use crate::agent::tools::base::Tool;
use crate::mcp::{McpClient, McpServerConfig, McpToolSpec};
use async_trait::async_trait;
use serde_json::{json, Value};
use std::sync::Arc;

pub struct McpTool {
    client: Arc<McpClient>,
    spec: McpToolSpec,
}

impl McpTool {
    pub fn new(client: Arc<McpClient>, spec: McpToolSpec) -> Self {
        Self { client, spec }
    }
}

#[async_trait]
impl Tool for McpTool {
    fn name(&self) -> &str {
        &self.spec.name
    }

    fn description(&self) -> &str {
        self.spec.description.as_deref().unwrap_or("MCP tool")
    }

    fn parameters(&self) -> Value {
        self.spec.input_schema.clone()
    }

    async fn execute(&self, params: Value) -> String {
        match self.client.call_tool(&self.spec.name, params).await {
            Ok(v) => v,
            Err(e) => format!("Error: {e}"),
        }
    }
}

pub async fn connect_and_list(cfg: &McpServerConfig) -> Result<(Arc<McpClient>, Vec<McpToolSpec>), String> {
    let client = McpClient::connect(cfg).await?;
    let tools = client.list_tools().await?;
    Ok((Arc::new(client), tools))
}

pub fn mcp_tool_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "name": {"type": "string"},
            "args": {"type": "object"}
        },
        "required": ["name"]
    })
}
