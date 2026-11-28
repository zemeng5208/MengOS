//! MengOS 的模型网关：统一走 OpenAI 兼容接口 `POST <base_url>/chat/completions`。
//!
//! 这个库**不依赖 GTK**，也不做任何 IO 之外的决策：
//! - 请求/响应结构、错误分类、脱敏都是纯逻辑，可以直接单元测试；
//! - 真正的网络调用只有一个函数 [`chat`]；
//! - Key 用 [`Secret`] 包起来，`Debug`/`Display` 都只输出 `<redacted>`。
//!
//! 默认状态是**未启用**（[`GatewayConfig::enabled`] 为 `false`）：未启用时
//! [`chat`] 直接返回 [`GatewayError::Disabled`]，**不会发出任何网络连接**。

mod client;
mod config;
mod error;
mod message;
mod secret;

pub use client::chat;
pub use config::{GatewayConfig, Preset, PRESETS};
pub use error::GatewayError;
pub use message::{parse_response, ChatMessage, ChatRequest, ChatResponse, Role};
pub use secret::{redact, truncate_detail, Secret};
