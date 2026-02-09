use reqwest::multipart::{Form, Part};
use std::path::Path;
use tracing::warn;

#[derive(Clone)]
pub struct GroqTranscriptionProvider {
    api_key: Option<String>,
    api_url: String,
    client: reqwest::Client,
}

impl GroqTranscriptionProvider {
    pub fn new(api_key: Option<String>) -> Self {
        Self {
            api_key,
            api_url: "https://api.groq.com/openai/v1/audio/transcriptions".to_string(),
            client: reqwest::Client::new(),
        }
    }

    pub async fn transcribe(&self, file_path: &Path) -> String {
        if self.api_key.is_none() {
            warn!("Groq API key not configured for transcription");
            return String::new();
        }
        if !file_path.exists() {
            warn!("Audio file not found: {}", file_path.display());
            return String::new();
        }
        let file_bytes = match tokio::fs::read(file_path).await {
            Ok(b) => b,
            Err(_) => return String::new(),
        };
        let filename = file_path
            .file_name()
            .and_then(|s| s.to_str())
            .map(|s| s.to_string())
            .unwrap_or_else(|| "audio".to_string());
        let part = Part::bytes(file_bytes).file_name(filename);
        let form = Form::new()
            .part("file", part)
            .text("model", "whisper-large-v3");
        let resp = self
            .client
            .post(&self.api_url)
            .bearer_auth(self.api_key.clone().unwrap_or_default())
            .multipart(form)
            .send()
            .await;
        match resp {
            Ok(r) => match r.json::<serde_json::Value>().await {
                Ok(v) => v
                    .get("text")
                    .and_then(|t| t.as_str())
                    .unwrap_or("")
                    .to_string(),
                Err(_) => String::new(),
            },
            Err(_) => String::new(),
        }
    }
}
