use crate::utils::helpers::{safe_filename, sessions_dir};
use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::path::PathBuf;
use tracing::warn;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub key: String,
    pub messages: Vec<HashMap<String, Value>>,
    pub created_at: DateTime<Local>,
    pub updated_at: DateTime<Local>,
    pub metadata: HashMap<String, Value>,
}

impl Session {
    pub fn new(key: &str) -> Self {
        let now = Local::now();
        Self {
            key: key.to_string(),
            messages: vec![],
            created_at: now,
            updated_at: now,
            metadata: HashMap::new(),
        }
    }

    pub fn add_message(&mut self, role: &str, content: &str, extra: Option<HashMap<String, Value>>) {
        let mut msg = HashMap::new();
        msg.insert("role".to_string(), Value::String(role.to_string()));
        msg.insert("content".to_string(), Value::String(content.to_string()));
        msg.insert("timestamp".to_string(), Value::String(Local::now().to_rfc3339()));
        if let Some(extra) = extra {
            for (k, v) in extra {
                msg.insert(k, v);
            }
        }
        self.messages.push(msg);
        self.updated_at = Local::now();
    }

    pub fn history(&self, max_messages: usize) -> Vec<Value> {
        let start = if self.messages.len() > max_messages {
            self.messages.len() - max_messages
        } else {
            0
        };
        self.messages[start..]
            .iter()
            .filter_map(|m| {
                let role = m.get("role")?.as_str()?.to_string();
                let content = m.get("content")?.as_str()?.to_string();
                Some(serde_json::json!({"role": role, "content": content}))
            })
            .collect()
    }

    pub fn clear(&mut self) {
        self.messages.clear();
        self.updated_at = Local::now();
    }
}

#[derive(Clone)]
pub struct SessionManager {
    sessions_dir: PathBuf,
    cache: std::sync::Arc<std::sync::Mutex<HashMap<String, Session>>>,
}

impl SessionManager {
    pub fn new() -> Self {
        let dir = sessions_dir().unwrap_or_else(|_| PathBuf::from("./.rustclaw/sessions"));
        Self {
            sessions_dir: dir,
            cache: std::sync::Arc::new(std::sync::Mutex::new(HashMap::new())),
        }
    }

    fn session_path(&self, key: &str) -> PathBuf {
        let safe = safe_filename(&key.replace(':', "_"));
        self.sessions_dir.join(format!("{safe}.jsonl"))
    }

    pub fn get_or_create(&self, key: &str) -> Session {
        if let Ok(cache) = self.cache.lock() {
            if let Some(session) = cache.get(key) {
                return session.clone();
            }
        }
        let session = self.load(key).unwrap_or_else(|| Session::new(key));
        if let Ok(mut cache) = self.cache.lock() {
            cache.insert(key.to_string(), session.clone());
        }
        session
    }

    fn load(&self, key: &str) -> Option<Session> {
        let path = self.session_path(key);
        if !path.exists() {
            return None;
        }
        let content = std::fs::read_to_string(&path).ok()?;
        let mut messages = Vec::new();
        let mut metadata = HashMap::new();
        let mut created_at = Local::now();
        let mut updated_at = Local::now();
        for line in content.lines() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            let value: Value = match serde_json::from_str(line) {
                Ok(v) => v,
                Err(_) => continue,
            };
            if value.get("_type").and_then(|v| v.as_str()) == Some("metadata") {
                if let Some(c) = value.get("created_at").and_then(|v| v.as_str()) {
                    created_at = DateTime::parse_from_rfc3339(c).map(|dt| dt.with_timezone(&Local)).unwrap_or(created_at);
                }
                if let Some(u) = value.get("updated_at").and_then(|v| v.as_str()) {
                    updated_at = DateTime::parse_from_rfc3339(u).map(|dt| dt.with_timezone(&Local)).unwrap_or(updated_at);
                }
                if let Some(meta) = value.get("metadata").and_then(|v| v.as_object()) {
                    for (k, v) in meta {
                        metadata.insert(k.clone(), v.clone());
                    }
                }
            } else if let Some(obj) = value.as_object() {
                let mut map = HashMap::new();
                for (k, v) in obj {
                    map.insert(k.clone(), v.clone());
                }
                messages.push(map);
            }
        }
        Some(Session {
            key: key.to_string(),
            messages,
            created_at,
            updated_at,
            metadata,
        })
    }

    pub fn save(&self, session: &Session) {
        let path = self.session_path(&session.key);
        if let Some(parent) = path.parent() {
            if let Err(e) = std::fs::create_dir_all(parent) {
                warn!("Failed to create session directory: {}", e);
                return;
            }
        }
        let mut lines = Vec::new();
        let meta = serde_json::json!({
            "_type": "metadata",
            "created_at": session.created_at.to_rfc3339(),
            "updated_at": session.updated_at.to_rfc3339(),
            "metadata": session.metadata,
        });
        lines.push(meta.to_string());
        for msg in &session.messages {
            lines.push(serde_json::to_string(msg).unwrap_or_else(|_| "{}".to_string()));
        }
        if let Err(e) = std::fs::write(&path, lines.join("\n")) {
            warn!("Failed to write session: {}", e);
        }
        if let Ok(mut cache) = self.cache.lock() {
            cache.insert(session.key.clone(), session.clone());
        }
    }

    pub fn delete(&self, key: &str) -> bool {
        if let Ok(mut cache) = self.cache.lock() {
            cache.remove(key);
        }
        let path = self.session_path(key);
        if path.exists() {
            std::fs::remove_file(path).is_ok()
        } else {
            false
        }
    }

    pub fn list_sessions(&self) -> Vec<HashMap<String, Value>> {
        let mut sessions = Vec::new();
        if let Ok(entries) = std::fs::read_dir(&self.sessions_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().and_then(|e| e.to_str()) != Some("jsonl") {
                    continue;
                }
                if let Ok(content) = std::fs::read_to_string(&path) {
                    if let Some(line) = content.lines().next() {
                        if let Ok(value) = serde_json::from_str::<Value>(line) {
                            if value.get("_type").and_then(|v| v.as_str()) == Some("metadata") {
                                let mut map = HashMap::new();
                                map.insert("key".to_string(), Value::String(path.file_stem().unwrap_or_default().to_string_lossy().replace('_', ":")));
                                if let Some(created) = value.get("created_at") {
                                    map.insert("created_at".to_string(), created.clone());
                                }
                                if let Some(updated) = value.get("updated_at") {
                                    map.insert("updated_at".to_string(), updated.clone());
                                }
                                map.insert("path".to_string(), Value::String(path.display().to_string()));
                                sessions.push(map);
                            }
                        }
                    }
                }
            }
        }
        sessions
    }
}
