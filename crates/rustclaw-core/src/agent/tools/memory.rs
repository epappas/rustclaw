use crate::agent::memory::MemoryStore;
use crate::agent::tools::base::Tool;
use async_trait::async_trait;
use serde_json::{json, Value};
use std::path::PathBuf;

pub struct MemoryReadTool {
    memory: MemoryStore,
}

pub struct MemoryAppendTool {
    memory: MemoryStore,
}

impl MemoryReadTool {
    pub fn new(workspace: PathBuf) -> std::io::Result<Self> {
        Ok(Self { memory: MemoryStore::new(&workspace)? })
    }
}

impl MemoryAppendTool {
    pub fn new(workspace: PathBuf) -> std::io::Result<Self> {
        Ok(Self { memory: MemoryStore::new(&workspace)? })
    }
}

#[async_trait]
impl Tool for MemoryReadTool {
    fn name(&self) -> &str {
        "memory_read"
    }

    fn description(&self) -> &str {
        "Read memory. Use type=long or type=today."
    }

    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "type": {"type": "string", "enum": ["long", "today"]}
            },
            "required": ["type"]
        })
    }

    async fn execute(&self, params: Value) -> String {
        let t = params.get("type").and_then(|v| v.as_str()).unwrap_or("");
        match t {
            "long" => self.memory.read_long_term(),
            "today" => self.memory.read_today(),
            _ => "Error: invalid type".to_string(),
        }
    }
}

#[async_trait]
impl Tool for MemoryAppendTool {
    fn name(&self) -> &str {
        "memory_append"
    }

    fn description(&self) -> &str {
        "Append to memory. Use type=long or type=today."
    }

    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "type": {"type": "string", "enum": ["long", "today"]},
                "content": {"type": "string", "minLength": 1}
            },
            "required": ["type", "content"]
        })
    }

    async fn execute(&self, params: Value) -> String {
        let t = params.get("type").and_then(|v| v.as_str()).unwrap_or("");
        let content = params.get("content").and_then(|v| v.as_str()).unwrap_or("");
        if content.is_empty() {
            return "Error: missing content".to_string();
        }
        let result = match t {
            "long" => self.memory.write_long_term(content),
            "today" => self.memory.append_today(content),
            _ => return "Error: invalid type".to_string(),
        };
        match result {
            Ok(_) => "ok".to_string(),
            Err(e) => format!("Error: {e}"),
        }
    }
}
