//! `feather-gateway` 的集成测试。
//!
//! 除了纯逻辑（请求体格式、响应解析、配置），其余测试都在本进程里用
//! `std::net::TcpListener` 起一个**假模型服务**：端口由 `127.0.0.1:0` 自动分配，
//! 不需要 python，也不需要网络和真实 Key。

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use feather_gateway::{
    chat, parse_response, ChatMessage, ChatRequest, GatewayConfig, GatewayError, Preset, Secret,
};

// ---------------------------------------------------------------------------
// 假模型服务
// ---------------------------------------------------------------------------

/// 收到的一条请求（只留头部原文和正文，够断言了）。
#[derive(Clone, Debug)]
struct Recorded {
    head: String,
    body: String,
}

type Handler = Arc<dyn Fn(&Recorded) -> (u16, String) + Send + Sync>;

struct FakeServer {
    addr: SocketAddr,
    hits: Arc<AtomicUsize>,
    requests: Arc<Mutex<Vec<Recorded>>>,
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

impl FakeServer {
    fn start(handler: Handler) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("假服务端口能绑定");
        let addr = listener.local_addr().expect("能取到本地地址");
        let hits = Arc::new(AtomicUsize::new(0));
        let requests = Arc::new(Mutex::new(Vec::new()));
        let stop = Arc::new(AtomicBool::new(false));

        let hits_in_thread = Arc::clone(&hits);
        let requests_in_thread = Arc::clone(&requests);
        let stop_in_thread = Arc::clone(&stop);
        let handle = thread::spawn(move || {
            for stream in listener.incoming() {
                if stop_in_thread.load(Ordering::SeqCst) {
                    break;
                }
                let Ok(mut stream) = stream else { continue };
                hits_in_thread.fetch_add(1, Ordering::SeqCst);
                let Some(recorded) = read_request(&mut stream) else {
                    continue;
                };
                let (status, body) = handler(&recorded);
                requests_in_thread
                    .lock()
                    .expect("请求列表锁没坏")
                    .push(recorded);
                write_response(&mut stream, status, &body);
            }
        });

        Self {
            addr,
            hits,
            requests,
            stop,
            handle: Some(handle),
        }
    }

    fn url(&self, path: &str) -> String {
        format!("http://{}{path}", self.addr)
    }

    fn hits(&self) -> usize {
        self.hits.load(Ordering::SeqCst)
    }

    fn requests(&self) -> Vec<Recorded> {
        self.requests.lock().expect("请求列表锁没坏").clone()
    }
}

impl Drop for FakeServer {
    fn drop(&mut self) {
        // 让 accept 返回一次，线程看到 stop 就退出
        self.stop.store(true, Ordering::SeqCst);
        let _ = TcpStream::connect(self.addr);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

fn read_request(stream: &mut TcpStream) -> Option<Recorded> {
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
            return Some(Recorded {
                head,
                body: String::from_utf8_lossy(&body).to_string(),
            });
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
    let reason = match status {
        200 => "OK",
        401 => "Unauthorized",
        403 => "Forbidden",
        429 => "Too Many Requests",
        500 => "Internal Server Error",
        _ => "Status",
    };
    let response = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let _ = stream.write_all(response.as_bytes());
    let _ = stream.flush();
}

// ---------------------------------------------------------------------------
// 测试用的小工具
// ---------------------------------------------------------------------------

const FAKE_KEY: &str = "sk-test-FAKE-0000";

fn ok_body(content: &str) -> String {
    serde_json::json!({
        "model": "test-model-from-server",
        "choices": [{ "message": { "role": "assistant", "content": content } }],
        "usage": { "prompt_tokens": 7, "completion_tokens": 3 }
    })
    .to_string()
}

fn serving(content: &'static str) -> FakeServer {
    FakeServer::start(Arc::new(move |_| (200, ok_body(content))))
}

fn config_for(server: &FakeServer, preset: Preset) -> GatewayConfig {
    GatewayConfig {
        preset,
        base_url: server.url("/v1"),
        model: "test-model".to_string(),
        timeout_secs: 5,
        enabled: true,
        max_context_messages: 20,
    }
}

fn user(text: &str) -> Vec<ChatMessage> {
    vec![ChatMessage::user(text)]
}

// ---------------------------------------------------------------------------
// ①–④ 纯逻辑
// ---------------------------------------------------------------------------

#[test]
fn request_body_has_openai_shape() {
    let request = ChatRequest::new(
        "my-model",
        &[ChatMessage::system("你是助手"), ChatMessage::user("你好")],
    );
    let value = serde_json::to_value(&request).expect("能序列化");
    assert_eq!(value["model"], "my-model");
    assert_eq!(value["stream"].as_bool(), Some(false));
    assert_eq!(value["messages"][0]["role"], "system");
    assert_eq!(value["messages"][0]["content"], "你是助手");
    assert_eq!(value["messages"][1]["role"], "user");
}

#[test]
fn presets_have_expected_defaults() {
    assert_eq!(
        Preset::DeepSeek.default_base_url(),
        "https://api.deepseek.com/v1"
    );
    assert_eq!(Preset::DeepSeek.default_model(), "deepseek-chat");
    assert_eq!(
        Preset::DashScope.default_base_url(),
        "https://dashscope.aliyuncs.com/compatible-mode/v1"
    );
    assert_eq!(Preset::DashScope.default_model(), "qwen-plus");
    assert_eq!(
        Preset::Ollama.default_base_url(),
        "http://127.0.0.1:11434/v1"
    );
    assert!(!Preset::Ollama.requires_key(), "本地 Ollama 不需要 Key");
    assert!(Preset::DeepSeek.requires_key());
    assert!(Preset::DashScope.requires_key());
    assert!(Preset::Custom.requires_key());
    assert_eq!(Preset::from_id("DeepSeek"), Some(Preset::DeepSeek));
    assert_eq!(Preset::from_id("ollama"), Some(Preset::Ollama));
    assert_eq!(Preset::from_id("没有这个"), None);

    let config = GatewayConfig::for_preset(Preset::DashScope);
    assert!(!config.enabled, "默认必须是未启用");
    assert_eq!(
        config.chat_url(),
        "https://dashscope.aliyuncs.com/compatible-mode/v1/chat/completions"
    );
    assert_eq!(config.host(), "dashscope.aliyuncs.com");
}

#[test]
fn config_roundtrips_through_toml() {
    let config = GatewayConfig::for_preset(Preset::Ollama);
    let text = toml::to_string(&config).expect("能写成 toml");
    let parsed: GatewayConfig = toml::from_str(&text).expect("能读回来");
    assert_eq!(parsed, config);

    // 缺字段时用默认值补上（配置文件被用户改坏一部分也不崩）
    let partial: GatewayConfig = toml::from_str("enabled = true\n").expect("缺字段也能解析");
    assert!(partial.enabled);
    assert_eq!(partial.preset, Preset::DeepSeek);
    assert_eq!(partial.timeout_secs, 60);
    assert_eq!(partial.max_context_messages, 20);
}

#[test]
fn response_parsing_handles_missing_usage_and_empty_choices() {
    // ② 有 usage
    let with_usage = serde_json::json!({
        "model": "m1",
        "choices": [{ "message": { "content": "你好" } }],
        "usage": { "prompt_tokens": 12, "completion_tokens": 5 }
    });
    let response = parse_response(&with_usage, 42).expect("能解析");
    assert_eq!(response.content, "你好");
    assert_eq!(response.prompt_tokens, Some(12));
    assert_eq!(response.completion_tokens, Some(5));
    assert_eq!(response.model, "m1");
    assert_eq!(response.latency_ms, 42);

    // ③ 没有 usage：token 是 None，不估算
    let without_usage = serde_json::json!({
        "choices": [{ "message": { "content": "ok" } }]
    });
    let response = parse_response(&without_usage, 1).expect("能解析");
    assert_eq!(response.prompt_tokens, None);
    assert_eq!(response.completion_tokens, None);
    assert_eq!(response.model, "");

    // ④ choices 为空
    let empty = serde_json::json!({ "choices": [] });
    assert!(matches!(
        parse_response(&empty, 1),
        Err(GatewayError::BadResponse { .. })
    ));

    // content 不是字符串
    let bad = serde_json::json!({ "choices": [{ "message": { "content": 1 } }] });
    assert!(matches!(
        parse_response(&bad, 1),
        Err(GatewayError::BadResponse { .. })
    ));
}

// ---------------------------------------------------------------------------
// ⑤–⑮ 用假服务
// ---------------------------------------------------------------------------

#[test]
fn success_response_parses_content_and_usage() {
    let server = serving("这是来自测试服务的回复");
    let response = chat(
        &config_for(&server, Preset::DeepSeek),
        Some(&Secret::new(FAKE_KEY)),
        &user("你好"),
    )
    .expect("请求应当成功");
    assert_eq!(response.content, "这是来自测试服务的回复");
    assert_eq!(response.prompt_tokens, Some(7));
    assert_eq!(response.completion_tokens, Some(3));
    assert_eq!(response.model, "test-model-from-server");
    assert_eq!(server.hits(), 1);
}

#[test]
fn request_carries_model_messages_and_no_auth_for_ollama() {
    let server = serving("ok");
    chat(&config_for(&server, Preset::Ollama), None, &user("hi"))
        .expect("Ollama 不带 Key 也能成功");

    let requests = server.requests();
    assert_eq!(requests.len(), 1);
    let body: serde_json::Value = serde_json::from_str(&requests[0].body).expect("请求体是 JSON");
    assert_eq!(body["model"], "test-model");
    assert_eq!(body["stream"].as_bool(), Some(false));
    assert_eq!(body["messages"][0]["content"], "hi");
    assert!(
        !requests[0]
            .head
            .to_ascii_lowercase()
            .contains("authorization"),
        "Ollama 请求不应带 Authorization 头"
    );
    assert!(requests[0].head.starts_with("POST /v1/chat/completions "));
}

#[test]
fn authorization_header_is_sent() {
    let server = serving("ok");
    chat(
        &config_for(&server, Preset::DeepSeek),
        Some(&Secret::new(FAKE_KEY)),
        &user("hi"),
    )
    .expect("请求应当成功");
    let requests = server.requests();
    assert!(requests[0].head.to_ascii_lowercase().contains(&format!(
        "authorization: bearer {}",
        FAKE_KEY.to_ascii_lowercase()
    )));
}

#[test]
fn unauthorized_is_auth_error() {
    let server = FakeServer::start(Arc::new(|_| {
        (
            401,
            serde_json::json!({ "error": { "message": "invalid api key" } }).to_string(),
        )
    }));
    let error = chat(
        &config_for(&server, Preset::DeepSeek),
        Some(&Secret::new(FAKE_KEY)),
        &user("hi"),
    )
    .expect_err("401 应当报错");
    match error {
        GatewayError::Auth { status, detail } => {
            assert_eq!(status, 401);
            assert!(detail.contains("invalid api key"));
        }
        other => panic!("应当是 Auth，实际是 {other:?}"),
    }
}

#[test]
fn too_many_requests_is_rate_limited() {
    let server = FakeServer::start(Arc::new(|_| (429, "{\"error\":\"slow down\"}".to_string())));
    let error = chat(
        &config_for(&server, Preset::DeepSeek),
        Some(&Secret::new(FAKE_KEY)),
        &user("hi"),
    )
    .expect_err("429 应当报错");
    assert!(matches!(error, GatewayError::RateLimited { .. }));
    assert_eq!(error.kind(), "rate_limited");
}

#[test]
fn server_error_is_server() {
    let server = FakeServer::start(Arc::new(|_| (500, "{\"error\":\"boom\"}".to_string())));
    let error = chat(
        &config_for(&server, Preset::DeepSeek),
        Some(&Secret::new(FAKE_KEY)),
        &user("hi"),
    )
    .expect_err("500 应当报错");
    match error {
        GatewayError::Server { status, .. } => assert_eq!(status, 500),
        other => panic!("应当是 Server，实际是 {other:?}"),
    }
}

#[test]
fn timeout_is_reported() {
    let server = FakeServer::start(Arc::new(|_| {
        thread::sleep(Duration::from_millis(2500));
        (200, ok_body("太慢了"))
    }));
    let mut config = config_for(&server, Preset::DeepSeek);
    config.timeout_secs = 1;
    let error =
        chat(&config, Some(&Secret::new(FAKE_KEY)), &user("hi")).expect_err("超过 1 秒应当超时");
    assert!(
        matches!(error, GatewayError::Timeout { .. }),
        "实际是 {error:?}"
    );
    assert_eq!(error.kind(), "timeout");
}

#[test]
fn connection_refused_is_network_error() {
    // 先占一个端口再释放，保证这个端口上没人监听
    let listener = TcpListener::bind("127.0.0.1:0").expect("能绑定");
    let addr = listener.local_addr().expect("能取地址");
    drop(listener);

    let config = GatewayConfig {
        preset: Preset::DeepSeek,
        base_url: format!("http://{addr}/v1"),
        model: "test-model".to_string(),
        timeout_secs: 5,
        enabled: true,
        max_context_messages: 20,
    };
    let error =
        chat(&config, Some(&Secret::new(FAKE_KEY)), &user("hi")).expect_err("连不上应当报错");
    assert!(
        matches!(error, GatewayError::Network { .. }),
        "实际是 {error:?}"
    );
}

#[test]
fn disabled_sends_no_connection() {
    let server = serving("不该出现");
    let mut config = config_for(&server, Preset::DeepSeek);
    config.enabled = false;
    let error =
        chat(&config, Some(&Secret::new(FAKE_KEY)), &user("hi")).expect_err("未启用应当报错");
    assert!(matches!(error, GatewayError::Disabled));
    assert_eq!(server.hits(), 0, "未启用时一个连接都不许发");
}

#[test]
fn missing_key_sends_no_connection() {
    let server = serving("不该出现");
    let error = chat(&config_for(&server, Preset::DeepSeek), None, &user("hi"))
        .expect_err("缺 Key 应当报错");
    assert!(matches!(error, GatewayError::MissingKey));
    assert_eq!(server.hits(), 0, "缺 Key 时一个连接都不许发");

    // 空字符串也算没设置
    let empty = Secret::new("   ");
    let error = chat(
        &config_for(&server, Preset::DeepSeek),
        Some(&empty),
        &user("hi"),
    )
    .expect_err("空 Key 应当报错");
    assert!(matches!(error, GatewayError::MissingKey));
    assert_eq!(server.hits(), 0);
}

#[test]
fn not_configured_when_base_url_is_empty() {
    let server = serving("不该出现");
    let mut config = config_for(&server, Preset::Custom);
    config.base_url = "  ".to_string();
    let error =
        chat(&config, Some(&Secret::new(FAKE_KEY)), &user("hi")).expect_err("没填地址应当报错");
    assert!(matches!(error, GatewayError::NotConfigured));
    assert_eq!(server.hits(), 0);
}

#[test]
fn debug_and_display_never_print_the_secret() {
    let secret = Secret::new(FAKE_KEY);
    assert_eq!(format!("{secret:?}"), "<redacted>");
    assert_eq!(format!("{secret}"), "<redacted>");
    assert!(!format!("{secret:?}").contains(FAKE_KEY));
    assert_eq!(secret.len(), FAKE_KEY.chars().count());

    // 带 Secret 的结构体，Debug 里也不该出现 Key
    #[derive(Debug)]
    struct Holder {
        key: Secret,
        note: String,
    }
    let holder = Holder {
        key: Secret::new(FAKE_KEY),
        note: "普通字段".to_string(),
    };
    let printed = format!("{holder:?}");
    assert!(!printed.contains(FAKE_KEY));
    assert!(printed.contains("普通字段"));
    // 字段本身还能正常读（顺便证明 Secret 的长度算得对）
    assert_eq!(holder.note, "普通字段");
    assert_eq!(holder.key.len(), FAKE_KEY.len());
}

#[test]
fn error_detail_is_redacted() {
    // 假服务把收到的 Authorization 头原样放进错误正文里，模拟「服务端回显 Key」
    let server = FakeServer::start(Arc::new(|recorded| {
        let auth = recorded
            .head
            .lines()
            .find(|line| line.to_ascii_lowercase().starts_with("authorization:"))
            .unwrap_or("(没有 Authorization 头)")
            .to_string();
        (
            401,
            serde_json::json!({ "error": { "message": format!("bad key: {auth}") } }).to_string(),
        )
    }));
    let error = chat(
        &config_for(&server, Preset::DeepSeek),
        Some(&Secret::new(FAKE_KEY)),
        &user("hi"),
    )
    .expect_err("401 应当报错");
    let printed = error.to_string();
    assert!(
        !printed.contains(FAKE_KEY),
        "错误信息里不能出现 Key：{printed}"
    );
    assert!(
        printed.contains("<redacted>"),
        "应当能看到脱敏标记：{printed}"
    );
}
