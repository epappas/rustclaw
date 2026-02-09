use crate::agent::subagent::SubagentManager;
use crate::agent::tools::base::Tool;
use async_trait::async_trait;
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct SpawnTool {
    manager: Arc<SubagentManager>,
    origin_channel: Arc<Mutex<String>>,
    origin_chat_id: Arc<Mutex<String>>,
}

impl SpawnTool {
    pub fn new(manager: Arc<SubagentManager>) -> Self {
        Self {
            manager,
            origin_channel: Arc::new(Mutex::new("cli".to_string())),
            origin_chat_id: Arc::new(Mutex::new("direct".to_string())),
        }
    }

    pub fn set_context(&self, channel: &str, chat_id: &str) {
        if let Ok(mut c) = self.origin_channel.lock() {
            *c = channel.to_string();
        }
        if let Ok(mut id) = self.origin_chat_id.lock() {
            *id = chat_id.to_string();
        }
    }
}

#[async_trait]
impl Tool for SpawnTool {
    fn name(&self) -> &str {
        "spawn"
    }

    fn description(&self) -> &str {
        "Spawn a subagent to handle a task in the background. The subagent will report back when done."
    }

    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "task": {"type": "string", "description": "The task for the subagent to complete"},
                "label": {"type": "string", "description": "Optional short label for the task"}
            },
            "required": ["task"]
        })
    }

    async fn execute(&self, params: Value) -> String {
        let task = params.get("task").and_then(|v| v.as_str()).unwrap_or("");
        let label = params.get("label").and_then(|v| v.as_str()).map(|s| s.to_string());
        let origin_channel = self.origin_channel.lock().map(|c| c.clone()).unwrap_or_else(|_| "cli".to_string());
        let origin_chat_id = self.origin_chat_id.lock().map(|c| c.clone()).unwrap_or_else(|_| "direct".to_string());
        self.manager
            .spawn(task, label.as_deref(), &origin_channel, &origin_chat_id)
            .await
    }
}
