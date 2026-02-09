use crate::agent::tools::base::Tool;
use async_trait::async_trait;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

fn resolve_path(path: &str, allowed_dir: Option<&Path>) -> Result<PathBuf, String> {
    let p = shellexpand::tilde(path).to_string();
    let raw = PathBuf::from(p);
    let resolved = if raw.exists() {
        raw.canonicalize().map_err(|e| format!("{e}"))?
    } else {
        let parent = raw.parent().unwrap_or_else(|| Path::new("."));
        let parent = parent.canonicalize().map_err(|e| format!("{e}"))?;
        parent.join(raw.file_name().unwrap_or_default())
    };
    if let Some(allowed) = allowed_dir {
        let allowed = allowed.canonicalize().map_err(|e| format!("{e}"))?;
        if !resolved.starts_with(&allowed) {
            return Err(format!("Path {path} is outside allowed directory {allowed:?}"));
        }
    }
    Ok(resolved)
}

pub struct ReadFileTool {
    allowed_dir: Option<PathBuf>,
}

impl ReadFileTool {
    pub fn new(allowed_dir: Option<PathBuf>) -> Self {
        Self { allowed_dir }
    }
}

#[async_trait]
impl Tool for ReadFileTool {
    fn name(&self) -> &str {
        "read_file"
    }

    fn description(&self) -> &str {
        "Read the contents of a file at the given path."
    }

    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "path": {"type": "string", "description": "The file path to read"}
            },
            "required": ["path"]
        })
    }

    async fn execute(&self, params: Value) -> String {
        let path = params.get("path").and_then(|v| v.as_str()).unwrap_or("");
        let allowed = self.allowed_dir.as_deref();
        match resolve_path(path, allowed) {
            Ok(file_path) => {
                if !file_path.exists() {
                    return format!("Error: File not found: {path}");
                }
                if !file_path.is_file() {
                    return format!("Error: Not a file: {path}");
                }
                std::fs::read_to_string(&file_path).unwrap_or_else(|e| format!("Error reading file: {e}"))
            }
            Err(e) => format!("Error: {e}"),
        }
    }
}

pub struct WriteFileTool {
    allowed_dir: Option<PathBuf>,
}

impl WriteFileTool {
    pub fn new(allowed_dir: Option<PathBuf>) -> Self {
        Self { allowed_dir }
    }
}

#[async_trait]
impl Tool for WriteFileTool {
    fn name(&self) -> &str {
        "write_file"
    }

    fn description(&self) -> &str {
        "Write content to a file at the given path. Creates parent directories if needed."
    }

    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "path": {"type": "string", "description": "The file path to write to"},
                "content": {"type": "string", "description": "The content to write"}
            },
            "required": ["path", "content"]
        })
    }

    async fn execute(&self, params: Value) -> String {
        let path = params.get("path").and_then(|v| v.as_str()).unwrap_or("");
        let content = params.get("content").and_then(|v| v.as_str()).unwrap_or("");
        let allowed = self.allowed_dir.as_deref();
        match resolve_path(path, allowed) {
            Ok(file_path) => {
                if let Some(parent) = file_path.parent() {
                    if let Err(e) = std::fs::create_dir_all(parent) {
                        return format!("Error writing file: {e}");
                    }
                }
                match std::fs::write(&file_path, content) {
                    Ok(_) => format!("Successfully wrote {} bytes to {path}", content.len()),
                    Err(e) => format!("Error writing file: {e}"),
                }
            }
            Err(e) => format!("Error: {e}"),
        }
    }
}

pub struct EditFileTool {
    allowed_dir: Option<PathBuf>,
}

impl EditFileTool {
    pub fn new(allowed_dir: Option<PathBuf>) -> Self {
        Self { allowed_dir }
    }
}

#[async_trait]
impl Tool for EditFileTool {
    fn name(&self) -> &str {
        "edit_file"
    }

    fn description(&self) -> &str {
        "Edit a file by replacing old_text with new_text. The old_text must exist exactly in the file."
    }

    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "path": {"type": "string", "description": "The file path to edit"},
                "old_text": {"type": "string", "description": "The exact text to find and replace"},
                "new_text": {"type": "string", "description": "The text to replace with"}
            },
            "required": ["path", "old_text", "new_text"]
        })
    }

    async fn execute(&self, params: Value) -> String {
        let path = params.get("path").and_then(|v| v.as_str()).unwrap_or("");
        let old_text = params.get("old_text").and_then(|v| v.as_str()).unwrap_or("");
        let new_text = params.get("new_text").and_then(|v| v.as_str()).unwrap_or("");
        let allowed = self.allowed_dir.as_deref();
        match resolve_path(path, allowed) {
            Ok(file_path) => {
                if !file_path.exists() {
                    return format!("Error: File not found: {path}");
                }
                let content = match std::fs::read_to_string(&file_path) {
                    Ok(c) => c,
                    Err(e) => return format!("Error editing file: {e}"),
                };
                if !content.contains(old_text) {
                    return "Error: old_text not found in file. Make sure it matches exactly.".to_string();
                }
                let count = content.matches(old_text).count();
                if count > 1 {
                    return format!("Warning: old_text appears {count} times. Please provide more context to make it unique.");
                }
                let new_content = content.replacen(old_text, new_text, 1);
                if let Err(e) = std::fs::write(&file_path, new_content) {
                    return format!("Error editing file: {e}");
                }
                format!("Successfully edited {path}")
            }
            Err(e) => format!("Error: {e}"),
        }
    }
}

pub struct ListDirTool {
    allowed_dir: Option<PathBuf>,
}

impl ListDirTool {
    pub fn new(allowed_dir: Option<PathBuf>) -> Self {
        Self { allowed_dir }
    }
}

#[async_trait]
impl Tool for ListDirTool {
    fn name(&self) -> &str {
        "list_dir"
    }

    fn description(&self) -> &str {
        "List the contents of a directory."
    }

    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "path": {"type": "string", "description": "The directory path to list"}
            },
            "required": ["path"]
        })
    }

    async fn execute(&self, params: Value) -> String {
        let path = params.get("path").and_then(|v| v.as_str()).unwrap_or("");
        let allowed = self.allowed_dir.as_deref();
        match resolve_path(path, allowed) {
            Ok(dir_path) => {
                if !dir_path.exists() {
                    return format!("Error: Directory not found: {path}");
                }
                if !dir_path.is_dir() {
                    return format!("Error: Not a directory: {path}");
                }
                let mut items = Vec::new();
                let entries = match std::fs::read_dir(&dir_path) {
                    Ok(e) => e,
                    Err(e) => return format!("Error listing directory: {e}"),
                };
                for entry in entries.flatten() {
                    let p = entry.path();
                    let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
                    let prefix = if p.is_dir() { "📁 " } else { "📄 " };
                    items.push(format!("{prefix}{name}"));
                }
                items.sort();
                if items.is_empty() {
                    format!("Directory {path} is empty")
                } else {
                    items.join("\n")
                }
            }
            Err(e) => format!("Error: {e}"),
        }
    }
}
