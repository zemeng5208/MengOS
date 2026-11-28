//! 请求与响应的数据结构，以及响应的解析。

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::GatewayError;

/// 一条消息的角色。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    /// 系统提示词（persona）
    System,
    /// 用户输入
    User,
    /// 模型回复
    Assistant,
}

impl Role {
    /// 写进 JSONL 历史与协议里的短名字。
    pub fn id(&self) -> &'static str {
        match self {
            Self::System => "system",
            Self::User => "user",
            Self::Assistant => "assistant",
        }
    }
}

/// 一条对话消息。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatMessage {
    /// 谁说的
    pub role: Role,
    /// 说了什么
    pub content: String,
}

impl ChatMessage {
    /// 系统提示词
    pub fn system(content: impl Into<String>) -> Self {
        Self {
            role: Role::System,
            content: content.into(),
        }
    }

    /// 用户消息
    pub fn user(content: impl Into<String>) -> Self {
        Self {
            role: Role::User,
            content: content.into(),
        }
    }

    /// 模型消息
    pub fn assistant(content: impl Into<String>) -> Self {
        Self {
            role: Role::Assistant,
            content: content.into(),
        }
    }
}

/// 发给 `/chat/completions` 的请求体。
///
/// 序列化结果固定是 `{"model": "...", "messages": [...], "stream": false}`。
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ChatRequest {
    /// 模型名
    pub model: String,
    /// 消息列表
    pub messages: Vec<ChatMessage>,
    /// 本批固定 `false`（整段返回，不做流式输出）
    pub stream: bool,
}

impl ChatRequest {
    /// 用模型名和消息列表组一个请求；`stream` 恒为 `false`。
    pub fn new(model: impl Into<String>, messages: &[ChatMessage]) -> Self {
        Self {
            model: model.into(),
            messages: messages.to_vec(),
            stream: false,
        }
    }
}

/// 解析好的模型回复。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatResponse {
    /// 回复正文
    pub content: String,
    /// 输入 token 数；供应商没返回就是 `None`（**不估算**）
    pub prompt_tokens: Option<u32>,
    /// 输出 token 数；供应商没返回就是 `None`（**不估算**）
    pub completion_tokens: Option<u32>,
    /// 实际使用的模型名；供应商没返回时由调用方填回请求里的模型名
    pub model: String,
    /// 这次请求耗时（毫秒）
    pub latency_ms: u64,
}

/// 从 OpenAI 兼容的响应 JSON 里取出正文、token 与模型名。
///
/// 只认 `choices[0].message.content` 和 `usage.{prompt_tokens,completion_tokens}`；
/// 拿不到就报 [`GatewayError::BadResponse`]，**绝不编造内容或 token 数**。
pub fn parse_response(value: &Value, latency_ms: u64) -> Result<ChatResponse, GatewayError> {
    let choices = value
        .get("choices")
        .and_then(Value::as_array)
        .ok_or_else(|| GatewayError::BadResponse {
            detail: "响应里没有 choices 数组".to_string(),
        })?;
    let first = choices.first().ok_or_else(|| GatewayError::BadResponse {
        detail: "响应里的 choices 是空数组".to_string(),
    })?;

    let content = first
        .get("message")
        .and_then(|message| message.get("content"))
        .and_then(Value::as_str)
        .ok_or_else(|| GatewayError::BadResponse {
            detail: "响应里没有 choices[0].message.content 字符串".to_string(),
        })?;
    if content.is_empty() {
        return Err(GatewayError::BadResponse {
            detail: "模型返回的 content 是空字符串".to_string(),
        });
    }

    let usage = value.get("usage");
    let prompt_tokens = usage
        .and_then(|usage| usage.get("prompt_tokens"))
        .and_then(Value::as_u64)
        .map(|tokens| tokens.min(u64::from(u32::MAX)) as u32);
    let completion_tokens = usage
        .and_then(|usage| usage.get("completion_tokens"))
        .and_then(Value::as_u64)
        .map(|tokens| tokens.min(u64::from(u32::MAX)) as u32);
    let model = value
        .get("model")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();

    Ok(ChatResponse {
        content: content.to_string(),
        prompt_tokens,
        completion_tokens,
        model,
        latency_ms,
    })
}
