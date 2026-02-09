use crate::bus::queue::MessageBus;
use crate::channels::base::Channel;
use crate::channels::discord::DiscordChannel;
use crate::channels::telegram::TelegramChannel;
use crate::channels::whatsapp::WhatsAppChannel;
use crate::config::schema::Config;
use crate::session::manager::SessionManager;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::task::JoinHandle;
use tracing::{error, info, warn};

pub struct ChannelManager {
    pub channels: HashMap<String, Arc<dyn Channel>>,
    dispatch_task: Option<JoinHandle<()>>,
    bus: MessageBus,
}

impl ChannelManager {
    pub fn new(config: &Config, bus: MessageBus, session_manager: Option<SessionManager>) -> Self {
        let mut channels: HashMap<String, Arc<dyn Channel>> = HashMap::new();

        if config.channels.telegram.enabled {
            let channel = TelegramChannel::new(
                config.channels.telegram.clone(),
                bus.clone(),
                if config.providers.groq.api_key.is_empty() { None } else { Some(config.providers.groq.api_key.clone()) },
                session_manager.clone(),
            );
            channels.insert("telegram".to_string(), Arc::new(channel));
            info!("Telegram channel enabled");
        }

        if config.channels.whatsapp.enabled {
            let channel = WhatsAppChannel::new(config.channels.whatsapp.clone(), bus.clone());
            channels.insert("whatsapp".to_string(), Arc::new(channel));
            info!("WhatsApp channel enabled");
        }

        if config.channels.discord.enabled {
            let channel = DiscordChannel::new(config.channels.discord.clone(), bus.clone());
            channels.insert("discord".to_string(), Arc::new(channel));
            info!("Discord channel enabled");
        }

        Self { channels, dispatch_task: None, bus }
    }

    pub async fn start_all(&mut self) {
        if self.channels.is_empty() {
            warn!("No channels enabled");
            return;
        }
        let bus = self.bus.clone();
        self.dispatch_task = Some(tokio::spawn(async move {
            bus.dispatch_outbound().await;
        }));

        let mut tasks = Vec::new();
        for (name, channel) in &self.channels {
            info!("Starting {} channel...", name);
            let channel = channel.clone();
            tasks.push(tokio::spawn(async move {
                channel.start().await;
            }));
        }
        for task in tasks {
            let _ = task.await;
        }
    }

    pub async fn stop_all(&mut self) {
        info!("Stopping all channels...");
        if let Some(task) = self.dispatch_task.take() {
            task.abort();
        }
        for (name, channel) in &self.channels {
            let channel = channel.clone();
            let name = name.clone();
            if let Err(e) = tokio::spawn(async move { channel.stop().await }).await {
                error!("Error stopping {}: {}", name, e);
            }
        }
    }

    pub fn enabled_channels(&self) -> Vec<String> {
        self.channels.keys().cloned().collect()
    }
}
