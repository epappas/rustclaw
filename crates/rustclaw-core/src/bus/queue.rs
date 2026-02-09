use crate::bus::events::{InboundMessage, OutboundMessage};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{mpsc, Mutex};
use tracing::error;

pub type OutboundCallback = Arc<dyn Fn(OutboundMessage) -> tokio::task::JoinHandle<()> + Send + Sync>;

#[derive(Clone)]
pub struct MessageBus {
    inbound_tx: mpsc::Sender<InboundMessage>,
    inbound_rx: Arc<Mutex<mpsc::Receiver<InboundMessage>>>,
    outbound_tx: mpsc::Sender<OutboundMessage>,
    outbound_rx: Arc<Mutex<mpsc::Receiver<OutboundMessage>>>,
    subscribers: Arc<Mutex<HashMap<String, Vec<OutboundCallback>>>>,
    running: Arc<Mutex<bool>>,
}

impl MessageBus {
    pub fn new(buffer: usize) -> Self {
        let (inbound_tx, inbound_rx) = mpsc::channel(buffer);
        let (outbound_tx, outbound_rx) = mpsc::channel(buffer);
        Self {
            inbound_tx,
            inbound_rx: Arc::new(Mutex::new(inbound_rx)),
            outbound_tx,
            outbound_rx: Arc::new(Mutex::new(outbound_rx)),
            subscribers: Arc::new(Mutex::new(HashMap::new())),
            running: Arc::new(Mutex::new(false)),
        }
    }

    pub async fn publish_inbound(&self, msg: InboundMessage) {
        let _ = self.inbound_tx.send(msg).await;
    }

    pub async fn consume_inbound(&self) -> Option<InboundMessage> {
        let mut rx = self.inbound_rx.lock().await;
        rx.recv().await
    }

    pub async fn publish_outbound(&self, msg: OutboundMessage) {
        let _ = self.outbound_tx.send(msg).await;
    }

    pub async fn consume_outbound(&self) -> Option<OutboundMessage> {
        let mut rx = self.outbound_rx.lock().await;
        rx.recv().await
    }

    pub async fn subscribe_outbound(&self, channel: &str, callback: OutboundCallback) {
        let mut subs = self.subscribers.lock().await;
        subs.entry(channel.to_string()).or_default().push(callback);
    }

    pub async fn dispatch_outbound(&self) {
        {
            let mut running = self.running.lock().await;
            *running = true;
        }
        loop {
            if !*self.running.lock().await {
                break;
            }
            let msg = {
                let mut rx = self.outbound_rx.lock().await;
                rx.recv().await
            };
            let msg = match msg {
                Some(m) => m,
                None => continue,
            };
            let subs = { self.subscribers.lock().await.clone() };
            if let Some(callbacks) = subs.get(&msg.channel) {
                for cb in callbacks {
                    let msg_clone = msg.clone();
                    let handle = (cb)(msg_clone);
                    tokio::spawn(async move {
                        let _ = handle.await;
                    });
                }
            } else {
                error!("No subscribers for channel {}", msg.channel);
            }
        }
    }

    pub async fn stop_dispatcher(&self) {
        let mut running = self.running.lock().await;
        *running = false;
    }
}

impl Default for MessageBus {
    fn default() -> Self {
        Self::new(256)
    }
}
