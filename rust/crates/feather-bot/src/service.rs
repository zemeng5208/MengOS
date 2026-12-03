//! `feather-botd`：用户级后台服务。
//!
//! - 监听 `$XDG_RUNTIME_DIR/mengos/featherbot.sock`（权限 0600）；
//! - **每个客户端连接一个线程**，模型调用阻塞在该线程里，不影响其他客户端；
//! - 所有数据读写都在这里做，`featherbot` 与以后的图形界面只通过 socket 请求。

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::Path;
use std::time::Instant;

use feather_gateway::{ChatMessage, GatewayConfig, Preset};
use serde::de::DeserializeOwned;
use serde_json::{json, Value};

use crate::config::Settings;
use crate::paths::Paths;
use crate::protocol::{self, ErrorBody, Request, Response};
use crate::secrets;
use crate::storage::{Bot, BotPatch, Store, StoredMessage, UsageRecord};
use crate::text;
use crate::usage;

/// 启动服务（阻塞，直到进程被杀）。
pub fn run(paths: Paths) -> Result<(), String> {
    paths
        .ensure()
        .map_err(|error| format!("创建目录失败：{error}"))?;

    let store = Store::new(paths.clone());
    let (bots, warning) = store.load_bots();
    if let Some(warning) = warning {
        eprintln!("警告：{warning}");
    }
    if bots.is_empty() {
        return Err("没有可用的 Bot（默认 Bot 也没建出来）".to_string());
    }

    if paths.socket.exists() {
        if UnixStream::connect(&paths.socket).is_ok() {
            return Err(format!(
                "已经有一个 feather-botd 在运行（socket：{}）",
                paths.socket.display()
            ));
        }
        let _ = std::fs::remove_file(&paths.socket);
    }

    let listener = UnixListener::bind(&paths.socket)
        .map_err(|error| format!("监听 {} 失败：{error}", paths.socket.display()))?;
    set_socket_permissions(&paths.socket)?;

    eprintln!(
        "feather-botd {} 已启动（socket：{}，Bot 数：{}）",
        crate::VERSION,
        paths.socket.display(),
        bots.len()
    );

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let store = store.clone();
                std::thread::spawn(move || handle_client(stream, store));
            }
            Err(error) => eprintln!("接受连接失败：{error}"),
        }
    }
    Ok(())
}

fn set_socket_permissions(socket: &Path) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    let metadata =
        std::fs::metadata(socket).map_err(|error| format!("读取 socket 权限失败：{error}"))?;
    let mut permissions = metadata.permissions();
    permissions.set_mode(0o600);
    std::fs::set_permissions(socket, permissions)
        .map_err(|error| format!("设置 socket 权限失败：{error}"))
}

fn handle_client(stream: UnixStream, store: Store) {
    let reader_stream = match stream.try_clone() {
        Ok(clone) => clone,
        Err(error) => {
            eprintln!("复制连接句柄失败：{error}");
            return;
        }
    };
    let mut writer = stream;
    let reader = BufReader::new(reader_stream);
    for line in reader.lines() {
        let line = match line {
            Ok(line) => line,
            Err(_) => break,
        };
        if line.trim().is_empty() {
            continue;
        }
        let response = match protocol::parse_request(&line) {
            Ok(request) => dispatch(&store, request),
            Err(error) => Response::error("", &error.kind, &error.message),
        };
        let mut text = match serde_json::to_string(&response) {
            Ok(text) => text,
            Err(error) => {
                eprintln!("序列化响应失败：{error}");
                break;
            }
        };
        text.push('\n');
        if writer.write_all(text.as_bytes()).is_err() {
            break;
        }
        if writer.flush().is_err() {
            break;
        }
    }
}

/// 处理一条请求。
pub fn dispatch(store: &Store, request: Request) -> Response {
    let id = request.id.clone();
    let outcome = match request.method.as_str() {
        protocol::METHOD_PING => Ok(json!(protocol::PingResult {
            pong: true,
            version: crate::VERSION.to_string(),
        })),
        protocol::METHOD_STATUS => status(store).map(|result| json!(result)),
        protocol::METHOD_GET_CONFIG => config_result(store).map(|result| json!(result)),
        protocol::METHOD_SET_CONFIG => set_config(store, &request.params),
        protocol::METHOD_LIST_BOTS => list_bots(store),
        protocol::METHOD_CREATE_BOT => create_bot(store, &request.params),
        protocol::METHOD_UPDATE_BOT => update_bot(store, &request.params),
        protocol::METHOD_COPY_BOT => copy_bot(store, &request.params),
        protocol::METHOD_DELETE_BOT => delete_bot(store, &request.params),
        protocol::METHOD_LIST_CONVERSATIONS => list_conversations(store, &request.params),
        protocol::METHOD_GET_MESSAGES => get_messages(store, &request.params),
        protocol::METHOD_SEND_MESSAGE => send_message(store, &request.params),
        protocol::METHOD_SEND_GROUP_MESSAGE => {
            params::<protocol::SendGroupMessageParams>(&request.params)
                .and_then(|p| crate::group::send(store, &p.text))
                .map(|result| json!(result))
        }
        protocol::METHOD_GET_GROUP_EVENTS => {
            let cursor = if request.params.is_null() {
                Ok(protocol::GetGroupEventsParams::default())
            } else {
                params(&request.params)
            };
            cursor
                .and_then(|p| {
                    crate::group::events(store, p.after_id.as_deref())
                        .map_err(|error| storage_error("读取群聊失败", &error))
                })
                .map(|result| json!(result))
        }
        protocol::METHOD_CLEAR_CONVERSATION => clear_conversation(store, &request.params),
        protocol::METHOD_CLEAR_ALL => clear_all(store),
        protocol::METHOD_GET_USAGE_SUMMARY => usage_summary(store),
        protocol::METHOD_SET_KEY => set_key(store, &request.params),
        protocol::METHOD_CLEAR_KEY => clear_key(store),
        other => Err(ErrorBody {
            kind: "unknown_method".to_string(),
            message: format!("未知方法：{other}"),
        }),
    };
    match outcome {
        Ok(result) => Response::ok(&id, result),
        Err(error) => Response::error(&id, &error.kind, &error.message),
    }
}

fn params<T: DeserializeOwned>(value: &Value) -> Result<T, ErrorBody> {
    serde_json::from_value(value.clone()).map_err(|error| ErrorBody {
        kind: "bad_params".to_string(),
        message: format!("参数不对：{error}"),
    })
}

fn storage_error(context: &str, error: &std::io::Error) -> ErrorBody {
    ErrorBody {
        kind: "storage".to_string(),
        message: format!("{context}：{error}"),
    }
}

pub(crate) fn load_settings(store: &Store) -> Settings {
    let loaded = Settings::load(&store.paths().config_file());
    if let Some(warning) = &loaded.warning {
        eprintln!("警告：{warning}");
    }
    loaded.value
}

fn status(store: &Store) -> Result<protocol::StatusResult, ErrorBody> {
    let settings = load_settings(store);
    let key = secrets::key_status(store.paths());
    let (bots, _) = store.load_bots();
    Ok(protocol::StatusResult {
        version: crate::VERSION.to_string(),
        preset: settings.gateway.preset.id().to_string(),
        preset_label: settings.gateway.preset.label().to_string(),
        base_url: settings.gateway.base_url.clone(),
        model: settings.gateway.model.clone(),
        host: settings.gateway.host(),
        enabled: settings.gateway.enabled,
        key_set: key.set,
        key_len: key.len,
        timeout_secs: settings.gateway.timeout_secs,
        max_context_messages: settings.gateway.max_context_messages,
        bots: bots.len(),
    })
}

fn config_result(store: &Store) -> Result<protocol::ConfigResult, ErrorBody> {
    let settings = load_settings(store);
    let key = secrets::key_status(store.paths());
    Ok(protocol::ConfigResult {
        preset: settings.gateway.preset.id().to_string(),
        preset_label: settings.gateway.preset.label().to_string(),
        base_url: settings.gateway.base_url.clone(),
        model: settings.gateway.model.clone(),
        host: settings.gateway.host(),
        enabled: settings.gateway.enabled,
        key_set: key.set,
        key_len: key.len,
        timeout_secs: settings.gateway.timeout_secs,
        max_context_messages: settings.gateway.max_context_messages,
    })
}

fn set_config(store: &Store, value: &Value) -> Result<Value, ErrorBody> {
    let params: protocol::SetConfigParams = params(value)?;
    let path = store.paths().config_file();
    let mut settings = load_settings(store);

    if let Some(preset_id) = params.preset.as_deref() {
        let preset = Preset::from_id(preset_id).ok_or_else(|| ErrorBody {
            kind: "bad_params".to_string(),
            message: format!(
                "不认识的预设：{preset_id}（可选：deepseek / dashscope / ollama / custom）"
            ),
        })?;
        settings.gateway.preset = preset;
        if preset != Preset::Custom {
            settings.gateway.base_url = preset.default_base_url().to_string();
            settings.gateway.model = preset.default_model().to_string();
        }
    }
    if let Some(base_url) = params.base_url {
        let base_url = base_url.trim();
        if base_url.is_empty() {
            return Err(ErrorBody {
                kind: "bad_params".to_string(),
                message: "接口地址不能是空的".to_string(),
            });
        }
        settings.gateway.base_url = base_url.to_string();
    }
    if let Some(model) = params.model {
        let model = model.trim();
        if model.is_empty() {
            return Err(ErrorBody {
                kind: "bad_params".to_string(),
                message: "模型名不能是空的".to_string(),
            });
        }
        settings.gateway.model = model.to_string();
    }
    if let Some(timeout_secs) = params.timeout_secs {
        settings.gateway.timeout_secs = timeout_secs.clamp(1, 600);
    }
    if let Some(enabled) = params.enabled {
        settings.gateway.enabled = enabled;
    }
    if let Some(max_context_messages) = params.max_context_messages {
        settings.gateway.max_context_messages = max_context_messages.clamp(1, 200);
    }

    settings
        .save(&path)
        .map_err(|error| storage_error("保存配置失败", &error))?;
    config_result(store).map(|result| json!(result))
}

fn list_bots(store: &Store) -> Result<Value, ErrorBody> {
    let (bots, _) = store.load_bots();
    Ok(json!(protocol::BotsResult { bots }))
}

fn create_bot(store: &Store, value: &Value) -> Result<Value, ErrorBody> {
    let params: protocol::CreateBotParams = params(value)?;
    let bot = store
        .create_bot(
            &params.name,
            params.persona.as_deref(),
            params.model_override.as_deref(),
        )
        .map_err(|message| ErrorBody {
            kind: "conflict".to_string(),
            message,
        })?;
    Ok(json!(protocol::BotResult { bot }))
}

fn update_bot(store: &Store, value: &Value) -> Result<Value, ErrorBody> {
    let params: protocol::UpdateBotParams = params(value)?;
    let patch = BotPatch {
        name: params.name,
        persona: params.persona,
        model_override: params.model_override,
        enabled: params.enabled,
    };
    let bot = store
        .update_bot(&params.id, patch)
        .map_err(|message| ErrorBody {
            kind: "not_found".to_string(),
            message,
        })?;
    Ok(json!(protocol::BotResult { bot }))
}

fn copy_bot(store: &Store, value: &Value) -> Result<Value, ErrorBody> {
    let params: protocol::CopyBotParams = params(value)?;
    let bot = store
        .copy_bot(&params.id, params.name.as_deref())
        .map_err(|message| ErrorBody {
            kind: "not_found".to_string(),
            message,
        })?;
    Ok(json!(protocol::BotResult { bot }))
}

fn delete_bot(store: &Store, value: &Value) -> Result<Value, ErrorBody> {
    let params: protocol::BotIdParams = params(value)?;
    let bot = store.delete_bot(&params.id).map_err(|message| ErrorBody {
        kind: "not_found".to_string(),
        message,
    })?;
    Ok(json!(protocol::BotResult { bot }))
}

fn list_conversations(store: &Store, value: &Value) -> Result<Value, ErrorBody> {
    let params: protocol::ListConversationsParams = params(value)?;
    let (bots, _) = store.load_bots();
    let mut conversations = store.list_conversations(&bots);
    if let Some(bot_id) = params.bot_id {
        conversations.retain(|conversation| conversation.bot_id == bot_id);
    }
    Ok(json!(protocol::ConversationsResult { conversations }))
}

fn get_messages(store: &Store, value: &Value) -> Result<Value, ErrorBody> {
    let params: protocol::GetMessagesParams = params(value)?;
    let messages = store
        .read_messages(&params.conversation_id, params.limit)
        .map_err(|error| storage_error("读取对话失败", &error))?;
    Ok(json!(protocol::MessagesResult {
        conversation_id: params.conversation_id,
        messages,
    }))
}

fn clear_conversation(store: &Store, value: &Value) -> Result<Value, ErrorBody> {
    let params: protocol::ClearConversationParams = params(value)?;
    let removed = store
        .clear_conversation(&params.conversation_id)
        .map_err(|error| storage_error("清空对话失败", &error))?;
    Ok(json!(protocol::ClearConversationResult { removed }))
}

fn clear_all(store: &Store) -> Result<Value, ErrorBody> {
    let report = store
        .clear_all()
        .map_err(|error| storage_error("清空失败", &error))?;
    Ok(json!(protocol::ClearAllResult {
        conversations: report.conversations,
        usage_removed: report.usage_removed,
    }))
}

fn usage_summary(store: &Store) -> Result<Value, ErrorBody> {
    let records = store
        .read_usage()
        .map_err(|error| storage_error("读取用量记录失败", &error))?;
    let rows = usage::summarize(&records);
    Ok(json!(protocol::UsageSummaryResult {
        details: Some(usage::details(&records)),
        total_calls: rows.iter().map(|row| row.calls).sum(),
        total_failures: rows.iter().map(|row| row.failures).sum(),
        total_prompt_tokens: rows.iter().map(|row| row.prompt_tokens).sum(),
        total_completion_tokens: rows.iter().map(|row| row.completion_tokens).sum(),
        rows,
    }))
}

fn set_key(store: &Store, value: &Value) -> Result<Value, ErrorBody> {
    let params: protocol::SetKeyParams = params(value)?;
    let len = secrets::write_key(store.paths(), &params.key)
        .map_err(|error| storage_error("保存 Key 失败", &error))?;
    Ok(json!(protocol::KeyResult {
        key_set: true,
        key_len: len,
    }))
}

fn clear_key(store: &Store) -> Result<Value, ErrorBody> {
    secrets::clear_key(store.paths()).map_err(|error| storage_error("清除 Key 失败", &error))?;
    Ok(json!(protocol::KeyResult {
        key_set: false,
        key_len: 0,
    }))
}

fn send_message(store: &Store, value: &Value) -> Result<Value, ErrorBody> {
    let params: protocol::SendMessageParams = params(value)?;
    let text = params.text.trim().to_string();
    if text.is_empty() {
        return Err(ErrorBody {
            kind: "bad_params".to_string(),
            message: "消息不能是空的".to_string(),
        });
    }

    let (bots, _) = store.load_bots();
    let bot = bots
        .into_iter()
        .find(|bot| bot.id == params.bot_id)
        .ok_or_else(|| ErrorBody {
            kind: "not_found".to_string(),
            message: format!("找不到 ID 为 {} 的 Bot", params.bot_id),
        })?;
    if !bot.enabled {
        return Err(ErrorBody {
            kind: "bot_disabled".to_string(),
            message: format!("Bot「{}」已停用，请先启用再聊天", bot.name),
        });
    }

    let settings = load_settings(store);
    let conversation_id = Store::conversation_id(&bot.id);

    let user_message = StoredMessage::user(text);
    let keep = settings.gateway.max_context_messages.max(1);
    let lock_history = || {
        store
            .lock_history_generation()
            .map_err(|error| storage_error("锁定对话历史失败", &error))
    };
    let (generation, history) = {
        let current = lock_history()?;
        store
            .append_message(&conversation_id, &user_message)
            .map_err(|error| storage_error("保存消息失败", &error))?;
        let history = store
            .recent_context(&conversation_id, keep)
            .map_err(|error| storage_error("读取对话历史失败", &error))?;
        (*current, history)
    };

    let mut messages: Vec<ChatMessage> = Vec::with_capacity(history.len() + 1);
    if !bot.persona.trim().is_empty() {
        messages.push(ChatMessage::system(bot.persona.clone()));
    }
    for message in &history {
        match message.role.as_str() {
            "user" => messages.push(ChatMessage::user(message.content.clone())),
            "assistant" => messages.push(ChatMessage::assistant(message.content.clone())),
            _ => {}
        }
    }

    let (reply, record) = call_model(store, &bot, settings.gateway, &conversation_id, &messages);
    let current = lock_history()?;
    if *current != generation {
        return Err(ErrorBody {
            kind: "history_cleared".to_string(),
            message: "请求期间已清空全部历史，本次回复和用量已丢弃。".to_string(),
        });
    }
    if let Ok(reply) = &reply {
        store
            .append_message(&conversation_id, reply)
            .map_err(|error| storage_error("保存回复失败", &error))?;
    }
    if let Err(error) = store.append_usage(&record) {
        if reply.is_ok() {
            return Err(storage_error("保存用量记录失败", &error));
        }
        eprintln!("警告：用量记录写不进去（{error}）");
    }
    Ok(json!(protocol::SendResult {
        conversation_id,
        user: user_message,
        reply: reply?,
    }))
}

/// 私聊和群聊使用同一套模型选择、响应元数据和用量统计。
pub(crate) fn call_model(
    store: &Store,
    bot: &Bot,
    mut config: GatewayConfig,
    conversation_id: &str,
    messages: &[ChatMessage],
) -> (Result<StoredMessage, ErrorBody>, UsageRecord) {
    if let Some(model) = bot
        .model_override
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        config.model = model.to_string();
    }
    let key = secrets::read_key(store.paths());
    let started = Instant::now();
    let result = feather_gateway::chat(&config, key.as_ref(), messages);
    let mut record = UsageRecord {
        at: text::now_epoch(),
        bot_id: bot.id.clone(),
        bot_name: bot.name.clone(),
        conversation_id: conversation_id.to_string(),
        provider: config.preset.id().to_string(),
        model: config.model,
        prompt_tokens: None,
        completion_tokens: None,
        latency_ms: started.elapsed().as_millis() as u64,
        outcome: "ok".to_string(),
    };
    let reply = match result {
        Ok(response) => {
            record.model.clone_from(&response.model);
            record.prompt_tokens = response.prompt_tokens;
            record.completion_tokens = response.completion_tokens;
            record.latency_ms = response.latency_ms;
            Ok(StoredMessage::assistant(
                response.content,
                response.prompt_tokens,
                response.completion_tokens,
                response.latency_ms,
                response.model,
            ))
        }
        Err(error) => {
            record.outcome = error.kind().to_string();
            Err(ErrorBody {
                kind: record.outcome.clone(),
                message: error.to_string(),
            })
        }
    };
    (reply, record)
}
