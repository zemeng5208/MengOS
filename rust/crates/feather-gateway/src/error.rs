//! 网关错误分类。每一类都有中文说明，界面上直接显示 `Display` 的内容。

use thiserror::Error;

/// 调用模型时可能出的错。`detail` 里永远是**已经脱敏过**的文字。
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum GatewayError {
    /// 还没填 base_url 或模型名
    #[error("模型网关未配置：请先设置接口地址与模型名")]
    NotConfigured,

    /// 网关处于「未启用」状态：此时不会发出任何网络请求
    #[error("模型网关未启用：请先启用网关（启用时会告诉你消息会发送到哪台服务器）")]
    Disabled,

    /// 这个服务商需要 Key，但没有设置
    #[error("缺少 API Key：请先设置 Key（本地 Ollama 预设不需要 Key）")]
    MissingKey,

    /// 401 / 403
    #[error("认证失败（HTTP {status}）：{detail}")]
    Auth {
        /// HTTP 状态码
        status: u16,
        /// 服务端返回的错误文字（已脱敏、已截断）
        detail: String,
    },

    /// 429
    #[error("请求过于频繁（HTTP 429）：{detail}")]
    RateLimited {
        /// 服务端返回的错误文字（已脱敏、已截断）
        detail: String,
    },

    /// 5xx
    #[error("模型服务端错误（HTTP {status}）：{detail}")]
    Server {
        /// HTTP 状态码
        status: u16,
        /// 服务端返回的错误文字（已脱敏、已截断）
        detail: String,
    },

    /// 超过配置的超时时间
    #[error("请求超时：{detail}")]
    Timeout {
        /// 说明文字
        detail: String,
    },

    /// 连不上（拒绝连接、DNS 失败、TLS 失败等）
    #[error("网络错误：{detail}")]
    Network {
        /// 说明文字
        detail: String,
    },

    /// 返回的内容不是预期的 JSON 结构
    #[error("返回内容无法解析：{detail}")]
    BadResponse {
        /// 说明文字
        detail: String,
    },
}

impl GatewayError {
    /// 给协议、日志、用量统计用的短名字（不含任何用户数据）。
    pub fn kind(&self) -> &'static str {
        match self {
            Self::NotConfigured => "not_configured",
            Self::Disabled => "disabled",
            Self::MissingKey => "missing_key",
            Self::Auth { .. } => "auth",
            Self::RateLimited { .. } => "rate_limited",
            Self::Server { .. } => "server",
            Self::Timeout { .. } => "timeout",
            Self::Network { .. } => "network",
            Self::BadResponse { .. } => "bad_response",
        }
    }
}
