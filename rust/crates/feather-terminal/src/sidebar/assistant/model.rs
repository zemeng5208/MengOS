//! 助手页的状态和发给私聊的正文。

use featherbot::client::ClientError;
use std::path::Path;

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Availability {
    Loading,
    Offline,
    Disabled,
    NoBots,
    Ready,
    Error(String),
}

impl Availability {
    pub fn online(enabled: bool, has_bots: bool) -> Self {
        match (enabled, has_bots) {
            (false, _) => Self::Disabled,
            (true, false) => Self::NoBots,
            (true, true) => Self::Ready,
        }
    }

    pub fn failed(error: ClientError) -> Self {
        if error.kind == "not_running" {
            Self::Offline
        } else {
            Self::Error(error.message)
        }
    }

    pub fn label(&self) -> &str {
        match self {
            Self::Loading => "正在连接 FeatherBot…",
            Self::Offline => "FeatherBot 服务未运行",
            Self::Disabled => "模型网关未启用",
            Self::NoBots => "没有可用的 Bot",
            Self::Ready => "",
            Self::Error(message) => message,
        }
    }
}

pub(super) fn compose(
    text: &str,
    include_dir: bool,
    dir: Option<&Path>,
) -> Result<String, &'static str> {
    if text.trim().is_empty() {
        return Err("消息不能是空的");
    }
    if include_dir {
        let dir = dir.ok_or("无法读取当前目录，请重试或取消附带目录")?;
        Ok(format!("（当前目录：{}）\n{text}", dir.display()))
    } else {
        Ok(text.to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_the_typed_text_is_sent_by_default() {
        assert_eq!(
            compose("第一行\n第二行", false, Some(Path::new("/etc"))),
            Ok("第一行\n第二行".into())
        );
    }
    #[test]
    fn opt_in_prefix_preserves_the_full_directory_and_multiline_text() {
        assert_eq!(
            compose("你好\n再见", true, Some(Path::new("/tmp/有 空格"))),
            Ok("（当前目录：/tmp/有 空格）\n你好\n再见".into())
        );
    }
    #[test]
    fn missing_directory_or_empty_message_is_not_sent() {
        assert!(compose("你好", true, None).is_err());
        assert!(compose(" \n ", true, Some(Path::new("/"))).is_err());
    }
    #[test]
    fn gateway_and_bot_availability_have_distinct_messages() {
        assert_eq!(Availability::online(false, true).label(), "模型网关未启用");
        assert_eq!(Availability::online(true, false).label(), "没有可用的 Bot");
        assert_eq!(Availability::online(true, true), Availability::Ready);
    }
    #[test]
    fn service_and_protocol_errors_are_distinguished() {
        let error = |kind: &str| ClientError {
            kind: kind.into(),
            message: "协议错误".into(),
        };
        assert_eq!(
            Availability::failed(error("not_running")).label(),
            "FeatherBot 服务未运行"
        );
        assert_eq!(
            Availability::failed(error("bad_response")).label(),
            "协议错误"
        );
    }
}
