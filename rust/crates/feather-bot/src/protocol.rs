//! `featherbot` 与 `feather-botd` 之间的协议。
//!
//! Unix socket 上**每行一个 JSON**：
//! - 请求：`{"v":1,"id":"<请求ID>","method":"...","params":{...}}`
//! - 成功：`{"v":1,"id":"...","ok":true,"result":{...}}`
//! - 失败：`{"v":1,"id":"...","ok":false,"error":{"kind":"...","message":"..."}}`
//!
//! 完整的请求/响应示例见 `docs/FEATHERBOT_PROTOCOL.md`。

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::storage::{Bot, ConversationInfo, StoredMessage};
use crate::usage::UsageRow;

/// 协议版本。
pub const PROTOCOL_VERSION: u32 = 1;

/// 方法名：探活
pub const METHOD_PING: &str = "ping";
/// 方法名：服务状态
pub const METHOD_STATUS: &str = "status";
/// 方法名：列出 Bot
pub const METHOD_LIST_BOTS: &str = "list_bots";
/// 方法名：新建 Bot
pub const METHOD_CREATE_BOT: &str = "create_bot";
/// 方法名：修改 Bot
pub const METHOD_UPDATE_BOT: &str = "update_bot";
/// 方法名：复制 Bot
pub const METHOD_COPY_BOT: &str = "copy_bot";
/// 方法名：删除 Bot
pub const METHOD_DELETE_BOT: &str = "delete_bot";
/// 方法名：列出对话
pub const METHOD_LIST_CONVERSATIONS: &str = "list_conversations";
/// 方法名：取消息
pub const METHOD_GET_MESSAGES: &str = "get_messages";
/// 方法名：发消息（会真的调模型）
pub const METHOD_SEND_MESSAGE: &str = "send_message";
pub const METHOD_SEND_GROUP_MESSAGE: &str = "send_group_message";
pub const METHOD_GET_GROUP_EVENTS: &str = "get_group_events";
pub const GROUP_CONVERSATION_ID: &str = "group-public";
/// 方法名：清空一个对话
pub const METHOD_CLEAR_CONVERSATION: &str = "clear_conversation";
/// 方法名：清空全部
pub const METHOD_CLEAR_ALL: &str = "clear_all";
/// 方法名：用量汇总
pub const METHOD_GET_USAGE_SUMMARY: &str = "get_usage_summary";
/// 方法名：读配置
pub const METHOD_GET_CONFIG: &str = "get_config";
/// 方法名：改配置
pub const METHOD_SET_CONFIG: &str = "set_config";
/// 方法名：设置 Key（任务书要求命令行「全部通过 socket 通信」，所以 Key 也走协议）
pub const METHOD_SET_KEY: &str = "set_key";
/// 方法名：清除 Key
pub const METHOD_CLEAR_KEY: &str = "clear_key";

/// 全部支持的方法（未知方法会被拒绝）。
pub const KNOWN_METHODS: [&str; 19] = [
    METHOD_PING,
    METHOD_STATUS,
    METHOD_LIST_BOTS,
    METHOD_CREATE_BOT,
    METHOD_UPDATE_BOT,
    METHOD_COPY_BOT,
    METHOD_DELETE_BOT,
    METHOD_LIST_CONVERSATIONS,
    METHOD_GET_MESSAGES,
    METHOD_SEND_MESSAGE,
    METHOD_SEND_GROUP_MESSAGE,
    METHOD_GET_GROUP_EVENTS,
    METHOD_CLEAR_CONVERSATION,
    METHOD_CLEAR_ALL,
    METHOD_GET_USAGE_SUMMARY,
    METHOD_GET_CONFIG,
    METHOD_SET_CONFIG,
    METHOD_SET_KEY,
    METHOD_CLEAR_KEY,
];

/// 一条请求。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Request {
    /// 协议版本
    pub v: u32,
    /// 请求 ID（客户端生成，响应里原样带回）
    pub id: String,
    /// 方法名
    pub method: String,
    /// 参数
    #[serde(default)]
    pub params: Value,
}

/// 一条响应。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Response {
    /// 协议版本
    pub v: u32,
    /// 请求 ID
    pub id: String,
    /// 是否成功
    pub ok: bool,
    /// 成功时的结果
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result: Option<Value>,
    /// 失败时的错误
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<ErrorBody>,
}

/// 错误内容。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorBody {
    /// 机器可读的错误类型（`bad_params`、`unknown_method`、`disabled`、`auth`…）
    pub kind: String,
    /// 给人看的中文说明
    pub message: String,
}

impl Request {
    /// 造一条请求（ID 自动生成）。
    pub fn new(method: &str, params: Value) -> Self {
        Self {
            v: PROTOCOL_VERSION,
            id: uuid::Uuid::new_v4().to_string(),
            method: method.to_string(),
            params,
        }
    }
}

impl Response {
    /// 成功响应。
    pub fn ok(id: &str, result: Value) -> Self {
        Self {
            v: PROTOCOL_VERSION,
            id: id.to_string(),
            ok: true,
            result: Some(result),
            error: None,
        }
    }

    /// 失败响应。
    pub fn error(id: &str, kind: &str, message: &str) -> Self {
        Self {
            v: PROTOCOL_VERSION,
            id: id.to_string(),
            ok: false,
            result: None,
            error: Some(ErrorBody {
                kind: kind.to_string(),
                message: message.to_string(),
            }),
        }
    }
}

/// 解析一行请求；JSON 坏了或者版本不认识都返回错误。
pub fn parse_request(line: &str) -> Result<Request, ErrorBody> {
    match serde_json::from_str::<Request>(line) {
        Ok(request) => {
            if request.v != PROTOCOL_VERSION {
                return Err(ErrorBody {
                    kind: "bad_version".to_string(),
                    message: format!(
                        "不支持的协议版本 {}（本程序只支持 v{}）",
                        request.v, PROTOCOL_VERSION
                    ),
                });
            }
            Ok(request)
        }
        Err(error) => Err(ErrorBody {
            kind: "bad_request".to_string(),
            message: format!("请求不是合法的 JSON：{error}"),
        }),
    }
}

// ---- 参数 ----

/// `create_bot` 的参数。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateBotParams {
    /// 名字
    pub name: String,
    /// persona（不填用默认）
    #[serde(default)]
    pub persona: Option<String>,
    /// 单独指定的模型
    #[serde(default)]
    pub model_override: Option<String>,
}

/// `update_bot` 的参数。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateBotParams {
    /// Bot ID
    pub id: String,
    /// 新名字
    #[serde(default)]
    pub name: Option<String>,
    /// 新 persona
    #[serde(default)]
    pub persona: Option<String>,
    /// 新模型；空字符串表示恢复默认模型
    #[serde(default)]
    pub model_override: Option<String>,
    /// 启用 / 停用
    #[serde(default)]
    pub enabled: Option<bool>,
}

/// `copy_bot` 的参数。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CopyBotParams {
    /// 源 Bot ID
    pub id: String,
    /// 新名字（不填是「原名 副本」）
    #[serde(default)]
    pub name: Option<String>,
}

/// 只需要一个 `id` 的方法（`delete_bot`）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BotIdParams {
    /// Bot ID
    pub id: String,
}

/// `list_conversations` 的参数。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ListConversationsParams {
    /// 只看这个 Bot 的对话
    #[serde(default)]
    pub bot_id: Option<String>,
}

/// `get_messages` 的参数。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetMessagesParams {
    /// 对话 ID
    pub conversation_id: String,
    /// 只要最后 N 条
    #[serde(default)]
    pub limit: Option<usize>,
}

/// `send_message` 的参数。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SendMessageParams {
    /// 发给哪个 Bot
    pub bot_id: String,
    /// 用户输入的文字
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SendGroupMessageParams {
    pub text: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetGroupEventsParams {
    #[serde(default)]
    pub after_id: Option<String>,
}

/// `clear_conversation` 的参数。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClearConversationParams {
    /// 对话 ID
    pub conversation_id: String,
}

/// `set_config` 的参数（只改给出的字段）。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SetConfigParams {
    /// 预设（`deepseek` / `dashscope` / `ollama` / `custom`）
    #[serde(default)]
    pub preset: Option<String>,
    /// 接口地址
    #[serde(default)]
    pub base_url: Option<String>,
    /// 模型名
    #[serde(default)]
    pub model: Option<String>,
    /// 超时秒数
    #[serde(default)]
    pub timeout_secs: Option<u64>,
    /// 是否启用
    #[serde(default)]
    pub enabled: Option<bool>,
    /// 上下文最多带多少条历史
    #[serde(default)]
    pub max_context_messages: Option<usize>,
}

/// `set_key` 的参数。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SetKeyParams {
    /// Key 原文（只走本机 socket，不落盘到日志）
    pub key: String,
}

// ---- 结果 ----

/// `ping` 的结果。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PingResult {
    /// 恒为 `true`
    pub pong: bool,
    /// 服务版本
    pub version: String,
}

/// `status` 的结果。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatusResult {
    /// 服务版本
    pub version: String,
    /// 预设 id
    pub preset: String,
    /// 预设中文名
    pub preset_label: String,
    /// 接口地址
    pub base_url: String,
    /// 模型名
    pub model: String,
    /// 会发到哪台主机
    pub host: String,
    /// 是否启用
    pub enabled: bool,
    /// Key 是否已设置
    pub key_set: bool,
    /// Key 长度
    pub key_len: usize,
    /// 超时秒数
    pub timeout_secs: u64,
    /// 上下文条数
    pub max_context_messages: usize,
    /// Bot 个数
    pub bots: usize,
}

/// `get_config` / `set_config` 的结果。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigResult {
    /// 预设 id
    pub preset: String,
    /// 预设中文名
    pub preset_label: String,
    /// 接口地址
    pub base_url: String,
    /// 模型名
    pub model: String,
    /// 会发到哪台主机
    pub host: String,
    /// 是否启用
    pub enabled: bool,
    /// Key 是否已设置（**只给状态，不给原文**）
    pub key_set: bool,
    /// Key 长度
    pub key_len: usize,
    /// 超时秒数
    pub timeout_secs: u64,
    /// 上下文条数
    pub max_context_messages: usize,
}

/// `list_bots` 的结果。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BotsResult {
    /// 全部 Bot
    pub bots: Vec<Bot>,
}

/// `create_bot` / `update_bot` / `copy_bot` / `delete_bot` 的结果。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BotResult {
    /// 被操作的那个 Bot
    pub bot: Bot,
}

/// `list_conversations` 的结果。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConversationsResult {
    /// 对话列表
    pub conversations: Vec<ConversationInfo>,
}

/// `get_messages` 的结果。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessagesResult {
    /// 对话 ID
    pub conversation_id: String,
    /// 消息（按时间从旧到新）
    pub messages: Vec<StoredMessage>,
}

/// `send_message` 的结果。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SendResult {
    /// 这次消息进了哪个对话
    pub conversation_id: String,
    /// 用户那条消息
    pub user: StoredMessage,
    /// Bot 的回复
    pub reply: StoredMessage,
}

/// 群聊事件也以相同的扁平结构存入 group-public.jsonl。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GroupEvent {
    pub id: String,
    pub turn_id: String,
    pub speaker: String,
    #[serde(flatten)]
    pub message: StoredMessage,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SendGroupResult {
    pub turn_id: String,
    pub user_event_id: String,
    pub recipients: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupEventsResult {
    pub events: Vec<GroupEvent>,
    /// 客户端游标已失效，须用 events 替换本地历史。
    pub reset: bool,
    pub active_turn: Option<String>,
}

/// `clear_conversation` 的结果。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClearConversationResult {
    /// 删掉了多少条消息
    pub removed: usize,
}

/// `clear_all` 的结果。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClearAllResult {
    /// 删掉了几个对话
    pub conversations: usize,
    /// 用量记录是否也删了
    pub usage_removed: bool,
}

/// `get_usage_summary` 的结果。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsageSummaryResult {
    /// 逐次调用的统计。旧版服务未提供这个字段。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub details: Option<crate::usage::UsageDetails>,
    /// 按 Bot + 模型汇总
    pub rows: Vec<UsageRow>,
    /// 总调用次数
    pub total_calls: u64,
    /// 总失败次数
    pub total_failures: u64,
    /// 总输入 token
    pub total_prompt_tokens: u64,
    /// 总输出 token
    pub total_completion_tokens: u64,
}

/// `set_key` / `clear_key` 的结果。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyResult {
    /// Key 是否已设置
    pub key_set: bool,
    /// Key 长度
    pub key_len: usize,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn request_serializes_to_the_documented_shape() {
        let request = Request::new(METHOD_SEND_MESSAGE, json!({"bot_id": "b1", "text": "你好"}));
        let value = serde_json::to_value(&request).expect("能序列化");
        assert_eq!(value["v"], 1);
        assert_eq!(value["method"], "send_message");
        assert_eq!(value["params"]["text"], "你好");
        assert!(value["id"]
            .as_str()
            .map(|id| !id.is_empty())
            .unwrap_or(false));
    }

    #[test]
    fn response_has_either_result_or_error() {
        let success = Response::ok("req-1", json!({"pong": true}));
        let value = serde_json::to_value(&success).expect("能序列化");
        assert_eq!(value["ok"], true);
        assert!(value.get("error").is_none(), "成功时不该有 error 字段");

        let failure = Response::error("req-2", "disabled", "模型网关未启用");
        let value = serde_json::to_value(&failure).expect("能序列化");
        assert_eq!(value["ok"], false);
        assert_eq!(value["error"]["kind"], "disabled");
        assert!(value.get("result").is_none(), "失败时不该有 result 字段");
    }

    #[test]
    fn parse_request_rejects_bad_json_and_bad_version() {
        let error = parse_request("{不是 json").expect_err("坏 JSON 必须报错");
        assert_eq!(error.kind, "bad_request");

        let error =
            parse_request(r#"{"v":99,"id":"x","method":"ping"}"#).expect_err("版本不对必须报错");
        assert_eq!(error.kind, "bad_version");

        let request = parse_request(r#"{"v":1,"id":"x","method":"ping"}"#).expect("能解析");
        assert_eq!(request.method, "ping");
        assert!(request.params.is_null(), "没给 params 时应当是 null");
    }

    #[test]
    fn every_documented_method_is_known() {
        for method in [
            "ping",
            "status",
            "list_bots",
            "create_bot",
            "update_bot",
            "copy_bot",
            "delete_bot",
            "list_conversations",
            "get_messages",
            "send_message",
            "send_group_message",
            "get_group_events",
            "clear_conversation",
            "clear_all",
            "get_usage_summary",
            "get_config",
            "set_config",
        ] {
            assert!(
                KNOWN_METHODS.contains(&method),
                "任务书要求的方法 {method} 必须存在"
            );
        }
    }
}
