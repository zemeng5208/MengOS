//! 公共群聊通过真实 daemon 的 socket 发起，模型请求只到测试进程的回环端口。

use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use featherbot::client;
use featherbot::paths::Paths;
use featherbot::protocol::{self, GroupEventsResult, SendGroupResult};
use serde_json::{json, Value};

use super::{call, temp_root, Daemon, FakeModel};

const WAIT: Duration = Duration::from_secs(8);

fn start_daemon(case: &str, model: &FakeModel) -> Daemon {
    let daemon = Daemon::start(&temp_root(case));
    call::<protocol::ConfigResult>(
        &daemon.paths,
        protocol::METHOD_SET_CONFIG,
        json!({"preset": "ollama", "base_url": model.base_url(), "model": "fake-a", "enabled": true}),
    );
    daemon
}

fn create_bot(paths: &Paths, name: &str, model: &str) -> String {
    let result: protocol::BotResult = call(
        paths,
        protocol::METHOD_CREATE_BOT,
        json!({"name": name, "persona": format!("{name}的职责"), "model_override": model}),
    );
    result.bot.id
}

fn send(paths: &Paths, text: &str) -> SendGroupResult {
    call(
        paths,
        protocol::METHOD_SEND_GROUP_MESSAGE,
        json!({"text": text}),
    )
}

fn events(paths: &Paths, after: Option<&str>) -> GroupEventsResult {
    call(
        paths,
        protocol::METHOD_GET_GROUP_EVENTS,
        json!({"after_id": after}),
    )
}

fn completed(paths: &Paths, after: Option<&str>) -> GroupEventsResult {
    let deadline = Instant::now() + WAIT;
    loop {
        let page = events(paths, after);
        if page.active_turn.is_none() {
            return page;
        }
        assert!(Instant::now() < deadline, "群聊没有结束");
        thread::sleep(Duration::from_millis(20));
    }
}

fn reply(request: &Value) -> (u16, Value) {
    let model = request["model"].as_str().expect("应有请求的模型名");
    (
        200,
        json!({
            "model": format!("{model}-actual"),
            "choices": [{"message": {"role": "assistant", "content": format!("来自{model}的回复")}}],
            "usage": {"prompt_tokens": 7, "completion_tokens": 3}
        }),
    )
}

#[test]
fn broadcast_replies_are_visible_individually_in_bot_order() {
    // 服务已经收到第二个请求时先不返回，给客户端可重复观察第一条回复的机会。
    let (received, requests) = mpsc::channel();
    let (release, gate) = mpsc::channel();
    let model = FakeModel::with_handler(move |request| {
        received.send(request.clone()).unwrap();
        if request["model"] == "fake-b" {
            gate.recv_timeout(WAIT)
                .expect("客户端应能在第二条回复前读事件");
        }
        reply(&request)
    });
    let daemon = start_daemon("group-stream", &model);
    let paths = &daemon.paths;
    create_bot(paths, "翻译官", "fake-b");

    let turn = send(paths, "大家好");
    assert_eq!(turn.recipients, ["助手", "翻译官"]);
    let first = requests.recv_timeout(WAIT).unwrap();
    let second = requests.recv_timeout(WAIT).unwrap();
    assert_eq!(first["model"], "fake-a");
    assert_eq!(second["model"], "fake-b");
    let messages = second["messages"].as_array().unwrap();
    assert_eq!(
        messages[0],
        json!({"role":"system", "content":"翻译官的职责"})
    );
    assert_eq!(messages[1]["content"], "[用户] 大家好");
    assert_eq!(
        messages[2],
        json!({"role":"user", "content":"[助手] 来自fake-a的回复"})
    );

    let partial = events(paths, Some(&turn.user_event_id));
    assert_eq!(partial.active_turn.as_deref(), Some(turn.turn_id.as_str()));
    assert!(!partial.reset);
    assert_eq!(partial.events.len(), 1);
    let first = &partial.events[0];
    assert_eq!(first.turn_id, turn.turn_id);
    assert_eq!(first.speaker, "助手");
    assert_eq!(first.message.model.as_deref(), Some("fake-a-actual"));
    let busy = client::call(
        paths,
        protocol::METHOD_SEND_GROUP_MESSAGE,
        json!({"text": "插入另一轮"}),
    )
    .expect_err("另一个客户端不能把新一轮插进正在回复的轮次");
    assert_eq!(busy.kind, "busy");
    release.send(()).unwrap();
    let final_page = completed(paths, Some(&first.id));
    assert_eq!(final_page.events.len(), 1);
    let last = &final_page.events[0];
    assert_eq!(last.turn_id, turn.turn_id);
    assert_eq!(last.speaker, "翻译官");
    assert_eq!(last.message.model.as_deref(), Some("fake-b-actual"));
    assert!(events(paths, Some(&last.id)).events.is_empty());
}

#[test]
fn mention_routing_uses_complete_names_and_skips_disabled_bots() {
    let model = FakeModel::with_handler(|request| reply(&request));
    let daemon = start_daemon("group-mentions", &model);
    let paths = &daemon.paths;
    create_bot(paths, "翻译", "fake-short");
    create_bot(paths, "翻译官", "fake-long");
    let disabled = create_bot(paths, "已停用", "fake-off");
    call::<protocol::BotResult>(
        paths,
        protocol::METHOD_UPDATE_BOT,
        json!({"id": disabled, "enabled": false}),
    );
    for (text, expected) in [
        ("@翻译官 @助手 @翻译官 你好", vec!["助手", "翻译官"]),
        ("@未知 @已停用 你好", vec![]),
        ("你好", vec!["助手", "翻译", "翻译官"]),
    ] {
        let previous_hits = model.hits();
        let turn = send(paths, text);
        assert_eq!(turn.recipients, expected);
        let page = completed(paths, Some(&turn.user_event_id));
        let speakers: Vec<_> = page
            .events
            .iter()
            .map(|event| event.speaker.as_str())
            .collect();
        assert_eq!(speakers, expected);
        assert_eq!(model.hits() - previous_hits, expected.len());
    }
}

#[test]
fn failed_model_yields_an_error_then_the_next_bot_replies() {
    let model = FakeModel::with_handler(|request| {
        if request["model"] == "fake-a" {
            (503, json!({"error": "测试服务暂不可用"}))
        } else {
            reply(&request)
        }
    });
    let daemon = start_daemon("group-error", &model);
    let paths = &daemon.paths;
    create_bot(paths, "翻译官", "fake-b");
    let turn = send(paths, "大家好");
    let page = completed(paths, Some(&turn.user_event_id));
    assert_eq!(page.events.len(), 2);
    let error = &page.events[0];
    assert_eq!(error.speaker, "助手");
    assert_eq!(error.message.role, "error");
    assert!(error.message.content.contains("503"));
    let success = &page.events[1];
    assert_eq!(success.speaker, "翻译官");
    assert_eq!(success.message.role, "assistant");
    assert_eq!(success.message.content, "来自fake-b的回复");
    assert_eq!(model.hits(), 2);
}

#[test]
fn private_and_group_contexts_are_isolated_in_both_directions() {
    let (record, requests) = mpsc::channel();
    let model = FakeModel::with_handler(move |request| {
        record.send(request.clone()).unwrap();
        reply(&request)
    });
    let daemon = start_daemon("group-private", &model);
    let paths = &daemon.paths;
    let bot = create_bot(paths, "翻译官", "fake-b");
    let private = |text: &str| {
        call::<protocol::SendResult>(
            paths,
            protocol::METHOD_SEND_MESSAGE,
            json!({"bot_id": bot, "text": text}),
        )
    };
    let first = private("私聊专用标记");
    assert_eq!(first.reply.model.as_deref(), Some("fake-b-actual"));
    let first_request = requests.recv_timeout(WAIT).unwrap();
    assert_eq!(first_request["model"], "fake-b");
    send(paths, "@翻译官 群聊专用标记");
    let group = completed(paths, None);
    assert_eq!(group.events.len(), 2);
    let group_request = requests.recv_timeout(WAIT).unwrap()["messages"].to_string();
    assert!(group_request.contains("[用户] @翻译官 群聊专用标记"));
    assert!(!group_request.contains("私聊专用标记"));
    private("再说一次");
    let private_request = requests.recv_timeout(WAIT).unwrap()["messages"].to_string();
    assert!(private_request.contains("私聊专用标记"));
    assert!(!private_request.contains("群聊专用标记"));
    call::<protocol::ClearConversationResult>(
        paths,
        protocol::METHOD_CLEAR_CONVERSATION,
        json!({"conversation_id": protocol::GROUP_CONVERSATION_ID}),
    );
    let cleared = events(paths, Some(&group.events.last().unwrap().id));
    assert!(cleared.reset);
    assert!(cleared.events.is_empty());
    let history: protocol::MessagesResult = call(
        paths,
        protocol::METHOD_GET_MESSAGES,
        json!({"conversation_id": first.conversation_id}),
    );
    assert_eq!(history.messages.len(), 4);
    assert_eq!(history.messages[0].content, "私聊专用标记");
}

#[test]
fn group_context_sends_only_the_latest_twenty_messages() {
    let (record, requests) = mpsc::channel();
    let model = FakeModel::with_handler(move |request| {
        record.send(request.clone()).unwrap();
        reply(&request)
    });
    let daemon = start_daemon("group-context-limit", &model);
    let paths = &daemon.paths;
    // 给不存在的 Bot 留言，会记入群史，但不产生模型回复。
    for i in 1..=21 {
        let turn = send(paths, &format!("@未知 第{i}条"));
        assert!(turn.recipients.is_empty());
        completed(paths, Some(&turn.user_event_id));
    }
    send(paths, "现在回答");
    assert_eq!(
        completed(paths, None).events.len(),
        23,
        "群史仍保留全部事件"
    );
    let request = requests.recv_timeout(WAIT).unwrap();
    let messages = request["messages"].as_array().unwrap();
    assert_eq!(messages.len(), 21, "当前 Bot 的 persona 加上最近 20 条");
    assert_eq!(messages[0]["role"], "system");
    assert_eq!(messages[1]["content"], "[用户] @未知 第3条");
    assert_eq!(messages[20]["content"], "[用户] 现在回答");
}

#[test]
fn restarting_daemon_preserves_group_event_ids_and_saved_cursor() {
    let model = FakeModel::with_handler(|request| reply(&request));
    let daemon = start_daemon("group-restart", &model);
    let turn = send(&daemon.paths, "重开后还要看到这条");
    let original = completed(&daemon.paths, None);
    assert_eq!(original.events.len(), 2);
    let root = daemon.paths.data_dir.parent().unwrap().to_path_buf();
    drop(daemon);

    let restarted = Daemon::start(&root);
    let restored = events(&restarted.paths, None);
    assert_eq!(restored.events, original.events);
    let remaining = events(&restarted.paths, Some(&turn.user_event_id));
    assert!(!remaining.reset);
    assert!(remaining.active_turn.is_none());
    assert_eq!(remaining.events, original.events[1..]);
    assert_eq!(model.hits(), 1, "重开服务不应重复请求模型");
}

#[test]
fn clearing_during_a_request_does_not_restore_the_old_group_history() {
    let (started, in_flight) = mpsc::channel();
    let (release, gate) = mpsc::channel();
    let model = FakeModel::with_handler(move |request| {
        started.send(()).unwrap();
        gate.recv_timeout(WAIT).expect("客户端在模型返回前就能清空");
        reply(&request)
    });
    let daemon = start_daemon("group-clear-pending", &model);
    let paths = &daemon.paths;
    create_bot(paths, "翻译官", "fake-b");
    let old = send(paths, "将被清理的消息");
    in_flight.recv_timeout(WAIT).unwrap();
    call::<protocol::ClearConversationResult>(
        paths,
        protocol::METHOD_CLEAR_CONVERSATION,
        json!({"conversation_id": protocol::GROUP_CONVERSATION_ID}),
    );
    release.send(()).unwrap();

    // 取消过程中可能短暂返回 busy。新消息被接受后，旧轮已完全退出。
    let deadline = Instant::now() + WAIT;
    loop {
        match client::call(
            paths,
            protocol::METHOD_SEND_GROUP_MESSAGE,
            json!({"text": "@未知 新一轮"}),
        ) {
            Ok(_) => break,
            Err(error) if error.kind == "busy" && Instant::now() < deadline => {
                thread::sleep(Duration::from_millis(20));
            }
            Err(error) => panic!("清空后应能开始新一轮：{error}"),
        }
    }
    let current = completed(paths, Some(&old.user_event_id));
    assert!(current.reset);
    assert_eq!(current.events.len(), 1);
    assert_eq!(current.events[0].message.content, "@未知 新一轮");
    assert_eq!(model.hits(), 1, "取消清空后不应调用旧轮后面的 Bot");
}
