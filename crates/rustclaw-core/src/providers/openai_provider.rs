use crate::providers::base::{LlmProvider, LlmResponse, ToolCallRequest, Usage};
use crate::providers::registry::{find_gateway, find_provider_by_name};
use async_trait::async_trait;
use reqwest::header::{HeaderMap, HeaderValue, AUTHORIZATION, CONTENT_TYPE};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Debug)]
pub enum OpenAiHttpError {
    Transport(String),
    Parse(String),
}

#[async_trait]
pub trait OpenAiHttpClient: Send + Sync {
    async fn post_json(
        &self,
        url: String,
        headers: HeaderMap,
        body: Value,
    ) -> Result<Value, OpenAiHttpError>;
}

#[derive(Clone)]
struct ReqwestOpenAiClient {
    client: reqwest::Client,
}

#[async_trait]
impl OpenAiHttpClient for ReqwestOpenAiClient {
    async fn post_json(
        &self,
        url: String,
        headers: HeaderMap,
        body: Value,
    ) -> Result<Value, OpenAiHttpError> {
        let response = self
            .client
            .post(url)
            .headers(headers)
            .json(&body)
            .send()
            .await
            .map_err(|e| OpenAiHttpError::Transport(e.to_string()))?;
        response
            .json::<Value>()
            .await
            .map_err(|e| OpenAiHttpError::Parse(e.to_string()))
    }
}

#[derive(Clone)]
pub struct OpenAiProvider {
    api_key: Option<String>,
    api_base: Option<String>,
    default_model: String,
    extra_headers: HashMap<String, String>,
    provider_name: Option<String>,
    client: Arc<dyn OpenAiHttpClient>,
}

impl OpenAiProvider {
    pub fn new(
        api_key: Option<String>,
        api_base: Option<String>,
        default_model: String,
        extra_headers: Option<HashMap<String, String>>,
        provider_name: Option<String>,
    ) -> Self {
        let client = reqwest::Client::builder()
            .user_agent("rustclaw")
            .build()
            .expect("reqwest client");
        Self::new_with_client(api_key, api_base, default_model, extra_headers, provider_name, client)
    }

    pub fn new_with_client(
        api_key: Option<String>,
        api_base: Option<String>,
        default_model: String,
        extra_headers: Option<HashMap<String, String>>,
        provider_name: Option<String>,
        client: reqwest::Client,
    ) -> Self {
        let client = Arc::new(ReqwestOpenAiClient { client });
        Self::new_with_http_client(api_key, api_base, default_model, extra_headers, provider_name, client)
    }

    pub fn new_with_http_client(
        api_key: Option<String>,
        api_base: Option<String>,
        default_model: String,
        extra_headers: Option<HashMap<String, String>>,
        provider_name: Option<String>,
        client: Arc<dyn OpenAiHttpClient>,
    ) -> Self {
        Self {
            api_key,
            api_base,
            default_model,
            extra_headers: extra_headers.unwrap_or_default(),
            provider_name,
            client,
        }
    }

    fn resolve_model(&self, model: &str) -> String {
        if let Some(gateway) = find_gateway(self.provider_name.as_deref(), self.api_key.as_deref(), self.api_base.as_deref()) {
            if gateway.name == "openrouter" && model.starts_with("openrouter/") {
                return model.trim_start_matches("openrouter/").to_string();
            }
            if gateway.name == "vllm" && model.starts_with("hosted_vllm/") {
                return model.trim_start_matches("hosted_vllm/").to_string();
            }
        }
        model.to_string()
    }

    fn api_base(&self) -> String {
        if let Some(base) = &self.api_base {
            return base.trim_end_matches('/').to_string();
        }
        if let Some(spec) = self.provider_name.as_deref().and_then(find_provider_by_name) {
            if !spec.default_api_base.is_empty() {
                return spec.default_api_base.to_string();
            }
        }
        "https://api.openai.com/v1".to_string()
    }

    fn build_headers(&self) -> HeaderMap {
        let mut headers = HeaderMap::new();
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
        if let Some(key) = &self.api_key {
            let mut value = String::from("Bearer ");
            value.push_str(key);
            if let Ok(header) = HeaderValue::from_str(&value) {
                headers.insert(AUTHORIZATION, header);
            }
        }
        for (k, v) in &self.extra_headers {
            if let (Ok(name), Ok(value)) = (
                reqwest::header::HeaderName::from_bytes(k.as_bytes()),
                HeaderValue::from_str(v),
            ) {
                headers.insert(name, value);
            }
        }
        headers
    }

    fn parse_response(&self, value: Value) -> LlmResponse {
        let choice = value
            .get("choices")
            .and_then(|c| c.get(0))
            .cloned()
            .unwrap_or_else(|| json!({}));
        let message = choice.get("message").cloned().unwrap_or_else(|| json!({}));

        let content = message.get("content").and_then(|v| v.as_str()).map(|s| s.to_string());
        let reasoning_content = message
            .get("reasoning_content")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());

        let mut tool_calls = Vec::new();
        if let Some(calls) = message.get("tool_calls").and_then(|v| v.as_array()) {
            for call in calls {
                let id = call.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string();
                let func = call.get("function").cloned().unwrap_or_else(|| json!({}));
                let name = func.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
                let args = func.get("arguments");
                let args_val = match args {
                    Some(Value::String(s)) => serde_json::from_str::<Value>(s).unwrap_or(Value::String(s.clone())),
                    Some(v) => v.clone(),
                    None => Value::Null,
                };
                tool_calls.push(ToolCallRequest { id, name, arguments: args_val });
            }
        }

        let usage = value.get("usage").and_then(|u| {
            Some(Usage {
                prompt_tokens: u.get("prompt_tokens").and_then(|v| v.as_u64()).unwrap_or(0) as u32,
                completion_tokens: u.get("completion_tokens").and_then(|v| v.as_u64()).unwrap_or(0) as u32,
                total_tokens: u.get("total_tokens").and_then(|v| v.as_u64()).unwrap_or(0) as u32,
            })
        });

        let finish_reason = choice
            .get("finish_reason")
            .and_then(|v| v.as_str())
            .unwrap_or("stop")
            .to_string();

        LlmResponse {
            content,
            tool_calls,
            finish_reason,
            usage,
            reasoning_content,
        }
    }
}

#[async_trait]
impl LlmProvider for OpenAiProvider {
    async fn chat(
        &self,
        messages: Vec<Value>,
        tools: Option<Vec<Value>>,
        model: Option<String>,
        max_tokens: u32,
        temperature: f32,
    ) -> LlmResponse {
        let model = self.resolve_model(model.as_deref().unwrap_or(&self.default_model));
        let mut body = json!({
            "model": model,
            "messages": messages,
            "max_tokens": max_tokens,
            "temperature": temperature,
        });
        if let Some(t) = tools {
            body["tools"] = Value::Array(t);
            body["tool_choice"] = json!("auto");
        }

        let url = format!("{}/chat/completions", self.api_base());
        match self.client.post_json(url, self.build_headers(), body).await {
            Ok(v) => self.parse_response(v),
            Err(OpenAiHttpError::Parse(e)) => LlmResponse {
                content: Some(format!("Error parsing LLM response: {e}")),
                tool_calls: vec![],
                finish_reason: "error".to_string(),
                usage: None,
                reasoning_content: None,
            },
            Err(OpenAiHttpError::Transport(e)) => LlmResponse {
                content: Some(format!("Error calling LLM: {e}")),
                tool_calls: vec![],
                finish_reason: "error".to_string(),
                usage: None,
                reasoning_content: None,
            },
        }
    }

    fn default_model(&self) -> String {
        self.default_model.clone()
    }
}
