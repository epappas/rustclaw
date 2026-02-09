use crate::bus::events::OutboundMessage;
use crate::bus::queue::MessageBus;
use crate::channels::base::{BaseChannel, Channel};
use crate::config::schema::TelegramConfig;
use crate::providers::transcription::GroqTranscriptionProvider;
use crate::session::manager::SessionManager;
use async_trait::async_trait;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use teloxide::dispatching::Dispatcher;
use teloxide::dptree;
use teloxide::prelude::*;
use teloxide::net::Download;
use teloxide::types::{BotCommand, Message, Update};
use teloxide::utils::command::BotCommands;
use tracing::{error, info, warn};

#[derive(Clone)]
pub struct TelegramChannel {
    base: BaseChannel,
    config: TelegramConfig,
    groq_api_key: Option<String>,
    session_manager: Option<SessionManager>,
    dispatcher_handle: Arc<std::sync::Mutex<Option<tokio::task::JoinHandle<()>>>>,
}

#[derive(BotCommands, Clone)]
#[command(rename_rule = "lowercase", description = "Available commands")]
enum Command {
    #[command(description = "Start the bot")]
    Start,
    #[command(description = "Reset conversation history")]
    Reset,
    #[command(description = "Show help")]
    Help,
}

impl TelegramChannel {
    pub fn new(config: TelegramConfig, bus: MessageBus, groq_api_key: Option<String>, session_manager: Option<SessionManager>) -> Self {
        Self {
            base: BaseChannel::new("telegram", bus, config.allow_from.clone()),
            config,
            groq_api_key,
            session_manager,
            dispatcher_handle: Arc::new(std::sync::Mutex::new(None)),
        }
    }

    async fn handle_message(&self, bot: Bot, message: Message) {
        let user = match message.from() {
            Some(u) => u,
            None => return,
        };
        let chat_id = message.chat.id;
        let mut sender_id = user.id.0.to_string();
        if let Some(username) = &user.username {
            sender_id = format!("{}|{}", sender_id, username);
        }

        let mut content_parts: Vec<String> = Vec::new();
        let mut media_paths: Vec<String> = Vec::new();

        if let Some(text) = message.text() {
            content_parts.push(text.to_string());
        }
        if let Some(caption) = message.caption() {
            content_parts.push(caption.to_string());
        }

        let mut media_file = None;
        let mut media_type = None;
            if let Some(photos) = message.photo() {
                if let Some(photo) = photos.last() {
                    media_file = Some(photo.file.id.clone());
                    media_type = Some("image");
                }
            } else if let Some(voice) = message.voice() {
                media_file = Some(voice.file.id.clone());
                media_type = Some("voice");
            } else if let Some(audio) = message.audio() {
                media_file = Some(audio.file.id.clone());
                media_type = Some("audio");
            } else if let Some(doc) = message.document() {
                media_file = Some(doc.file.id.clone());
                media_type = Some("file");
            }

        if let (Some(file_id), Some(media_type)) = (media_file, media_type) {
            let ext = match media_type {
                "image" => ".jpg",
                "voice" => ".ogg",
                "audio" => ".mp3",
                _ => "",
            };
            let media_dir = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."))
                .join(".rustclaw")
                .join("media");
            let _ = std::fs::create_dir_all(&media_dir);
            let file_path = media_dir.join(format!("{}{}", &file_id, ext));
            if let Ok(file) = bot.get_file(file_id.clone()).await {
                match tokio::fs::File::create(&file_path).await {
                    Ok(mut out) => {
                        if let Err(e) = bot.download_file(&file.path, &mut out).await {
                            warn!("Failed to download media: {}", e);
                        } else {
                            media_paths.push(file_path.display().to_string());
                            if media_type == "voice" || media_type == "audio" {
                                let transcriber = GroqTranscriptionProvider::new(self.groq_api_key.clone());
                                let transcription = transcriber.transcribe(&file_path).await;
                                if !transcription.is_empty() {
                                    content_parts.push(format!("[transcription: {}]", transcription));
                                } else {
                                    content_parts.push(format!("[{}: {}]", media_type, file_path.display()));
                                }
                            } else {
                                content_parts.push(format!("[{}: {}]", media_type, file_path.display()));
                            }
                        }
                    }
                    Err(e) => warn!("Failed to create media file: {}", e),
                }
            }
        }

        let content = if content_parts.is_empty() { "[empty message]".to_string() } else { content_parts.join("\n") };
        let mut metadata = HashMap::new();
        metadata.insert("message_id".to_string(), serde_json::json!(message.id.0));
        metadata.insert("user_id".to_string(), serde_json::json!(user.id.0));
        metadata.insert("username".to_string(), serde_json::json!(user.username.clone()));
        metadata.insert("first_name".to_string(), serde_json::json!(user.first_name.clone()));
        metadata.insert("is_group".to_string(), serde_json::json!(message.chat.is_group()));

        self.base
            .handle_message(&sender_id, &chat_id.0.to_string(), &content, media_paths, metadata)
            .await;
    }

    async fn on_start(bot: Bot, msg: Message) -> ResponseResult<()> {
        let user = msg.from().map(|u| u.first_name.clone()).unwrap_or_else(|| "there".to_string());
        bot.send_message(msg.chat.id, format!("Hi {user}! Send me a message and I'll respond. Type /help for commands."))
            .await?;
        Ok(())
    }

    async fn on_help(bot: Bot, msg: Message) -> ResponseResult<()> {
        let text = "Commands:\n/start - Start the bot\n/reset - Reset conversation history\n/help - Show this help message";
        bot.send_message(msg.chat.id, text).await?;
        Ok(())
    }

    async fn on_reset(bot: Bot, msg: Message, session_manager: Option<SessionManager>) -> ResponseResult<()> {
        let chat_id = msg.chat.id.0.to_string();
        if let Some(manager) = session_manager {
            let session_key = format!("telegram:{}", chat_id);
            let mut session = manager.get_or_create(&session_key);
            let count = session.messages.len();
            session.clear();
            manager.save(&session);
            bot.send_message(msg.chat.id, format!("Conversation history cleared ({} messages).", count))
                .await?;
        } else {
            bot.send_message(msg.chat.id, "Session management is not available.").await?;
        }
        Ok(())
    }
}

#[async_trait]
impl Channel for TelegramChannel {
    fn name(&self) -> &str {
        "telegram"
    }

    async fn start(&self) {
        if self.config.token.is_empty() {
            error!("Telegram token not configured");
            return;
        }
        self.base.set_running(true);
        let bot = Bot::new(self.config.token.clone());
        let commands = vec![
            BotCommand::new("start", "Start the bot"),
            BotCommand::new("reset", "Reset conversation history"),
            BotCommand::new("help", "Show available commands"),
        ];
        let _ = bot.set_my_commands(commands).await;

        let handler = Update::filter_message()
            .branch(dptree::entry().filter_command::<Command>().endpoint(|bot: Bot, msg: Message, cmd: Command, session_manager: Option<SessionManager>| async move {
                match cmd {
                    Command::Start => TelegramChannel::on_start(bot, msg).await,
                    Command::Help => TelegramChannel::on_help(bot, msg).await,
                    Command::Reset => TelegramChannel::on_reset(bot, msg, session_manager).await,
                }
            }))
            .branch(dptree::entry().endpoint(|bot: Bot, msg: Message, channel: TelegramChannel| async move {
                channel.handle_message(bot, msg).await;
                Ok(())
            }));

        let channel = self.clone();
        let session_manager = self.session_manager.clone();
        let handle = tokio::spawn(async move {
            Dispatcher::builder(bot, handler)
                .dependencies(dptree::deps![channel, session_manager])
                .enable_ctrlc_handler()
                .build()
                .dispatch()
                .await;
        });
        if let Ok(mut guard) = self.dispatcher_handle.lock() {
            *guard = Some(handle);
        }
        info!("Telegram bot started");
    }

    async fn stop(&self) {
        self.base.set_running(false);
        if let Ok(mut guard) = self.dispatcher_handle.lock() {
            if let Some(handle) = guard.take() {
                handle.abort();
            }
        }
    }

    async fn send(&self, msg: OutboundMessage) {
        if self.config.token.is_empty() {
            return;
        }
        let bot = Bot::new(self.config.token.clone());
        let chat_id: i64 = match msg.chat_id.parse() {
            Ok(id) => id,
            Err(_) => return,
        };
        let _ = bot.send_message(ChatId(chat_id), msg.content).await;
    }

    fn is_running(&self) -> bool {
        self.base.running()
    }
}
