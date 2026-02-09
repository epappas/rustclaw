use crate::agent::tools::base::Tool;
use async_trait::async_trait;
use pulldown_cmark::{Event, Parser, Tag, TagEnd};
use serde_json::{json, Value};
use std::process::Stdio;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpStream, UdpSocket};
use tokio::process::Command;
use tokio::time::{timeout, Duration};

fn missing_bin(bin: &str) -> String {
    format!("Error: required binary '{bin}' not found")
}

async fn run_cmd(cmd: &str, args: &[String]) -> String {
    if which::which(cmd).is_err() {
        return missing_bin(cmd);
    }
    let output = Command::new(cmd)
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await;
    match output {
        Ok(out) => {
            let mut text = String::new();
            text.push_str(&String::from_utf8_lossy(&out.stdout));
            if !out.stderr.is_empty() {
                if !text.is_empty() {
                    text.push('\n');
                }
                text.push_str(&String::from_utf8_lossy(&out.stderr));
            }
            text.trim().to_string()
        }
        Err(e) => format!("Error: {e}"),
    }
}

pub struct BashTool;

impl BashTool {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl Tool for BashTool {
    fn name(&self) -> &str {
        "bash"
    }

    fn description(&self) -> &str {
        "Run a bash command via bash -lc."
    }

    fn parameters(&self) -> Value {
        json!({"type":"object","properties":{"command":{"type":"string"}},"required":["command"]})
    }

    async fn execute(&self, params: Value) -> String {
        let command = params.get("command").and_then(|v| v.as_str()).unwrap_or("");
        if command.is_empty() {
            return "Error: missing command".to_string();
        }
        run_cmd("bash", &["-lc".to_string(), command.to_string()]).await
    }
}

pub struct PythonTool;

impl PythonTool {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl Tool for PythonTool {
    fn name(&self) -> &str {
        "python"
    }

    fn description(&self) -> &str {
        "Run Python code with python -c."
    }

    fn parameters(&self) -> Value {
        json!({
            "type":"object",
            "properties":{
                "code":{"type":"string"},
                "args":{"type":"array","items":{"type":"string"}}
            },
            "required":["code"]
        })
    }

    async fn execute(&self, params: Value) -> String {
        let code = params.get("code").and_then(|v| v.as_str()).unwrap_or("");
        if code.is_empty() {
            return "Error: missing code".to_string();
        }
        let mut args = vec!["-c".to_string(), code.to_string()];
        if let Some(arr) = params.get("args").and_then(|v| v.as_array()) {
            for v in arr {
                if let Some(s) = v.as_str() {
                    args.push(s.to_string());
                }
            }
        }
        run_cmd("python", &args).await
    }
}

pub struct PipTool;

impl PipTool {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl Tool for PipTool {
    fn name(&self) -> &str {
        "pip"
    }

    fn description(&self) -> &str {
        "Run pip via python -m pip."
    }

    fn parameters(&self) -> Value {
        json!({"type":"object","properties":{"args":{"type":"array","items":{"type":"string"}}},"required":["args"]})
    }

    async fn execute(&self, params: Value) -> String {
        let mut args = vec!["-m".to_string(), "pip".to_string()];
        if let Some(arr) = params.get("args").and_then(|v| v.as_array()) {
            for v in arr {
                if let Some(s) = v.as_str() {
                    args.push(s.to_string());
                }
            }
        }
        run_cmd("python", &args).await
    }
}

pub struct UvTool;

impl UvTool {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl Tool for UvTool {
    fn name(&self) -> &str {
        "uv"
    }

    fn description(&self) -> &str {
        "Run uv with arguments."
    }

    fn parameters(&self) -> Value {
        json!({"type":"object","properties":{"args":{"type":"array","items":{"type":"string"}}},"required":["args"]})
    }

    async fn execute(&self, params: Value) -> String {
        let mut args = Vec::new();
        if let Some(arr) = params.get("args").and_then(|v| v.as_array()) {
            for v in arr {
                if let Some(s) = v.as_str() {
                    args.push(s.to_string());
                }
            }
        }
        run_cmd("uv", &args).await
    }
}

pub struct AnsibleTool;

impl AnsibleTool {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl Tool for AnsibleTool {
    fn name(&self) -> &str {
        "ansible"
    }

    fn description(&self) -> &str {
        "Run ansible with arguments."
    }

    fn parameters(&self) -> Value {
        json!({"type":"object","properties":{"args":{"type":"array","items":{"type":"string"}}},"required":["args"]})
    }

    async fn execute(&self, params: Value) -> String {
        let mut args = Vec::new();
        if let Some(arr) = params.get("args").and_then(|v| v.as_array()) {
            for v in arr {
                if let Some(s) = v.as_str() {
                    args.push(s.to_string());
                }
            }
        }
        run_cmd("ansible", &args).await
    }
}

pub struct NmapTool;

impl NmapTool {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl Tool for NmapTool {
    fn name(&self) -> &str {
        "nmap"
    }

    fn description(&self) -> &str {
        "Run nmap with arguments."
    }

    fn parameters(&self) -> Value {
        json!({"type":"object","properties":{"args":{"type":"array","items":{"type":"string"}}},"required":["args"]})
    }

    async fn execute(&self, params: Value) -> String {
        let mut args = Vec::new();
        if let Some(arr) = params.get("args").and_then(|v| v.as_array()) {
            for v in arr {
                if let Some(s) = v.as_str() {
                    args.push(s.to_string());
                }
            }
        }
        run_cmd("nmap", &args).await
    }
}

pub struct DockerTool;

impl DockerTool {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl Tool for DockerTool {
    fn name(&self) -> &str {
        "docker"
    }

    fn description(&self) -> &str {
        "Run docker with arguments."
    }

    fn parameters(&self) -> Value {
        json!({"type":"object","properties":{"args":{"type":"array","items":{"type":"string"}}},"required":["args"]})
    }

    async fn execute(&self, params: Value) -> String {
        let mut args = Vec::new();
        if let Some(arr) = params.get("args").and_then(|v| v.as_array()) {
            for v in arr {
                if let Some(s) = v.as_str() {
                    args.push(s.to_string());
                }
            }
        }
        run_cmd("docker", &args).await
    }
}

pub struct DockerComposeTool;

impl DockerComposeTool {
    pub fn new() -> Self {
        Self
    }
}

async fn detect_compose_command() -> Result<(String, Vec<String>), String> {
    if which::which("docker-compose").is_ok() {
        return Ok(("docker-compose".to_string(), Vec::new()));
    }
    if which::which("docker").is_err() {
        return Err(missing_bin("docker"));
    }
    let check = Command::new("docker")
        .args(["compose", "version"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .await;
    match check {
        Ok(status) if status.success() => Ok(("docker".to_string(), vec!["compose".to_string()])),
        _ => Err("Error: docker compose is not available".to_string()),
    }
}

#[async_trait]
impl Tool for DockerComposeTool {
    fn name(&self) -> &str {
        "docker_compose"
    }

    fn description(&self) -> &str {
        "Run docker compose (auto-detect docker compose vs docker-compose)."
    }

    fn parameters(&self) -> Value {
        json!({"type":"object","properties":{"args":{"type":"array","items":{"type":"string"}}},"required":["args"]})
    }

    async fn execute(&self, params: Value) -> String {
        let mut args = Vec::new();
        if let Some(arr) = params.get("args").and_then(|v| v.as_array()) {
            for v in arr {
                if let Some(s) = v.as_str() {
                    args.push(s.to_string());
                }
            }
        }
        let (cmd, prefix) = match detect_compose_command().await {
            Ok(v) => v,
            Err(e) => return e,
        };
        let mut full_args = prefix;
        full_args.extend(args);
        run_cmd(&cmd, &full_args).await
    }
}

pub struct SystemdTool;

impl SystemdTool {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl Tool for SystemdTool {
    fn name(&self) -> &str {
        "systemd"
    }

    fn description(&self) -> &str {
        "Run systemctl for a unit."
    }

    fn parameters(&self) -> Value {
        json!({
            "type":"object",
            "properties":{
                "action":{"type":"string","enum":["status","start","stop","restart","enable","disable"]},
                "unit":{"type":"string"}
            },
            "required":["action","unit"]
        })
    }

    async fn execute(&self, params: Value) -> String {
        let action = params.get("action").and_then(|v| v.as_str()).unwrap_or("");
        let unit = params.get("unit").and_then(|v| v.as_str()).unwrap_or("");
        if action.is_empty() || unit.is_empty() {
            return "Error: missing action or unit".to_string();
        }
        run_cmd("systemctl", &[action.to_string(), unit.to_string()]).await
    }
}

pub struct GrpcTool;

impl GrpcTool {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl Tool for GrpcTool {
    fn name(&self) -> &str {
        "grpc"
    }

    fn description(&self) -> &str {
        "Call a gRPC endpoint using grpcurl."
    }

    fn parameters(&self) -> Value {
        json!({
            "type":"object",
            "properties":{
                "target":{"type":"string"},
                "method":{"type":"string"},
                "data":{"type":"string"},
                "headers":{"type":"array","items":{"type":"string"}},
                "plaintext":{"type":"boolean"}
            },
            "required":["target","method"]
        })
    }

    async fn execute(&self, params: Value) -> String {
        let target = params.get("target").and_then(|v| v.as_str()).unwrap_or("");
        let method = params.get("method").and_then(|v| v.as_str()).unwrap_or("");
        if target.is_empty() || method.is_empty() {
            return "Error: missing target or method".to_string();
        }
        if which::which("grpcurl").is_err() {
            return missing_bin("grpcurl");
        }
        let mut args = Vec::new();
        if params.get("plaintext").and_then(|v| v.as_bool()).unwrap_or(true) {
            args.push("-plaintext".to_string());
        }
        if let Some(headers) = params.get("headers").and_then(|v| v.as_array()) {
            for h in headers {
                if let Some(s) = h.as_str() {
                    args.push("-H".to_string());
                    args.push(s.to_string());
                }
            }
        }
        if let Some(data) = params.get("data").and_then(|v| v.as_str()) {
            args.push("-d".to_string());
            args.push(data.to_string());
        }
        args.push(target.to_string());
        args.push(method.to_string());
        run_cmd("grpcurl", &args).await
    }
}

pub struct TcpTool;

impl TcpTool {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl Tool for TcpTool {
    fn name(&self) -> &str {
        "tcp"
    }

    fn description(&self) -> &str {
        "Send a TCP message and read a response."
    }

    fn parameters(&self) -> Value {
        json!({
            "type":"object",
            "properties":{
                "host":{"type":"string"},
                "port":{"type":"integer"},
                "message":{"type":"string"},
                "timeoutSeconds":{"type":"integer","minimum":1}
            },
            "required":["host","port","message"]
        })
    }

    async fn execute(&self, params: Value) -> String {
        let host = params.get("host").and_then(|v| v.as_str()).unwrap_or("");
        let port = params.get("port").and_then(|v| v.as_u64()).unwrap_or(0) as u16;
        let message = params.get("message").and_then(|v| v.as_str()).unwrap_or("");
        let timeout_secs = params.get("timeoutSeconds").and_then(|v| v.as_u64()).unwrap_or(5);
        if host.is_empty() || port == 0 {
            return "Error: missing host or port".to_string();
        }
        let addr = format!("{host}:{port}");
        let stream = timeout(Duration::from_secs(timeout_secs), TcpStream::connect(&addr)).await;
        let mut stream = match stream {
            Ok(Ok(s)) => s,
            Ok(Err(e)) => return format!("Error: {e}"),
            Err(_) => return "Error: timeout".to_string(),
        };
        if let Err(e) = stream.write_all(message.as_bytes()).await {
            return format!("Error: {e}");
        }
        let mut buf = Vec::new();
        let read = timeout(Duration::from_secs(timeout_secs), stream.read_to_end(&mut buf)).await;
        match read {
            Ok(Ok(_)) => String::from_utf8_lossy(&buf).to_string(),
            Ok(Err(e)) => format!("Error: {e}"),
            Err(_) => "Error: timeout".to_string(),
        }
    }
}

pub struct UdpTool;

impl UdpTool {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl Tool for UdpTool {
    fn name(&self) -> &str {
        "udp"
    }

    fn description(&self) -> &str {
        "Send a UDP message and read a response."
    }

    fn parameters(&self) -> Value {
        json!({
            "type":"object",
            "properties":{
                "host":{"type":"string"},
                "port":{"type":"integer"},
                "message":{"type":"string"},
                "timeoutSeconds":{"type":"integer","minimum":1}
            },
            "required":["host","port","message"]
        })
    }

    async fn execute(&self, params: Value) -> String {
        let host = params.get("host").and_then(|v| v.as_str()).unwrap_or("");
        let port = params.get("port").and_then(|v| v.as_u64()).unwrap_or(0) as u16;
        let message = params.get("message").and_then(|v| v.as_str()).unwrap_or("");
        let timeout_secs = params.get("timeoutSeconds").and_then(|v| v.as_u64()).unwrap_or(5);
        if host.is_empty() || port == 0 {
            return "Error: missing host or port".to_string();
        }
        let bind_addr = "0.0.0.0:0";
        let socket = match UdpSocket::bind(bind_addr).await {
            Ok(s) => s,
            Err(e) => return format!("Error: {e}"),
        };
        let addr = format!("{host}:{port}");
        if let Err(e) = socket.send_to(message.as_bytes(), &addr).await {
            return format!("Error: {e}");
        }
        let mut buf = vec![0u8; 4096];
        let recv = timeout(Duration::from_secs(timeout_secs), socket.recv_from(&mut buf)).await;
        match recv {
            Ok(Ok((n, _))) => String::from_utf8_lossy(&buf[..n]).to_string(),
            Ok(Err(e)) => format!("Error: {e}"),
            Err(_) => "Error: timeout".to_string(),
        }
    }
}

pub struct MarkdownWriterTool;

impl MarkdownWriterTool {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl Tool for MarkdownWriterTool {
    fn name(&self) -> &str {
        "markdown_write"
    }

    fn description(&self) -> &str {
        "Create markdown text from a title and list of lines."
    }

    fn parameters(&self) -> Value {
        json!({
            "type":"object",
            "properties":{
                "title":{"type":"string"},
                "lines":{"type":"array","items":{"type":"string"}}
            },
            "required":["lines"]
        })
    }

    async fn execute(&self, params: Value) -> String {
        let title = params.get("title").and_then(|v| v.as_str()).unwrap_or("");
        let lines = params.get("lines").and_then(|v| v.as_array()).cloned().unwrap_or_default();
        let mut out = String::new();
        if !title.is_empty() {
            out.push_str(&format!("# {}\n\n", title));
        }
        for line in lines {
            if let Some(s) = line.as_str() {
                out.push_str("- ");
                out.push_str(s);
                out.push('\n');
            }
        }
        out.trim().to_string()
    }
}

pub struct MarkdownParseTool;

impl MarkdownParseTool {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl Tool for MarkdownParseTool {
    fn name(&self) -> &str {
        "markdown_parse"
    }

    fn description(&self) -> &str {
        "Parse markdown and return headings, links, and plain text."
    }

    fn parameters(&self) -> Value {
        json!({"type":"object","properties":{"markdown":{"type":"string"}},"required":["markdown"]})
    }

    async fn execute(&self, params: Value) -> String {
        let markdown = params.get("markdown").and_then(|v| v.as_str()).unwrap_or("");
        if markdown.is_empty() {
            return "Error: missing markdown".to_string();
        }
        let parser = Parser::new(markdown);
        let mut headings = Vec::new();
        let mut links = Vec::new();
        let mut text = String::new();
        let mut current_heading: Option<(u8, String)> = None;
        let mut current_link: Option<(String, String)> = None;

        for event in parser {
            match event {
                Event::Start(Tag::Heading { level, .. }) => {
                    current_heading = Some((level as u8, String::new()));
                }
                Event::End(TagEnd::Heading(_)) => {
                    if let Some((lvl, content)) = current_heading.take() {
                        headings.push(json!({"level": lvl, "text": content.trim()}));
                    }
                }
                Event::Start(Tag::Link { dest_url, .. }) => {
                    current_link = Some((dest_url.to_string(), String::new()));
                }
                Event::End(TagEnd::Link) => {
                    if let Some((url, label)) = current_link.take() {
                        links.push(json!({"url": url, "text": label.trim()}));
                    }
                }
                Event::Text(t) => {
                    let s = t.to_string();
                    text.push_str(&s);
                    text.push(' ');
                    if let Some((_, ref mut content)) = current_heading {
                        content.push_str(&s);
                    }
                    if let Some((_, ref mut label)) = current_link {
                        label.push_str(&s);
                    }
                }
                _ => {}
            }
        }

        json!({
            "headings": headings,
            "links": links,
            "text": text.trim()
        })
        .to_string()
    }
}
