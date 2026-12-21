//! `secrets.toml`：只存 API Key，权限 0600。
//!
//! 格式固定是：
//! ```toml
//! [keys]
//! default = "sk-..."
//! ```
//! 这个文件**不写进** `config.toml`，也不会出现在任何日志、错误信息或用量记录里。

use std::collections::BTreeMap;
use std::fmt;
use std::io;

use feather_gateway::Secret;
use serde::{Deserialize, Serialize};

use crate::config::DEFAULT_KEY_ID;
use crate::paths::Paths;

#[derive(Clone, Default, Serialize, Deserialize)]
struct SecretsFile {
    #[serde(default)]
    keys: BTreeMap<String, String>,
}

impl fmt::Debug for SecretsFile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("<redacted>")
    }
}

/// Key 的状态：只告诉调用方「有没有」「多长」，**永远不给出原文**。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct KeyStatus {
    /// 是否已经设置
    pub set: bool,
    /// 长度（字符数）
    pub len: usize,
}

/// 读 Key 的状态。
pub fn key_status(paths: &Paths) -> KeyStatus {
    match read_key(paths) {
        Some(secret) => KeyStatus {
            set: true,
            len: secret.len(),
        },
        None => KeyStatus::default(),
    }
}

/// 读出 Key 原文（只在拼 `Authorization` 头时用）。
pub fn read_key(paths: &Paths) -> Option<Secret> {
    let (file, warning) = load(paths);
    if let Some(warning) = warning {
        eprintln!("警告：{warning}");
    }
    let value = file.keys.get(DEFAULT_KEY_ID)?;
    if value.trim().is_empty() {
        return None;
    }
    Some(Secret::new(value.clone()))
}

/// 保存 Key，返回它的长度。空 Key 直接报错。
pub fn write_key(paths: &Paths, key: &str) -> io::Result<usize> {
    let key = key.trim();
    if key.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Key 不能是空的",
        ));
    }
    let (mut file, _) = load(paths);
    file.keys
        .insert(DEFAULT_KEY_ID.to_string(), key.to_string());
    save(paths, &file)?;
    Ok(key.chars().count())
}

/// 删除 Key；返回原来是否存在。
pub fn clear_key(paths: &Paths) -> io::Result<bool> {
    let (mut file, _) = load(paths);
    let existed = file.keys.remove(DEFAULT_KEY_ID).is_some();
    save(paths, &file)?;
    Ok(existed)
}

fn load(paths: &Paths) -> (SecretsFile, Option<String>) {
    let path = paths.secrets_file();
    match crate::fsutil::read_optional(&path) {
        Ok(None) => (SecretsFile::default(), None),
        Ok(Some(text)) => match toml::from_str::<SecretsFile>(&text) {
            Ok(file) => (file, None),
            Err(_) => {
                let backup = crate::fsutil::backup_broken(&path);
                (
                    SecretsFile::default(),
                    Some(crate::fsutil::broken_warning(
                        &path,
                        backup.as_deref(),
                        "secrets.toml 格式无效",
                    )),
                )
            }
        },
        Err(error) => (
            SecretsFile::default(),
            Some(format!(
                "Key 文件 {} 读不出来（{error}），本次当作没有 Key",
                path.display()
            )),
        ),
    }
}

fn save(paths: &Paths, file: &SecretsFile) -> io::Result<()> {
    let text = toml::to_string(file).map_err(io::Error::other)?;
    crate::fsutil::write_private(&paths.secrets_file(), &text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    const FAKE_KEY: &str = "sk-test-FAKE-0000";

    fn temp_paths(name: &str) -> Paths {
        let root = std::env::temp_dir()
            .join("mengos-featherbot-tests")
            .join(name);
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("建临时目录");
        Paths {
            config_dir: root.join("config"),
            data_dir: root.join("data"),
            socket: root.join("featherbot.sock"),
        }
    }

    #[test]
    fn writing_a_key_creates_a_0600_file() {
        let paths = temp_paths("secrets-write");
        paths.ensure().expect("能建目录");
        let len = write_key(&paths, &format!("  {FAKE_KEY}\n")).expect("能写");
        assert_eq!(len, FAKE_KEY.chars().count());

        let mode = std::fs::metadata(paths.secrets_file())
            .expect("有元数据")
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o600, "secrets.toml 必须是 0600");

        let status = key_status(&paths);
        assert!(status.set);
        assert_eq!(status.len, FAKE_KEY.len());

        let secret = read_key(&paths).expect("能读回来");
        assert_eq!(secret.expose(), FAKE_KEY);
    }

    #[test]
    fn missing_key_file_means_no_key() {
        let paths = temp_paths("secrets-missing");
        paths.ensure().expect("能建目录");
        assert_eq!(key_status(&paths), KeyStatus::default());
        assert!(read_key(&paths).is_none());
    }

    #[test]
    fn clear_key_removes_it_and_reports_whether_it_existed() {
        let paths = temp_paths("secrets-clear");
        paths.ensure().expect("能建目录");
        write_key(&paths, FAKE_KEY).expect("能写");
        assert!(clear_key(&paths).expect("能清"));
        assert!(!key_status(&paths).set);
        assert!(!clear_key(&paths).expect("再清一次也不报错"));
        assert!(write_key(&paths, "   ").is_err(), "空 Key 必须报错");
    }

    #[test]
    fn broken_secrets_file_is_backed_up_and_treated_as_no_key() {
        let paths = temp_paths("secrets-broken");
        paths.ensure().expect("能建目录");
        let malformed = format!("[keys]\ndefault = \"{FAKE_KEY}\n");
        crate::fsutil::write_private(&paths.secrets_file(), &malformed).expect("能写坏文件");
        let (file, warning) = load(&paths);
        assert!(file.keys.is_empty());
        let warning = warning.expect("警告应说明已备份坏文件");
        assert!(warning.contains(".broken-"));
        assert!(!warning.contains(FAKE_KEY), "警告不能包含损坏文件里的 Key");
        assert!(!paths.secrets_file().exists(), "坏文件应当被备份走");
    }

    /// 第一部分第 2 条第 4 点：Debug 输出、错误信息、日志行里都不准出现 Key。
    #[test]
    fn debug_output_and_data_files_never_contain_the_key() {
        let paths = temp_paths("secrets-redaction");
        paths.ensure().expect("能建目录");
        write_key(&paths, FAKE_KEY).expect("能写");
        let (file, warning) = load(&paths);
        assert!(warning.is_none());
        assert_eq!(format!("{file:?}"), "<redacted>");

        // 1) 配置的 Debug 输出里没有 Key
        let settings = crate::config::Settings::default();
        settings.save(&paths.config_file()).expect("能写配置");
        let debug = format!("{settings:?}");
        assert!(
            !debug.contains(FAKE_KEY),
            "配置的 Debug 里不许出现 Key：{debug}"
        );

        // 2) Key 自己的 Debug / Display 只有 <redacted>
        let secret = read_key(&paths).expect("能读回来");
        assert!(!format!("{secret:?}").contains(FAKE_KEY));
        assert!(!format!("{secret}").contains(FAKE_KEY));

        // 3) 状态里只有「有没有」和长度
        let status = key_status(&paths);
        assert!(status.set);
        assert!(!format!("{status:?}").contains(FAKE_KEY));

        // 4) 对话记录、用量记录、配置文件里都没有 Key
        let store = crate::storage::Store::new(paths.clone());
        store
            .append_message("private-test", &crate::storage::StoredMessage::user("你好"))
            .expect("能写对话");
        store
            .append_usage(&crate::storage::UsageRecord {
                at: 1_795_869_245,
                bot_id: "bot-1".to_string(),
                bot_name: "助手".to_string(),
                conversation_id: "private-bot-1".to_string(),
                provider: "custom".to_string(),
                model: "test-model".to_string(),
                prompt_tokens: Some(7),
                completion_tokens: Some(3),
                latency_ms: 10,
                outcome: "ok".to_string(),
            })
            .expect("能写用量");
        for path in [
            paths.config_file(),
            paths.usage_file(),
            store.conversation_file("private-test"),
        ] {
            let text = std::fs::read_to_string(&path).expect("能读文件");
            assert!(
                !text.contains(FAKE_KEY),
                "{} 里不许出现 Key",
                path.display()
            );
        }

        // 5) 只有 secrets.toml 里才有 Key
        let secrets_text = std::fs::read_to_string(paths.secrets_file()).expect("能读");
        assert!(secrets_text.contains(FAKE_KEY));
    }
}
