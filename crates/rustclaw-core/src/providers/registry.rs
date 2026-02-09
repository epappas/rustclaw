#[derive(Debug, Clone)]
pub struct ProviderSpec {
    pub name: &'static str,
    pub keywords: &'static [&'static str],
    pub is_gateway: bool,
    pub is_local: bool,
    pub detect_by_key_prefix: &'static str,
    pub detect_by_base_keyword: &'static str,
    pub default_api_base: &'static str,
}

pub const PROVIDERS: &[ProviderSpec] = &[
    ProviderSpec {
        name: "openrouter",
        keywords: &["openrouter"],
        is_gateway: true,
        is_local: false,
        detect_by_key_prefix: "sk-or-",
        detect_by_base_keyword: "openrouter",
        default_api_base: "https://openrouter.ai/api/v1",
    },
    ProviderSpec {
        name: "anthropic",
        keywords: &["anthropic", "claude"],
        is_gateway: false,
        is_local: false,
        detect_by_key_prefix: "",
        detect_by_base_keyword: "",
        default_api_base: "https://api.anthropic.com/v1",
    },
    ProviderSpec {
        name: "openai",
        keywords: &["openai", "gpt"],
        is_gateway: false,
        is_local: false,
        detect_by_key_prefix: "",
        detect_by_base_keyword: "",
        default_api_base: "https://api.openai.com/v1",
    },
    ProviderSpec {
        name: "vllm",
        keywords: &["vllm"],
        is_gateway: false,
        is_local: true,
        detect_by_key_prefix: "",
        detect_by_base_keyword: "",
        default_api_base: "",
    },
];

pub fn find_provider_by_name(name: &str) -> Option<&'static ProviderSpec> {
    PROVIDERS.iter().find(|spec| spec.name == name)
}

pub fn find_provider_by_model(model: &str) -> Option<&'static ProviderSpec> {
    let model_lower = model.to_lowercase();
    PROVIDERS
        .iter()
        .find(|spec| !spec.is_gateway && !spec.is_local && spec.keywords.iter().any(|k| model_lower.contains(k)))
}

pub fn find_gateway(provider_name: Option<&str>, api_key: Option<&str>, api_base: Option<&str>) -> Option<&'static ProviderSpec> {
    if let Some(name) = provider_name {
        if let Some(spec) = find_provider_by_name(name) {
            if spec.is_gateway || spec.is_local {
                return Some(spec);
            }
        }
    }

    for spec in PROVIDERS.iter() {
        if !spec.detect_by_key_prefix.is_empty() {
            if let Some(key) = api_key {
                if key.starts_with(spec.detect_by_key_prefix) {
                    return Some(spec);
                }
            }
        }
        if !spec.detect_by_base_keyword.is_empty() {
            if let Some(base) = api_base {
                if base.contains(spec.detect_by_base_keyword) {
                    return Some(spec);
                }
            }
        }
    }

    None
}
