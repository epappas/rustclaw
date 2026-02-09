use crate::providers::base::{LlmProvider, LlmResponse, ToolCallRequest, Usage};
use async_trait::async_trait;
use reqwest::header::{HeaderMap, HeaderValue, CONTENT_TYPE};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Clone)]
pub struct AnthropicProvider {
    api_key: Option<String>,
    api_base: String,
    default_model: String,
    extra_headers: HashMap<String, String>,
    client: Arc<reqwest::Client>,
}

impl AnthropicProvider {
    pub fn new(
        api_key: Option<String>,
        api_base: Option<String>,
        default_model: String,
        extra_headers: Option<HashMap<String, String>>,
    ) -> Self {
        let client = reqwest::Client::builder()
            .user_agent("rustclaw")
            .build()
            .expect("reqwest client");
        Self {
            api_key,
            api_base: api_base.unwrap_or_else(|| "https://api.anthropic.com/v1".to_string()),
            default_model,
            extra_headers: extra_headers.unwrap_or_default(),
            client: Arc::new(client),
        }
    }

    fn build_headers(&self) -> HeaderMap {
        let mut headers = HeaderMap::new();
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
        headers.insert("anthropic-version", HeaderValue::from_static("2023-06-01"));
        if let Some(key) = &self.api_key {
            if let Ok(val) = HeaderValue::from_str(key) {
                headers.insert("x-api-key", val);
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

    fn split_system(messages: &[Value]) -> (Option<String>, Vec<Value>) {
        let mut system = None;
        let mut out = Vec::new();
        for msg in messages {
            let role = msg.get("role").and_then(|v| v.as_str()).unwrap_or("");
            if role == "system" && system.is_none() {
                system = msg.get("content").and_then(|v| v.as_str()).map(|s| s.to_string());
            } else {
                out.push(msg.clone());
            }
        }
        (system, out)
    }

    fn convert_messages(messages: Vec<Value>) -> Vec<Value> {
        messages
            .into_iter()
            .filter_map(|msg| {
                let role = msg.get("role").and_then(|v| v.as_str())?.to_string();
                if role != "user" && role != "assistant" {
                    return None;
                }
                let content = msg.get("content").cloned().unwrap_or(Value::String(String::new()));
                Some(json!({
                    "role": role,
                    "content": content,
                }))
            })
            .collect()
    }

    fn convert_tools(tools: Vec<Value>) -> Vec<Value> {
        tools
            .into_iter()
            .filter_map(|tool| {
                let func = tool.get("function")?;
                let name = func.get("name")?.as_str()?;
                let description = func.get("description").and_then(|v| v.as_str()).unwrap_or("");
                let input_schema = func.get("parameters").cloned().unwrap_or(json!({}));
                Some(json!({
                    "name": name,
                    "description": description,
                    "input_schema": input_schema,
                }))
            })
            .collect()
    }

    fn parse_response(&self, value: Value) -> LlmResponse {
        let mut content = String::new();
        let mut tool_calls = Vec::new();

        if let Some(blocks) = value.get("content").and_then(|v| v.as_array()) {
            for block in blocks {
                let block_type = block.get("type").and_then(|v| v.as_str()).unwrap_or("");
                if block_type == "text" {
                    if let Some(text) = block.get("text").and_then(|v| v.as_str()) {
                        content.push_str(text);
                    }
                } else if block_type == "tool_use" {
                    let id = block.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string();
                    let name = block.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
                    let args = block.get("input").cloned().unwrap_or(Value::Null);
                    tool_calls.push(ToolCallRequest { id, name, arguments: args });
                }
            }
        }

        let usage = value.get("usage").and_then(|u| {
            Some(Usage {
                prompt_tokens: u.get("input_tokens").and_then(|v| v.as_u64()).unwrap_or(0) as u32,
                completion_tokens: u.get("output_tokens").and_then(|v| v.as_u64()).unwrap_or(0) as u32,
                total_tokens: (u.get("input_tokens").and_then(|v| v.as_u64()).unwrap_or(0)
                    + u.get("output_tokens").and_then(|v| v.as_u64()).unwrap_or(0)) as u32,
            })
        });

        LlmResponse {
            content: if content.is_empty() { None } else { Some(content) },
            tool_calls,
            finish_reason: value
                .get("stop_reason")
                .and_then(|v| v.as_str())
                .unwrap_or("stop")
                .to_string(),
            usage,
            reasoning_content: None,
        }
    }
}

#[async_trait]
impl LlmProvider for AnthropicProvider {
    async fn chat(
        &self,
        messages: Vec<Value>,
        tools: Option<Vec<Value>>,
        model: Option<String>,
        max_tokens: u32,
        temperature: f32,
    ) -> LlmResponse {
        let (system, rest) = Self::split_system(&messages);
        let messages = Self::convert_messages(rest);
        let mut body = json!({
            "model": model.unwrap_or_else(|| self.default_model.clone()),
            "max_tokens": max_tokens,
            "temperature": temperature,
            "messages": messages,
        });
        if let Some(system) = system {
            body["system"] = Value::String(system);
        }
        if let Some(t) = tools {
            let converted = Self::convert_tools(t);
            if !converted.is_empty() {
                body["tools"] = Value::Array(converted);
            }
        }

        let url = format!("{}/messages", self.api_base.trim_end_matches('/'));
        let resp = self
            .client
            .post(url)
            .headers(self.build_headers())
            .json(&body)
            .send()
            .await;
        match resp {
            Ok(r) => match r.json::<Value>().await {
                Ok(v) => self.parse_response(v),
                Err(e) => LlmResponse {
                    content: Some(format!("Error parsing LLM response: {e}")),
                    tool_calls: vec![],
                    finish_reason: "error".to_string(),
                    usage: None,
                    reasoning_content: None,
                },
            },
            Err(e) => LlmResponse {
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
