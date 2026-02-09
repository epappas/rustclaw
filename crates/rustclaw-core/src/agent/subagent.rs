use crate::agent::tools::filesystem::{ListDirTool, ReadFileTool, WriteFileTool};
use crate::agent::tools::registry::ToolRegistry;
use crate::agent::tools::shell::ExecTool;
use crate::agent::tools::web::{WebFetchTool, WebSearchTool};
use crate::bus::events::InboundMessage;
use crate::bus::queue::MessageBus;
use crate::config::schema::ExecToolConfig;
use crate::providers::base::LlmProvider;
use serde_json::json;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tokio::task::JoinHandle;
use tracing::{debug, error, info};
use uuid::Uuid;

#[derive(Clone)]
pub struct SubagentManager {
    provider: Arc<dyn LlmProvider>,
    workspace: PathBuf,
    bus: MessageBus,
    model: String,
    brave_api_key: Option<String>,
    exec_config: ExecToolConfig,
    restrict_to_workspace: bool,
    running: Arc<Mutex<HashMap<String, JoinHandle<()>>>>,
}

impl SubagentManager {
    pub fn new(
        provider: Arc<dyn LlmProvider>,
        workspace: PathBuf,
        bus: MessageBus,
        model: Option<String>,
        brave_api_key: Option<String>,
        exec_config: ExecToolConfig,
        restrict_to_workspace: bool,
    ) -> Self {
        let model = model.unwrap_or_else(|| provider.default_model());
        Self {
            provider,
            workspace,
            bus,
            model,
            brave_api_key,
            exec_config,
            restrict_to_workspace,
            running: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub async fn spawn(&self, task: &str, label: Option<&str>, origin_channel: &str, origin_chat_id: &str) -> String {
        let task_id = Uuid::new_v4().to_string()[..8].to_string();
        let display_label = label
            .map(|l| l.to_string())
            .unwrap_or_else(|| {
                if task.len() > 30 {
                    format!("{}...", &task[..30])
                } else {
                    task.to_string()
                }
            });

        let origin = (origin_channel.to_string(), origin_chat_id.to_string());
        let manager = self.clone();
        let task_string = task.to_string();
        let task_id_spawn = task_id.clone();
        let label_spawn = display_label.clone();

        let handle = tokio::spawn(async move {
            manager
                .run_subagent(&task_id_spawn, &task_string, &label_spawn, origin)
                .await;
        });

        if let Ok(mut map) = self.running.lock() {
            map.insert(task_id.clone(), handle);
        }

        info!("Spawned subagent [{}]: {}", task_id, display_label);
        format!(
            "Subagent [{}] started (id: {}). I'll notify you when it completes.",
            display_label, task_id
        )
    }

    async fn run_subagent(&self, task_id: &str, task: &str, label: &str, origin: (String, String)) {
        info!("Subagent [{}] starting task: {}", task_id, label);
        let result = self.execute_task(task_id, task).await;
        match result {
            Ok(output) => {
                info!("Subagent [{}] completed successfully", task_id);
                self.announce_result(task_id, label, task, &output, origin, "ok").await;
            }
            Err(err) => {
                error!("Subagent [{}] failed: {}", task_id, err);
                self.announce_result(task_id, label, task, &format!("Error: {err}"), origin, "error").await;
            }
        }
    }

    async fn execute_task(&self, task_id: &str, task: &str) -> Result<String, String> {
        let mut tools = ToolRegistry::new();
        let allowed_dir = if self.restrict_to_workspace {
            Some(self.workspace.clone())
        } else {
            None
        };
        tools.register(ReadFileTool::new(allowed_dir.clone()));
        tools.register(WriteFileTool::new(allowed_dir.clone()));
        tools.register(ListDirTool::new(allowed_dir));
        tools.register(ExecTool::new(
            self.exec_config.timeout,
            Some(self.workspace.clone()),
            None,
            None,
            self.restrict_to_workspace,
        ));
        tools.register(WebSearchTool::new(self.brave_api_key.clone(), 5));
        tools.register(WebFetchTool::new(50_000));

        let system_prompt = self.build_prompt(task);
        let mut messages = vec![
            json!({"role": "system", "content": system_prompt}),
            json!({"role": "user", "content": task}),
        ];

        let mut iteration = 0;
        let max_iterations = 15;
        let mut final_result: Option<String> = None;

        while iteration < max_iterations {
            iteration += 1;
            let response = self
                .provider
                .chat(messages.clone(), Some(tools.get_definitions()), Some(self.model.clone()), 4096, 0.7)
                .await;

            if response.has_tool_calls() {
                let tool_call_dicts: Vec<_> = response
                    .tool_calls
                    .iter()
                    .map(|tc| {
                        json!({
                            "id": tc.id,
                            "type": "function",
                            "function": {
                                "name": tc.name,
                                "arguments": tc.arguments.to_string(),
                            }
                        })
                    })
                    .collect();
                messages.push(json!({
                    "role": "assistant",
                    "content": response.content.clone().unwrap_or_default(),
                    "tool_calls": tool_call_dicts,
                }));

                for tool_call in response.tool_calls {
                    debug!("Subagent [{}] executing {}", task_id, tool_call.name);
                    let result = tools.execute(&tool_call.name, tool_call.arguments).await;
                    messages.push(json!({
                        "role": "tool",
                        "tool_call_id": tool_call.id,
                        "name": tool_call.name,
                        "content": result,
                    }));
                }
            } else {
                final_result = response.content;
                break;
            }
        }

        Ok(final_result.unwrap_or_else(|| "Task completed but no final response was generated.".to_string()))
    }

    async fn announce_result(&self, task_id: &str, label: &str, task: &str, result: &str, origin: (String, String), status: &str) {
        let status_text = if status == "ok" { "completed successfully" } else { "failed" };
        let announce_content = format!(
            "[Subagent '{label}' {status_text}]\n\nTask: {task}\n\nResult:\n{result}\n\nSummarize this naturally for the user. Keep it brief (1-2 sentences). Do not mention technical details like 'subagent' or task IDs.",
        );
        let msg = InboundMessage {
            channel: "system".to_string(),
            sender_id: "subagent".to_string(),
            chat_id: format!("{}:{}", origin.0, origin.1),
            content: announce_content,
            timestamp: chrono::Local::now(),
            media: vec![],
            metadata: HashMap::new(),
        };
        self.bus.publish_inbound(msg).await;
        debug!("Subagent [{}] announced result to {}:{}", task_id, origin.0, origin.1);
    }

    fn build_prompt(&self, task: &str) -> String {
        format!(
            "# Subagent\n\nYou are a subagent spawned by the main agent to complete a specific task.\n\n## Your Task\n{task}\n\n## Rules\n1. Stay focused - complete only the assigned task, nothing else\n2. Your final response will be reported back to the main agent\n3. Do not initiate conversations or take on side tasks\n4. Be concise but informative in your findings\n\n## What You Can Do\n- Read and write files in the workspace\n- Execute shell commands\n- Search the web and fetch web pages\n- Complete the task thoroughly\n\n## What You Cannot Do\n- Send messages directly to users (no message tool available)\n- Spawn other subagents\n- Access the main agent's conversation history\n\n## Workspace\nYour workspace is at: {}\n\nWhen you have completed the task, provide a clear summary of your findings or actions.",
            self.workspace.display()
        )
    }

    pub fn running_count(&self) -> usize {
        self.running.lock().map(|m| m.len()).unwrap_or(0)
    }
}
