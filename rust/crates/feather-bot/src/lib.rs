//! MengOS 的模型网关后台服务与命令行。
//!
//! 分成三个部分：
//! - [`service`]：`feather-botd`，用户级 systemd 服务，管 Bot、对话、用量，调模型；
//! - [`cli`]：`featherbot`，命令行，**只通过 Unix socket 和 botd 说话**；
//! - 其余模块是两者共用的纯逻辑（路径、协议、存储、文案），都能单独测试。
//!
//! 目录约定（都能用环境变量改，测试里就是这么做的）：
//! - `MENGOS_FEATHERBOT_CONFIG_DIR`：默认 `~/.config/mengos/featherbot`
//! - `MENGOS_FEATHERBOT_DATA_DIR`：默认 `~/.local/share/mengos/featherbot`
//! - `MENGOS_FEATHERBOT_SOCKET`：默认 `$XDG_RUNTIME_DIR/mengos/featherbot.sock`

pub mod cli;
pub mod client;
pub mod config;
pub mod fsutil;
mod group;
pub mod paths;
pub mod protocol;
pub mod secrets;
pub mod service;
pub mod storage;
pub mod text;
pub mod usage;

/// 编译时注入的版本号（`MENGOS_BUILD=0.0.1+61`），没有注入时显示 `dev`。
pub const VERSION: &str = match option_env!("MENGOS_BUILD") {
    Some(version) => version,
    None => "dev",
};
