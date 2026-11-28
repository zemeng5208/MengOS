//! 网关配置与 4 个预置服务商。

use serde::{Deserialize, Serialize};

/// 预置的模型服务商。序列化时用小写 id（`deepseek`、`dashscope`、`ollama`、`custom`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Preset {
    /// DeepSeek 官方接口
    DeepSeek,
    /// 阿里云百炼（DashScope）的 OpenAI 兼容模式
    DashScope,
    /// 本机 Ollama，不需要 Key
    Ollama,
    /// 用户自己填 base_url 与模型名
    Custom,
}

/// 全部预置，顺序就是界面上的显示顺序。
pub const PRESETS: [Preset; 4] = [
    Preset::DeepSeek,
    Preset::DashScope,
    Preset::Ollama,
    Preset::Custom,
];

impl Preset {
    /// 写进配置文件、命令行参数里的短名字。
    pub fn id(&self) -> &'static str {
        match self {
            Self::DeepSeek => "deepseek",
            Self::DashScope => "dashscope",
            Self::Ollama => "ollama",
            Self::Custom => "custom",
        }
    }

    /// 界面上显示的中文名字。
    pub fn label(&self) -> &'static str {
        match self {
            Self::DeepSeek => "DeepSeek",
            Self::DashScope => "阿里云百炼",
            Self::Ollama => "本地 Ollama",
            Self::Custom => "自定义",
        }
    }

    /// 从短名字解析（命令行 `config preset <名字>` 用）。
    pub fn from_id(id: &str) -> Option<Self> {
        PRESETS
            .into_iter()
            .find(|preset| preset.id().eq_ignore_ascii_case(id.trim()))
    }

    /// 预置的接口地址（OpenAI 兼容模式的 base_url，不带 `/chat/completions`）。
    pub fn default_base_url(&self) -> &'static str {
        match self {
            Self::DeepSeek => "https://api.deepseek.com/v1",
            Self::DashScope => "https://dashscope.aliyuncs.com/compatible-mode/v1",
            Self::Ollama => "http://127.0.0.1:11434/v1",
            Self::Custom => "",
        }
    }

    /// 预置的模型名。
    pub fn default_model(&self) -> &'static str {
        match self {
            Self::DeepSeek => "deepseek-chat",
            Self::DashScope => "qwen-plus",
            Self::Ollama => "qwen2.5:3b",
            Self::Custom => "",
        }
    }

    /// 这个服务商是否必须要有 API Key（本地 Ollama 不需要）。
    pub fn requires_key(&self) -> bool {
        !matches!(self, Self::Ollama)
    }
}

/// 网关配置。**不含 Key**，Key 单独存在 secrets 文件里。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct GatewayConfig {
    /// 服务商预置
    pub preset: Preset,
    /// 接口地址（OpenAI 兼容 base_url）
    pub base_url: String,
    /// 模型名
    pub model: String,
    /// 单次请求超时（秒）
    pub timeout_secs: u64,
    /// 是否启用：未启用时**不会发出任何网络请求**
    pub enabled: bool,
    /// 发给模型的上下文最多带多少条历史消息
    pub max_context_messages: usize,
}

impl Default for GatewayConfig {
    fn default() -> Self {
        Self::for_preset(Preset::DeepSeek)
    }
}

impl GatewayConfig {
    /// 按预置填好 base_url 与模型名；默认未启用。
    pub fn for_preset(preset: Preset) -> Self {
        Self {
            preset,
            base_url: preset.default_base_url().to_string(),
            model: preset.default_model().to_string(),
            timeout_secs: 60,
            enabled: false,
            max_context_messages: 20,
        }
    }

    /// 真正要 POST 的地址。
    pub fn chat_url(&self) -> String {
        format!(
            "{}/chat/completions",
            self.base_url.trim().trim_end_matches('/')
        )
    }

    /// 从 base_url 里取出 `主机[:端口]`，用于「将把你的消息发送到 X」的确认提示。
    pub fn host(&self) -> String {
        let rest = self.base_url.trim();
        let rest = rest
            .strip_prefix("https://")
            .or_else(|| rest.strip_prefix("http://"))
            .unwrap_or(rest);
        let host = rest.split('/').next().unwrap_or(rest);
        if host.is_empty() {
            self.base_url.trim().to_string()
        } else {
            host.to_string()
        }
    }
}
