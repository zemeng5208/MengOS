//! 配置文件 `config.toml`（**不含 Key**）。
//!
//! 内容就是网关配置 + Key 的标识（Key 本身在 `secrets.toml`）。

use std::io;
use std::path::Path;

use feather_gateway::GatewayConfig;
use serde::{Deserialize, Serialize};

/// `secrets.toml` 里默认用的那一条 Key 的名字。
pub const DEFAULT_KEY_ID: &str = "default";

/// `config.toml` 的内容。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// 网关配置
    pub gateway: GatewayConfig,
    /// Key 的标识（目前固定是 `default`）
    pub key_id: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            gateway: GatewayConfig::default(),
            key_id: DEFAULT_KEY_ID.to_string(),
        }
    }
}

/// 读文件的结果：值 + 可选的警告（文件损坏时会有一条）。
#[derive(Debug, Clone)]
pub struct Loaded<T> {
    /// 读到的值（读不出来就是默认值）
    pub value: T,
    /// 要不要在 stderr 打一条警告
    pub warning: Option<String>,
}

impl Settings {
    /// 读配置。文件不存在 → 默认值且不报警告；文件坏了 → 备份 + 警告 + 默认值。
    pub fn load(path: &Path) -> Loaded<Self> {
        match crate::fsutil::read_optional(path) {
            Ok(None) => Loaded {
                value: Self::default(),
                warning: None,
            },
            Ok(Some(text)) => match toml::from_str::<Self>(&text) {
                Ok(value) => Loaded {
                    value,
                    warning: None,
                },
                Err(error) => {
                    let backup = crate::fsutil::backup_broken(path);
                    Loaded {
                        value: Self::default(),
                        warning: Some(crate::fsutil::broken_warning(
                            path,
                            backup.as_deref(),
                            &error.to_string(),
                        )),
                    }
                }
            },
            Err(error) => Loaded {
                value: Self::default(),
                warning: Some(format!(
                    "配置文件 {} 读不出来（{error}），本次使用默认配置",
                    path.display()
                )),
            },
        }
    }

    /// 写配置（0600）。
    pub fn save(&self, path: &Path) -> io::Result<()> {
        let text = toml::to_string(self).map_err(io::Error::other)?;
        crate::fsutil::write_private(path, &text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use feather_gateway::Preset;
    use std::path::PathBuf;

    fn temp_dir(name: &str) -> PathBuf {
        let root = std::env::temp_dir()
            .join("mengos-featherbot-tests")
            .join(name);
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("建临时目录");
        root
    }

    #[test]
    fn missing_file_gives_defaults_without_warning() {
        let dir = temp_dir("config-missing");
        let loaded = Settings::load(&dir.join("config.toml"));
        assert!(loaded.warning.is_none(), "文件不存在不该报警告");
        assert_eq!(loaded.value, Settings::default());
        assert!(!loaded.value.gateway.enabled, "默认必须是未启用");
        assert_eq!(loaded.value.gateway.preset, Preset::DeepSeek);
        assert_eq!(loaded.value.key_id, DEFAULT_KEY_ID);
    }

    #[test]
    fn save_then_load_roundtrips() {
        let dir = temp_dir("config-roundtrip");
        let path = dir.join("config.toml");
        let mut settings = Settings::default();
        settings.gateway.preset = Preset::DashScope;
        settings.gateway.base_url = "https://dashscope.aliyuncs.com/compatible-mode/v1".to_string();
        settings.gateway.model = "qwen-plus".to_string();
        settings.gateway.enabled = true;
        settings.gateway.max_context_messages = 10;
        settings.save(&path).expect("能保存");

        let loaded = Settings::load(&path);
        assert!(loaded.warning.is_none());
        assert_eq!(loaded.value, settings);

        let text = std::fs::read_to_string(&path).expect("能读");
        assert!(text.contains("dashscope"), "配置里应当写着预设：{text}");
        assert!(!text.contains("api_key"), "配置里不许出现 Key 字段");
    }

    #[test]
    fn broken_file_is_backed_up_and_defaults_are_used() {
        let dir = temp_dir("config-broken");
        let path = dir.join("config.toml");
        std::fs::write(&path, "这不是 = = toml [[[").expect("能写坏文件");
        let loaded = Settings::load(&path);
        assert!(loaded.warning.is_some(), "坏文件必须报警告");
        assert_eq!(loaded.value, Settings::default(), "坏文件用默认值");
        assert!(!path.exists(), "坏文件应当被改名备份");
        let backups: Vec<_> = std::fs::read_dir(&dir)
            .expect("能列目录")
            .filter_map(|entry| entry.ok())
            .filter(|entry| entry.file_name().to_string_lossy().contains(".broken-"))
            .collect();
        assert_eq!(backups.len(), 1, "应当有且只有一个备份文件");
    }
}
