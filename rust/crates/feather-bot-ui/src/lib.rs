//! FeatherBot 窗口（`featherbot-gui`）。
//!
//! 分工：
//! - [`display`]：纯逻辑（消息列表怎么显示、时间怎么格式化、token 文字），不依赖 GTK，可以单元测试；
//! - [`client`]：只通过 socket 和 `feather-botd` 说话，不直接读写数据文件、不直接调模型；
//! - [`app`]：GTK4 界面。所有 socket 请求都在后台线程里跑，结果用 `async-channel` 送回主线程。
//!
//! 窗口里的颜色只写在 `assets/featherbot.css` 一个文件里（任务书第三批第一部分第 4 条）。

pub mod app;
pub mod client;
pub mod display;

/// 编译时由 CI 注入的版本号（例如 `0.0.1+70`）；本地构建没有注入时显示 `dev`。
pub const VERSION: &str = match option_env!("MENGOS_BUILD") {
    Some(version) => version,
    None => "dev",
};
