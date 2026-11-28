//! `feather-botd` 的入口。
//!
//! 用户级 systemd 服务：`systemctl --user start feather-botd`。

fn main() {
    let paths = featherbot::paths::Paths::from_env();
    if let Err(error) = featherbot::service::run(paths) {
        eprintln!("feather-botd 启动失败：{error}");
        std::process::exit(1);
    }
}
