use crate::bus::events::OutboundMessage;
use crate::bus::queue::MessageBus;
use crate::channels::base::{BaseChannel, Channel};
use crate::config::schema::WhatsAppConfig;
use async_trait::async_trait;
use futures::{SinkExt, StreamExt};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;
use tokio::time::Duration;
use tokio_tungstenite::{connect_async, MaybeTlsStream};
use tracing::{error, info, warn};

#[derive(Clone)]
pub struct WhatsAppChannel {
    base: BaseChannel,
    config: WhatsAppConfig,
    ws_sender: Arc<Mutex<Option<futures::stream::SplitSink<tokio_tungstenite::WebSocketStream<MaybeTlsStream<tokio::net::TcpStream>>, tokio_tungstenite::tungstenite::Message>>>>,
}

impl WhatsAppChannel {
    pub fn new(config: WhatsAppConfig, bus: MessageBus) -> Self {
        Self {
            base: BaseChannel::new("whatsapp", bus, config.allow_from.clone()),
            config,
            ws_sender: Arc::new(Mutex::new(None)),
        }
    }

    async fn handle_bridge_message(&self, raw: &str) {
        let data: Value = match serde_json::from_str(raw) {
            Ok(v) => v,
            Err(_) => {
                warn!("Invalid JSON from bridge: {}", raw);
                return;
            }
        };
        let msg_type = data.get("type").and_then(|v| v.as_str()).unwrap_or("");
        match msg_type {
            "message" => {
                let pn = data.get("pn").and_then(|v| v.as_str()).unwrap_or("");
                let sender = data.get("sender").and_then(|v| v.as_str()).unwrap_or("");
                let content = data.get("content").and_then(|v| v.as_str()).unwrap_or("");
                let user_id = if !pn.is_empty() { pn } else { sender };
                let sender_id = user_id.split('@').next().unwrap_or(user_id);
                let content = if content == "[Voice Message]" {
                    "[Voice Message: Transcription not available for WhatsApp yet]".to_string()
                } else {
                    content.to_string()
                };
                let mut metadata = HashMap::new();
                metadata.insert("message_id".to_string(), data.get("id").cloned().unwrap_or(Value::Null));
                metadata.insert("timestamp".to_string(), data.get("timestamp").cloned().unwrap_or(Value::Null));
                metadata.insert("is_group".to_string(), data.get("isGroup").cloned().unwrap_or(Value::Null));
                self.base
                    .handle_message(sender_id, sender, &content, vec![], metadata)
                    .await;
            }
            "status" => {
                let status = data.get("status").and_then(|v| v.as_str()).unwrap_or("");
                info!("WhatsApp status: {}", status);
            }
            "qr" => {
                info!("Scan QR code in the bridge terminal to connect WhatsApp");
            }
            "error" => {
                let err = data.get("error").and_then(|v| v.as_str()).unwrap_or("");
                error!("WhatsApp bridge error: {}", err);
            }
            _ => {}
        }
    }
}

#[async_trait]
impl Channel for WhatsAppChannel {
    fn name(&self) -> &str {
        "whatsapp"
    }

    async fn start(&self) {
        let bridge_url = self.config.bridge_url.clone();
        self.base.set_running(true);
        while self.base.running() {
            match connect_async(&bridge_url).await {
                Ok((ws, _)) => {
                    let (write, mut read) = ws.split();
                    let mut guard = self.ws_sender.lock().await;
                    *guard = Some(write);
                    info!("Connected to WhatsApp bridge");
                    while let Some(msg) = read.next().await {
                        match msg {
                            Ok(m) => {
                                if let Some(text) = m.to_text().ok() {
                                    self.handle_bridge_message(text).await;
                                }
                            }
                            Err(e) => {
                                warn!("WhatsApp bridge error: {}", e);
                                break;
                            }
                        }
                    }
                }
                Err(e) => {
                    warn!("WhatsApp bridge connection error: {}", e);
                }
            }
            tokio::time::sleep(Duration::from_secs(5)).await;
        }
    }

    async fn stop(&self) {
        self.base.set_running(false);
        let mut guard = self.ws_sender.lock().await;
        guard.take();
    }

    async fn send(&self, msg: OutboundMessage) {
        let payload = serde_json::json!({
            "type": "send",
            "to": msg.chat_id,
            "text": msg.content
        });
        let mut guard = self.ws_sender.lock().await;
        if let Some(sender) = guard.as_mut() {
            let _ = sender.send(tokio_tungstenite::tungstenite::Message::Text(payload.to_string())).await;
        }
    }

    fn is_running(&self) -> bool {
        self.base.running()
    }
}
