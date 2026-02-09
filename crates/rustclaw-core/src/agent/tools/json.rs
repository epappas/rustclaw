use crate::agent::tools::base::Tool;
use async_trait::async_trait;
use jsonpath_lib::select;
use serde_json::{json, Value};

pub struct JsonQueryTool;

impl JsonQueryTool {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl Tool for JsonQueryTool {
    fn name(&self) -> &str {
        "json_query"
    }

    fn description(&self) -> &str {
        "Query JSON using JSONPath and return matches."
    }

    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "json": {"type": "object"},
                "path": {"type": "string"}
            },
            "required": ["json", "path"]
        })
    }

    async fn execute(&self, params: Value) -> String {
        let path = params.get("path").and_then(|v| v.as_str()).unwrap_or("");
        let json_val = params.get("json");
        if path.is_empty() || json_val.is_none() {
            return "Error: missing json or path".to_string();
        }
        let json_val = json_val.unwrap();
        match select(json_val, path) {
            Ok(values) => json!(values).to_string(),
            Err(e) => format!("Error: {e}"),
        }
    }
}
