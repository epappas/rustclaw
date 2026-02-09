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

pub struct MemoryFactsReadTool {
    memory: MemoryStore,
}

pub struct MemoryFactsAppendTool {
    memory: MemoryStore,
}

pub struct MemoryPoliciesReadTool {
    memory: MemoryStore,
}

pub struct MemoryPoliciesAppendTool {
    memory: MemoryStore,
}

pub struct MemorySoulReadTool {
    memory: MemoryStore,
}

pub struct MemorySoulAppendTool {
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

impl MemoryFactsReadTool {
    pub fn new(workspace: PathBuf) -> std::io::Result<Self> {
        Ok(Self { memory: MemoryStore::new(&workspace)? })
    }
}

impl MemoryFactsAppendTool {
    pub fn new(workspace: PathBuf) -> std::io::Result<Self> {
        Ok(Self { memory: MemoryStore::new(&workspace)? })
    }
}

impl MemoryPoliciesReadTool {
    pub fn new(workspace: PathBuf) -> std::io::Result<Self> {
        Ok(Self { memory: MemoryStore::new(&workspace)? })
    }
}

impl MemoryPoliciesAppendTool {
    pub fn new(workspace: PathBuf) -> std::io::Result<Self> {
        Ok(Self { memory: MemoryStore::new(&workspace)? })
    }
}

impl MemorySoulReadTool {
    pub fn new(workspace: PathBuf) -> std::io::Result<Self> {
        Ok(Self { memory: MemoryStore::new(&workspace)? })
    }
}

impl MemorySoulAppendTool {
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
                "type": {"type": "string", "enum": ["long", "today", "facts", "policies", "soul"]}
            },
            "required": ["type"]
        })
    }

    async fn execute(&self, params: Value) -> String {
        let t = params.get("type").and_then(|v| v.as_str()).unwrap_or("");
        match t {
            "long" => self.memory.read_long_term(),
            "today" => self.memory.read_today(),
            "facts" => self.memory.read_facts(),
            "policies" => self.memory.read_policies(),
            "soul" => self.memory.read_soul(),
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
                "type": {"type": "string", "enum": ["long", "today", "facts", "policies", "soul"]},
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
            "facts" => self.memory.append_facts(content),
            "policies" => self.memory.append_policies(content),
            "soul" => self.memory.append_soul(content),
            _ => return "Error: invalid type".to_string(),
        };
        match result {
            Ok(_) => "ok".to_string(),
            Err(e) => format!("Error: {e}"),
        }
    }
}

#[async_trait]
impl Tool for MemoryFactsReadTool {
    fn name(&self) -> &str {
        "memory_facts_read"
    }

    fn description(&self) -> &str {
        "Read facts memory (FACTS.md)."
    }

    fn parameters(&self) -> Value {
        json!({"type": "object", "properties": {}})
    }

    async fn execute(&self, _params: Value) -> String {
        self.memory.read_facts()
    }
}

#[async_trait]
impl Tool for MemoryFactsAppendTool {
    fn name(&self) -> &str {
        "memory_facts_append"
    }

    fn description(&self) -> &str {
        "Append a verified fact to FACTS.md."
    }

    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "content": {"type": "string", "minLength": 1}
            },
            "required": ["content"]
        })
    }

    async fn execute(&self, params: Value) -> String {
        let content = params.get("content").and_then(|v| v.as_str()).unwrap_or("");
        if content.is_empty() {
            return "Error: missing content".to_string();
        }
        match self.memory.append_facts(content) {
            Ok(_) => "ok".to_string(),
            Err(e) => format!("Error: {e}"),
        }
    }
}

#[async_trait]
impl Tool for MemoryPoliciesReadTool {
    fn name(&self) -> &str {
        "memory_policies_read"
    }

    fn description(&self) -> &str {
        "Read policies (POLICIES.md)."
    }

    fn parameters(&self) -> Value {
        json!({"type": "object", "properties": {}})
    }

    async fn execute(&self, _params: Value) -> String {
        self.memory.read_policies()
    }
}

#[async_trait]
impl Tool for MemoryPoliciesAppendTool {
    fn name(&self) -> &str {
        "memory_policies_append"
    }

    fn description(&self) -> &str {
        "Append a policy to POLICIES.md. Use only when explicitly instructed."
    }

    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "content": {"type": "string", "minLength": 1}
            },
            "required": ["content"]
        })
    }

    async fn execute(&self, params: Value) -> String {
        let content = params.get("content").and_then(|v| v.as_str()).unwrap_or("");
        if content.is_empty() {
            return "Error: missing content".to_string();
        }
        match self.memory.append_policies(content) {
            Ok(_) => "ok".to_string(),
            Err(e) => format!("Error: {e}"),
        }
    }
}

#[async_trait]
impl Tool for MemorySoulReadTool {
    fn name(&self) -> &str {
        "memory_soul_read"
    }

    fn description(&self) -> &str {
        "Read SOUL.md."
    }

    fn parameters(&self) -> Value {
        json!({"type": "object", "properties": {}})
    }

    async fn execute(&self, _params: Value) -> String {
        self.memory.read_soul()
    }
}

#[async_trait]
impl Tool for MemorySoulAppendTool {
    fn name(&self) -> &str {
        "memory_soul_append"
    }

    fn description(&self) -> &str {
        "Append to SOUL.md to define agent temperament and approach."
    }

    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "content": {"type": "string", "minLength": 1}
            },
            "required": ["content"]
        })
    }

    async fn execute(&self, params: Value) -> String {
        let content = params.get("content").and_then(|v| v.as_str()).unwrap_or("");
        if content.is_empty() {
            return "Error: missing content".to_string();
        }
        match self.memory.append_soul(content) {
            Ok(_) => "ok".to_string(),
            Err(e) => format!("Error: {e}"),
        }
    }
}
