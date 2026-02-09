use crate::agent::tools::base::Tool;
use crate::bus::events::OutboundMessage;
use async_trait::async_trait;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

pub type SendCallback = Arc<dyn Fn(OutboundMessage) -> tokio::task::JoinHandle<()> + Send + Sync>;

#[derive(Clone)]
pub struct MessageTool {
    send_callback: Arc<Mutex<Option<SendCallback>>>,
    default_channel: Arc<Mutex<String>>,
    default_chat_id: Arc<Mutex<String>>,
}

impl MessageTool {
    pub fn new(send_callback: Option<SendCallback>) -> Self {
        Self {
            send_callback: Arc::new(Mutex::new(send_callback)),
            default_channel: Arc::new(Mutex::new(String::new())),
            default_chat_id: Arc::new(Mutex::new(String::new())),
        }
    }

    pub fn set_context(&self, channel: &str, chat_id: &str) {
        if let Ok(mut c) = self.default_channel.lock() {
            *c = channel.to_string();
        }
        if let Ok(mut id) = self.default_chat_id.lock() {
            *id = chat_id.to_string();
        }
    }

    pub fn set_send_callback(&self, callback: SendCallback) {
        if let Ok(mut cb) = self.send_callback.lock() {
            *cb = Some(callback);
        }
    }
}

#[async_trait]
impl Tool for MessageTool {
    fn name(&self) -> &str {
        "message"
    }

    fn description(&self) -> &str {
        "Send a message to the user. Use this when you want to communicate something."
    }

    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "content": {"type": "string", "description": "The message content to send"},
                "channel": {"type": "string", "description": "Optional: target channel (telegram, discord, etc.)"},
                "chat_id": {"type": "string", "description": "Optional: target chat/user ID"}
            },
            "required": ["content"]
        })
    }

    async fn execute(&self, params: Value) -> String {
        let content = params.get("content").and_then(|v| v.as_str()).unwrap_or("");
        let channel = params.get("channel").and_then(|v| v.as_str()).map(|s| s.to_string());
        let chat_id = params.get("chat_id").and_then(|v| v.as_str()).map(|s| s.to_string());
        let channel = channel.unwrap_or_else(|| self.default_channel.lock().map(|c| c.clone()).unwrap_or_default());
        let chat_id = chat_id.unwrap_or_else(|| self.default_chat_id.lock().map(|c| c.clone()).unwrap_or_default());
        if channel.is_empty() || chat_id.is_empty() {
            return "Error: No target channel/chat specified".to_string();
        }
        let callback = match self.send_callback.lock().ok().and_then(|cb| cb.clone()) {
            Some(cb) => cb,
            None => return "Error: Message sending not configured".to_string(),
        };

        let msg = OutboundMessage {
            channel: channel.clone(),
            chat_id: chat_id.clone(),
            content: content.to_string(),
            reply_to: None,
            media: vec![],
            metadata: HashMap::new(),
        };
        let handle = (callback)(msg);
        let _ = handle.await;
        format!("Message sent to {channel}:{chat_id}")
    }
}
