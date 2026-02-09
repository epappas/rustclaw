use crate::bus::events::InboundMessage;
use crate::bus::queue::MessageBus;
use async_trait::async_trait;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Arc;
use tracing::warn;

#[async_trait]
pub trait Channel: Send + Sync {
    fn name(&self) -> &str;
    async fn start(&self);
    async fn stop(&self);
    async fn send(&self, msg: crate::bus::events::OutboundMessage);
    fn is_running(&self) -> bool;
}

#[derive(Clone)]
pub struct BaseChannel {
    pub name: String,
    pub bus: MessageBus,
    pub allow_from: Vec<String>,
    pub running: Arc<std::sync::Mutex<bool>>,
}

impl BaseChannel {
    pub fn new(name: &str, bus: MessageBus, allow_from: Vec<String>) -> Self {
        Self {
            name: name.to_string(),
            bus,
            allow_from,
            running: Arc::new(std::sync::Mutex::new(false)),
        }
    }

    pub fn is_allowed(&self, sender_id: &str) -> bool {
        if self.allow_from.is_empty() {
            return true;
        }
        if self.allow_from.contains(&sender_id.to_string()) {
            return true;
        }
        if sender_id.contains('|') {
            for part in sender_id.split('|') {
                if self.allow_from.contains(&part.to_string()) {
                    return true;
                }
            }
        }
        false
    }

    pub async fn handle_message(
        &self,
        sender_id: &str,
        chat_id: &str,
        content: &str,
        media: Vec<String>,
        metadata: HashMap<String, Value>,
    ) {
        if !self.is_allowed(sender_id) {
            warn!("Access denied for sender {} on channel {}", sender_id, self.name);
            return;
        }
        let msg = InboundMessage {
            channel: self.name.clone(),
            sender_id: sender_id.to_string(),
            chat_id: chat_id.to_string(),
            content: content.to_string(),
            timestamp: chrono::Local::now(),
            media,
            metadata,
        };
        self.bus.publish_inbound(msg).await;
    }

    pub fn set_running(&self, value: bool) {
        if let Ok(mut running) = self.running.lock() {
            *running = value;
        }
    }

    pub fn running(&self) -> bool {
        self.running.lock().map(|v| *v).unwrap_or(false)
    }
}
