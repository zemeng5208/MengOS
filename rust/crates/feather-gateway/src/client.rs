//! 真正的网络调用：`POST <base_url>/chat/completions`。
//!
//! 用 `ureq` 的同步 API，调用方负责把它放到后台线程里跑（GTK 主线程不能做阻塞 IO）。
//! 关键设置：
//! - `timeout_global`：整次请求（含读响应体）的总超时；
//! - `http_status_as_error(false)`：4xx/5xx 不当作 `Err`，这样才能读到服务端
//!   返回的错误正文，把原文交给用户看（先脱敏）。

use std::time::{Duration, Instant};

use ureq::Agent;

use crate::config::GatewayConfig;
use crate::error::GatewayError;
use crate::message::{parse_response, ChatMessage, ChatRequest, ChatResponse};
use crate::secret::{redact, truncate_detail, Secret};

/// 服务端返回的错误正文最多保留多少个字符（脱敏后再截断）。
const MAX_DETAIL_CHARS: usize = 500;

/// 调一次模型，整段返回。
///
/// - 未启用 → [`GatewayError::Disabled`]，**不会发出任何连接**；
/// - 服务商需要 Key 却没有 → [`GatewayError::MissingKey`]，同样不发连接；
/// - 401/403 → `Auth`，429 → `RateLimited`，5xx → `Server`，超时 → `Timeout`，
///   连不上 → `Network`，结构不对 → `BadResponse`。
pub fn chat(
    config: &GatewayConfig,
    api_key: Option<&Secret>,
    messages: &[ChatMessage],
) -> Result<ChatResponse, GatewayError> {
    if !config.enabled {
        return Err(GatewayError::Disabled);
    }
    if config.base_url.trim().is_empty() || config.model.trim().is_empty() {
        return Err(GatewayError::NotConfigured);
    }

    let key = api_key.filter(|key| !key.is_empty());
    if config.preset.requires_key() && key.is_none() {
        return Err(GatewayError::MissingKey);
    }

    let secrets: Vec<&str> = key.map(|key| vec![key.expose()]).unwrap_or_default();
    let body = ChatRequest::new(&config.model, messages);
    let body = serde_json::to_string(&body).map_err(|error| GatewayError::BadResponse {
        detail: redact(&error.to_string(), &secrets),
    })?;

    let timeout = Duration::from_secs(config.timeout_secs.max(1));
    let agent: Agent = Agent::config_builder()
        .timeout_global(Some(timeout))
        .http_status_as_error(false)
        .build()
        .into();

    let url = config.chat_url();
    let mut request = agent
        .post(&url)
        .header("Content-Type", "application/json")
        .header("Accept", "application/json");
    if let Some(key) = key {
        let authorization = format!("Bearer {}", key.expose());
        request = request.header("Authorization", authorization.as_str());
    }

    let started = Instant::now();
    let mut response = match request.send(body.as_str()) {
        Ok(response) => response,
        Err(error) => return Err(transport_error(error, &secrets, config)),
    };
    let status = response.status().as_u16();
    let text = response
        .body_mut()
        .read_to_string()
        .map_err(|error| GatewayError::BadResponse {
            detail: redact(
                &truncate_detail(&error.to_string(), MAX_DETAIL_CHARS),
                &secrets,
            ),
        })?;
    let latency_ms = started.elapsed().as_millis() as u64;
    let detail = redact(&truncate_detail(&text, MAX_DETAIL_CHARS), &secrets);

    match status {
        200..=299 => {}
        401 | 403 => {
            return Err(GatewayError::Auth { status, detail });
        }
        429 => {
            return Err(GatewayError::RateLimited { detail });
        }
        500..=599 => {
            return Err(GatewayError::Server { status, detail });
        }
        _ => {
            return Err(GatewayError::BadResponse {
                detail: format!("HTTP {status}：{detail}"),
            });
        }
    }

    let value: serde_json::Value =
        serde_json::from_str(&text).map_err(|error| GatewayError::BadResponse {
            detail: redact(
                &truncate_detail(&format!("{error}；服务端原文：{text}"), MAX_DETAIL_CHARS),
                &secrets,
            ),
        })?;
    let mut parsed =
        parse_response(&value, latency_ms).map_err(|error| redact_error(error, &secrets))?;
    if parsed.model.is_empty() {
        parsed.model = config.model.clone();
    }
    Ok(parsed)
}

/// 把 `ureq` 的传输层错误翻译成我们的分类。
fn transport_error(error: ureq::Error, secrets: &[&str], config: &GatewayConfig) -> GatewayError {
    let detail = redact(
        &truncate_detail(&error.to_string(), MAX_DETAIL_CHARS),
        secrets,
    );
    match error {
        ureq::Error::Timeout(_) => GatewayError::Timeout {
            detail: format!(
                "超过 {} 秒没有收到响应（{detail}）",
                config.timeout_secs.max(1)
            ),
        },
        _ => GatewayError::Network { detail },
    }
}

/// 再兜一次脱敏：解析阶段拼出来的 `detail` 也可能夹带服务端回显的 Key。
fn redact_error(error: GatewayError, secrets: &[&str]) -> GatewayError {
    let clean = |detail: String| redact(&detail, secrets);
    match error {
        GatewayError::Auth { status, detail } => GatewayError::Auth {
            status,
            detail: clean(detail),
        },
        GatewayError::RateLimited { detail } => GatewayError::RateLimited {
            detail: clean(detail),
        },
        GatewayError::Server { status, detail } => GatewayError::Server {
            status,
            detail: clean(detail),
        },
        GatewayError::Timeout { detail } => GatewayError::Timeout {
            detail: clean(detail),
        },
        GatewayError::Network { detail } => GatewayError::Network {
            detail: clean(detail),
        },
        GatewayError::BadResponse { detail } => GatewayError::BadResponse {
            detail: clean(detail),
        },
        other => other,
    }
}
