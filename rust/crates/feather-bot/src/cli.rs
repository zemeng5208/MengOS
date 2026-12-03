//! `featherbot` 命令行：解析参数、把命令变成一次 socket 请求、打印结果。
//!
//! 所有命令都**只通过 socket** 和 `feather-botd` 通信，自己不读写数据文件。

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use feather_gateway::Preset;
use serde::de::DeserializeOwned;
use serde_json::{json, Value};

use crate::client::{self, ClientError};
use crate::paths::Paths;
use crate::protocol;
use crate::storage::Store;
use crate::text;
use crate::usage;

/// `featherbot help` 的内容。
pub const HELP: &str = "\
featherbot —— MengOS 的模型网关命令行

用法：
  featherbot status                          看服务状态、预设、模型、是否启用、Key 状态
  featherbot config preset <预设>            切换预设：deepseek / dashscope / ollama / custom
  featherbot config model <模型名>           设置模型名
  featherbot config base-url <地址>          设置接口地址（OpenAI 兼容）
  featherbot enable                          启用网关（会先问你要发到哪台服务器）
  featherbot disable                         停用网关
  featherbot key set                         输入 API Key（输入时屏幕不显示）
  featherbot key import <文件>               从文件第一行导入 Key
  featherbot key clear                       删除已保存的 Key
  featherbot bots                            列出所有 Bot
  featherbot chat \"<消息>\" [--bot <名字>]     给 Bot 发消息并打印回复
  featherbot history [--bot <名字>]          看对话记录
  featherbot group \"<消息>\"                   发到公共群聊，依次显示本轮 Bot 回复
  featherbot group-history                    看公共群聊记录
  featherbot clear [--bot <名字>]            清空某个 Bot 的对话
  featherbot clear --group                   清空公共群聊
  featherbot clear --all                     清空全部对话和用量记录
  featherbot usage                           按 Bot 和模型看调用次数、token、平均耗时

说明：
  - 默认不联网；`featherbot enable` 之前不会发出任何网络请求。
  - 只发送你亲手输入的文字，不发送终端输出、文件内容或命令历史。";

/// 一条命令。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    /// 帮助
    Help,
    /// 版本
    Version,
    /// 服务状态
    Status,
    /// 切换预设
    ConfigPreset(String),
    /// 设置模型
    ConfigModel(String),
    /// 设置接口地址
    ConfigBaseUrl(String),
    /// 启用网关
    Enable,
    /// 停用网关
    Disable,
    /// 设置 Key（隐藏输入）
    KeySet,
    /// 从文件导入 Key
    KeyImport(PathBuf),
    /// 删除 Key
    KeyClear,
    /// 列出 Bot
    Bots,
    /// 发消息
    Chat {
        /// 消息正文
        text: String,
        /// 指定 Bot
        bot: Option<String>,
    },
    /// 看对话记录
    History {
        /// 指定 Bot
        bot: Option<String>,
    },
    /// 发到公共群聊并等待本轮回复
    Group(String),
    /// 查看公共群聊记录
    GroupHistory,
    /// 只清空公共群聊
    ClearGroup,
    /// 清空
    Clear {
        /// 指定 Bot
        bot: Option<String>,
        /// 清空全部
        all: bool,
    },
    /// 用量汇总
    Usage,
}

/// 解析命令行参数（纯函数，方便测试）。
pub fn parse(args: &[String]) -> Result<Command, String> {
    let mut iter = args.iter();
    let first = match iter.next() {
        Some(value) => value.as_str(),
        None => return Ok(Command::Help),
    };
    match first {
        "help" | "--help" | "-h" => Ok(Command::Help),
        "version" | "--version" | "-V" => Ok(Command::Version),
        "status" => expect_no_arguments(iter, Command::Status),
        "enable" => expect_no_arguments(iter, Command::Enable),
        "disable" => expect_no_arguments(iter, Command::Disable),
        "bots" => expect_no_arguments(iter, Command::Bots),
        "usage" => expect_no_arguments(iter, Command::Usage),
        "group-history" => expect_no_arguments(iter, Command::GroupHistory),
        "config" => {
            let field = iter.next().ok_or_else(|| {
                "用法：featherbot config <preset|model|base-url> <值>".to_string()
            })?;
            let value = iter
                .next()
                .ok_or_else(|| format!("用法：featherbot config {field} <值>"))?;
            if iter.next().is_some() {
                return Err("参数太多了".to_string());
            }
            match field.as_str() {
                "preset" => Ok(Command::ConfigPreset(value.clone())),
                "model" => Ok(Command::ConfigModel(value.clone())),
                "base-url" | "base_url" | "url" => Ok(Command::ConfigBaseUrl(value.clone())),
                other => Err(format!(
                    "不认识的配置项：{other}（可选 preset / model / base-url）"
                )),
            }
        }
        "key" => {
            let action = iter
                .next()
                .ok_or_else(|| "用法：featherbot key <set|import|clear>".to_string())?;
            match action.as_str() {
                "set" => expect_no_arguments(iter, Command::KeySet),
                "clear" => expect_no_arguments(iter, Command::KeyClear),
                "import" => {
                    let file = iter
                        .next()
                        .ok_or_else(|| "用法：featherbot key import <文件>".to_string())?;
                    if iter.next().is_some() {
                        return Err("参数太多了".to_string());
                    }
                    Ok(Command::KeyImport(PathBuf::from(file)))
                }
                other => Err(format!(
                    "不认识的 key 子命令：{other}（可选 set / import / clear）"
                )),
            }
        }
        "chat" => {
            let (positional, bot, all) = parse_flags(iter)?;
            if all {
                return Err("chat 不支持 --all".to_string());
            }
            let text = positional.join(" ");
            if text.trim().is_empty() {
                return Err("用法：featherbot chat \"<消息>\" [--bot <名字>]".to_string());
            }
            Ok(Command::Chat { text, bot })
        }
        "history" => {
            let (positional, bot, all) = parse_flags(iter)?;
            if all {
                return Err("history 不支持 --all".to_string());
            }
            if !positional.is_empty() {
                return Err("history 只接受 --bot <名字>".to_string());
            }
            Ok(Command::History { bot })
        }
        "group" => {
            let (positional, bot, all) = parse_flags(iter)?;
            let text = positional.join(" ");
            if text.trim().is_empty() || bot.is_some() || all {
                return Err("用法：featherbot group \"<消息>\"（可在消息里 @Bot）".to_string());
            }
            Ok(Command::Group(text))
        }
        "clear" => {
            if iter.as_slice().iter().any(|arg| arg == "--group") {
                if iter.len() == 1 {
                    return Ok(Command::ClearGroup);
                }
                return Err("--group 只能单独用于 clear".to_string());
            }
            let (positional, bot, all) = parse_flags(iter)?;
            if !positional.is_empty() {
                return Err("clear 只接受 --bot <名字> 或 --all".to_string());
            }
            if all && bot.is_some() {
                return Err("--bot 和 --all 只能选一个".to_string());
            }
            Ok(Command::Clear { bot, all })
        }
        other => Err(format!(
            "不认识的命令：{other}（运行 featherbot help 看用法）"
        )),
    }
}

fn expect_no_arguments(
    mut iter: std::slice::Iter<'_, String>,
    command: Command,
) -> Result<Command, String> {
    if iter.next().is_some() {
        return Err("这个命令不接受额外参数".to_string());
    }
    Ok(command)
}

fn parse_flags(
    mut iter: std::slice::Iter<'_, String>,
) -> Result<(Vec<String>, Option<String>, bool), String> {
    let mut positional = Vec::new();
    let mut bot = None;
    let mut all = false;
    while let Some(argument) = iter.next() {
        let argument = argument.as_str();
        if argument == "--bot" || argument == "-b" {
            let value = iter
                .next()
                .ok_or_else(|| "--bot 后面要跟 Bot 名字".to_string())?;
            bot = Some(value.clone());
        } else if let Some(value) = argument.strip_prefix("--bot=") {
            bot = Some(value.to_string());
        } else if argument == "--all" {
            all = true;
        } else if argument.starts_with('-') {
            return Err(format!("不认识的选项：{argument}"));
        } else {
            positional.push(argument.to_string());
        }
    }
    Ok((positional, bot, all))
}

/// 执行一条命令，返回进程退出码。
pub fn run(command: Command, paths: &Paths) -> i32 {
    let outcome = match command {
        Command::Help => {
            println!("{HELP}");
            Ok(())
        }
        Command::Version => {
            println!("featherbot {}", crate::VERSION);
            Ok(())
        }
        Command::Status => print_status(paths),
        Command::Enable => enable(paths),
        Command::Disable => disable(paths),
        Command::ConfigPreset(preset) => config_preset(paths, &preset),
        Command::ConfigModel(model) => set_config_field(paths, json!({ "model": model }), "模型"),
        Command::ConfigBaseUrl(url) => {
            set_config_field(paths, json!({ "base_url": url }), "接口地址")
        }
        Command::KeySet => key_set(paths),
        Command::KeyImport(file) => key_import(paths, &file),
        Command::KeyClear => key_clear(paths),
        Command::Bots => print_bots(paths),
        Command::Chat { text, bot } => chat(paths, &text, bot.as_deref()),
        Command::History { bot } => history(paths, bot.as_deref()),
        Command::Group(text) => group(paths, &text),
        Command::GroupHistory => group_history(paths),
        Command::ClearGroup => clear_group(paths),
        Command::Clear { bot, all } => clear(paths, bot.as_deref(), all),
        Command::Usage => print_usage(paths),
    };
    match outcome {
        Ok(()) => 0,
        Err(error) => {
            eprintln!("{}", error.message);
            1
        }
    }
}

fn request<T: DeserializeOwned>(
    paths: &Paths,
    method: &str,
    params: Value,
) -> Result<T, ClientError> {
    let value = client::call(paths, method, params)?;
    serde_json::from_value(value).map_err(|error| ClientError {
        kind: "bad_response".to_string(),
        message: format!("feather-botd 返回的内容看不懂：{error}"),
    })
}

fn read_line() -> Result<String, ClientError> {
    let mut buffer = String::new();
    std::io::stdin()
        .read_line(&mut buffer)
        .map_err(|error| ClientError {
            kind: "io".to_string(),
            message: format!("读取输入失败：{error}"),
        })?;
    Ok(buffer)
}

fn confirmed(answer: &str) -> bool {
    let answer = answer.trim().to_lowercase();
    answer == "y" || answer == "yes"
}

fn print_status(paths: &Paths) -> Result<(), ClientError> {
    let status: protocol::StatusResult = request(paths, protocol::METHOD_STATUS, json!({}))?;
    println!("feather-botd：运行中（版本 {}）", status.version);
    println!("网关预设：{}（{}）", status.preset_label, status.preset);
    println!("接口地址：{}", status.base_url);
    println!("模型：{}", status.model);
    println!(
        "状态：{}",
        if status.enabled {
            "已启用"
        } else {
            "未启用"
        }
    );
    if status.enabled {
        println!("消息会发往：{}", status.host);
    }
    println!(
        "API Key：{}",
        if status.key_set {
            format!("已设置（长度 {}）", status.key_len)
        } else {
            "未设置".to_string()
        }
    );
    println!(
        "超时：{} 秒；上下文最多 {} 条；Bot 数：{}",
        status.timeout_secs, status.max_context_messages, status.bots
    );
    Ok(())
}

fn needs_key_hint(preset: &str, key_set: bool) -> bool {
    !key_set && Preset::from_id(preset).is_none_or(|provider| provider.requires_key())
}

fn enable(paths: &Paths) -> Result<(), ClientError> {
    let status: protocol::StatusResult = request(paths, protocol::METHOD_STATUS, json!({}))?;
    if status.enabled {
        println!("网关已经是启用状态，消息会发往：{}", status.host);
        return Ok(());
    }
    println!("将把你输入的消息发送到 {}，是否继续？[y/N]", status.host);
    let answer = read_line()?;
    if !confirmed(&answer) {
        println!("已取消，网关仍未启用。");
        return Ok(());
    }
    let config: protocol::ConfigResult = request(
        paths,
        protocol::METHOD_SET_CONFIG,
        json!({ "enabled": true }),
    )?;
    println!(
        "已启用。之后你输入的消息会发送到 {}（模型 {}）。",
        config.host, config.model
    );
    if needs_key_hint(&config.preset, config.key_set) {
        println!("提示：还没有设置 API Key，运行 featherbot key set");
    }
    Ok(())
}

fn disable(paths: &Paths) -> Result<(), ClientError> {
    request::<protocol::ConfigResult>(
        paths,
        protocol::METHOD_SET_CONFIG,
        json!({ "enabled": false }),
    )?;
    println!("已停用。现在不会发出任何网络请求。");
    Ok(())
}

fn config_preset(paths: &Paths, preset: &str) -> Result<(), ClientError> {
    let config: protocol::ConfigResult = request(
        paths,
        protocol::METHOD_SET_CONFIG,
        json!({ "preset": preset }),
    )?;
    println!("已切换预设：{}（{}）", config.preset_label, config.preset);
    println!("接口地址：{}", config.base_url);
    println!("模型：{}", config.model);
    if needs_key_hint(&config.preset, config.key_set) {
        println!("请运行 featherbot key set 设置 Key。");
    }
    if !config.enabled {
        println!("可运行 featherbot enable 启用网关。");
    }
    Ok(())
}

fn set_config_field(paths: &Paths, params: Value, what: &str) -> Result<(), ClientError> {
    let config: protocol::ConfigResult = request(paths, protocol::METHOD_SET_CONFIG, params)?;
    println!("已设置{what}。");
    println!("预设：{}（{}）", config.preset_label, config.preset);
    println!("接口地址：{}", config.base_url);
    println!("模型：{}", config.model);
    Ok(())
}

fn key_set(paths: &Paths) -> Result<(), ClientError> {
    let key = read_secret()?;
    let key = key.trim().to_string();
    if key.is_empty() {
        return Err(ClientError {
            kind: "bad_input".to_string(),
            message: "没有读到内容，Key 没有保存".to_string(),
        });
    }
    let result: protocol::KeyResult =
        request(paths, protocol::METHOD_SET_KEY, json!({ "key": key }))?;
    println!("已保存（长度 {}）。", result.key_len);
    Ok(())
}

fn read_secret() -> Result<String, ClientError> {
    use std::io::IsTerminal;
    if std::io::stdin().is_terminal() {
        rpassword::prompt_password("请输入 API Key（输入时屏幕不显示）：").map_err(|error| {
            ClientError {
                kind: "io".to_string(),
                message: format!("读取输入失败：{error}"),
            }
        })
    } else {
        // 不是终端（例如 CI 里用 echo 管道输入）就直接读一行
        read_line()
    }
}

fn key_import(paths: &Paths, file: &Path) -> Result<(), ClientError> {
    let text = std::fs::read_to_string(file).map_err(|error| ClientError {
        kind: "io".to_string(),
        message: format!("读不了文件 {}：{error}", file.display()),
    })?;
    let first = text.lines().next().unwrap_or("").trim().to_string();
    if first.is_empty() {
        return Err(ClientError {
            kind: "bad_input".to_string(),
            message: format!("文件 {} 的第一行是空的", file.display()),
        });
    }
    let result: protocol::KeyResult =
        request(paths, protocol::METHOD_SET_KEY, json!({ "key": first }))?;
    println!(
        "已保存（长度 {}）。请删除原文件：{}",
        result.key_len,
        file.display()
    );
    Ok(())
}

fn key_clear(paths: &Paths) -> Result<(), ClientError> {
    request::<protocol::KeyResult>(paths, protocol::METHOD_CLEAR_KEY, json!({}))?;
    println!("已删除保存的 Key。");
    Ok(())
}

fn print_bots(paths: &Paths) -> Result<(), ClientError> {
    let result: protocol::BotsResult = request(paths, protocol::METHOD_LIST_BOTS, json!({}))?;
    if result.bots.is_empty() {
        println!("还没有 Bot。");
        return Ok(());
    }
    let offset = text::local_offset_minutes();
    println!("{:<12} {:<6} {:<24} 创建时间", "名字", "状态", "模型");
    for bot in result.bots {
        println!(
            "{:<12} {:<6} {:<24} {}",
            bot.name,
            if bot.enabled { "启用" } else { "停用" },
            bot.model_override
                .unwrap_or_else(|| "（用网关默认模型）".to_string()),
            text::format_local(bot.created_at, offset)
        );
    }
    Ok(())
}

fn resolve_bot(paths: &Paths, name: Option<&str>) -> Result<crate::storage::Bot, ClientError> {
    let result: protocol::BotsResult = request(paths, protocol::METHOD_LIST_BOTS, json!({}))?;
    match name {
        Some(name) => result
            .bots
            .into_iter()
            .find(|bot| bot.name == name)
            .ok_or_else(|| ClientError {
                kind: "not_found".to_string(),
                message: format!("找不到叫「{name}」的 Bot，先运行 featherbot bots 看看"),
            }),
        None => {
            let first = result.bots.iter().find(|bot| bot.enabled).cloned();
            first.ok_or_else(|| ClientError {
                kind: "not_found".to_string(),
                message: "没有启用的 Bot，先运行 featherbot bots 看看".to_string(),
            })
        }
    }
}

fn chat(paths: &Paths, text: &str, bot_name: Option<&str>) -> Result<(), ClientError> {
    let bot = resolve_bot(paths, bot_name)?;
    let result: protocol::SendResult = request(
        paths,
        protocol::METHOD_SEND_MESSAGE,
        json!({ "bot_id": bot.id, "text": text }),
    )?;
    println!("{}", result.reply.content);
    println!(
        "{}",
        text::format_tokens(result.reply.prompt_tokens, result.reply.completion_tokens)
    );
    println!("耗时：{} ms", result.reply.latency_ms.unwrap_or(0));
    Ok(())
}

fn history(paths: &Paths, bot_name: Option<&str>) -> Result<(), ClientError> {
    let bot = resolve_bot(paths, bot_name)?;
    let conversation_id = Store::conversation_id(&bot.id);
    let result: protocol::MessagesResult = request(
        paths,
        protocol::METHOD_GET_MESSAGES,
        json!({ "conversation_id": conversation_id }),
    )?;
    if result.messages.is_empty() {
        println!("{}", text::NO_HISTORY);
        return Ok(());
    }
    let offset = text::local_offset_minutes();
    for message in &result.messages {
        let role = match message.role.as_str() {
            "user" => "我",
            "assistant" => "Bot",
            "error" => "错误",
            other => other,
        };
        println!(
            "{}  {}：{}",
            text::format_local(message.at, offset),
            role,
            message.content
        );
    }
    Ok(())
}

fn group_events(
    paths: &Paths,
    after_id: Option<&str>,
) -> Result<protocol::GroupEventsResult, ClientError> {
    request(
        paths,
        protocol::METHOD_GET_GROUP_EVENTS,
        json!({ "after_id": after_id }),
    )
}

fn print_group_event(event: &protocol::GroupEvent) {
    let label = if event.message.role == "error" {
        "（错误）"
    } else {
        ""
    };
    println!("{}{label}：{}", event.speaker, event.message.content);
}

fn group(paths: &Paths, text: &str) -> Result<(), ClientError> {
    let turn: protocol::SendGroupResult = request(
        paths,
        protocol::METHOD_SEND_GROUP_MESSAGE,
        json!({ "text": text }),
    )?;
    let mut remaining = turn.recipients.len();
    if remaining == 0 {
        println!("本轮没有匹配的已启用 Bot。");
        return Ok(());
    }
    let mut cursor = turn.user_event_id;
    let mut last_reply = Instant::now();
    loop {
        let batch = group_events(paths, Some(&cursor))?;
        if batch.reset {
            return Err(ClientError {
                kind: "cleared".to_string(),
                message: "公共群聊记录已重置，本轮等待已结束。".to_string(),
            });
        }
        for event in batch.events {
            if event.turn_id == turn.turn_id
                && matches!(event.message.role.as_str(), "assistant" | "error")
            {
                print_group_event(&event);
                remaining = remaining.saturating_sub(1);
                last_reply = Instant::now();
            }
            cursor = event.id;
        }
        if batch.active_turn.as_deref() != Some(turn.turn_id.as_str()) {
            if remaining == 0 {
                return Ok(());
            }
            return Err(ClientError {
                kind: "interrupted".to_string(),
                message: format!("本轮群聊已中断，还有 {remaining} 个 Bot 未返回结果。"),
            });
        }
        // 网关可配置的单次调用上限为 600 秒，另留时间给落盘和轮询。
        if last_reply.elapsed() >= Duration::from_secs(630) {
            return Err(ClientError {
                kind: "timeout".to_string(),
                message: "等待群聊回复超时，可用 featherbot group-history 查看进度。".to_string(),
            });
        }
        std::thread::sleep(Duration::from_secs(1));
    }
}

fn group_history(paths: &Paths) -> Result<(), ClientError> {
    let batch = group_events(paths, None)?;
    if batch.events.is_empty() {
        println!("{}", text::NO_HISTORY);
    }
    for event in batch.events {
        print_group_event(&event);
    }
    Ok(())
}

fn clear_group(paths: &Paths) -> Result<(), ClientError> {
    let result: protocol::ClearConversationResult = request(
        paths,
        protocol::METHOD_CLEAR_CONVERSATION,
        json!({ "conversation_id": protocol::GROUP_CONVERSATION_ID }),
    )?;
    println!("已清空公共群聊的 {} 条消息。", result.removed);
    Ok(())
}

fn clear(paths: &Paths, bot_name: Option<&str>, all: bool) -> Result<(), ClientError> {
    if all {
        println!("将清空所有私聊、公共群聊和用量记录，是否继续？[y/N]");
        let answer = read_line()?;
        if !confirmed(&answer) {
            println!("已取消。");
            return Ok(());
        }
        let result = client::clear_all(paths)?;
        println!(
            "已清空 {} 个对话{}。",
            result.conversations,
            if result.usage_removed {
                "，用量记录也删了"
            } else {
                ""
            }
        );
        return Ok(());
    }

    let bot = resolve_bot(paths, bot_name)?;
    let conversation_id = Store::conversation_id(&bot.id);
    let result: protocol::ClearConversationResult = request(
        paths,
        protocol::METHOD_CLEAR_CONVERSATION,
        json!({ "conversation_id": conversation_id }),
    )?;
    println!("已清空「{}」的 {} 条消息。", bot.name, result.removed);
    Ok(())
}

fn print_usage(paths: &Paths) -> Result<(), ClientError> {
    let summary: protocol::UsageSummaryResult =
        request(paths, protocol::METHOD_GET_USAGE_SUMMARY, json!({}))?;
    println!("{}", usage::format_summary(&summary.rows));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_providers_missing_a_required_key_get_the_setup_hint() {
        assert!(!needs_key_hint("ollama", false));
        assert!(needs_key_hint("deepseek", false));
        assert!(needs_key_hint("custom", false));
        assert!(!needs_key_hint("dashscope", true));
    }

    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    #[test]
    fn simple_commands_parse() {
        assert_eq!(parse(&[]).expect("能解析"), Command::Help);
        assert_eq!(parse(&args(&["status"])).expect("能解析"), Command::Status);
        assert_eq!(parse(&args(&["enable"])).expect("能解析"), Command::Enable);
        assert_eq!(parse(&args(&["bots"])).expect("能解析"), Command::Bots);
        assert_eq!(parse(&args(&["usage"])).expect("能解析"), Command::Usage);
        assert_eq!(
            parse(&args(&["--version"])).expect("能解析"),
            Command::Version
        );
        assert!(parse(&args(&["status", "多余"])).is_err());
    }

    #[test]
    fn config_subcommands_parse() {
        assert_eq!(
            parse(&args(&["config", "preset", "dashscope"])).expect("能解析"),
            Command::ConfigPreset("dashscope".to_string())
        );
        assert_eq!(
            parse(&args(&["config", "model", "qwen-plus"])).expect("能解析"),
            Command::ConfigModel("qwen-plus".to_string())
        );
        assert_eq!(
            parse(&args(&["config", "base-url", "http://127.0.0.1:11434/v1"])).expect("能解析"),
            Command::ConfigBaseUrl("http://127.0.0.1:11434/v1".to_string())
        );
        assert!(parse(&args(&["config", "preset"])).is_err(), "缺值必须报错");
        assert!(parse(&args(&["config", "什么", "值"])).is_err());
    }

    #[test]
    fn key_subcommands_parse() {
        assert_eq!(
            parse(&args(&["key", "set"])).expect("能解析"),
            Command::KeySet
        );
        assert_eq!(
            parse(&args(&["key", "clear"])).expect("能解析"),
            Command::KeyClear
        );
        assert_eq!(
            parse(&args(&["key", "import", "/home/user/key.txt"])).expect("能解析"),
            Command::KeyImport(PathBuf::from("/home/user/key.txt"))
        );
        assert!(parse(&args(&["key"])).is_err());
        assert!(parse(&args(&["key", "import"])).is_err());
    }

    #[test]
    fn chat_history_clear_parse_flags() {
        assert_eq!(
            parse(&args(&["chat", "你好"])).expect("能解析"),
            Command::Chat {
                text: "你好".to_string(),
                bot: None
            }
        );
        assert_eq!(
            parse(&args(&["chat", "你好", "世界", "--bot", "翻译官"])).expect("能解析"),
            Command::Chat {
                text: "你好 世界".to_string(),
                bot: Some("翻译官".to_string())
            }
        );
        assert_eq!(
            parse(&args(&["history", "--bot=助手"])).expect("能解析"),
            Command::History {
                bot: Some("助手".to_string())
            }
        );
        assert_eq!(
            parse(&args(&["clear", "--all"])).expect("能解析"),
            Command::Clear {
                bot: None,
                all: true
            }
        );
        assert!(
            parse(&args(&["clear", "--all", "--bot", "助手"])).is_err(),
            "--all 和 --bot 不能同时给"
        );
        assert!(parse(&args(&["chat"])).is_err(), "没有消息必须报错");
        assert!(parse(&args(&["chat", "--bot", "助手"])).is_err());
        assert!(parse(&args(&["什么命令"])).is_err());
    }

    #[test]
    fn confirmation_accepts_only_yes() {
        assert!(confirmed("y"));
        assert!(confirmed("Y\n"));
        assert!(confirmed("yes"));
        assert!(!confirmed("n"));
        assert!(!confirmed(""));
        assert!(!confirmed("好的"));
    }

    #[test]
    fn group_commands_keep_public_and_private_targets_separate() {
        assert_eq!(
            parse(&args(&["group", "@翻译官", "你好"])),
            Ok(Command::Group("@翻译官 你好".to_string()))
        );
        assert_eq!(parse(&args(&["group-history"])), Ok(Command::GroupHistory));
        assert_eq!(parse(&args(&["clear", "--group"])), Ok(Command::ClearGroup));
        for invalid in [
            vec!["group", " "],
            vec!["group", "你好", "--bot", "助手"],
            vec!["group-history", "--bot", "助手"],
            vec!["clear", "--all", "--group"],
            vec!["clear", "--group", "--bot", "助手"],
            vec!["clear", "多余参数", "--group"],
        ] {
            assert!(parse(&args(&invalid)).is_err(), "{invalid:?}");
        }
    }
}
