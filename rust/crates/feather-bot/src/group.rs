//! 公共群聊。只在磁盘读写和状态切换期间持锁，模型调用由单一后台线程依次执行。

use std::collections::{HashSet, VecDeque};
use std::fs::File;
use std::io::{self, BufRead, BufReader};

use feather_gateway::ChatMessage;
use uuid::Uuid;

use crate::fsutil;
use crate::protocol::{
    ErrorBody, GroupEvent, GroupEventsResult, SendGroupResult, GROUP_CONVERSATION_ID,
};
use crate::service::{call_model, load_settings};
use crate::storage::{Bot, Store, StoredMessage};

const CONTEXT_LIMIT: usize = 20;

struct Round {
    id: String,
    /// 清空后，等待在途 HTTP 请求结束才释放 worker 名额。
    cancelled: bool,
}

#[derive(Default)]
pub(crate) struct GroupState {
    worker: Option<Round>,
    /// 最近的持久化事件，同时服务上下文和每秒一次的游标轮询。None 表示尚未读盘。
    recent: Option<VecDeque<GroupEvent>>,
}

impl GroupState {
    pub(crate) fn cleared(&mut self) {
        self.recent = None;
        if let Some(round) = &mut self.worker {
            round.cancelled = true;
        }
    }

    fn active_turn(&self) -> Option<&str> {
        self.worker
            .as_ref()
            .filter(|round| !round.cancelled)
            .map(|round| round.id.as_str())
    }

    fn recent(&mut self, store: &Store) -> io::Result<&mut VecDeque<GroupEvent>> {
        if self.recent.is_none() {
            let mut tail = VecDeque::new();
            visit_events(store, |event| remember(&mut tail, event))?;
            self.recent = Some(tail);
        }
        Ok(self.recent.as_mut().expect("recent 已加载"))
    }

    fn append(&mut self, store: &Store, event: GroupEvent) -> io::Result<()> {
        let tail = self.recent(store)?;
        let line = serde_json::to_string(&event).map_err(io::Error::other)?;
        fsutil::append_private(&store.conversation_file(GROUP_CONVERSATION_ID), &line)?;
        remember(tail, event);
        Ok(())
    }
}

fn remember(tail: &mut VecDeque<GroupEvent>, event: GroupEvent) {
    if tail.len() == CONTEXT_LIMIT {
        tail.pop_front();
    }
    tail.push_back(event);
}

fn visit_events(store: &Store, mut visit: impl FnMut(GroupEvent)) -> io::Result<()> {
    let file = match File::open(store.conversation_file(GROUP_CONVERSATION_ID)) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    for line in BufReader::new(file).lines() {
        let event = serde_json::from_str(&line?).map_err(io::Error::other)?;
        visit(event);
    }
    Ok(())
}

/// 显式 @ 即采用点名模式。匹配最长完整名字，包括已停用的长名字，避免误投短名。
fn recipients<'a>(text: &str, bots: &'a [Bot]) -> Vec<&'a Bot> {
    let mut named = HashSet::new();
    let mut rest = text;
    while let Some((_, suffix)) = rest.split_once('@') {
        let matched = bots
            .iter()
            .filter(|bot| {
                !bot.name.is_empty()
                    && suffix.strip_prefix(&bot.name).is_some_and(|after| {
                        !after
                            .starts_with(|ch: char| ch.is_alphanumeric() || ch == '_' || ch == '-')
                    })
            })
            .max_by_key(|bot| bot.name.len());
        if let Some(bot) = matched {
            named.insert(bot.id.as_str());
            rest = &suffix[bot.name.len()..];
        } else {
            rest = suffix;
        }
    }
    let broadcast = !text.contains('@');
    bots.iter()
        .filter(|bot| bot.enabled && (broadcast || named.contains(bot.id.as_str())))
        .collect()
}

fn event(turn_id: &str, speaker: &str, message: StoredMessage) -> GroupEvent {
    GroupEvent {
        id: Uuid::new_v4().to_string(),
        turn_id: turn_id.to_string(),
        speaker: speaker.to_string(),
        message,
    }
}

fn context(bot: &Bot, turn: &str, tail: &VecDeque<GroupEvent>) -> Vec<ChatMessage> {
    let mut messages = Vec::with_capacity(tail.len() + 1);
    if !bot.persona.is_empty() {
        messages.push(ChatMessage::system(&bot.persona));
    }
    for event in tail {
        let content = format!("[{}] {}", event.speaker, event.message.content);
        let message = match event.message.role.as_str() {
            "assistant" if event.turn_id != turn => ChatMessage::assistant(content),
            // 每个 Bot 每轮只发言一次，本轮已有回复都来自其他成员。
            // 用输入角色交给当前 Bot，让聊天模板开始新回复。
            "user" | "assistant" => ChatMessage::user(content),
            // 错误是群里的系统通知，不把上游错误正文提升成模型的系统指令。
            _ => ChatMessage::user(format!("[系统] {content}")),
        };
        messages.push(message);
    }
    messages
}

fn storage_error(error: io::Error) -> ErrorBody {
    ErrorBody {
        kind: "storage".into(),
        message: format!("处理群聊记录失败：{error}"),
    }
}

pub(crate) fn send(store: &Store, text: &str) -> Result<SendGroupResult, ErrorBody> {
    let text = text.trim();
    if text.is_empty() {
        return Err(ErrorBody {
            kind: "bad_params".into(),
            message: "消息不能是空的".into(),
        });
    }
    let mut state = store.group_state().map_err(storage_error)?;
    if state.worker.is_some() {
        return Err(ErrorBody {
            kind: "busy".into(),
            message: "群聊正在处理上一轮消息，请稍后再试".into(),
        });
    }
    let (bots, _) = store.load_bots();
    let bots: Vec<Bot> = recipients(text, &bots).into_iter().cloned().collect();
    let turn_id = Uuid::new_v4().to_string();
    let user = event(&turn_id, "用户", StoredMessage::user(text));
    let result = SendGroupResult {
        turn_id: turn_id.clone(),
        user_event_id: user.id.clone(),
        recipients: bots.iter().map(|bot| bot.name.clone()).collect(),
    };
    if !bots.is_empty() {
        // 先确保有线程可用。它必须等本锁释放，才能看到已写好的用户消息或取消状态。
        let worker_store = store.clone();
        let worker_turn = turn_id.clone();
        std::thread::Builder::new()
            .name("group-public".into())
            .spawn(move || {
                if let Err(error) = run_turn(&worker_store, &worker_turn, &bots) {
                    eprintln!("处理群聊回复失败：{error}");
                }
                if let Ok(mut state) = worker_store.group_state() {
                    if state
                        .worker
                        .as_ref()
                        .is_some_and(|round| round.id == worker_turn)
                    {
                        state.worker = None;
                    }
                }
            })
            .map_err(storage_error)?;
        state.worker = Some(Round {
            id: turn_id,
            cancelled: false,
        });
    }
    if let Err(error) = state.append(store, user) {
        state.cleared();
        return Err(storage_error(error));
    }
    Ok(result)
}

fn run_turn(store: &Store, turn: &str, bots: &[Bot]) -> io::Result<()> {
    for (index, bot) in bots.iter().enumerate() {
        let messages = {
            let mut state = store.group_state()?;
            if state.active_turn() != Some(turn) {
                return Ok(());
            }
            context(bot, turn, state.recent(store)?)
        };
        let config = load_settings(store).gateway;
        let (reply, record) = call_model(store, bot, config, GROUP_CONVERSATION_ID, &messages);
        let mut state = store.group_state()?;
        if state.active_turn() != Some(turn) {
            return Ok(());
        }
        let message = reply.unwrap_or_else(|error| StoredMessage::error(error.message));
        state.append(store, event(turn, &bot.name, message))?;
        store.append_usage(&record)?;
        // 最后一条事件与轮次结束对轮询者同时可见。
        if index + 1 == bots.len() {
            state.worker = None;
        }
    }
    Ok(())
}

pub(crate) fn events(store: &Store, after: Option<&str>) -> io::Result<GroupEventsResult> {
    let mut state = store.group_state()?;
    let active_turn = state.active_turn().map(str::to_owned);
    let tail = state.recent(store)?;
    if let Some(index) = after.and_then(|id| tail.iter().position(|event| event.id == id)) {
        return Ok(GroupEventsResult {
            events: tail.iter().skip(index + 1).cloned().collect(),
            reset: false,
            active_turn,
        });
    }
    // 首次读取、落后超过 20 条或旧游标被清空时，从持久化历史恢复。
    let mut found = after.is_none();
    let mut events = Vec::new();
    visit_events(store, |event| {
        if !found && Some(event.id.as_str()) == after {
            events.clear();
            found = true;
        } else {
            events.push(event);
        }
    })?;
    Ok(GroupEventsResult {
        events,
        reset: !found,
        active_turn,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::default_bot;

    fn bot(name: &str, enabled: bool) -> Bot {
        Bot {
            name: name.to_string(),
            enabled,
            ..default_bot()
        }
    }

    fn names(text: &str, bots: &[Bot]) -> Vec<String> {
        recipients(text, bots)
            .into_iter()
            .map(|bot| bot.name.clone())
            .collect()
    }

    #[test]
    fn broadcast_preserves_order_and_skips_disabled_bots() {
        let bots = [bot("翻译官", true), bot("助教", false), bot("助手", true)];
        assert_eq!(names("大家好", &bots), ["翻译官", "助手"]);
        assert!(names("@助教 你好", &bots).is_empty());
    }

    #[test]
    fn multiple_chinese_mentions_follow_list_order_and_deduplicate() {
        let bots = [bot("翻译官", true), bot("助手", true), bot("画师", true)];
        assert_eq!(
            names("请@助手、@翻译官，@助手！", &bots),
            ["翻译官", "助手"]
        );
    }

    #[test]
    fn unknown_mentions_never_broadcast_or_partially_match() {
        let bots = [bot("助手", true), bot("译", true)];
        assert!(names("@不存在 你好", &bots).is_empty());
        assert!(names("@助手甲 你好", &bots).is_empty());
        assert_eq!(names("@不存在 @译", &bots), ["译"]);
    }

    #[test]
    fn overlapping_names_select_only_the_longest_even_when_disabled() {
        let bots = [bot("风", true), bot("风羽", true), bot("风羽 副本", false)];
        assert_eq!(names("@风羽！", &bots), ["风羽"]);
        assert!(names("@风羽 副本 你好", &bots).is_empty());
    }

    #[test]
    fn names_can_contain_spaces_and_punctuation() {
        let bots = [bot("A", true), bot("A bot+", true)];
        assert_eq!(names("@A bot+ 请翻译", &bots), ["A bot+"]);
    }

    #[test]
    fn context_uses_only_this_bots_persona_and_speaker_tagged_group_history() {
        let bot = bot("乙", true);
        let mut tail = VecDeque::new();
        remember(&mut tail, event("t1", "用户", StoredMessage::user("你好")));
        remember(
            &mut tail,
            event(
                "t1",
                "甲",
                StoredMessage::assistant("早", None, None, 1, "a"),
            ),
        );
        remember(
            &mut tail,
            event("t1", "丙", StoredMessage::error("网关未启用")),
        );
        remember(
            &mut tail,
            event("t2", "用户", StoredMessage::user("再问一次")),
        );
        remember(
            &mut tail,
            event(
                "t2",
                "甲",
                StoredMessage::assistant("我先答", None, None, 1, "a"),
            ),
        );
        let msgs = context(&bot, "t2", &tail);
        assert_eq!(
            msgs,
            [
                ChatMessage::system(bot.persona),
                ChatMessage::user("[用户] 你好"),
                ChatMessage::assistant("[甲] 早"),
                ChatMessage::user("[系统] [丙] 网关未启用"),
                ChatMessage::user("[用户] 再问一次"),
                ChatMessage::user("[甲] 我先答"),
            ]
        );
    }

    #[test]
    fn recent_context_drops_only_the_oldest_event() {
        let mut tail = VecDeque::new();
        for index in 0..30 {
            remember(
                &mut tail,
                event("t1", "用户", StoredMessage::user(index.to_string())),
            );
        }
        assert_eq!(tail.len(), 20);
        assert_eq!(tail[0].message.content, "10");
        assert_eq!(tail[19].message.content, "29");
    }
}
