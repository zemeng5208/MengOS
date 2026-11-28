//! 目录与文件的路径。全部可以用环境变量覆盖，测试就靠这个把数据指到临时目录。

use std::path::PathBuf;

/// `feather-botd` 与 `featherbot` 用到的全部路径。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Paths {
    /// 配置目录（`config.toml`、`secrets.toml`）
    pub config_dir: PathBuf,
    /// 数据目录（`bots.json`、`conversations/`、`usage.jsonl`）
    pub data_dir: PathBuf,
    /// Unix socket 文件
    pub socket: PathBuf,
}

impl Paths {
    /// 按环境变量与 XDG 约定算出所有路径。
    pub fn from_env() -> Self {
        Self {
            config_dir: base_dir(
                "MENGOS_FEATHERBOT_CONFIG_DIR",
                "XDG_CONFIG_HOME",
                ".config",
                "mengos/featherbot",
            ),
            data_dir: base_dir(
                "MENGOS_FEATHERBOT_DATA_DIR",
                "XDG_DATA_HOME",
                ".local/share",
                "mengos/featherbot",
            ),
            socket: match std::env::var_os("MENGOS_FEATHERBOT_SOCKET") {
                Some(value) => PathBuf::from(value),
                None => default_socket(),
            },
        }
    }

    /// `config.toml`
    pub fn config_file(&self) -> PathBuf {
        self.config_dir.join("config.toml")
    }

    /// `secrets.toml`（权限 0600）
    pub fn secrets_file(&self) -> PathBuf {
        self.config_dir.join("secrets.toml")
    }

    /// `bots.json`
    pub fn bots_file(&self) -> PathBuf {
        self.data_dir.join("bots.json")
    }

    /// `conversations/`
    pub fn conversations_dir(&self) -> PathBuf {
        self.data_dir.join("conversations")
    }

    /// `usage.jsonl`
    pub fn usage_file(&self) -> PathBuf {
        self.data_dir.join("usage.jsonl")
    }

    /// 建好所有目录（权限 0700）。
    pub fn ensure(&self) -> std::io::Result<()> {
        crate::fsutil::ensure_dir(&self.config_dir)?;
        crate::fsutil::ensure_dir(&self.data_dir)?;
        crate::fsutil::ensure_dir(&self.conversations_dir())?;
        if let Some(parent) = self.socket.parent() {
            crate::fsutil::ensure_dir(parent)?;
        }
        Ok(())
    }
}

fn base_dir(override_name: &str, xdg_name: &str, fallback: &str, suffix: &str) -> PathBuf {
    if let Some(value) = std::env::var_os(override_name) {
        return PathBuf::from(value);
    }
    let base = std::env::var_os(xdg_name)
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(fallback)))
        .unwrap_or_else(|| PathBuf::from(fallback));
    base.join(suffix)
}

fn default_socket() -> PathBuf {
    if let Some(runtime) = std::env::var_os("XDG_RUNTIME_DIR") {
        return PathBuf::from(runtime)
            .join("mengos")
            .join("featherbot.sock");
    }
    let user = std::env::var("USER").unwrap_or_else(|_| "user".to_string());
    PathBuf::from(format!("/tmp/mengos-{user}")).join("featherbot.sock")
}

/// 把对话 ID / Bot ID 里不安全的字符去掉，避免拼出奇怪的路径。
pub fn sanitize_id(id: &str) -> String {
    let cleaned: String = id
        .chars()
        .filter(|character| {
            character.is_ascii_alphanumeric() || *character == '-' || *character == '_'
        })
        .collect();
    if cleaned.is_empty() {
        "conversation".to_string()
    } else {
        cleaned
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_id_keeps_safe_characters_only() {
        assert_eq!(sanitize_id("private-abc_123"), "private-abc_123");
        assert_eq!(sanitize_id("../../etc/passwd"), "etcpasswd");
        assert_eq!(sanitize_id("有中文"), "conversation");
        assert_eq!(sanitize_id(""), "conversation");
    }

    #[test]
    fn paths_build_expected_file_names() {
        let paths = Paths {
            config_dir: PathBuf::from("/tmp/cfg"),
            data_dir: PathBuf::from("/tmp/data"),
            socket: PathBuf::from("/tmp/run/featherbot.sock"),
        };
        assert_eq!(paths.config_file(), PathBuf::from("/tmp/cfg/config.toml"));
        assert_eq!(paths.secrets_file(), PathBuf::from("/tmp/cfg/secrets.toml"));
        assert_eq!(paths.bots_file(), PathBuf::from("/tmp/data/bots.json"));
        assert_eq!(
            paths.conversations_dir(),
            PathBuf::from("/tmp/data/conversations")
        );
        assert_eq!(paths.usage_file(), PathBuf::from("/tmp/data/usage.jsonl"));
    }
}
