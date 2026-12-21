//! 只通过 socket 和 `feather-botd` 通信的客户端。
//!
//! 界面**不直接读写** `~/.config/mengos` / `~/.local/share/mengos` 里的任何文件，
//! 也不直接调用模型：一切都转成一条 socket 请求交给 `feather-botd`。
//! 这里复用 `featherbot` crate 里已经写好的连接代码与协议类型，避免两份实现走偏。

use serde::de::DeserializeOwned;
use serde_json::{json, Value};

use featherbot::client::{call, ClientError};
use featherbot::paths::Paths;
use featherbot::protocol::{
    self, BotResult, BotsResult, ClearConversationResult, ConfigResult, GroupEventsResult,
    KeyResult, MessagesResult, SendGroupResult, SendResult, StatusResult,
};
use featherbot::storage::Bot;

/// 界面侧的请求结果。
pub type Result<T> = std::result::Result<T, ClientError>;

/// 发一条请求并把结果解析成具体类型。
fn request<T: DeserializeOwned>(paths: &Paths, method: &str, params: Value) -> Result<T> {
    let value = call(paths, method, params)?;
    serde_json::from_value(value).map_err(|error| ClientError {
        kind: "bad_response".to_string(),
        message: format!("feather-botd 返回的内容和预期不一致：{error}"),
    })
}

/// 网关与运行状态（版本、预设、模型、是否启用、Key 有没有设置）。
pub fn status(paths: &Paths) -> Result<StatusResult> {
    request(paths, protocol::METHOD_STATUS, json!({}))
}

/// 所有 Bot。
pub fn list_bots(paths: &Paths) -> Result<Vec<Bot>> {
    let result: BotsResult = request(paths, protocol::METHOD_LIST_BOTS, json!({}))?;
    Ok(result.bots)
}

/// 某个对话里的消息。
pub fn messages(
    paths: &Paths,
    conversation_id: &str,
) -> Result<Vec<featherbot::storage::StoredMessage>> {
    let result: MessagesResult = request(
        paths,
        protocol::METHOD_GET_MESSAGES,
        json!({ "conversation_id": conversation_id, "limit": 500 }),
    )?;
    Ok(result.messages)
}

/// 给某个 Bot 发一条消息，等模型回复。
pub fn send_message(paths: &Paths, bot_id: &str, text: &str) -> Result<SendResult> {
    request(
        paths,
        protocol::METHOD_SEND_MESSAGE,
        json!({ "bot_id": bot_id, "text": text }),
    )
}

/// 提交群消息；各 Bot 的回复随后从事件接口读取。
pub fn send_group(paths: &Paths, text: &str) -> Result<SendGroupResult> {
    request(
        paths,
        protocol::METHOD_SEND_GROUP_MESSAGE,
        json!({ "text": text }),
    )
}

pub fn group_events(paths: &Paths, after_id: Option<&str>) -> Result<GroupEventsResult> {
    request(
        paths,
        protocol::METHOD_GET_GROUP_EVENTS,
        json!({ "after_id": after_id }),
    )
}

/// 清空一个对话，返回删掉的消息条数。
pub fn clear_conversation(paths: &Paths, conversation_id: &str) -> Result<usize> {
    let result: ClearConversationResult = request(
        paths,
        protocol::METHOD_CLEAR_CONVERSATION,
        json!({ "conversation_id": conversation_id }),
    )?;
    Ok(result.removed)
}

/// 新建 Bot。
pub fn create_bot(
    paths: &Paths,
    name: &str,
    persona: &str,
    model_override: Option<&str>,
) -> Result<Bot> {
    let result: BotResult = request(
        paths,
        protocol::METHOD_CREATE_BOT,
        json!({ "name": name, "persona": persona, "model_override": model_override }),
    )?;
    Ok(result.bot)
}

/// 修改 Bot（只改给出的字段）。
pub fn update_bot(
    paths: &Paths,
    id: &str,
    name: &str,
    persona: &str,
    model_override: Option<&str>,
    enabled: Option<bool>,
) -> Result<Bot> {
    let result: BotResult = request(
        paths,
        protocol::METHOD_UPDATE_BOT,
        json!({
            "id": id,
            "name": name,
            "persona": persona,
            "model_override": model_override,
            "enabled": enabled,
        }),
    )?;
    Ok(result.bot)
}

/// 复制一个 Bot。
pub fn copy_bot(paths: &Paths, id: &str, name: &str) -> Result<Bot> {
    let result: BotResult = request(
        paths,
        protocol::METHOD_COPY_BOT,
        json!({ "id": id, "name": name }),
    )?;
    Ok(result.bot)
}

/// 删除一个 Bot（它自己的私聊记录也一起删掉）。
pub fn delete_bot(paths: &Paths, id: &str) -> Result<Bot> {
    let result: BotResult = request(paths, protocol::METHOD_DELETE_BOT, json!({ "id": id }))?;
    Ok(result.bot)
}

/// 改网关配置（预设、地址、模型、超时、启用状态）。
pub fn set_config(paths: &Paths, params: Value) -> Result<ConfigResult> {
    request(paths, protocol::METHOD_SET_CONFIG, params)
}

/// 设置 Key（只发给 botd，界面不保存原文）。
pub fn set_key(paths: &Paths, key: &str) -> Result<KeyResult> {
    request(paths, protocol::METHOD_SET_KEY, json!({ "key": key }))
}

/// 只改「启用 / 不启用」。
pub fn set_enabled(paths: &Paths, enabled: bool) -> Result<ConfigResult> {
    set_config(paths, json!({ "enabled": enabled }))
}
