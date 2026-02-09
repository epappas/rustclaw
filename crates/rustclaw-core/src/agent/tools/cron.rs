use crate::agent::tools::base::Tool;
use crate::cron::service::CronService;
use crate::cron::types::CronSchedule;
use async_trait::async_trait;
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct CronTool {
    cron: Arc<CronService>,
    channel: Arc<Mutex<String>>,
    chat_id: Arc<Mutex<String>>,
}

impl CronTool {
    pub fn new(cron: Arc<CronService>) -> Self {
        Self {
            cron,
            channel: Arc::new(Mutex::new(String::new())),
            chat_id: Arc::new(Mutex::new(String::new())),
        }
    }

    pub fn set_context(&self, channel: &str, chat_id: &str) {
        if let Ok(mut c) = self.channel.lock() {
            *c = channel.to_string();
        }
        if let Ok(mut id) = self.chat_id.lock() {
            *id = chat_id.to_string();
        }
    }
}

#[async_trait]
impl Tool for CronTool {
    fn name(&self) -> &str {
        "cron"
    }

    fn description(&self) -> &str {
        "Schedule reminders and recurring tasks. Actions: add, list, remove."
    }

    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "action": {"type": "string", "enum": ["add", "list", "remove"], "description": "Action to perform"},
                "message": {"type": "string", "description": "Reminder message (for add)"},
                "every_seconds": {"type": "integer", "description": "Interval in seconds (for recurring tasks)"},
                "cron_expr": {"type": "string", "description": "Cron expression like '0 9 * * *'"},
                "job_id": {"type": "string", "description": "Job ID (for remove)"}
            },
            "required": ["action"]
        })
    }

    async fn execute(&self, params: Value) -> String {
        let action = params.get("action").and_then(|v| v.as_str()).unwrap_or("");
        match action {
            "add" => {
                let message = params.get("message").and_then(|v| v.as_str()).unwrap_or("");
                let every_seconds = params.get("every_seconds").and_then(|v| v.as_i64());
                let cron_expr = params.get("cron_expr").and_then(|v| v.as_str());
                self.add_job(message, every_seconds, cron_expr)
            }
            "list" => self.list_jobs(),
            "remove" => {
                let job_id = params.get("job_id").and_then(|v| v.as_str());
                self.remove_job(job_id)
            }
            _ => format!("Unknown action: {action}"),
        }
    }
}

impl CronTool {
    fn add_job(&self, message: &str, every_seconds: Option<i64>, cron_expr: Option<&str>) -> String {
        if message.is_empty() {
            return "Error: message is required for add".to_string();
        }
        let channel = self.channel.lock().map(|c| c.clone()).unwrap_or_default();
        let chat_id = self.chat_id.lock().map(|c| c.clone()).unwrap_or_default();
        if channel.is_empty() || chat_id.is_empty() {
            return "Error: no session context (channel/chat_id)".to_string();
        }

        let schedule = if let Some(every) = every_seconds {
            CronSchedule::every(every * 1000)
        } else if let Some(expr) = cron_expr {
            CronSchedule::cron(expr)
        } else {
            return "Error: either every_seconds or cron_expr is required".to_string();
        };

        let job = self.cron.add_job(
            message.chars().take(30).collect::<String>(),
            schedule,
            message.to_string(),
            true,
            Some(channel),
            Some(chat_id),
            false,
        );
        format!("Created job '{}' (id: {})", job.name, job.id)
    }

    fn list_jobs(&self) -> String {
        let jobs = self.cron.list_jobs(false);
        if jobs.is_empty() {
            return "No scheduled jobs.".to_string();
        }
        let lines: Vec<String> = jobs
            .iter()
            .map(|j| format!("- {} (id: {}, {})", j.name, j.id, j.schedule.kind))
            .collect();
        format!("Scheduled jobs:\n{}", lines.join("\n"))
    }

    fn remove_job(&self, job_id: Option<&str>) -> String {
        let Some(job_id) = job_id else {
            return "Error: job_id is required for remove".to_string();
        };
        if self.cron.remove_job(job_id) {
            format!("Removed job {job_id}")
        } else {
            format!("Job {job_id} not found")
        }
    }
}
