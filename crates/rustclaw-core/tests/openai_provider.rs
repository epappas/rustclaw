use async_trait::async_trait;
use rustclaw_core::providers::openai_provider::{OpenAiHttpClient, OpenAiHttpError, OpenAiProvider};
use rustclaw_core::providers::base::LlmProvider;
use reqwest::header::HeaderMap;
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};

#[tokio::test]
async fn openai_provider_sends_chat_completion() {
    let captured: Arc<Mutex<Option<Value>>> = Arc::new(Mutex::new(None));

    #[derive(Clone)]
    struct TestClient {
        captured: Arc<Mutex<Option<Value>>>,
    }

    #[async_trait]
    impl OpenAiHttpClient for TestClient {
        async fn post_json(
            &self,
            _url: String,
            _headers: HeaderMap,
            body: Value,
        ) -> Result<Value, OpenAiHttpError> {
            *self.captured.lock().unwrap() = Some(body);
            Ok(json!({
                "choices": [{"message": {"content": "ok"}, "finish_reason": "stop"}]
            }))
        }
    }

    let client = Arc::new(TestClient { captured: captured.clone() });

    let provider = OpenAiProvider::new_with_http_client(
        Some("sk-test".to_string()),
        Some("http://localhost".to_string()),
        "gpt-4o-mini".to_string(),
        None,
        Some("openai".to_string()),
        client,
    );

    let response = provider
        .chat(
            vec![json!({"role": "user", "content": "ping"})],
            None,
            None,
            16,
            0.1,
        )
        .await;

    assert_eq!(response.content.unwrap_or_default(), "ok");
    let body = captured.lock().unwrap().clone().unwrap();
    assert_eq!(body.get("model").and_then(|v| v.as_str()).unwrap_or(""), "gpt-4o-mini");
}
