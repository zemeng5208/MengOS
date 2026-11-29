//! `featherbot` 用来跟 `feather-botd` 说话的客户端。
//!
//! 连不上 socket 时给出任务书要求的那句提示，而不是抛一个看不懂的错误。

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::time::Duration;

use serde_json::Value;

use crate::paths::Paths;
use crate::protocol::{self, Request, Response};
use crate::text;

/// 客户端错误：`kind` 给程序看，`message` 给用户看。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientError {
    /// 错误类型（`not_running`、`not_found`、`bad_params`…）
    pub kind: String,
    /// 中文说明
    pub message: String,
}

impl std::fmt::Display for ClientError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for ClientError {}

/// 发一条请求，等一条响应。
pub fn call(paths: &Paths, method: &str, params: Value) -> Result<Value, ClientError> {
    call_with_timeout(paths, method, params, Duration::from_secs(180))
}

/// 带超时的版本（模型调用可能很慢，所以默认给 180 秒）。
pub fn call_with_timeout(
    paths: &Paths,
    method: &str,
    params: Value,
    timeout: Duration,
) -> Result<Value, ClientError> {
    let stream = UnixStream::connect(&paths.socket).map_err(|_| ClientError {
        kind: "not_running".to_string(),
        message: text::DAEMON_NOT_RUNNING.to_string(),
    })?;
    let _ = stream.set_read_timeout(Some(timeout));
    let _ = stream.set_write_timeout(Some(timeout));

    let request = Request::new(method, params);
    let line = serde_json::to_string(&request).map_err(|error| ClientError {
        kind: "internal".to_string(),
        message: format!("请求序列化失败：{error}"),
    })?;

    let mut writer = stream.try_clone().map_err(|error| ClientError {
        kind: "io".to_string(),
        message: format!("复制连接句柄失败：{error}"),
    })?;
    writeln!(writer, "{line}").map_err(|error| ClientError {
        kind: "io".to_string(),
        message: format!("发送请求失败：{error}"),
    })?;
    let _ = writer.flush();

    let mut reader = BufReader::new(stream);
    let mut response_line = String::new();
    reader
        .read_line(&mut response_line)
        .map_err(|error| ClientError {
            kind: "io".to_string(),
            message: format!("等待 feather-botd 回应时出错：{error}"),
        })?;
    if response_line.trim().is_empty() {
        return Err(ClientError {
            kind: "io".to_string(),
            message: "feather-botd 没有返回任何内容".to_string(),
        });
    }

    let response: Response =
        serde_json::from_str(response_line.trim()).map_err(|error| ClientError {
            kind: "bad_response".to_string(),
            message: format!("feather-botd 返回的内容看不懂：{error}"),
        })?;
    if response.ok {
        Ok(response.result.unwrap_or(Value::Null))
    } else {
        let error = response.error.unwrap_or(protocol::ErrorBody {
            kind: "unknown".to_string(),
            message: "feather-botd 没有给出错误说明".to_string(),
        });
        Err(ClientError {
            kind: error.kind,
            message: error.message,
        })
    }
}
