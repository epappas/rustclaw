use crate::agent::tools::base::Tool;
use async_trait::async_trait;
use regex::Regex;
use serde_json::{json, Value};
use std::path::PathBuf;
use tokio::process::Command;
use tokio::time::{timeout, Duration};

pub struct ExecTool {
    timeout_s: u64,
    working_dir: Option<PathBuf>,
    deny_patterns: Vec<Regex>,
    allow_patterns: Vec<Regex>,
    restrict_to_workspace: bool,
}

impl ExecTool {
    pub fn new(
        timeout_s: u64,
        working_dir: Option<PathBuf>,
        deny_patterns: Option<Vec<String>>,
        allow_patterns: Option<Vec<String>>,
        restrict_to_workspace: bool,
    ) -> Self {
        let deny_patterns = deny_patterns.unwrap_or_else(|| {
            vec![
                r"\brm\s+-[rf]{1,2}\b".to_string(),
                r"\bdel\s+/[fq]\b".to_string(),
                r"\brmdir\s+/s\b".to_string(),
                r"\b(format|mkfs|diskpart)\b".to_string(),
                r"\bdd\s+if=".to_string(),
                r">\s*/dev/sd".to_string(),
                r"\b(shutdown|reboot|poweroff)\b".to_string(),
                r":\(\)\s*\{.*\};\s*:".to_string(),
            ]
        });
        let deny_patterns = deny_patterns
            .into_iter()
            .filter_map(|p| Regex::new(&p).ok())
            .collect();
        let allow_patterns = allow_patterns
            .unwrap_or_default()
            .into_iter()
            .filter_map(|p| Regex::new(&p).ok())
            .collect();
        Self {
            timeout_s,
            working_dir,
            deny_patterns,
            allow_patterns,
            restrict_to_workspace,
        }
    }

    fn guard_command(&self, command: &str, cwd: &PathBuf) -> Option<String> {
        let lower = command.to_lowercase();
        for pattern in &self.deny_patterns {
            if pattern.is_match(&lower) {
                return Some("Error: Command blocked by safety guard (dangerous pattern detected)".to_string());
            }
        }
        if !self.allow_patterns.is_empty() {
            if !self.allow_patterns.iter().any(|p| p.is_match(&lower)) {
                return Some("Error: Command blocked by safety guard (not in allowlist)".to_string());
            }
        }
        if self.restrict_to_workspace {
            if lower.contains("../") || lower.contains("..\\") {
                return Some("Error: Command blocked by safety guard (path traversal detected)".to_string());
            }
            let cwd = cwd.canonicalize().unwrap_or_else(|_| cwd.clone());
            let mut paths = Vec::new();
            let win_re = Regex::new(r#"[A-Za-z]:\\[^\"']+"#).unwrap();
            let posix_re = Regex::new(r#"/[^\s\"']+"#).unwrap();
            for m in win_re.find_iter(command) {
                paths.push(m.as_str().to_string());
            }
            for m in posix_re.find_iter(command) {
                paths.push(m.as_str().to_string());
            }
            for raw in paths {
                let p = PathBuf::from(raw);
                if let Ok(resolved) = p.canonicalize() {
                    if resolved != cwd && !resolved.starts_with(&cwd) {
                        return Some("Error: Command blocked by safety guard (path outside working dir)".to_string());
                    }
                }
            }
        }
        None
    }
}

#[async_trait]
impl Tool for ExecTool {
    fn name(&self) -> &str {
        "exec"
    }

    fn description(&self) -> &str {
        "Execute a shell command and return its output. Use with caution."
    }

    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "command": {"type": "string", "description": "The shell command to execute"},
                "working_dir": {"type": "string", "description": "Optional working directory for the command"}
            },
            "required": ["command"]
        })
    }

    async fn execute(&self, params: Value) -> String {
        let command = params.get("command").and_then(|v| v.as_str()).unwrap_or("");
        let cwd = params
            .get("working_dir")
            .and_then(|v| v.as_str())
            .map(PathBuf::from)
            .or_else(|| self.working_dir.clone())
            .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
        if let Some(err) = self.guard_command(command, &cwd) {
            return err;
        }

        let mut cmd = Command::new("sh");
        cmd.arg("-lc").arg(command).current_dir(&cwd);
        let fut = cmd.output();
        let result = timeout(Duration::from_secs(self.timeout_s), fut).await;
        let output = match result {
            Ok(Ok(out)) => out,
            Ok(Err(e)) => return format!("Error executing command: {e}"),
            Err(_) => return format!("Error: Command timed out after {} seconds", self.timeout_s),
        };

        let mut parts = Vec::new();
        if !output.stdout.is_empty() {
            parts.push(String::from_utf8_lossy(&output.stdout).to_string());
        }
        if !output.stderr.is_empty() {
            let stderr = String::from_utf8_lossy(&output.stderr).to_string();
            if !stderr.trim().is_empty() {
                parts.push(format!("STDERR:\n{stderr}"));
            }
        }
        if !output.status.success() {
            if let Some(code) = output.status.code() {
                parts.push(format!("\nExit code: {code}"));
            }
        }
        let mut result = if parts.is_empty() { "(no output)".to_string() } else { parts.join("\n") };
        let max_len = 10_000;
        if result.len() > max_len {
            let extra = result.len() - max_len;
            result.truncate(max_len);
            result.push_str(&format!("\n... (truncated, {extra} more chars)"));
        }
        result
    }
}
