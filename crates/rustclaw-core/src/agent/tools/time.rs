use crate::agent::tools::base::Tool;
use async_trait::async_trait;
use chrono::Local;
use serde_json::{json, Value};

pub struct TimeNowTool;

impl TimeNowTool {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl Tool for TimeNowTool {
    fn name(&self) -> &str {
        "time_now"
    }

    fn description(&self) -> &str {
        "Return the current local time in RFC3339 format."
    }

    fn parameters(&self) -> Value {
        json!({"type": "object", "properties": {}})
    }

    async fn execute(&self, _params: Value) -> String {
        Local::now().to_rfc3339()
    }
}
