//! API Key 的包装与脱敏。

use std::fmt;

/// 一个 API Key。
///
/// `Debug` 与 `Display` 都只输出 `<redacted>`，所以即使有人不小心
/// `println!("{config:?}")` 也不会把 Key 打到日志里。真正要用 Key 的地方
/// 必须显式调用 [`Secret::expose`]。
#[derive(Clone, PartialEq, Eq)]
pub struct Secret(String);

impl Secret {
    /// 包一个 Key 进来。
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    /// 取出原文。**只允许**在拼 `Authorization` 请求头时调用。
    pub fn expose(&self) -> &str {
        &self.0
    }

    /// Key 的字符数（界面上只显示「已设置（长度 N）」）。
    pub fn len(&self) -> usize {
        self.0.chars().count()
    }

    /// 是否为空 Key。
    pub fn is_empty(&self) -> bool {
        self.0.trim().is_empty()
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("<redacted>")
    }
}

impl fmt::Display for Secret {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("<redacted>")
    }
}

/// 把 `secrets` 里出现的每一段文字替换成 `<redacted>`。
///
/// 所有要写进日志、错误信息、stderr 的内容都必须先过这个函数。
pub fn redact(text: &str, secrets: &[&str]) -> String {
    let mut output = text.to_string();
    for secret in secrets {
        if !secret.is_empty() {
            output = output.replace(secret, "<redacted>");
        }
    }
    output
}

/// 把过长的服务端返回截断到 `max_chars` 个字符，末尾加 `…`。
pub fn truncate_detail(text: &str, max_chars: usize) -> String {
    let mut chars = text.chars();
    let truncated: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() {
        format!("{truncated}…")
    } else {
        truncated
    }
}
