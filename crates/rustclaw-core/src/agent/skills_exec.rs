use crate::agent::skills::SkillsLoader;
use crate::agent::tools::registry::ToolRegistry;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Arc;
use async_recursion::async_recursion;

#[derive(Debug, Clone)]
pub struct ExecutableSkill {
    pub name: String,
    pub description: String,
    pub goal: String,
    pub success: String,
    pub inputs: Vec<SkillInput>,
    pub steps: Vec<SkillStep>,
}

#[derive(Debug, Clone)]
pub struct SkillInput {
    pub name: String,
    pub type_name: String,
}

#[derive(Debug, Clone)]
pub struct SkillStep {
    pub tool: Option<String>,
    pub skill: Option<String>,
    pub args: Value,
}

#[derive(Clone)]
pub struct SkillExecutor {
    skills: SkillsLoader,
    tools: Arc<ToolRegistry>,
    max_depth: usize,
}

impl SkillExecutor {
    pub fn new(skills: SkillsLoader, tools: Arc<ToolRegistry>) -> Self {
        Self {
            skills,
            tools,
            max_depth: 4,
        }
    }

    pub async fn execute(&self, name: &str, inputs: Value) -> Result<String, String> {
        self.execute_with_depth(name, inputs, 0).await
    }

    #[async_recursion]
    async fn execute_with_depth(&self, name: &str, inputs: Value, depth: usize) -> Result<String, String> {
        if depth > self.max_depth {
            return Err("Skill recursion limit exceeded".to_string());
        }
        let skill = self.load_skill(name)?;
        let input_map = self.validate_inputs(&skill, &inputs)?;
        let mut vars = HashMap::new();
        for (k, v) in input_map {
            vars.insert(k, value_to_string(&v));
        }

        let mut last_output = String::new();
        for (idx, step) in skill.steps.iter().enumerate() {
            let args = render_value(&step.args, &vars);
            let output = if let Some(tool_name) = &step.tool {
                self.tools.execute(tool_name, args).await
            } else if let Some(skill_name) = &step.skill {
                self.execute_with_depth(skill_name, args, depth + 1).await?
            } else {
                return Err(format!("Invalid step {}: missing tool or skill", idx + 1));
            };
            last_output = output.clone();
            vars.insert("last_output".to_string(), last_output.clone());
            vars.insert(format!("step.{}.output", idx + 1), last_output.clone());
        }

        if last_output.trim().is_empty() {
            return Err("Skill produced empty output".to_string());
        }

        Ok(last_output)
    }

    fn load_skill(&self, name: &str) -> Result<ExecutableSkill, String> {
        let meta = self.skills.skill_meta_json(name);
        let kind = meta.get("kind").and_then(|v| v.as_str()).unwrap_or("instruction");
        if kind != "executable" {
            return Err(format!("Skill '{name}' is not executable"));
        }
        let goal = meta.get("goal").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let success = meta.get("success").and_then(|v| v.as_str()).unwrap_or("").to_string();
        if goal.is_empty() || success.is_empty() {
            return Err(format!("Skill '{name}' must define goal and success"));
        }

        let inputs = meta
            .get("inputs")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .filter_map(|v| {
                let name = v.get("name").and_then(|v| v.as_str())?.to_string();
                let type_name = v.get("type").and_then(|v| v.as_str()).unwrap_or("string").to_string();
                Some(SkillInput { name, type_name })
            })
            .collect::<Vec<_>>();

        let steps = meta
            .get("steps")
            .and_then(|v| v.as_array())
            .cloned()
            .ok_or_else(|| format!("Skill '{name}' missing steps"))?
            .into_iter()
            .map(|v| {
                let tool = v.get("tool").and_then(|v| v.as_str()).map(|s| s.to_string());
                let skill = v.get("skill").and_then(|v| v.as_str()).map(|s| s.to_string());
                let args = v.get("args").cloned().unwrap_or(Value::Object(Default::default()));
                SkillStep { tool, skill, args }
            })
            .collect::<Vec<_>>();

        let description = self.skills.get_skill_metadata(name).and_then(|m| m.get("description").cloned()).unwrap_or_else(|| name.to_string());

        Ok(ExecutableSkill {
            name: name.to_string(),
            description,
            goal,
            success,
            inputs,
            steps,
        })
    }

    fn validate_inputs(&self, skill: &ExecutableSkill, inputs: &Value) -> Result<HashMap<String, Value>, String> {
        let obj = inputs.as_object().cloned().unwrap_or_default();
        let mut out = HashMap::new();
        for input in &skill.inputs {
            let val = obj
                .get(&input.name)
                .ok_or_else(|| format!("Missing input: {}", input.name))?
                .clone();
            if !matches_type(&val, &input.type_name) {
                return Err(format!("Input '{}' should be {}", input.name, input.type_name));
            }
            out.insert(input.name.clone(), val);
        }
        Ok(out)
    }
}

fn matches_type(val: &Value, t: &str) -> bool {
    match t {
        "string" => val.is_string(),
        "integer" => val.as_i64().is_some(),
        "number" => val.as_f64().is_some(),
        "boolean" => val.is_boolean(),
        "array" => val.is_array(),
        "object" => val.is_object(),
        _ => true,
    }
}

fn value_to_string(val: &Value) -> String {
    match val {
        Value::String(s) => s.clone(),
        Value::Null => "".to_string(),
        _ => val.to_string(),
    }
}

fn render_value(val: &Value, vars: &HashMap<String, String>) -> Value {
    match val {
        Value::String(s) => Value::String(render_string(s, vars)),
        Value::Array(arr) => Value::Array(arr.iter().map(|v| render_value(v, vars)).collect()),
        Value::Object(obj) => {
            let mut out = serde_json::Map::new();
            for (k, v) in obj {
                out.insert(k.clone(), render_value(v, vars));
            }
            Value::Object(out)
        }
        _ => val.clone(),
    }
}

fn render_string(input: &str, vars: &HashMap<String, String>) -> String {
    let mut out = input.to_string();
    let re = regex::Regex::new(r"\{\{([^}]+)\}\}").unwrap();
    let caps = re.captures_iter(input).collect::<Vec<_>>();
    for cap in caps {
        let key = cap.get(1).map(|m| m.as_str().trim()).unwrap_or("");
        if let Some(val) = vars.get(key) {
            out = out.replace(&format!("{{{{{key}}}}}"), val);
        }
    }
    out
}
