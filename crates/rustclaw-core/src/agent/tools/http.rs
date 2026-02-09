use crate::agent::tools::base::Tool;
use async_trait::async_trait;
use reqwest::Client;
use serde_json::{json, Value};

pub struct HttpRequestTool {
    client: Client,
}

impl HttpRequestTool {
    pub fn new() -> Self {
        Self { client: Client::new() }
    }
}

#[async_trait]
impl Tool for HttpRequestTool {
    fn name(&self) -> &str {
        "http_request"
    }

    fn description(&self) -> &str {
        "Perform an HTTP request with method, headers, and optional JSON body."
    }

    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "url": {"type": "string"},
                "method": {"type": "string", "enum": ["GET", "POST", "PUT", "PATCH", "DELETE"]},
                "headers": {"type": "object"},
                "json": {"type": "object"},
                "timeoutSeconds": {"type": "integer", "minimum": 1}
            },
            "required": ["url"]
        })
    }

    async fn execute(&self, params: Value) -> String {
        let url = params.get("url").and_then(|v| v.as_str()).unwrap_or("");
        if url.is_empty() {
            return "Error: missing url".to_string();
        }
        let method = params.get("method").and_then(|v| v.as_str()).unwrap_or("GET");
        let timeout = params.get("timeoutSeconds").and_then(|v| v.as_u64()).unwrap_or(30) as u64;
        let mut req = self.client.request(method.parse().unwrap_or(reqwest::Method::GET), url);
        req = req.timeout(std::time::Duration::from_secs(timeout));

        if let Some(headers) = params.get("headers").and_then(|v| v.as_object()) {
            for (k, v) in headers {
                if let Some(val) = v.as_str() {
                    req = req.header(k, val);
                }
            }
        }

        if let Some(body) = params.get("json") {
            req = req.json(body);
        }

        let resp = match req.send().await {
            Ok(r) => r,
            Err(e) => return format!("Error: {e}"),
        };

        let status = resp.status().as_u16();
        let headers = resp
            .headers()
            .iter()
            .map(|(k, v)| (k.to_string(), Value::String(v.to_str().unwrap_or("").to_string())))
            .collect::<serde_json::Map<String, Value>>();

        let text = match resp.text().await {
            Ok(t) => t,
            Err(e) => return format!("Error: {e}"),
        };

        json!({
            "status": status,
            "headers": headers,
            "body": text
        })
        .to_string()
    }
}
