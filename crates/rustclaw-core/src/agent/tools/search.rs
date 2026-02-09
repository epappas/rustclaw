use crate::agent::tools::base::Tool;
use async_trait::async_trait;
use regex::Regex;
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

pub struct WorkspaceSearchTool {
    root: PathBuf,
}

impl WorkspaceSearchTool {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }
}

#[async_trait]
impl Tool for WorkspaceSearchTool {
    fn name(&self) -> &str {
        "workspace_search"
    }

    fn description(&self) -> &str {
        "Search files in the workspace with a regex pattern."
    }

    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "pattern": {"type": "string"},
                "maxResults": {"type": "integer", "minimum": 1},
                "fileExtensions": {"type": "array", "items": {"type": "string"}}
            },
            "required": ["pattern"]
        })
    }

    async fn execute(&self, params: Value) -> String {
        let pattern = params.get("pattern").and_then(|v| v.as_str()).unwrap_or("");
        if pattern.is_empty() {
            return "Error: missing pattern".to_string();
        }
        let max_results = params.get("maxResults").and_then(|v| v.as_u64()).unwrap_or(50) as usize;
        let exts = params
            .get("fileExtensions")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .filter_map(|v| v.as_str().map(|s| s.to_string()))
            .collect::<Vec<_>>();

        let re = match Regex::new(pattern) {
            Ok(r) => r,
            Err(e) => return format!("Error: invalid regex: {e}"),
        };

        let mut results = Vec::new();
        for entry in WalkDir::new(&self.root).into_iter().filter_map(|e| e.ok()) {
            if results.len() >= max_results {
                break;
            }
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            if !exts.is_empty() && !has_extension(path, &exts) {
                continue;
            }
            let content = match fs::read_to_string(path) {
                Ok(c) => c,
                Err(_) => continue,
            };
            for (idx, line) in content.lines().enumerate() {
                if re.is_match(line) {
                    results.push(json!({
                        "path": path.display().to_string(),
                        "line": idx + 1,
                        "text": line
                    }));
                    if results.len() >= max_results {
                        break;
                    }
                }
            }
        }

        json!(results).to_string()
    }
}

fn has_extension(path: &Path, exts: &[String]) -> bool {
    match path.extension().and_then(|e| e.to_str()) {
        Some(ext) => exts.iter().any(|e| e == ext),
        None => false,
    }
}
