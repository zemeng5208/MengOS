//! 端到端测试：真的启动 `feather-botd` 进程，真的连一个假模型服务。
//!
//! - socket、配置目录、数据目录都用环境变量指到临时目录；
//! - 假模型服务用 `std::net::TcpListener` 起在 `127.0.0.1:0`；
//! - 跑完一遍 `send_message` 后检查回复、对话 JSONL、用量记录，并确认数据目录里
//!   **找不到**假 Key。

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use featherbot::client;
use featherbot::paths::Paths;
use featherbot::protocol;
use serde_json::{json, Value};

#[path = "end_to_end/group.rs"]
mod group;

const FAKE_KEY: &str = "sk-test-FAKE-0000";
const FAKE_REPLY: &str = "这是来自测试服务的回复";

fn temp_root(name: &str) -> PathBuf {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("e2e-{name}"));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("建临时目录");
    root
}

fn call<T: serde::de::DeserializeOwned>(paths: &Paths, method: &str, params: Value) -> T {
    let value = client::call(paths, method, params)
        .unwrap_or_else(|error| panic!("{method} 应当成功，实际失败：{error}"));
    serde_json::from_value(value)
        .unwrap_or_else(|error| panic!("{method} 返回的内容看不懂：{error}"))
}

// ---------------------------------------------------------------------------
// 假模型服务
// ---------------------------------------------------------------------------

struct FakeModel {
    addr: SocketAddr,
    hits: Arc<AtomicUsize>,
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

impl FakeModel {
    fn start() -> Self {
        Self::with_handler(|_| {
            (
                200,
                json!({
                    "model": "test-model",
                    "choices": [{ "message": { "role": "assistant", "content": FAKE_REPLY } }],
                    "usage": { "prompt_tokens": 7, "completion_tokens": 3 }
                }),
            )
        })
    }

    fn with_handler(mut reply: impl FnMut(Value) -> (u16, Value) + Send + 'static) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("假服务端口能绑定");
        let addr = listener.local_addr().expect("能取到地址");
        let hits = Arc::new(AtomicUsize::new(0));
        let stop = Arc::new(AtomicBool::new(false));
        let hits_in_thread = Arc::clone(&hits);
        let stop_in_thread = Arc::clone(&stop);

        let handle = thread::spawn(move || {
            for stream in listener.incoming() {
                if stop_in_thread.load(Ordering::SeqCst) {
                    break;
                }
                let Ok(mut stream) = stream else { continue };
                let Some(body) = read_request(&mut stream) else {
                    continue;
                };
                hits_in_thread.fetch_add(1, Ordering::SeqCst);
                let request = serde_json::from_str(&body).expect("模型请求是 JSON");
                let (status, body) = reply(request);
                write_response(&mut stream, status, &body.to_string());
            }
        });

        Self {
            addr,
            hits,
            stop,
            handle: Some(handle),
        }
    }

    fn base_url(&self) -> String {
        format!("http://{}/v1", self.addr)
    }

    fn hits(&self) -> usize {
        self.hits.load(Ordering::SeqCst)
    }
}

impl Drop for FakeModel {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        let _ = TcpStream::connect(self.addr);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

fn read_request(stream: &mut TcpStream) -> Option<String> {
    stream
        .set_read_timeout(Some(Duration::from_millis(500)))
        .ok()?;
    let mut buffer = Vec::new();
    let mut chunk = [0u8; 2048];
    loop {
        let read = stream.read(&mut chunk).ok()?;
        if read == 0 {
            return None;
        }
        buffer.extend_from_slice(&chunk[..read]);
        if let Some(split) = find_headers_end(&buffer) {
            let head = String::from_utf8_lossy(&buffer[..split]).to_string();
            let expected = content_length(&head);
            let mut body = buffer[split..].to_vec();
            while body.len() < expected {
                let read = stream.read(&mut chunk).ok()?;
                if read == 0 {
                    break;
                }
                body.extend_from_slice(&chunk[..read]);
            }
            return Some(String::from_utf8_lossy(&body).to_string());
        }
        if buffer.len() > 64 * 1024 {
            return None;
        }
    }
}

fn find_headers_end(buffer: &[u8]) -> Option<usize> {
    buffer
        .windows(4)
        .position(|window| window == b"\r\n\r\n")
        .map(|index| index + 4)
}

fn content_length(head: &str) -> usize {
    head.lines()
        .find_map(|line| {
            let (name, value) = line.split_once(':')?;
            if name.trim().eq_ignore_ascii_case("content-length") {
                value.trim().parse().ok()
            } else {
                None
            }
        })
        .unwrap_or(0)
}

fn write_response(stream: &mut TcpStream, status: u16, body: &str) {
    let response = format!(
        "HTTP/1.1 {status} OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let _ = stream.write_all(response.as_bytes());
    let _ = stream.flush();
}

// ---------------------------------------------------------------------------
// 真的起一个 feather-botd
// ---------------------------------------------------------------------------

struct Daemon {
    child: Child,
    paths: Paths,
}

impl Daemon {
    fn start(root: &Path) -> Self {
        let paths = Paths {
            config_dir: root.join("config"),
            data_dir: root.join("data"),
            socket: root.join("run/featherbot.sock"),
        };
        std::fs::create_dir_all(root.join("run")).expect("建 run 目录");
        let child = Command::new(env!("CARGO_BIN_EXE_feather-botd"))
            .env("MENGOS_FEATHERBOT_CONFIG_DIR", &paths.config_dir)
            .env("MENGOS_FEATHERBOT_DATA_DIR", &paths.data_dir)
            .env("MENGOS_FEATHERBOT_SOCKET", &paths.socket)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("能启动 feather-botd");
        let daemon = Self { child, paths };
        daemon.wait_until_ready();
        daemon
    }

    fn wait_until_ready(&self) {
        let deadline = Instant::now() + Duration::from_secs(20);
        while Instant::now() < deadline {
            if self.paths.socket.exists() && client::call(&self.paths, "ping", json!({})).is_ok() {
                return;
            }
            thread::sleep(Duration::from_millis(100));
        }
        panic!(
            "feather-botd 20 秒内没起来（socket：{}）",
            self.paths.socket.display()
        );
    }
}

impl Drop for Daemon {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn dir_contains(dir: &Path, needle: &str) -> bool {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return false;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if dir_contains(&path, needle) {
                return true;
            }
        } else if let Ok(text) = std::fs::read_to_string(&path) {
            if text.contains(needle) {
                return true;
            }
        }
    }
    false
}

// ---------------------------------------------------------------------------
// 测试
// ---------------------------------------------------------------------------

#[test]
fn chat_end_to_end_writes_conversation_and_usage() {
    let root = temp_root("chat");
    let model = FakeModel::start();
    let daemon = Daemon::start(&root);
    let paths = &daemon.paths;

    let bots: protocol::BotsResult = call(paths, protocol::METHOD_LIST_BOTS, json!({}));
    assert_eq!(bots.bots.len(), 1, "第一次运行应当只有一个默认 Bot");
    assert_eq!(bots.bots[0].name, "助手");
    let bot_id = bots.bots[0].id.clone();

    // 未启用时不许聊天，也不许连模型服务
    let error = client::call(
        paths,
        protocol::METHOD_SEND_MESSAGE,
        json!({ "bot_id": bot_id.clone(), "text": "你好" }),
    )
    .expect_err("网关未启用时不能聊天");
    assert_eq!(error.kind, "disabled");
    assert_eq!(model.hits(), 0, "未启用时不该连模型服务");

    let config: protocol::ConfigResult = call(
        paths,
        protocol::METHOD_SET_CONFIG,
        json!({
            "preset": "custom",
            "base_url": model.base_url(),
            "model": "test-model"
        }),
    );
    assert_eq!(config.base_url, model.base_url());
    assert!(!config.key_set, "还没设置 Key");

    let key: protocol::KeyResult =
        call(paths, protocol::METHOD_SET_KEY, json!({ "key": FAKE_KEY }));
    assert_eq!(key.key_len, FAKE_KEY.len());

    let config: protocol::ConfigResult = call(
        paths,
        protocol::METHOD_SET_CONFIG,
        json!({ "enabled": true }),
    );
    assert!(config.enabled);
    assert!(config.key_set);
    assert_eq!(config.key_len, FAKE_KEY.len());

    let send: protocol::SendResult = call(
        paths,
        protocol::METHOD_SEND_MESSAGE,
        json!({ "bot_id": bot_id, "text": "你好" }),
    );
    assert_eq!(send.reply.content, FAKE_REPLY);
    assert_eq!(send.reply.prompt_tokens, Some(7));
    assert_eq!(send.reply.completion_tokens, Some(3));
    assert_eq!(model.hits(), 1, "应当真的连了一次模型服务");

    // 对话文件里是「用户 → 助手」，外加未启用那次尝试留下的用户消息
    let messages: protocol::MessagesResult = call(
        paths,
        protocol::METHOD_GET_MESSAGES,
        json!({ "conversation_id": send.conversation_id }),
    );
    assert_eq!(messages.messages.len(), 3, "失败那次也记了用户消息");
    assert_eq!(messages.messages[0].role, "user");
    assert_eq!(messages.messages[1].role, "user");
    assert_eq!(messages.messages[2].role, "assistant");
    assert_eq!(messages.messages[2].content, FAKE_REPLY);
    assert_eq!(messages.messages[2].prompt_tokens, Some(7));
    let conversation_file = paths
        .conversations_dir()
        .join(format!("{}.jsonl", send.conversation_id));
    assert!(conversation_file.exists(), "对话 JSONL 应当存在");
    let mode = std::fs::metadata(&conversation_file)
        .expect("有元数据")
        .permissions()
        .mode()
        & 0o777;
    assert_eq!(mode, 0o600, "对话文件必须是 0600");

    // 用量：一次成功 + 一次失败（未启用），token 只统计成功那次
    let summary: protocol::UsageSummaryResult =
        call(paths, protocol::METHOD_GET_USAGE_SUMMARY, json!({}));
    assert_eq!(summary.total_calls, 2);
    assert_eq!(summary.total_failures, 1);
    assert_eq!(summary.total_prompt_tokens, 7);
    assert_eq!(summary.total_completion_tokens, 3);

    // 数据目录里不能出现 Key
    assert!(
        !dir_contains(&paths.data_dir, FAKE_KEY),
        "数据目录里不许出现 Key"
    );
    assert!(
        !dir_contains(&root.join("run"), FAKE_KEY),
        "运行目录里不许出现 Key"
    );

    // 清空之后对话就没了
    let cleared: protocol::ClearAllResult = call(paths, protocol::METHOD_CLEAR_ALL, json!({}));
    assert_eq!(cleared.conversations, 1);
    assert!(cleared.usage_removed);
    let messages: protocol::MessagesResult = call(
        paths,
        protocol::METHOD_GET_MESSAGES,
        json!({ "conversation_id": send.conversation_id }),
    );
    assert!(messages.messages.is_empty());
}

#[test]
fn clear_all_discards_a_pending_private_reply_and_its_usage() {
    let (started, received) = std::sync::mpsc::channel();
    let (release, gate) = std::sync::mpsc::channel();
    let timeout = Duration::from_secs(8);
    let model = FakeModel::with_handler(move |request| {
        let messages = request["messages"].as_array().unwrap();
        if messages.last().unwrap()["content"] == "旧消息" {
            started.send(()).unwrap();
            gate.recv_timeout(timeout).unwrap();
        } else {
            assert!(messages.iter().all(|m| m["content"] != "旧消息"));
        }
        (
            200,
            json!({"model":"test", "choices":[{"message":{"role":"assistant","content":FAKE_REPLY}}]}),
        )
    });
    let daemon = Daemon::start(&temp_root("clear-private-pending"));
    let paths = &daemon.paths;
    call::<protocol::ConfigResult>(
        paths,
        protocol::METHOD_SET_CONFIG,
        json!({"preset":"ollama", "base_url":model.base_url(), "model":"test", "enabled":true}),
    );
    let bot = client::list_bots(paths).unwrap().remove(0);
    thread::scope(|scope| {
        let pending = scope.spawn(|| client::send_message(paths, &bot.id, "旧消息"));
        received.recv_timeout(timeout).unwrap();
        let cleared = client::clear_all(paths).unwrap();
        assert_eq!(cleared.conversations, 1);
        release.send(()).unwrap();
        assert_eq!(pending.join().unwrap().unwrap_err().kind, "history_cleared");
    });
    let id = featherbot::storage::Store::conversation_id(&bot.id);
    assert!(client::messages(paths, &id).unwrap().is_empty());
    assert_eq!(client::usage_summary(paths).unwrap().total_calls, 0);
    let fresh = client::send_message(paths, &bot.id, "新消息").unwrap();
    assert_eq!(
        client::messages(paths, &id).unwrap(),
        [fresh.user, fresh.reply]
    );
    assert_eq!(client::usage_summary(paths).unwrap().total_calls, 1);
}

#[test]
fn protocol_errors_permissions_and_bot_management() {
    let root = temp_root("errors");
    let daemon = Daemon::start(&root);
    let paths = &daemon.paths;

    // 未知方法
    let error = client::call(paths, "没有这个方法", json!({})).expect_err("未知方法必须报错");
    assert_eq!(error.kind, "unknown_method");
    assert!(error.message.contains("未知方法"), "{}", error.message);

    // 参数不对
    let error = client::call(paths, protocol::METHOD_CREATE_BOT, json!({ "nope": 1 }))
        .expect_err("参数不对必须报错");
    assert_eq!(error.kind, "bad_params");

    // socket 权限必须是 0600
    let socket_mode = std::fs::metadata(&paths.socket)
        .expect("socket 存在")
        .permissions()
        .mode()
        & 0o777;
    assert_eq!(socket_mode, 0o600, "socket 必须是 0600");

    // secrets.toml 权限必须是 0600
    call::<protocol::KeyResult>(paths, protocol::METHOD_SET_KEY, json!({ "key": FAKE_KEY }));
    let secrets_mode = std::fs::metadata(paths.secrets_file())
        .expect("secrets.toml 存在")
        .permissions()
        .mode()
        & 0o777;
    assert_eq!(secrets_mode, 0o600, "secrets.toml 必须是 0600");

    // Bot 增删改复制
    let created: protocol::BotResult = call(
        paths,
        protocol::METHOD_CREATE_BOT,
        json!({ "name": "翻译官", "persona": "你是翻译", "model_override": "qwen-plus" }),
    );
    assert_eq!(created.bot.name, "翻译官");
    assert_eq!(created.bot.model_override.as_deref(), Some("qwen-plus"));

    let renamed: protocol::BotResult = call(
        paths,
        protocol::METHOD_UPDATE_BOT,
        json!({ "id": created.bot.id.clone(), "name": "翻译官二号", "enabled": false }),
    );
    assert_eq!(renamed.bot.name, "翻译官二号");
    assert!(!renamed.bot.enabled);

    let copied: protocol::BotResult = call(
        paths,
        protocol::METHOD_COPY_BOT,
        json!({ "id": created.bot.id.clone() }),
    );
    assert_eq!(copied.bot.name, "翻译官二号 副本");

    let deleted: protocol::BotResult = call(
        paths,
        protocol::METHOD_DELETE_BOT,
        json!({ "id": created.bot.id.clone() }),
    );
    assert_eq!(deleted.bot.id, created.bot.id);

    let bots: protocol::BotsResult = call(paths, protocol::METHOD_LIST_BOTS, json!({}));
    assert_eq!(bots.bots.len(), 2, "默认 Bot + 复制出来的那个");

    // 停用的 Bot 不许聊天
    let error = client::call(
        paths,
        protocol::METHOD_SEND_MESSAGE,
        json!({ "bot_id": copied.bot.id, "text": "你好" }),
    )
    .expect_err("停用的 Bot 不能聊天");
    assert_eq!(error.kind, "bot_disabled");
}

#[test]
fn missing_daemon_gives_the_documented_hint() {
    let root = temp_root("no-daemon");
    let paths = Paths {
        config_dir: root.join("config"),
        data_dir: root.join("data"),
        socket: root.join("run/featherbot.sock"),
    };
    let error =
        client::call(&paths, protocol::METHOD_PING, json!({})).expect_err("没有 botd 时必须报错");
    assert_eq!(error.kind, "not_running");
    assert_eq!(error.message, featherbot::text::DAEMON_NOT_RUNNING);
}
