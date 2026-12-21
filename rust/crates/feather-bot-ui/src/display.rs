//! 界面上「怎么显示」的纯逻辑：不依赖 GTK，可以直接单元测试。
//!
//! 这里只做三件事：把一条消息变成一行展示数据、把时间变成人看的文字、把 token 数变成文字。
//! **token 数只来自模型返回的 `usage` 字段**：没有就是「供应商未返回」，绝不估算。

use featherbot::storage::StoredMessage;

/// 等待模型回复时输入框旁边的小字。
pub const WAITING: &str = "正在等待模型回复…";

/// 网关未启用时顶部黄色提示条的文字（与命令行一致）。
pub const BANNER_TEXT: &str = "模型网关未启用";

/// 右栏标题（任务书 T19 第 3 条要求逐字一致）。
pub const RIGHT_PANEL_TITLE: &str = "共享 GUI 工作区";

/// 右栏正文（任务书 T19 第 3 条要求逐字一致，**不准放假画面**）。
pub const RIGHT_PANEL_BODY: &str =
    "尚未实现（第四批）：所有 Bot 共用一个独立的图形工作环境，操作冲突自动排队。";

/// 左栏的「公共群聊」入口文字。
pub const GROUP_CHAT_LABEL: &str = "公共群聊";

/// Bot 没有单独指定模型时的说明。
pub const DEFAULT_MODEL_HINT: &str = "（用网关默认模型）";

/// 一条消息在界面上的展示模型。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessageRow {
    /// `user` / `bot` / `error`：决定气泡样式
    pub kind: String,
    /// 正文
    pub content: String,
    /// 气泡下面那行小字
    pub meta: String,
    /// 用户消息靠右
    pub align_end: bool,
}

/// 把一条存下来的消息变成展示行。
///
/// `offset_minutes` 是本地时区相对 UTC 的分钟数（`featherbot::text::local_offset_minutes()`）。
pub fn message_row(message: &StoredMessage, now: u64, offset_minutes: i32) -> MessageRow {
    let align_end = message.role == "user";
    let kind = match message.role.as_str() {
        "user" => "user",
        "assistant" => "bot",
        _ => "error",
    };
    MessageRow {
        kind: kind.to_string(),
        content: message.content.clone(),
        meta: meta_line(message, now, offset_minutes),
        align_end,
    }
}

/// 时间：同一天只显示 `HH:MM`，不是同一天显示 `MM-DD HH:MM`（本地时间）。
pub fn format_time(epoch: u64, now: u64, offset_minutes: i32) -> String {
    let stamp = featherbot::text::format_local(epoch, offset_minutes);
    let today = featherbot::text::format_local(now, offset_minutes);
    let (day, clock) = match stamp.split_once(' ') {
        Some(parts) => parts,
        None => return stamp,
    };
    let today_day = today.split_once(' ').map(|(day, _)| day).unwrap_or("");
    if day == today_day {
        clock.to_string()
    } else {
        stamp
    }
}

/// token 文字：`输入 7 / 输出 3`；供应商没返回就说 `供应商未返回`。
///
/// 直接复用命令行里的实现，保证窗口和 `featherbot chat` 显示一致。
pub fn token_text(prompt_tokens: Option<u32>, completion_tokens: Option<u32>) -> String {
    let text = featherbot::text::format_tokens(prompt_tokens, completion_tokens);
    text.strip_prefix("tokens: ").unwrap_or(&text).to_string()
}

/// 气泡下面那行小字：时间；Bot 的消息再带上 token 数与耗时。
pub fn meta_line(message: &StoredMessage, now: u64, offset_minutes: i32) -> String {
    let time = format_time(message.at, now, offset_minutes);
    if message.role != "assistant" {
        return time;
    }
    let mut parts = vec![
        time,
        token_text(message.prompt_tokens, message.completion_tokens),
    ];
    if let Some(latency_ms) = message.latency_ms {
        parts.push(format!("{latency_ms} ms"));
    }
    if let Some(model) = message.model.as_deref().filter(|model| !model.is_empty()) {
        parts.push(format!("模型：{model}"));
    }
    parts.join(" · ")
}

/// 出错时插进消息列表的那条红色提示：中文说明 + 原文。
pub fn error_text(kind: &str, message: &str) -> String {
    format!("{}：{message}", error_label(kind))
}

/// 错误类型的短中文名（协议里的 `kind` → 界面文字）。
pub fn error_label(kind: &str) -> &'static str {
    match kind {
        "not_configured" => "网关未配置",
        "disabled" => "网关未启用",
        "missing_key" => "缺少 API Key",
        "auth" => "认证失败",
        "rate_limited" => "请求过于频繁",
        "server" => "模型服务端错误",
        "timeout" => "请求超时",
        "network" => "网络错误",
        "bad_response" => "返回内容看不懂",
        "not_running" => "后台服务未运行",
        "storage" => "读写数据失败",
        "not_found" => "找不到",
        "conflict" => "名字冲突",
        "bad_params" => "参数不对",
        _ => "出错了",
    }
}

/// 私聊对话 ID：和 `feather-botd` 里的约定一致（T18 的决定）。
pub fn conversation_id_for(bot_id: &str) -> String {
    format!("private-{bot_id}")
}

/// Bot 用的模型文字：留空说明用网关默认模型。
pub fn model_text(model_override: Option<&str>) -> String {
    match model_override.map(str::trim) {
        Some(model) if !model.is_empty() => model.to_string(),
        _ => DEFAULT_MODEL_HINT.to_string(),
    }
}

/// 消息列表为空时的提示（有 Bot 但没有对话记录）。
pub fn empty_chat_hint(bot_name: &str) -> String {
    format!("还没有和「{bot_name}」聊过。在下面输入消息，按 Ctrl+Enter 发送。")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 造一条消息：`role` 是 user / assistant / error。
    fn message(role: &str, content: &str, at: u64) -> StoredMessage {
        StoredMessage {
            role: role.to_string(),
            content: content.to_string(),
            at,
            prompt_tokens: None,
            completion_tokens: None,
            latency_ms: None,
            model: None,
        }
    }

    /// 造一条带用量信息的 Bot 消息。
    fn bot_message(at: u64) -> StoredMessage {
        StoredMessage {
            prompt_tokens: Some(7),
            completion_tokens: Some(3),
            latency_ms: Some(12),
            ..message("assistant", "这是来自测试服务的回复", at)
        }
    }

    #[test]
    fn token_text_shows_both_numbers() {
        assert_eq!(token_text(Some(7), Some(3)), "输入 7 / 输出 3");
    }

    #[test]
    fn token_text_says_not_returned_when_usage_missing() {
        assert_eq!(token_text(None, None), "供应商未返回");
    }

    #[test]
    fn token_text_says_not_returned_when_only_one_side_present() {
        assert_eq!(token_text(Some(7), None), "供应商未返回");
        assert_eq!(token_text(None, Some(3)), "供应商未返回");
    }

    #[test]
    fn format_time_same_day_shows_only_hour_and_minute() {
        // 2026-11-29 12:37 与 2026-11-29 13:00（东八区）
        let at = 1_796_018_220;
        let now = at + 1_380;
        let text = format_time(at, now, 480);
        assert_eq!(text.len(), 5, "同一天只显示 HH:MM，实际是 {text}");
        assert!(text.contains(':'), "实际是 {text}");
    }

    #[test]
    fn format_time_other_day_shows_month_and_day() {
        let at = 1_796_018_220;
        let now = at + 86_400;
        let text = format_time(at, now, 480);
        assert_eq!(
            text.len(),
            11,
            "不是同一天要显示 MM-DD HH:MM，实际是 {text}"
        );
        assert!(text.contains(' '), "实际是 {text}");
    }

    #[test]
    fn meta_line_for_bot_has_time_tokens_and_latency() {
        let now = 1_796_018_220 + 60;
        let meta = meta_line(&bot_message(1_796_018_220), now, 480);
        assert!(meta.contains("输入 7 / 输出 3"), "实际是 {meta}");
        assert!(meta.contains("12 ms"), "实际是 {meta}");
        assert_eq!(meta.matches(" · ").count(), 2, "实际是 {meta}");
    }

    #[test]
    fn reply_shows_model_returned_by_provider_when_available() {
        let mut message = bot_message(1_796_018_220);
        assert!(!meta_line(&message, message.at, 480).contains("模型："));
        message.model = Some("provider-model".into());
        assert!(meta_line(&message, message.at, 480).ends_with("模型：provider-model"));
    }

    #[test]
    fn meta_line_for_user_has_only_time() {
        let now = 1_796_018_220 + 60;
        let meta = meta_line(&message("user", "你好", 1_796_018_220), now, 480);
        assert!(!meta.contains("tokens"), "用户消息不该显示 token：{meta}");
        assert!(!meta.contains(" · "), "用户消息只有时间：{meta}");
    }

    #[test]
    fn message_row_aligns_user_to_the_end_and_bot_to_the_start() {
        let now = 1_796_018_280;
        let user = message_row(&message("user", "你好", 1_796_018_220), now, 480);
        assert!(user.align_end);
        assert_eq!(user.kind, "user");
        let bot = message_row(&bot_message(1_796_018_220), now, 480);
        assert!(!bot.align_end);
        assert_eq!(bot.kind, "bot");
        assert_eq!(bot.content, "这是来自测试服务的回复");
    }

    #[test]
    fn error_message_becomes_error_row() {
        let row = message_row(
            &message("error", "网关未启用", 1_796_018_220),
            1_796_018_280,
            480,
        );
        assert_eq!(row.kind, "error");
        assert!(!row.align_end);
    }

    #[test]
    fn error_text_keeps_chinese_label_and_original_message() {
        let text = error_text("disabled", "模型网关未启用：请先启用网关");
        assert!(text.starts_with("网关未启用："), "实际是 {text}");
        assert!(
            text.contains("模型网关未启用：请先启用网关"),
            "实际是 {text}"
        );
    }

    #[test]
    fn error_label_covers_unknown_kind() {
        assert_eq!(error_label("something_new"), "出错了");
    }

    #[test]
    fn conversation_id_for_private_bot_matches_daemon_convention() {
        assert_eq!(conversation_id_for("bot-1"), "private-bot-1");
    }

    #[test]
    fn model_text_falls_back_to_gateway_default() {
        assert_eq!(model_text(None), DEFAULT_MODEL_HINT);
        assert_eq!(model_text(Some("   ")), DEFAULT_MODEL_HINT);
        assert_eq!(model_text(Some("test-model")), "test-model");
    }

    #[test]
    fn empty_chat_hint_names_the_bot() {
        let hint = empty_chat_hint("助手");
        assert!(hint.contains("助手"), "实际是 {hint}");
        assert!(hint.contains("Ctrl+Enter"), "实际是 {hint}");
    }
}
