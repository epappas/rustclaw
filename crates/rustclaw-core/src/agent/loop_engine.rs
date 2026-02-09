use crate::agent::context::ContextBuilder;
use crate::agent::subagent::SubagentManager;
use crate::agent::tools::cron::CronTool;
use crate::agent::tools::filesystem::{EditFileTool, ListDirTool, ReadFileTool, WriteFileTool};
use crate::agent::tools::extra::{
    AnsibleTool, BashTool, DockerComposeTool, DockerTool, GrpcTool, MarkdownParseTool,
    MarkdownWriterTool, NmapTool, PipTool, PythonTool, SystemdTool, TcpTool, UdpTool, UvTool,
};
use crate::agent::tools::http::HttpRequestTool;
use crate::agent::tools::json::JsonQueryTool;
use crate::agent::tools::memory::{
    MemoryAppendTool, MemoryFactsAppendTool, MemoryFactsReadTool, MemoryPoliciesAppendTool,
    MemoryPoliciesReadTool, MemoryReadTool, MemorySoulAppendTool, MemorySoulReadTool,
};
use crate::agent::tools::message::MessageTool;
use crate::agent::tools::registry::ToolRegistry;
use crate::agent::tools::search::WorkspaceSearchTool;
use crate::agent::tools::shell::ExecTool;
use crate::agent::tools::skill::RunSkillTool;
use crate::agent::tools::spawn::SpawnTool;
use crate::agent::tools::time::TimeNowTool;
use crate::agent::tools::web::{WebFetchTool, WebSearchTool};
use crate::agent::tools::mcp::{connect_and_list, McpTool};
use crate::bus::events::{InboundMessage, OutboundMessage};
use crate::bus::queue::MessageBus;
use crate::config::schema::ExecToolConfig;
use crate::cron::service::CronService;
use crate::providers::base::LlmProvider;
use crate::session::manager::SessionManager;
use crate::utils::helpers::{builtin_skills_dir, generated_skills_dir, safe_filename};
use serde_json::json;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::time::{timeout, Duration};
use tracing::info;

pub struct AgentLoop {
    bus: MessageBus,
    provider: Arc<dyn LlmProvider>,
    workspace: PathBuf,
    model: String,
    max_iterations: usize,
    brave_api_key: Option<String>,
    exec_config: ExecToolConfig,
    restrict_to_workspace: bool,
    context: ContextBuilder,
    sessions: SessionManager,
    tools: ToolRegistry,
    message_tool: Arc<MessageTool>,
    spawn_tool: Arc<SpawnTool>,
    cron_tool: Option<Arc<CronTool>>,
    running: Arc<std::sync::Mutex<bool>>,
    plan_mode: bool,
    mcp_servers: Vec<crate::mcp::McpServerConfig>,
}

impl AgentLoop {
    pub fn new(
        bus: MessageBus,
        provider: Arc<dyn LlmProvider>,
        workspace: PathBuf,
        model: Option<String>,
        max_iterations: usize,
        brave_api_key: Option<String>,
        exec_config: ExecToolConfig,
        cron_service: Option<Arc<CronService>>,
        restrict_to_workspace: bool,
        sessions: Option<SessionManager>,
    ) -> std::io::Result<Self> {
        Self::new_with_system_profile(
            bus,
            provider,
            workspace,
            model,
            max_iterations,
            brave_api_key,
            exec_config,
            cron_service,
            restrict_to_workspace,
            sessions,
            None,
        )
    }

    pub fn new_with_system_profile(
        bus: MessageBus,
        provider: Arc<dyn LlmProvider>,
        workspace: PathBuf,
        model: Option<String>,
        max_iterations: usize,
        brave_api_key: Option<String>,
        exec_config: ExecToolConfig,
        cron_service: Option<Arc<CronService>>,
        restrict_to_workspace: bool,
        sessions: Option<SessionManager>,
        system_profile: Option<String>,
    ) -> std::io::Result<Self> {
        Self::new_with_options(
            bus,
            provider,
            workspace,
            model,
            max_iterations,
            brave_api_key,
            exec_config,
            cron_service,
            restrict_to_workspace,
            sessions,
            system_profile,
            false,
            Vec::new(),
        )
    }

    pub fn new_with_options(
        bus: MessageBus,
        provider: Arc<dyn LlmProvider>,
        workspace: PathBuf,
        model: Option<String>,
        max_iterations: usize,
        brave_api_key: Option<String>,
        exec_config: ExecToolConfig,
        cron_service: Option<Arc<CronService>>,
        restrict_to_workspace: bool,
        sessions: Option<SessionManager>,
        system_profile: Option<String>,
        plan_mode: bool,
        mcp_servers: Vec<crate::mcp::McpServerConfig>,
    ) -> std::io::Result<Self> {
        let model = model.unwrap_or_else(|| provider.default_model());
        let context = ContextBuilder::new_with_options(&workspace, system_profile, plan_mode)?;
        let sessions = sessions.unwrap_or_else(SessionManager::new);
        let subagents = Arc::new(SubagentManager::new(
            provider.clone(),
            workspace.clone(),
            bus.clone(),
            Some(model.clone()),
            brave_api_key.clone(),
            exec_config.clone(),
            restrict_to_workspace,
        ));
        let message_tool = Arc::new(MessageTool::new(None));
        let spawn_tool = Arc::new(SpawnTool::new(subagents.clone()));
        let cron_tool = cron_service.as_ref().map(|cron| Arc::new(CronTool::new(cron.clone())));
        let mut agent = Self {
            bus,
            provider,
            workspace,
            model,
            max_iterations,
            brave_api_key,
            exec_config,
            restrict_to_workspace,
            context,
            sessions,
            tools: ToolRegistry::new(),
            message_tool,
            spawn_tool,
            cron_tool,
            running: Arc::new(std::sync::Mutex::new(false)),
            plan_mode,
            mcp_servers,
        };
        agent.register_default_tools();
        if let Ok(rt) = tokio::runtime::Handle::try_current() {
            let _ = rt.block_on(agent.register_mcp_tools());
        }
        Ok(agent)
    }

    fn register_default_tools(&mut self) {
        let allowed_dir = if self.restrict_to_workspace { Some(self.workspace.clone()) } else { None };
        self.tools.register(ReadFileTool::new(allowed_dir.clone()));
        self.tools.register(WriteFileTool::new(allowed_dir.clone()));
        self.tools.register(EditFileTool::new(allowed_dir.clone()));
        self.tools.register(ListDirTool::new(allowed_dir));
        self.tools.register(ExecTool::new(
            self.exec_config.timeout,
            Some(self.workspace.clone()),
            None,
            None,
            self.restrict_to_workspace,
        ));
        self.tools.register(WebSearchTool::new(self.brave_api_key.clone(), 5));
        self.tools.register(WebFetchTool::new(50_000));
        self.tools.register(HttpRequestTool::new());
        self.tools.register(JsonQueryTool::new());
        self.tools.register(WorkspaceSearchTool::new(self.workspace.clone()));
        if let Ok(mem_read) = MemoryReadTool::new(self.workspace.clone()) {
            self.tools.register(mem_read);
        }
        if let Ok(mem_append) = MemoryAppendTool::new(self.workspace.clone()) {
            self.tools.register(mem_append);
        }
        if let Ok(facts_read) = MemoryFactsReadTool::new(self.workspace.clone()) {
            self.tools.register(facts_read);
        }
        if let Ok(facts_append) = MemoryFactsAppendTool::new(self.workspace.clone()) {
            self.tools.register(facts_append);
        }
        if let Ok(policies_read) = MemoryPoliciesReadTool::new(self.workspace.clone()) {
            self.tools.register(policies_read);
        }
        if let Ok(policies_append) = MemoryPoliciesAppendTool::new(self.workspace.clone()) {
            self.tools.register(policies_append);
        }
        if let Ok(soul_read) = MemorySoulReadTool::new(self.workspace.clone()) {
            self.tools.register(soul_read);
        }
        if let Ok(soul_append) = MemorySoulAppendTool::new(self.workspace.clone()) {
            self.tools.register(soul_append);
        }
        self.tools.register(TimeNowTool::new());
        self.tools.register(BashTool::new());
        self.tools.register(PythonTool::new());
        self.tools.register(PipTool::new());
        self.tools.register(UvTool::new());
        self.tools.register(AnsibleTool::new());
        self.tools.register(NmapTool::new());
        self.tools.register(DockerTool::new());
        self.tools.register(DockerComposeTool::new());
        self.tools.register(SystemdTool::new());
        self.tools.register(GrpcTool::new());
        self.tools.register(TcpTool::new());
        self.tools.register(UdpTool::new());
        self.tools.register(MarkdownWriterTool::new());
        self.tools.register(MarkdownParseTool::new());

        let bus = self.bus.clone();
        let message_tool = self.message_tool.clone();
        message_tool.set_send_callback(Arc::new(move |msg| {
            let bus = bus.clone();
            tokio::spawn(async move { bus.publish_outbound(msg).await })
        }));
        self.tools.register_arc(message_tool.clone());
        self.tools.register_arc(self.spawn_tool.clone());
        if let Some(cron_tool) = &self.cron_tool {
            self.tools.register_arc(cron_tool.clone());
        }

        let tools_arc = Arc::new(self.tools.clone());
        let run_skill = RunSkillTool::new(self.workspace.clone(), tools_arc, builtin_skills_dir());
        self.tools.register(run_skill);
    }

    pub async fn register_mcp_tools(&mut self) {
        let generated_dir = generated_skills_dir(&self.workspace).ok();
        for server in self.mcp_servers.clone() {
            if !server.enabled {
                continue;
            }
            if let Ok((client, specs)) = connect_and_list(&server).await {
                if let Some(dir) = &generated_dir {
                    let _ = Self::write_mcp_skill(dir, &server.name, &specs);
                }
                for spec in specs {
                    let tool = McpTool::new(client.clone(), spec);
                    self.tools.register(tool);
                }
            }
        }
    }

    fn write_mcp_skill(
        base_dir: &PathBuf,
        server_name: &str,
        specs: &[crate::mcp::McpToolSpec],
    ) -> std::io::Result<()> {
        let skill_name = format!("mcp-{}", safe_filename(server_name));
        let skill_dir = base_dir.join(&skill_name);
        std::fs::create_dir_all(&skill_dir)?;

        let tool_names: Vec<String> = specs.iter().map(|s| s.name.clone()).collect();
        let metadata = serde_json::json!({
            "mcp_server": server_name,
            "tools": tool_names,
        });
        let metadata_str = serde_json::to_string(&metadata).unwrap_or_else(|_| "{}".to_string());
        let metadata_escaped = metadata_str.replace('\\', "\\\\").replace('"', "\\\"");

        let mut content = String::new();
        content.push_str("---\n");
        content.push_str(&format!("name: {skill_name}\n"));
        content.push_str(&format!("description: \"MCP server: {server_name}\"\n"));
        content.push_str(&format!("metadata: \"{}\"\n", metadata_escaped));
        content.push_str("---\n\n");
        content.push_str(&format!("# MCP Server: {server_name}\n\n"));
        content.push_str("This skill describes the tools exposed by the MCP server. Use the tool name directly when calling tools.\n\n");
        content.push_str("## Available Tools\n\n");

        for spec in specs {
            content.push_str(&format!("### {}\n\n", spec.name));
            if let Some(desc) = &spec.description {
                if !desc.trim().is_empty() {
                    content.push_str(desc.trim());
                    content.push_str("\n\n");
                }
            }
            let schema = serde_json::to_string_pretty(&spec.input_schema).unwrap_or_else(|_| "{}".to_string());
            content.push_str("Input schema:\n\n```json\n");
            content.push_str(&schema);
            content.push_str("\n```\n\n");
        }

        std::fs::write(skill_dir.join("SKILL.md"), content)?;
        Ok(())
    }

    pub async fn run(&self) {
        if let Ok(mut running) = self.running.lock() {
            *running = true;
        }
        info!("Agent loop started");
        while self.is_running() {
            match timeout(Duration::from_secs(1), self.bus.consume_inbound()).await {
                Ok(Some(msg)) => {
                    let response = if msg.channel == "system" {
                        self.process_system_message(&msg).await
                    } else {
                        self.process_message(&msg).await
                    };
                    if let Some(out) = response {
                        self.bus.publish_outbound(out).await;
                    }
                }
                Ok(None) => continue,
                Err(_) => continue,
            }
        }
    }

    pub fn stop(&self) {
        if let Ok(mut running) = self.running.lock() {
            *running = false;
        }
        info!("Agent loop stopping");
    }

    fn is_running(&self) -> bool {
        self.running.lock().map(|r| *r).unwrap_or(false)
    }

    async fn process_message(&self, msg: &InboundMessage) -> Option<OutboundMessage> {
        let preview = if msg.content.len() > 80 { format!("{}...", &msg.content[..80]) } else { msg.content.clone() };
        info!("Processing message from {}:{}: {}", msg.channel, msg.sender_id, preview);

        let mut session = self.sessions.get_or_create(&msg.session_key());

        self.message_tool.set_context(&msg.channel, &msg.chat_id);
        self.spawn_tool.set_context(&msg.channel, &msg.chat_id);
        if let Some(ct) = &self.cron_tool {
            ct.set_context(&msg.channel, &msg.chat_id);
        }

        let mut messages = self.context.build_messages(
            session.history(50),
            &msg.content,
            None,
            if msg.media.is_empty() { None } else { Some(&msg.media) },
            Some(&msg.channel),
            Some(&msg.chat_id),
        );

        let mut iteration = 0;
        let mut final_content: Option<String> = None;
        while iteration < self.max_iterations {
            iteration += 1;
            let response = self
                .provider
                .chat(messages.clone(), Some(self.tools.get_definitions()), Some(self.model.clone()), 4096, 0.7)
                .await;

            if response.has_tool_calls() {
                if self.plan_mode {
                    return Some(self.plan_response(&response));
                }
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
                self.context.add_assistant_message(
                    &mut messages,
                    response.content.clone(),
                    Some(tool_call_dicts),
                    response.reasoning_content.clone(),
                );

                for tool_call in response.tool_calls {
                    let result = self.tools.execute(&tool_call.name, tool_call.arguments).await;
                    self.context.add_tool_result(&mut messages, &tool_call.id, &tool_call.name, &result);
                }
            } else {
                final_content = response.content;
                break;
            }
        }

        if final_content.is_none() {
            final_content = Some("I've completed processing but have no response to give.".to_string());
        }

        let content = final_content.unwrap_or_default();
        let preview = if content.len() > 120 { format!("{}...", &content[..120]) } else { content.clone() };
        info!("Response to {}:{}: {}", msg.channel, msg.sender_id, preview);

        session.add_message("user", &msg.content, None);
        session.add_message("assistant", &content, None);
        self.sessions.save(&session);

        Some(OutboundMessage {
            channel: msg.channel.clone(),
            chat_id: msg.chat_id.clone(),
            content,
            reply_to: None,
            media: vec![],
            metadata: HashMap::new(),
        })
    }

    fn plan_response(&self, response: &crate::providers::base::LlmResponse) -> OutboundMessage {
        let mut lines = Vec::new();
        lines.push("Plan mode: no tools were executed.".to_string());
        if let Some(content) = &response.content {
            if !content.trim().is_empty() {
                lines.push(content.trim().to_string());
            }
        }
        if response.has_tool_calls() {
            lines.push("\nProposed tool calls:".to_string());
            for (i, tc) in response.tool_calls.iter().enumerate() {
                lines.push(format!("{}. {} {}", i + 1, tc.name, tc.arguments));
            }
        }
        lines.push("\nReply with APPROVE to proceed (run again without --plan).".to_string());
        OutboundMessage {
            channel: "cli".to_string(),
            chat_id: "direct".to_string(),
            content: lines.join("\n"),
            reply_to: None,
            media: vec![],
            metadata: HashMap::new(),
        }
    }

    async fn process_system_message(&self, msg: &InboundMessage) -> Option<OutboundMessage> {
        info!("Processing system message from {}", msg.sender_id);
        let (origin_channel, origin_chat_id) = if let Some((c, id)) = msg.chat_id.split_once(':') {
            (c.to_string(), id.to_string())
        } else {
            ("cli".to_string(), msg.chat_id.clone())
        };

        let mut session = self.sessions.get_or_create(&format!("{}:{}", origin_channel, origin_chat_id));

        self.message_tool.set_context(&origin_channel, &origin_chat_id);
        self.spawn_tool.set_context(&origin_channel, &origin_chat_id);
        if let Some(ct) = &self.cron_tool {
            ct.set_context(&origin_channel, &origin_chat_id);
        }

        let mut messages = self.context.build_messages(
            session.history(50),
            &msg.content,
            None,
            None,
            Some(&origin_channel),
            Some(&origin_chat_id),
        );

        let mut iteration = 0;
        let mut final_content: Option<String> = None;
        while iteration < self.max_iterations {
            iteration += 1;
            let response = self
                .provider
                .chat(messages.clone(), Some(self.tools.get_definitions()), Some(self.model.clone()), 4096, 0.7)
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
                self.context.add_assistant_message(
                    &mut messages,
                    response.content.clone(),
                    Some(tool_call_dicts),
                    response.reasoning_content.clone(),
                );
                for tool_call in response.tool_calls {
                    let result = self.tools.execute(&tool_call.name, tool_call.arguments).await;
                    self.context.add_tool_result(&mut messages, &tool_call.id, &tool_call.name, &result);
                }
            } else {
                final_content = response.content;
                break;
            }
        }

        let content = final_content.unwrap_or_else(|| "Background task completed.".to_string());
        session.add_message("user", &format!("[System: {}] {}", msg.sender_id, msg.content), None);
        session.add_message("assistant", &content, None);
        self.sessions.save(&session);

        Some(OutboundMessage {
            channel: origin_channel,
            chat_id: origin_chat_id,
            content,
            reply_to: None,
            media: vec![],
            metadata: HashMap::new(),
        })
    }

    pub async fn process_direct(&self, content: &str, session_key: &str, channel: &str, chat_id: &str) -> String {
        let (chan, cid) = if let Some((c, id)) = session_key.split_once(':') {
            (c.to_string(), id.to_string())
        } else {
            (channel.to_string(), chat_id.to_string())
        };
        let msg = InboundMessage {
            channel: chan,
            sender_id: "user".to_string(),
            chat_id: cid,
            content: content.to_string(),
            timestamp: chrono::Local::now(),
            media: vec![],
            metadata: HashMap::new(),
        };
        if let Some(response) = self.process_message(&msg).await {
            response.content
        } else {
            String::new()
        }
    }
}
