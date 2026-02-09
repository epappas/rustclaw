use crate::bus::events::OutboundMessage;
use crate::bus::queue::MessageBus;
use crate::channels::base::{BaseChannel, Channel};
use crate::config::schema::DiscordConfig;
use async_trait::async_trait;
use futures::{SinkExt, StreamExt};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex as StdMutex};
use tokio::sync::Mutex;
use tokio::time::Duration;
use tokio_tungstenite::{connect_async, tungstenite::Message, MaybeTlsStream};
use tracing::{error, info, warn};

const DISCORD_API_BASE: &str = "https://discord.com/api/v10";
const MAX_ATTACHMENT_BYTES: usize = 20 * 1024 * 1024;

type WsStreamType = tokio_tungstenite::WebSocketStream<MaybeTlsStream<tokio::net::TcpStream>>;
type WsSink = futures::stream::SplitSink<WsStreamType, Message>;
type WsStream = futures::stream::SplitStream<WsStreamType>;

#[derive(Clone)]
pub struct DiscordChannel {
    base: BaseChannel,
    config: DiscordConfig,
    http: reqwest::Client,
    heartbeat_task: Arc<StdMutex<Option<tokio::task::JoinHandle<()>>>>,
    typing_tasks: Arc<StdMutex<HashMap<String, tokio::task::JoinHandle<()>>>>,
}

impl DiscordChannel {
    pub fn new(config: DiscordConfig, bus: MessageBus) -> Self {
        Self {
            base: BaseChannel::new("discord", bus, config.allow_from.clone()),
            config,
            http: reqwest::Client::new(),
            heartbeat_task: Arc::new(StdMutex::new(None)),
            typing_tasks: Arc::new(StdMutex::new(HashMap::new())),
        }
    }

    async fn identify(&self, ws: &Arc<Mutex<WsSink>>) -> Result<(), String> {
        let payload = json!({
            "op": 2,
            "d": {
                "token": self.config.token,
                "intents": self.config.intents,
                "properties": {"os": "rust", "browser": "rustclaw", "device": "rustclaw"}
            }
        });
        let mut guard = ws.lock().await;
        guard.send(Message::Text(payload.to_string())).await.map_err(|e| e.to_string())
    }

    fn start_heartbeat(&self, ws: Arc<Mutex<WsSink>>, interval: Duration, seq: Arc<Mutex<Option<u64>>>) {
        let handle = tokio::spawn(async move {
            loop {
                let seq_val = *seq.lock().await;
                let payload = json!({"op": 1, "d": seq_val});
                let mut guard = ws.lock().await;
                if guard.send(Message::Text(payload.to_string())).await.is_err() {
                    break;
                }
                tokio::time::sleep(interval).await;
            }
        });
        if let Ok(mut guard) = self.heartbeat_task.lock() {
            if let Some(existing) = guard.take() {
                existing.abort();
            }
            *guard = Some(handle);
        }
    }

    async fn handle_message_create(&self, payload: Value) {
        let author = payload.get("author").cloned().unwrap_or(Value::Null);
        if author.get("bot").and_then(|v| v.as_bool()).unwrap_or(false) {
            return;
        }
        let sender_id = author.get("id").and_then(|v| v.as_str()).unwrap_or("");
        let channel_id = payload.get("channel_id").and_then(|v| v.as_str()).unwrap_or("");
        if sender_id.is_empty() || channel_id.is_empty() {
            return;
        }
        if !self.base.is_allowed(sender_id) {
            return;
        }
        let content = payload.get("content").and_then(|v| v.as_str()).unwrap_or("");
        let mut content_parts: Vec<String> = Vec::new();
        if !content.is_empty() {
            content_parts.push(content.to_string());
        }
        let mut media_paths = Vec::new();
        let media_dir = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."))
            .join(".rustclaw")
            .join("media");
        let _ = std::fs::create_dir_all(&media_dir);

        if let Some(attachments) = payload.get("attachments").and_then(|v| v.as_array()) {
            for attachment in attachments {
                let url = attachment.get("url").and_then(|v| v.as_str()).unwrap_or("");
                let filename = attachment.get("filename").and_then(|v| v.as_str()).unwrap_or("attachment");
                let size = attachment.get("size").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
                if url.is_empty() {
                    continue;
                }
                if size > MAX_ATTACHMENT_BYTES {
                    content_parts.push(format!("[attachment: {filename} - too large]"));
                    continue;
                }
                match self.http.get(url).send().await {
                    Ok(resp) => match resp.bytes().await {
                        Ok(bytes) => {
                            let file_path = media_dir.join(format!("{}_{}", attachment.get("id").and_then(|v| v.as_str()).unwrap_or("file"), filename.replace('/', "_")));
                            if std::fs::write(&file_path, &bytes).is_ok() {
                                media_paths.push(file_path.display().to_string());
                                content_parts.push(format!("[attachment: {}]", file_path.display()));
                            }
                        }
                        Err(e) => {
                            warn!("Failed to download attachment: {}", e);
                            content_parts.push(format!("[attachment: {filename} - download failed]"));
                        }
                    },
                    Err(e) => {
                        warn!("Failed to fetch attachment: {}", e);
                        content_parts.push(format!("[attachment: {filename} - download failed]"));
                    }
                }
            }
        }

        let mut metadata = HashMap::new();
        metadata.insert("message_id".to_string(), payload.get("id").cloned().unwrap_or(Value::Null));
        metadata.insert("guild_id".to_string(), payload.get("guild_id").cloned().unwrap_or(Value::Null));
        metadata.insert("reply_to".to_string(), payload.get("referenced_message").and_then(|m| m.get("id")).cloned().unwrap_or(Value::Null));

        let content = if content_parts.is_empty() { "[empty message]".to_string() } else { content_parts.join("\n") };
        self.start_typing(channel_id).await;
        self.base
            .handle_message(sender_id, channel_id, &content, media_paths, metadata)
            .await;
    }

    async fn start_typing(&self, channel_id: &str) {
        self.stop_typing(channel_id).await;
        let token = self.config.token.clone();
        let http = self.http.clone();
        let channel_id = channel_id.to_string();
        let key = channel_id.clone();
        let handle = tokio::spawn(async move {
            let url = format!("{}/channels/{}/typing", DISCORD_API_BASE, channel_id);
            loop {
                let _ = http.post(&url).header("Authorization", format!("Bot {}", token)).send().await;
                tokio::time::sleep(Duration::from_secs(8)).await;
            }
        });
        if let Ok(mut guard) = self.typing_tasks.lock() {
            guard.insert(key, handle);
        }
    }

    async fn stop_typing(&self, channel_id: &str) {
        if let Ok(mut guard) = self.typing_tasks.lock() {
            if let Some(handle) = guard.remove(channel_id) {
                handle.abort();
            }
        }
    }

    async fn gateway_loop(&self, ws_stream: &mut WsStream, ws_sink: Arc<Mutex<WsSink>>) -> Result<(), String> {
        let seq = Arc::new(Mutex::new(None));
        while let Some(msg) = ws_stream.next().await {
            let msg = msg.map_err(|e| e.to_string())?;
            if !msg.is_text() {
                continue;
            }
            let data: Value = serde_json::from_str(msg.to_text().unwrap_or("")).map_err(|e| e.to_string())?;
            if let Some(s) = data.get("s").and_then(|v| v.as_u64()) {
                let mut guard = seq.lock().await;
                *guard = Some(s);
            }
            let op = data.get("op").and_then(|v| v.as_i64()).unwrap_or(0);
            let event_type = data.get("t").and_then(|v| v.as_str()).unwrap_or("");
            let payload = data.get("d").cloned().unwrap_or(Value::Null);
            match op {
                10 => {
                    let interval_ms = payload.get("heartbeat_interval").and_then(|v| v.as_u64()).unwrap_or(45000);
                    self.start_heartbeat(ws_sink.clone(), Duration::from_millis(interval_ms), seq.clone());
                    self.identify(&ws_sink).await?;
                }
                0 => {
                    if event_type == "READY" {
                        info!("Discord gateway READY");
                    } else if event_type == "MESSAGE_CREATE" {
                        self.handle_message_create(payload).await;
                    }
                }
                7 => {
                    info!("Discord gateway requested reconnect");
                    break;
                }
                9 => {
                    warn!("Discord invalid session");
                    break;
                }
                _ => {}
            }
        }
        Ok(())
    }
}

#[async_trait]
impl Channel for DiscordChannel {
    fn name(&self) -> &str {
        "discord"
    }

    async fn start(&self) {
        if self.config.token.is_empty() {
            error!("Discord token not configured");
            return;
        }
        self.base.set_running(true);
        while self.base.running() {
            match connect_async(&self.config.gateway_url).await {
                Ok((ws, _)) => {
                    let (sink, mut stream) = ws.split();
                    let sink = Arc::new(Mutex::new(sink));
                    if let Err(e) = self.gateway_loop(&mut stream, sink.clone()).await {
                        warn!("Discord gateway error: {}", e);
                    }
                }
                Err(e) => {
                    warn!("Discord gateway connection error: {}", e);
                }
            }
            tokio::time::sleep(Duration::from_secs(5)).await;
        }
    }

    async fn stop(&self) {
        self.base.set_running(false);
        if let Ok(mut guard) = self.heartbeat_task.lock() {
            if let Some(handle) = guard.take() {
                handle.abort();
            }
        }
        if let Ok(mut guard) = self.typing_tasks.lock() {
            for (_, handle) in guard.drain() {
                handle.abort();
            }
        }
    }

    async fn send(&self, msg: OutboundMessage) {
        let url = format!("{}/channels/{}/messages", DISCORD_API_BASE, msg.chat_id);
        let mut payload = json!({"content": msg.content});
        if let Some(reply) = msg.reply_to {
            payload["message_reference"] = json!({"message_id": reply});
            payload["allowed_mentions"] = json!({"replied_user": false});
        }
        let mut attempt = 0;
        loop {
            attempt += 1;
            let resp = self
                .http
                .post(&url)
                .header("Authorization", format!("Bot {}", self.config.token))
                .json(&payload)
                .send()
                .await;
            match resp {
                Ok(r) => {
                    let status = r.status();
                    if status.as_u16() == 429 {
                        if let Ok(v) = r.json::<Value>().await {
                            let retry = v.get("retry_after").and_then(|v| v.as_f64()).unwrap_or(1.0);
                            tokio::time::sleep(Duration::from_millis((retry * 1000.0) as u64)).await;
                            continue;
                        }
                    }
                    if !status.is_success() {
                        if attempt >= 3 {
                            error!("Discord send failed: HTTP {}", status);
                        } else {
                            tokio::time::sleep(Duration::from_secs(1)).await;
                            continue;
                        }
                    }
                    break;
                }
                Err(e) => {
                    if attempt >= 3 {
                        error!("Discord send failed: {}", e);
                        break;
                    }
                    tokio::time::sleep(Duration::from_secs(1)).await;
                }
            }
        }
        self.stop_typing(&msg.chat_id).await;
    }

    fn is_running(&self) -> bool {
        self.base.running()
    }
}
