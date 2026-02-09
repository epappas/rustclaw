use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::process::Stdio;
use std::sync::Arc;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::{Child, Command};
use tokio::sync::Mutex;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpServerConfig {
    pub name: String,
    pub command: String,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default)]
    pub env: HashMap<String, String>,
    #[serde(default)]
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct McpConfig {
    #[serde(default)]
    pub servers: Vec<McpServerConfig>,
}

#[derive(Clone)]
pub struct McpClient {
    inner: Arc<Mutex<McpClientInner>>,
}

struct McpClientInner {
    _child: Child,
    stdin: tokio::process::ChildStdin,
    stdout: BufReader<tokio::process::ChildStdout>,
    next_id: u64,
}

#[derive(Debug, Clone)]
pub struct McpToolSpec {
    pub name: String,
    pub description: Option<String>,
    pub input_schema: Value,
}

impl McpClient {
    pub async fn connect(cfg: &McpServerConfig) -> Result<Self, String> {
        let mut cmd = Command::new(&cfg.command);
        cmd.args(&cfg.args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit());
        for (k, v) in &cfg.env {
            cmd.env(k, v);
        }

        let mut child = cmd.spawn().map_err(|e| format!("Failed to start MCP server {}: {e}", cfg.name))?;
        let stdin = child.stdin.take().ok_or_else(|| "Failed to open MCP stdin".to_string())?;
        let stdout = child.stdout.take().ok_or_else(|| "Failed to open MCP stdout".to_string())?;
        let mut inner = McpClientInner {
            _child: child,
            stdin,
            stdout: BufReader::new(stdout),
            next_id: 1,
        };

        let init = json!({
            "jsonrpc": "2.0",
            "id": inner.next_id,
            "method": "initialize",
            "params": {
                "protocolVersion": "2024-11-05",
                "capabilities": {"tools": {"listChanged": true}},
                "clientInfo": {"name": "rustclaw", "version": env!("CARGO_PKG_VERSION")}
            }
        });
        inner.next_id += 1;
        send_request(&mut inner, init).await?;
        let _ = read_response(&mut inner).await?;

        Ok(Self { inner: Arc::new(Mutex::new(inner)) })
    }

    pub async fn list_tools(&self) -> Result<Vec<McpToolSpec>, String> {
        let mut tools = Vec::new();
        let mut cursor: Option<String> = None;
        loop {
            let mut inner = self.inner.lock().await;
            let req = json!({
                "jsonrpc": "2.0",
                "id": inner.next_id,
                "method": "tools/list",
                "params": cursor.as_ref().map(|c| json!({"cursor": c}))
            });
            inner.next_id += 1;
            send_request(&mut inner, req).await?;
            let resp = read_response(&mut inner).await?;
            let result = resp.get("result").cloned().unwrap_or(Value::Null);
            if let Some(arr) = result.get("tools").and_then(|v| v.as_array()) {
                for t in arr {
                    let name = t.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
                    if name.is_empty() {
                        continue;
                    }
                    let description = t.get("description").and_then(|v| v.as_str()).map(|s| s.to_string());
                    let input_schema = t.get("inputSchema").cloned().unwrap_or_else(|| json!({"type":"object"}));
                    tools.push(McpToolSpec { name, description, input_schema });
                }
            }
            cursor = result.get("nextCursor").and_then(|v| v.as_str()).map(|s| s.to_string());
            if cursor.is_none() {
                break;
            }
        }
        Ok(tools)
    }

    pub async fn call_tool(&self, name: &str, args: Value) -> Result<String, String> {
        let mut inner = self.inner.lock().await;
        let req = json!({
            "jsonrpc": "2.0",
            "id": inner.next_id,
            "method": "tools/call",
            "params": {"name": name, "arguments": args}
        });
        inner.next_id += 1;
        send_request(&mut inner, req).await?;
        let resp = read_response(&mut inner).await?;
        let result = resp.get("result").cloned().unwrap_or(Value::Null);
        let is_error = result.get("isError").and_then(|v| v.as_bool()).unwrap_or(false);
        let content = result.get("content").and_then(|v| v.as_array()).cloned().unwrap_or_default();
        let mut parts = Vec::new();
        for item in content {
            if item.get("type").and_then(|v| v.as_str()) == Some("text") {
                if let Some(text) = item.get("text").and_then(|v| v.as_str()) {
                    parts.push(text.to_string());
                }
            } else if let Some(text) = item.get("text").and_then(|v| v.as_str()) {
                parts.push(text.to_string());
            }
        }
        let out = parts.join("\n");
        if is_error {
            return Err(out);
        }
        Ok(out)
    }
}

async fn send_request(inner: &mut McpClientInner, value: Value) -> Result<(), String> {
    let line = serde_json::to_string(&value).map_err(|e| e.to_string())?;
    inner.stdin.write_all(line.as_bytes()).await.map_err(|e| e.to_string())?;
    inner.stdin.write_all(b"\n").await.map_err(|e| e.to_string())?;
    inner.stdin.flush().await.map_err(|e| e.to_string())?;
    Ok(())
}

async fn read_response(inner: &mut McpClientInner) -> Result<Value, String> {
    let mut line = String::new();
    let n = inner.stdout.read_line(&mut line).await.map_err(|e| e.to_string())?;
    if n == 0 {
        return Err("MCP server closed connection".to_string());
    }
    let value: Value = serde_json::from_str(line.trim()).map_err(|e| e.to_string())?;
    Ok(value)
}
