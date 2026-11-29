//! `featherbot` 命令行的入口。

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let paths = featherbot::paths::Paths::from_env();
    let command = match featherbot::cli::parse(&args) {
        Ok(command) => command,
        Err(message) => {
            eprintln!("{message}");
            println!();
            println!("{}", featherbot::cli::HELP);
            std::process::exit(2);
        }
    };
    std::process::exit(featherbot::cli::run(command, &paths));
}
