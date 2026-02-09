use crate::agent::skills::SkillsLoader;
use crate::agent::skills_exec::SkillExecutor;
use crate::agent::tools::base::Tool;
use crate::agent::tools::registry::ToolRegistry;
use async_trait::async_trait;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::Arc;

pub struct RunSkillTool {
    executor: SkillExecutor,
}

impl RunSkillTool {
    pub fn new(workspace: PathBuf, tools: Arc<ToolRegistry>, builtin_skills: Option<PathBuf>) -> Self {
        let skills = SkillsLoader::new(&workspace, builtin_skills);
        let executor = SkillExecutor::new(skills, tools);
        Self { executor }
    }
}

#[async_trait]
impl Tool for RunSkillTool {
    fn name(&self) -> &str {
        "run_skill"
    }

    fn description(&self) -> &str {
        "Execute an executable SKILL.md by name with inputs"
    }

    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "name": {"type": "string", "description": "Skill name"},
                "inputs": {"type": "object", "description": "Skill inputs"}
            },
            "required": ["name"]
        })
    }

    async fn execute(&self, params: Value) -> String {
        let name = params.get("name").and_then(|v| v.as_str()).unwrap_or("");
        if name.is_empty() {
            return "Error: missing skill name".to_string();
        }
        let inputs = params.get("inputs").cloned().unwrap_or(Value::Object(Default::default()));
        match self.executor.execute(name, inputs).await {
            Ok(v) => v,
            Err(e) => format!("Error: {e}"),
        }
    }
}
