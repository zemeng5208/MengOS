//! 数据文件：Bot 列表、对话 JSONL、用量 JSONL。
//!
//! 目录与权限由 [`crate::fsutil`] 保证（目录 0700、文件 0600）。所有「读坏文件」
//! 的情况都是：备份 → 用默认值 → 返回一条警告，**不 panic**。

use std::io;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};

use serde::{Deserialize, Serialize};

use crate::fsutil;
use crate::group::GroupState;
use crate::paths::{sanitize_id, Paths};
use crate::protocol::GROUP_CONVERSATION_ID;
use crate::text;

/// `bots.json` 的格式版本。
pub const BOTS_VERSION: u32 = 1;

/// 第一次运行时自动创建的 Bot 的名字（任务书指定）。
pub const DEFAULT_BOT_NAME: &str = "助手";

/// 默认 Bot 的系统提示词（任务书指定原文）。
pub const DEFAULT_BOT_PERSONA: &str = "你是 MengOS 中的中文助手，回答简洁准确。";

/// 一个 Bot。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bot {
    /// 唯一 ID
    pub id: String,
    /// 显示名字
    pub name: String,
    /// 系统提示词
    #[serde(default)]
    pub persona: String,
    /// 单独指定的模型；空表示用网关默认模型
    #[serde(default)]
    pub model_override: Option<String>,
    /// 是否启用
    #[serde(default = "default_enabled")]
    pub enabled: bool,
    /// 创建时间（Unix 秒）
    #[serde(default)]
    pub created_at: u64,
}

fn default_enabled() -> bool {
    true
}

/// 一次 Bot 修改（只改给出的字段）。
#[derive(Debug, Clone, Default)]
pub struct BotPatch {
    /// 新名字
    pub name: Option<String>,
    /// 新 persona
    pub persona: Option<String>,
    /// 新模型；`Some("")` 表示恢复成「用网关默认模型」
    pub model_override: Option<String>,
    /// 启用 / 停用
    pub enabled: Option<bool>,
}

/// 一条存下来的消息。
///
/// `role` 是 `user` / `assistant` / `system` / `error`；`error` 是界面上的红色系统提示。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredMessage {
    /// 角色
    pub role: String,
    /// 正文
    pub content: String,
    /// 时间（Unix 秒）
    pub at: u64,
    /// 输入 token 数
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prompt_tokens: Option<u32>,
    /// 输出 token 数
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub completion_tokens: Option<u32>,
    /// 这次调用的耗时（毫秒）
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub latency_ms: Option<u64>,
    /// 实际使用的模型
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
}

impl StoredMessage {
    /// 一条用户消息。
    pub fn user(content: impl Into<String>) -> Self {
        Self {
            role: "user".to_string(),
            content: content.into(),
            at: text::now_epoch(),
            prompt_tokens: None,
            completion_tokens: None,
            latency_ms: None,
            model: None,
        }
    }

    /// 一条 Bot 回复。
    pub fn assistant(
        content: impl Into<String>,
        prompt_tokens: Option<u32>,
        completion_tokens: Option<u32>,
        latency_ms: u64,
        model: impl Into<String>,
    ) -> Self {
        Self {
            role: "assistant".to_string(),
            content: content.into(),
            at: text::now_epoch(),
            prompt_tokens,
            completion_tokens,
            latency_ms: Some(latency_ms),
            model: Some(model.into()),
        }
    }

    /// 一条错误提示（界面显示成红色）。
    pub fn error(content: impl Into<String>) -> Self {
        Self {
            role: "error".to_string(),
            content: content.into(),
            at: text::now_epoch(),
            prompt_tokens: None,
            completion_tokens: None,
            latency_ms: None,
            model: None,
        }
    }
}

/// 一条用量记录。**不记录消息内容**。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UsageRecord {
    /// 时间（Unix 秒）
    pub at: u64,
    /// Bot ID
    pub bot_id: String,
    /// Bot 名字（方便以后 Bot 删了还能看懂历史）
    pub bot_name: String,
    /// 对话 ID
    pub conversation_id: String,
    /// 服务商（`deepseek` / `dashscope` / `ollama` / `custom`）
    pub provider: String,
    /// 模型名
    pub model: String,
    /// 输入 token 数
    #[serde(default)]
    pub prompt_tokens: Option<u32>,
    /// 输出 token 数
    #[serde(default)]
    pub completion_tokens: Option<u32>,
    /// 耗时（毫秒）
    #[serde(default)]
    pub latency_ms: u64,
    /// `ok` 或错误类型（`disabled`、`auth`…）
    pub outcome: String,
}

/// 一个对话的概要（给界面列表用）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConversationInfo {
    /// 对话 ID
    pub id: String,
    /// 属于哪个 Bot
    pub bot_id: String,
    /// Bot 名字
    pub bot_name: String,
    /// 消息条数
    pub message_count: usize,
    /// 最后一条消息的时间
    pub updated_at: u64,
}

/// `clear_all` 的结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClearReport {
    /// 删掉了几个对话
    pub conversations: usize,
    /// 用量记录是否也删了
    pub usage_removed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct BotsFile {
    #[serde(default = "default_version")]
    version: u32,
    #[serde(default)]
    bots: Vec<Bot>,
}

fn default_version() -> u32 {
    BOTS_VERSION
}

/// 数据文件的读写入口。可以 `clone` 给多个客户端线程用（内部用同一把锁）。
#[derive(Clone)]
pub struct Store {
    paths: Paths,
    /// 保护数据变更。数值在全量清理时递增，用于识别清理前发起的私聊。
    lock: Arc<Mutex<u64>>,
    group: Arc<Mutex<GroupState>>,
}

impl Store {
    /// 用给定路径建一个 Store。
    pub fn new(paths: Paths) -> Self {
        Self {
            paths,
            lock: Arc::default(),
            group: Arc::default(),
        }
    }

    /// 路径。
    pub fn paths(&self) -> &Paths {
        &self.paths
    }

    pub(crate) fn group_state(&self) -> io::Result<MutexGuard<'_, GroupState>> {
        self.group
            .lock()
            .map_err(|_| io::Error::other("群聊锁损坏"))
    }

    pub(crate) fn lock_history_generation(&self) -> io::Result<MutexGuard<'_, u64>> {
        self.lock.lock().map_err(|_| io::Error::other("内部锁坏了"))
    }

    /// 私聊对话的 ID。
    pub fn conversation_id(bot_id: &str) -> String {
        format!("private-{}", sanitize_id(bot_id))
    }

    /// 对话文件路径。
    pub fn conversation_file(&self, conversation_id: &str) -> PathBuf {
        self.paths
            .conversations_dir()
            .join(format!("{}.jsonl", sanitize_id(conversation_id)))
    }

    // ---- Bot ----

    /// 读 Bot 列表；第一次运行（文件不存在或列表为空）时自动创建默认 Bot 并保存。
    pub fn load_bots(&self) -> (Vec<Bot>, Option<String>) {
        match self.read_bots() {
            Ok((mut bots, warning)) => {
                if bots.is_empty() {
                    let bot = default_bot();
                    if let Err(error) = self.save_bots(std::slice::from_ref(&bot)) {
                        return (vec![bot], Some(format!("默认 Bot 存不下去（{error}）")));
                    }
                    bots.push(bot);
                }
                (bots, warning)
            }
            Err(error) => (
                vec![default_bot()],
                Some(format!("Bot 列表读不出来（{error}），本次用默认 Bot")),
            ),
        }
    }

    fn read_bots(&self) -> io::Result<(Vec<Bot>, Option<String>)> {
        let path = self.paths.bots_file();
        let text = match fsutil::read_optional(&path)? {
            Some(text) => text,
            None => return Ok((Vec::new(), None)),
        };
        match serde_json::from_str::<BotsFile>(&text) {
            Ok(file) => Ok((file.bots, None)),
            Err(error) => {
                let backup = fsutil::backup_broken(&path);
                Ok((
                    Vec::new(),
                    Some(fsutil::broken_warning(
                        &path,
                        backup.as_deref(),
                        &error.to_string(),
                    )),
                ))
            }
        }
    }

    /// 保存 Bot 列表。
    pub fn save_bots(&self, bots: &[Bot]) -> io::Result<()> {
        let file = BotsFile {
            version: BOTS_VERSION,
            bots: bots.to_vec(),
        };
        let text = serde_json::to_string_pretty(&file).map_err(io::Error::other)?;
        fsutil::write_private(&self.paths.bots_file(), &text)
    }

    /// 新建 Bot。
    pub fn create_bot(
        &self,
        name: &str,
        persona: Option<&str>,
        model_override: Option<&str>,
    ) -> Result<Bot, String> {
        let name = name.trim();
        if name.is_empty() {
            return Err("Bot 名字不能为空".to_string());
        }
        let _guard = self.lock.lock().map_err(|_| "内部锁坏了".to_string())?;
        let (mut bots, _) = self.load_bots();
        if bots.iter().any(|bot| bot.name == name) {
            return Err(format!("已经有一个叫「{name}」的 Bot 了"));
        }
        let bot = Bot {
            id: uuid::Uuid::new_v4().to_string(),
            name: name.to_string(),
            persona: persona
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .unwrap_or(DEFAULT_BOT_PERSONA)
                .to_string(),
            model_override: normalize_model(model_override),
            enabled: true,
            created_at: text::now_epoch(),
        };
        bots.push(bot.clone());
        self.save_bots(&bots)
            .map_err(|error| format!("保存 Bot 列表失败：{error}"))?;
        Ok(bot)
    }

    /// 改 Bot。
    pub fn update_bot(&self, id: &str, patch: BotPatch) -> Result<Bot, String> {
        let _guard = self.lock.lock().map_err(|_| "内部锁坏了".to_string())?;
        let (mut bots, _) = self.load_bots();
        let index = bots
            .iter()
            .position(|bot| bot.id == id)
            .ok_or_else(|| format!("找不到 ID 为 {id} 的 Bot"))?;

        if let Some(name) = patch.name.as_deref() {
            let name = name.trim();
            if name.is_empty() {
                return Err("Bot 名字不能为空".to_string());
            }
            if bots
                .iter()
                .enumerate()
                .any(|(other, bot)| other != index && bot.name == name)
            {
                return Err(format!("已经有一个叫「{name}」的 Bot 了"));
            }
            bots[index].name = name.to_string();
        }
        if let Some(persona) = patch.persona {
            let persona = persona.trim();
            if !persona.is_empty() {
                bots[index].persona = persona.to_string();
            }
        }
        if let Some(model) = patch.model_override.as_deref() {
            bots[index].model_override = normalize_model(Some(model));
        }
        if let Some(enabled) = patch.enabled {
            bots[index].enabled = enabled;
        }

        let updated = bots[index].clone();
        self.save_bots(&bots)
            .map_err(|error| format!("保存 Bot 列表失败：{error}"))?;
        Ok(updated)
    }

    /// 复制一个 Bot（persona、模型、启用状态都照抄，名字换一个）。
    pub fn copy_bot(&self, id: &str, name: Option<&str>) -> Result<Bot, String> {
        let _guard = self.lock.lock().map_err(|_| "内部锁坏了".to_string())?;
        let (mut bots, _) = self.load_bots();
        let source = bots
            .iter()
            .find(|bot| bot.id == id)
            .cloned()
            .ok_or_else(|| format!("找不到 ID 为 {id} 的 Bot"))?;

        let base = match name {
            Some(name) if !name.trim().is_empty() => name.trim().to_string(),
            _ => format!("{} 副本", source.name),
        };
        let mut candidate = base.clone();
        let mut counter = 2;
        while bots.iter().any(|bot| bot.name == candidate) {
            candidate = format!("{base} {counter}");
            counter += 1;
        }

        let bot = Bot {
            id: uuid::Uuid::new_v4().to_string(),
            name: candidate,
            persona: source.persona,
            model_override: source.model_override,
            enabled: source.enabled,
            created_at: text::now_epoch(),
        };
        bots.push(bot.clone());
        self.save_bots(&bots)
            .map_err(|error| format!("保存 Bot 列表失败：{error}"))?;
        Ok(bot)
    }

    /// 删 Bot，连同它的私聊记录一起删掉。
    pub fn delete_bot(&self, id: &str) -> Result<Bot, String> {
        let _guard = self.lock.lock().map_err(|_| "内部锁坏了".to_string())?;
        let (mut bots, _) = self.load_bots();
        let index = bots
            .iter()
            .position(|bot| bot.id == id)
            .ok_or_else(|| format!("找不到 ID 为 {id} 的 Bot"))?;
        let removed = bots.remove(index);
        self.save_bots(&bots)
            .map_err(|error| format!("保存 Bot 列表失败：{error}"))?;
        let conversation = self.conversation_file(&Self::conversation_id(&removed.id));
        if conversation.exists() {
            std::fs::remove_file(&conversation)
                .map_err(|error| format!("删除对话记录失败：{error}"))?;
        }
        Ok(removed)
    }

    // ---- 对话 ----

    /// 追加一条消息。
    pub fn append_message(&self, conversation_id: &str, message: &StoredMessage) -> io::Result<()> {
        let line = serde_json::to_string(message).map_err(io::Error::other)?;
        fsutil::append_private(&self.conversation_file(conversation_id), &line)
    }

    /// 读消息；`limit` 只保留最后 N 条。坏行跳过。
    pub fn read_messages(
        &self,
        conversation_id: &str,
        limit: Option<usize>,
    ) -> io::Result<Vec<StoredMessage>> {
        let path = self.conversation_file(conversation_id);
        let text = match fsutil::read_optional(&path)? {
            Some(text) => text,
            None => return Ok(Vec::new()),
        };
        let mut messages = Vec::new();
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            if let Ok(message) = serde_json::from_str::<StoredMessage>(line) {
                messages.push(message);
            }
        }
        if let Some(limit) = limit {
            if messages.len() > limit {
                messages = messages.split_off(messages.len() - limit);
            }
        }
        Ok(messages)
    }

    /// 取最近 `keep` 条消息（发给模型的上下文）。
    pub fn recent_context(
        &self,
        conversation_id: &str,
        keep: usize,
    ) -> io::Result<Vec<StoredMessage>> {
        self.read_messages(conversation_id, Some(keep.max(1)))
    }

    /// 清空一个对话，返回删掉的条数。
    pub fn clear_conversation(&self, conversation_id: &str) -> io::Result<usize> {
        let mut group = (sanitize_id(conversation_id) == GROUP_CONVERSATION_ID)
            .then(|| self.group_state())
            .transpose()?;
        let count = self.read_messages(conversation_id, None)?.len();
        let path = self.conversation_file(conversation_id);
        if path.exists() {
            std::fs::remove_file(&path)?;
        }
        if let Some(state) = group.as_mut() {
            state.cleared();
        }
        Ok(count)
    }

    /// 清空全部对话与用量记录。
    pub fn clear_all(&self) -> io::Result<ClearReport> {
        let mut group = self.group_state()?;
        let mut generation = self.lock_history_generation()?;
        // 即使随后有磁盘错误，也不能让飞行中的请求把已删除的消息写回来。
        group.cleared();
        *generation = generation.wrapping_add(1);
        let mut conversations = 0;
        let dir = self.paths.conversations_dir();
        if dir.exists() {
            for entry in std::fs::read_dir(&dir)? {
                let entry = entry?;
                let path = entry.path();
                if path.extension().and_then(|extension| extension.to_str()) == Some("jsonl") {
                    std::fs::remove_file(&path)?;
                    conversations += 1;
                }
            }
        }
        let usage = self.paths.usage_file();
        let usage_removed = if usage.exists() {
            std::fs::remove_file(&usage)?;
            true
        } else {
            false
        };
        Ok(ClearReport {
            conversations,
            usage_removed,
        })
    }

    /// 列出所有有消息的对话。
    pub fn list_conversations(&self, bots: &[Bot]) -> Vec<ConversationInfo> {
        let mut result = Vec::new();
        for bot in bots {
            let id = Self::conversation_id(&bot.id);
            let messages = self.read_messages(&id, None).unwrap_or_default();
            if messages.is_empty() {
                continue;
            }
            result.push(ConversationInfo {
                id,
                bot_id: bot.id.clone(),
                bot_name: bot.name.clone(),
                message_count: messages.len(),
                updated_at: messages.last().map(|message| message.at).unwrap_or(0),
            });
        }
        result
    }

    // ---- 用量 ----

    /// 追加一条用量记录。
    pub fn append_usage(&self, record: &UsageRecord) -> io::Result<()> {
        let line = serde_json::to_string(record).map_err(io::Error::other)?;
        fsutil::append_private(&self.paths.usage_file(), &line)
    }

    /// 读全部用量记录；坏行跳过。
    pub fn read_usage(&self) -> io::Result<Vec<UsageRecord>> {
        let text = match fsutil::read_optional(&self.paths.usage_file())? {
            Some(text) => text,
            None => return Ok(Vec::new()),
        };
        let mut records = Vec::new();
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            if let Ok(record) = serde_json::from_str::<UsageRecord>(line) {
                records.push(record);
            }
        }
        Ok(records)
    }
}

fn normalize_model(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

/// 默认 Bot。
pub fn default_bot() -> Bot {
    Bot {
        id: uuid::Uuid::new_v4().to_string(),
        name: DEFAULT_BOT_NAME.to_string(),
        persona: DEFAULT_BOT_PERSONA.to_string(),
        model_override: None,
        enabled: true,
        created_at: text::now_epoch(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_store(name: &str) -> Store {
        let root = std::env::temp_dir()
            .join("mengos-featherbot-tests")
            .join(name);
        let _ = std::fs::remove_dir_all(&root);
        let paths = Paths {
            config_dir: root.join("config"),
            data_dir: root.join("data"),
            socket: root.join("featherbot.sock"),
        };
        paths.ensure().expect("能建目录");
        Store::new(paths)
    }

    #[test]
    fn first_run_creates_the_default_bot() {
        let store = temp_store("store-default-bot");
        let (bots, warning) = store.load_bots();
        assert!(warning.is_none());
        assert_eq!(bots.len(), 1);
        assert_eq!(bots[0].name, DEFAULT_BOT_NAME);
        assert_eq!(bots[0].persona, DEFAULT_BOT_PERSONA);
        assert!(bots[0].enabled);
        assert!(store.paths().bots_file().exists(), "默认 Bot 应当被存下来");
    }

    #[test]
    fn create_update_copy_delete_roundtrip() {
        let store = temp_store("store-crud");
        store.load_bots();

        let created = store
            .create_bot("翻译官", Some("你是翻译"), Some("qwen-plus"))
            .expect("能新建");
        assert_eq!(created.name, "翻译官");
        assert_eq!(created.model_override.as_deref(), Some("qwen-plus"));
        assert!(
            store.create_bot("翻译官", None, None).is_err(),
            "重名必须报错"
        );

        let updated = store
            .update_bot(
                &created.id,
                BotPatch {
                    name: Some("翻译官二号".to_string()),
                    enabled: Some(false),
                    model_override: Some(String::new()),
                    ..BotPatch::default()
                },
            )
            .expect("能修改");
        assert_eq!(updated.name, "翻译官二号");
        assert!(!updated.enabled);
        assert_eq!(updated.model_override, None, "空字符串表示恢复默认模型");

        let copied = store.copy_bot(&created.id, None).expect("能复制");
        assert_eq!(copied.name, "翻译官二号 副本");
        assert_eq!(copied.persona, "你是翻译");
        assert!(!copied.enabled);

        let deleted = store.delete_bot(&created.id).expect("能删除");
        assert_eq!(deleted.id, created.id);
        let (bots, _) = store.load_bots();
        assert_eq!(bots.len(), 2, "默认 Bot + 复制出来的那个");
        assert!(store.delete_bot("没有这个 ID").is_err());
    }

    #[test]
    fn conversations_append_and_keep_only_the_recent_window() {
        let store = temp_store("store-conversations");
        let id = Store::conversation_id("bot-1");
        for index in 0..25 {
            store
                .append_message(&id, &StoredMessage::user(format!("第 {index} 条")))
                .expect("能追加");
        }
        let all = store.read_messages(&id, None).expect("能读");
        assert_eq!(all.len(), 25);

        let recent = store.recent_context(&id, 20).expect("能读");
        assert_eq!(recent.len(), 20);
        assert_eq!(recent[0].content, "第 5 条");
        assert_eq!(recent[19].content, "第 24 条");

        let conversations = store.list_conversations(&[Bot {
            id: "bot-1".to_string(),
            name: "助手".to_string(),
            persona: String::new(),
            model_override: None,
            enabled: true,
            created_at: 0,
        }]);
        assert_eq!(conversations.len(), 1);
        assert_eq!(conversations[0].message_count, 25);
    }

    #[test]
    fn clear_conversation_and_clear_all() {
        let store = temp_store("store-clear");
        let first = Store::conversation_id("bot-1");
        let second = Store::conversation_id("bot-2");
        store
            .append_message(&first, &StoredMessage::user("你好"))
            .expect("能追加");
        store
            .append_message(&second, &StoredMessage::user("在吗"))
            .expect("能追加");
        store
            .append_usage(&sample_usage("bot-1"))
            .expect("能追加用量");

        assert_eq!(store.clear_conversation(&first).expect("能清"), 1);
        assert!(store.read_messages(&first, None).expect("能读").is_empty());
        assert_eq!(store.read_messages(&second, None).expect("能读").len(), 1);

        let report = store.clear_all().expect("能清全部");
        assert_eq!(report.conversations, 1);
        assert!(report.usage_removed);
        assert!(store.read_usage().expect("能读").is_empty());
    }

    #[test]
    fn usage_records_are_appended_without_message_text() {
        let store = temp_store("store-usage");
        store
            .append_usage(&sample_usage("bot-1"))
            .expect("能追加用量");
        store
            .append_usage(&sample_usage("bot-2"))
            .expect("能追加用量");
        let records = store.read_usage().expect("能读");
        assert_eq!(records.len(), 2);
        assert_eq!(records[0].outcome, "ok");
        assert_eq!(records[0].prompt_tokens, Some(7));
        let text = std::fs::read_to_string(store.paths().usage_file()).expect("能读文件");
        assert!(
            !text.contains("你好呀"),
            "用量记录里不许出现消息内容：{text}"
        );
    }

    #[test]
    fn broken_bots_file_falls_back_to_the_default_bot() {
        let store = temp_store("store-broken");
        std::fs::write(store.paths().bots_file(), "{坏的 json").expect("能写坏文件");
        let (bots, warning) = store.load_bots();
        assert!(warning.is_some(), "坏文件必须报警告");
        assert_eq!(bots.len(), 1);
        assert_eq!(bots[0].name, DEFAULT_BOT_NAME);
    }

    fn sample_usage(bot_id: &str) -> UsageRecord {
        UsageRecord {
            at: 1_795_869_245,
            bot_id: bot_id.to_string(),
            bot_name: "助手".to_string(),
            conversation_id: Store::conversation_id(bot_id),
            provider: "deepseek".to_string(),
            model: "deepseek-chat".to_string(),
            prompt_tokens: Some(7),
            completion_tokens: Some(3),
            latency_ms: 1200,
            outcome: "ok".to_string(),
        }
    }
}
