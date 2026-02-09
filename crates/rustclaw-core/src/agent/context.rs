use crate::agent::memory::MemoryStore;
use crate::agent::skills::SkillsLoader;
use crate::utils::helpers::builtin_skills_dir;
use base64::engine::general_purpose;
use base64::Engine;
use chrono::Local;
use mime_guess::MimeGuess;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

pub struct ContextBuilder {
    workspace: PathBuf,
    memory: MemoryStore,
    skills: SkillsLoader,
    system_profile: Option<String>,
    plan_mode: bool,
}

impl ContextBuilder {
    pub const BOOTSTRAP_FILES: [&'static str; 5] = [
        "AGENTS.md",
        "SOUL.md",
        "USER.md",
        "TOOLS.md",
        "IDENTITY.md",
    ];

    pub fn new(workspace: &Path) -> std::io::Result<Self> {
        Self::new_with_system_profile(workspace, None)
    }

    pub fn new_with_system_profile(workspace: &Path, system_profile: Option<String>) -> std::io::Result<Self> {
        Self::new_with_options(workspace, system_profile, false)
    }

    pub fn new_with_options(
        workspace: &Path,
        system_profile: Option<String>,
        plan_mode: bool,
    ) -> std::io::Result<Self> {
        let memory = MemoryStore::new(workspace)?;
        let builtin_skills = builtin_skills_dir();
        let skills = SkillsLoader::new(workspace, builtin_skills);
        Ok(Self {
            workspace: workspace.to_path_buf(),
            memory,
            skills,
            system_profile,
            plan_mode,
        })
    }

    pub fn build_system_prompt(&self, skill_names: Option<&[String]>) -> String {
        let mut parts = Vec::new();
        if let Some(profile) = &self.system_profile {
            if !profile.trim().is_empty() {
                parts.push(profile.clone());
            }
        }
        parts.push(self.identity());
        if self.plan_mode {
            parts.push("# Plan Mode\n\nYou are in plan mode. Do not execute tools. Provide a concise plan and the exact tool calls you would run. Ask for explicit approval before execution.".to_string());
        }
        let bootstrap = self.load_bootstrap_files();
        if !bootstrap.is_empty() {
            parts.push(bootstrap);
        }
        let memory = self.memory.memory_context();
        if !memory.is_empty() {
            parts.push(format!("# Memory\n\n{memory}"));
        }
        let always_skills = self.skills.get_always_skills();
        if !always_skills.is_empty() {
            let content = self.skills.load_skills_for_context(&always_skills);
            if !content.is_empty() {
                parts.push(format!("# Active Skills\n\n{content}"));
            }
        }
        if let Some(names) = skill_names {
            let content = self.skills.load_skills_for_context(names);
            if !content.is_empty() {
                parts.push(format!("# Active Skills\n\n{content}"));
            }
        }
        let summary = self.skills.build_skills_summary();
        if !summary.is_empty() {
            parts.push(format!("# Skills\n\nThe following skills extend your capabilities. To use a skill, read its SKILL.md file using the read_file tool.\nSkills with available=\"false\" need dependencies installed first.\n\n{summary}"));
        }
        parts.join("\n\n---\n\n")
    }

    fn identity(&self) -> String {
        let now = Local::now().format("%Y-%m-%d %H:%M (%A)").to_string();
        let workspace_path = self.workspace.canonicalize().unwrap_or_else(|_| self.workspace.clone());
        let runtime = format!(
            "{} {}, Rust {}",
            std::env::consts::OS,
            std::env::consts::ARCH,
            env!("CARGO_PKG_VERSION")
        );

        format!(
            "# Rustclaw\n\nYou are Rustclaw, a helpful AI assistant. You have access to tools that allow you to:\n- Read, write, and edit files\n- Execute shell commands\n- Search the web and fetch web pages\n- Send messages to users on chat channels\n- Spawn subagents for complex background tasks\n\n## Current Time\n{now}\n\n## Runtime\n{runtime}\n\n## Workspace\nYour workspace is at: {}\n- Memory files: {}/memory/MEMORY.md\n- Daily notes: {}/memory/YYYY-MM-DD.md\n- Custom skills: {}/skills/{{skill-name}}/SKILL.md\n\nIMPORTANT: When responding to direct questions or conversations, reply directly with your text response.\nOnly use the 'message' tool when you need to send a message to a specific chat channel.\nFor normal conversation, just respond with text - do not call the message tool.\n\nAlways be helpful, accurate, and concise. When using tools, explain what you're doing.\nWhen remembering something, write to {}/memory/MEMORY.md",
            workspace_path.display(),
            workspace_path.display(),
            workspace_path.display(),
            workspace_path.display(),
            workspace_path.display()
        )
    }

    fn load_bootstrap_files(&self) -> String {
        let mut parts = Vec::new();
        for filename in Self::BOOTSTRAP_FILES.iter() {
            let path = self.workspace.join(filename);
            if path.exists() {
                if let Ok(content) = std::fs::read_to_string(&path) {
                    parts.push(format!("## {filename}\n\n{content}"));
                }
            }
        }
        parts.join("\n\n")
    }

    pub fn build_messages(
        &self,
        history: Vec<Value>,
        current_message: &str,
        skill_names: Option<&[String]>,
        media: Option<&[String]>,
        channel: Option<&str>,
        chat_id: Option<&str>,
    ) -> Vec<Value> {
        let mut messages = Vec::new();
        let mut system_prompt = self.build_system_prompt(skill_names);
        if let (Some(channel), Some(chat_id)) = (channel, chat_id) {
            system_prompt.push_str(&format!("\n\n## Current Session\nChannel: {channel}\nChat ID: {chat_id}"));
        }
        messages.push(json!({"role": "system", "content": system_prompt}));
        messages.extend(history);

        let content = self.build_user_content(current_message, media);
        messages.push(json!({"role": "user", "content": content}));
        messages
    }

    fn build_user_content(&self, text: &str, media: Option<&[String]>) -> Value {
        let Some(media) = media else {
            return Value::String(text.to_string());
        };
        let mut images = Vec::new();
        for path in media {
            let p = PathBuf::from(path);
            if !p.is_file() {
                continue;
            }
            let mime: MimeGuess = mime_guess::from_path(&p);
            let Some(mime) = mime.first() else {
                continue;
            };
            if !mime.type_().as_str().starts_with("image") {
                continue;
            }
            if let Ok(bytes) = std::fs::read(&p) {
                let b64 = general_purpose::STANDARD.encode(bytes);
                images.push(json!({
                    "type": "image_url",
                    "image_url": {"url": format!("data:{};base64,{}", mime, b64)}
                }));
            }
        }
        if images.is_empty() {
            Value::String(text.to_string())
        } else {
            let mut items = images;
            items.push(json!({"type": "text", "text": text}));
            Value::Array(items)
        }
    }

    pub fn add_tool_result(&self, messages: &mut Vec<Value>, tool_call_id: &str, tool_name: &str, result: &str) {
        messages.push(json!({
            "role": "tool",
            "tool_call_id": tool_call_id,
            "name": tool_name,
            "content": result,
        }));
    }

    pub fn add_assistant_message(
        &self,
        messages: &mut Vec<Value>,
        content: Option<String>,
        tool_calls: Option<Vec<Value>>,
        reasoning_content: Option<String>,
    ) {
        let mut msg = json!({
            "role": "assistant",
            "content": content.unwrap_or_default(),
        });
        if let Some(calls) = tool_calls {
            msg["tool_calls"] = Value::Array(calls);
        }
        if let Some(reasoning) = reasoning_content {
            msg["reasoning_content"] = Value::String(reasoning);
        }
        messages.push(msg);
    }
}
