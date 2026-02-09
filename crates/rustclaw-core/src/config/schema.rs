use crate::providers::registry::{find_provider_by_model, find_provider_by_name};
use serde::{Deserialize, Serialize};
use crate::mcp::McpConfig;
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WhatsAppConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default = "default_whatsapp_bridge")]
    pub bridge_url: String,
    #[serde(default)]
    pub allow_from: Vec<String>,
}

fn default_whatsapp_bridge() -> String {
    "ws://localhost:3001".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TelegramConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub token: String,
    #[serde(default)]
    pub allow_from: Vec<String>,
    #[serde(default)]
    pub proxy: Option<String>,
}


#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiscordConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub token: String,
    #[serde(default)]
    pub allow_from: Vec<String>,
    #[serde(default = "default_discord_gateway")]
    pub gateway_url: String,
    #[serde(default = "default_discord_intents")]
    pub intents: u64,
}

fn default_discord_gateway() -> String {
    "wss://gateway.discord.gg/?v=10&encoding=json".to_string()
}

fn default_discord_intents() -> u64 {
    37377
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChannelsConfig {
    #[serde(default)]
    pub whatsapp: WhatsAppConfig,
    #[serde(default)]
    pub telegram: TelegramConfig,
    #[serde(default)]
    pub discord: DiscordConfig,
}

impl Default for ChannelsConfig {
    fn default() -> Self {
        Self {
            whatsapp: WhatsAppConfig {
                enabled: false,
                bridge_url: default_whatsapp_bridge(),
                allow_from: vec![],
            },
            telegram: TelegramConfig {
                enabled: false,
                token: String::new(),
                allow_from: vec![],
                proxy: None,
            },
            discord: DiscordConfig {
                enabled: false,
                token: String::new(),
                allow_from: vec![],
                gateway_url: default_discord_gateway(),
                intents: default_discord_intents(),
            },
        }
    }
}

impl Default for WhatsAppConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            bridge_url: default_whatsapp_bridge(),
            allow_from: vec![],
        }
    }
}

impl Default for TelegramConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            token: String::new(),
            allow_from: vec![],
            proxy: None,
        }
    }
}

impl Default for DiscordConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            token: String::new(),
            allow_from: vec![],
            gateway_url: default_discord_gateway(),
            intents: default_discord_intents(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentDefaults {
    #[serde(default = "default_workspace")]
    pub workspace: String,
    #[serde(default = "default_model")]
    pub model: String,
    #[serde(default = "default_max_tokens")]
    pub max_tokens: u32,
    #[serde(default = "default_temperature")]
    pub temperature: f32,
    #[serde(default = "default_max_tool_iterations")]
    pub max_tool_iterations: usize,
}

fn default_workspace() -> String {
    "~/.rustclaw/workspace".to_string()
}

fn default_model() -> String {
    "anthropic/claude-opus-4-5".to_string()
}

fn default_max_tokens() -> u32 {
    8192
}

fn default_temperature() -> f32 {
    0.7
}

fn default_max_tool_iterations() -> usize {
    20
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentsConfig {
    #[serde(default)]
    pub defaults: AgentDefaults,
}

impl Default for AgentsConfig {
    fn default() -> Self {
        Self {
            defaults: AgentDefaults {
                workspace: default_workspace(),
                model: default_model(),
                max_tokens: default_max_tokens(),
                temperature: default_temperature(),
                max_tool_iterations: default_max_tool_iterations(),
            },
        }
    }
}

impl Default for AgentDefaults {
    fn default() -> Self {
        Self {
            workspace: default_workspace(),
            model: default_model(),
            max_tokens: default_max_tokens(),
            temperature: default_temperature(),
            max_tool_iterations: default_max_tool_iterations(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderConfig {
    #[serde(default)]
    pub api_key: String,
    #[serde(default)]
    pub api_base: Option<String>,
    #[serde(default)]
    pub extra_headers: Option<HashMap<String, String>>,
}

impl Default for ProviderConfig {
    fn default() -> Self {
        Self {
            api_key: String::new(),
            api_base: None,
            extra_headers: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProvidersConfig {
    #[serde(default)]
    pub anthropic: ProviderConfig,
    #[serde(default)]
    pub openai: ProviderConfig,
    #[serde(default)]
    pub openrouter: ProviderConfig,
    #[serde(default)]
    pub vllm: ProviderConfig,
    #[serde(default)]
    pub groq: ProviderConfig,
}

impl Default for ProvidersConfig {
    fn default() -> Self {
        Self {
            anthropic: ProviderConfig::default(),
            openai: ProviderConfig::default(),
            openrouter: ProviderConfig::default(),
            vllm: ProviderConfig::default(),
            groq: ProviderConfig::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GatewayConfig {
    #[serde(default = "default_gateway_host")]
    pub host: String,
    #[serde(default = "default_gateway_port")]
    pub port: u16,
}

fn default_gateway_host() -> String {
    "0.0.0.0".to_string()
}

fn default_gateway_port() -> u16 {
    18790
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WebSearchConfig {
    #[serde(default)]
    pub api_key: String,
    #[serde(default = "default_web_max_results")]
    pub max_results: usize,
}

fn default_web_max_results() -> usize {
    5
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WebToolsConfig {
    #[serde(default)]
    pub search: WebSearchConfig,
}

impl Default for WebToolsConfig {
    fn default() -> Self {
        Self {
            search: WebSearchConfig {
                api_key: String::new(),
                max_results: default_web_max_results(),
            },
        }
    }
}

impl Default for WebSearchConfig {
    fn default() -> Self {
        Self {
            api_key: String::new(),
            max_results: default_web_max_results(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExecToolConfig {
    #[serde(default = "default_exec_timeout")]
    pub timeout: u64,
}

fn default_exec_timeout() -> u64 {
    60
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolsConfig {
    #[serde(default)]
    pub web: WebToolsConfig,
    #[serde(default)]
    pub exec: ExecToolConfig,
    #[serde(default)]
    pub restrict_to_workspace: bool,
    #[serde(default)]
    pub mcp: McpConfig,
}

impl Default for ToolsConfig {
    fn default() -> Self {
        Self {
            web: WebToolsConfig::default(),
            exec: ExecToolConfig {
                timeout: default_exec_timeout(),
            },
            restrict_to_workspace: false,
            mcp: McpConfig { servers: Vec::new() },
        }
    }
}

impl Default for ExecToolConfig {
    fn default() -> Self {
        Self {
            timeout: default_exec_timeout(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Config {
    #[serde(default)]
    pub agents: AgentsConfig,
    #[serde(default)]
    pub channels: ChannelsConfig,
    #[serde(default)]
    pub providers: ProvidersConfig,
    #[serde(default)]
    pub gateway: GatewayConfig,
    #[serde(default)]
    pub tools: ToolsConfig,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            agents: AgentsConfig::default(),
            channels: ChannelsConfig::default(),
            providers: ProvidersConfig::default(),
            gateway: GatewayConfig {
                host: default_gateway_host(),
                port: default_gateway_port(),
            },
            tools: ToolsConfig::default(),
        }
    }
}

impl Default for GatewayConfig {
    fn default() -> Self {
        Self {
            host: default_gateway_host(),
            port: default_gateway_port(),
        }
    }
}

impl Config {
    pub fn workspace_path(&self) -> PathBuf {
        shellexpand::tilde(&self.agents.defaults.workspace).to_string().into()
    }

    fn match_provider(&self, model: Option<&str>) -> (Option<ProviderConfig>, Option<String>) {
        let model = model.unwrap_or(&self.agents.defaults.model).to_lowercase();

        if let Some(spec) = find_provider_by_model(&model) {
            if self.provider_ready(spec.name) {
                return (self.provider_config(spec.name).into_owned(), Some(spec.name.to_string()));
            }
        }

        if self.provider_ready("openrouter") {
            return (self.provider_config("openrouter").into_owned(), Some("openrouter".to_string()));
        }

        for name in ["anthropic", "openai", "vllm"] {
            if self.provider_ready(name) {
                return (self.provider_config(name).into_owned(), Some(name.to_string()));
            }
        }

        (None, None)
    }

    fn provider_config(&self, name: &str) -> ProviderConfigRef<'_> {
        match name {
            "anthropic" => ProviderConfigRef::Borrowed(&self.providers.anthropic),
            "openai" => ProviderConfigRef::Borrowed(&self.providers.openai),
            "openrouter" => ProviderConfigRef::Borrowed(&self.providers.openrouter),
            "vllm" => ProviderConfigRef::Borrowed(&self.providers.vllm),
            "groq" => ProviderConfigRef::Borrowed(&self.providers.groq),
            _ => ProviderConfigRef::Owned(ProviderConfig::default()),
        }
    }

    fn provider_ready(&self, name: &str) -> bool {
        let cfg = self.provider_config(name);
        if let Some(key) = cfg.api_key() {
            return !key.is_empty();
        }
        cfg.api_base().is_some()
    }

    pub fn get_provider(&self, model: Option<&str>) -> Option<ProviderConfig> {
        let (cfg, _) = self.match_provider(model);
        cfg
    }

    pub fn get_provider_name(&self, model: Option<&str>) -> Option<String> {
        let (_, name) = self.match_provider(model);
        name
    }

    pub fn get_api_key(&self, model: Option<&str>) -> Option<String> {
        self.get_provider(model).and_then(|c| if c.api_key.is_empty() { None } else { Some(c.api_key) })
    }

    pub fn get_api_base(&self, model: Option<&str>) -> Option<String> {
        let (cfg, name) = self.match_provider(model);
        let cfg = cfg?;
        if let Some(base) = cfg.api_base.clone() {
            return Some(base);
        }
        if let Some(name) = name {
            if let Some(spec) = find_provider_by_name(&name) {
                if spec.is_gateway && !spec.default_api_base.is_empty() {
                    return Some(spec.default_api_base.to_string());
                }
            }
        }
        None
    }
}

enum ProviderConfigRef<'a> {
    Borrowed(&'a ProviderConfig),
    Owned(ProviderConfig),
}

impl<'a> ProviderConfigRef<'a> {
    fn api_key(&self) -> Option<String> {
        match self {
            ProviderConfigRef::Borrowed(c) => {
                if c.api_key.is_empty() {
                    None
                } else {
                    Some(c.api_key.clone())
                }
            }
            ProviderConfigRef::Owned(c) => {
                if c.api_key.is_empty() {
                    None
                } else {
                    Some(c.api_key.clone())
                }
            }
        }
    }

    fn api_base(&self) -> Option<String> {
        match self {
            ProviderConfigRef::Borrowed(c) => c.api_base.clone(),
            ProviderConfigRef::Owned(c) => c.api_base.clone(),
        }
    }

    fn into_owned(self) -> Option<ProviderConfig> {
        match self {
            ProviderConfigRef::Borrowed(c) => Some(c.clone()),
            ProviderConfigRef::Owned(c) => Some(c),
        }
        .map(|mut c| {
            if c.api_key.is_empty() {
                c.api_key = String::new();
            }
            c
        })
    }
}
