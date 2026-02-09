use crate::agent::tools::base::Tool;
use async_trait::async_trait;
use regex::Regex;
use reqwest::Client;
use scraper::{Html, Selector};
use serde_json::{json, Value};
use std::time::Duration;
use url::Url;

const USER_AGENT: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 14_7_2) AppleWebKit/537.36";
const MAX_REDIRECTS: usize = 5;

fn strip_tags(text: &str) -> String {
    let script_re = Regex::new(r"(?is)<script[\s\S]*?</script>").unwrap();
    let style_re = Regex::new(r"(?is)<style[\s\S]*?</style>").unwrap();
    let tag_re = Regex::new(r"<[^>]+>").unwrap();
    let text = script_re.replace_all(text, "");
    let text = style_re.replace_all(&text, "");
    let text = tag_re.replace_all(&text, "");
    html_escape::decode_html_entities(&text).trim().to_string()
}

fn normalize(text: &str) -> String {
    let space_re = Regex::new(r"[ \t]+").unwrap();
    let newline_re = Regex::new(r"\n{3,}").unwrap();
    let text = space_re.replace_all(text, " ");
    newline_re.replace_all(&text, "\n\n").trim().to_string()
}

fn validate_url(url: &str) -> Result<(), String> {
    let parsed = Url::parse(url).map_err(|e| e.to_string())?;
    if parsed.scheme() != "http" && parsed.scheme() != "https" {
        return Err(format!("Only http/https allowed, got '{}'", parsed.scheme()));
    }
    if parsed.host_str().is_none() {
        return Err("Missing domain".to_string());
    }
    Ok(())
}

pub struct WebSearchTool {
    api_key: String,
    max_results: usize,
    client: Client,
}

impl WebSearchTool {
    pub fn new(api_key: Option<String>, max_results: usize) -> Self {
        Self {
            api_key: api_key.unwrap_or_default(),
            max_results,
            client: Client::new(),
        }
    }
}

#[async_trait]
impl Tool for WebSearchTool {
    fn name(&self) -> &str {
        "web_search"
    }

    fn description(&self) -> &str {
        "Search the web. Returns titles, URLs, and snippets."
    }

    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "query": {"type": "string", "description": "Search query"},
                "count": {"type": "integer", "description": "Results (1-10)", "minimum": 1, "maximum": 10}
            },
            "required": ["query"]
        })
    }

    async fn execute(&self, params: Value) -> String {
        let query = params.get("query").and_then(|v| v.as_str()).unwrap_or("");
        let count = params.get("count").and_then(|v| v.as_u64()).unwrap_or(self.max_results as u64);
        let n = count.max(1).min(10) as usize;
        if self.api_key.is_empty() {
            return "Error: BRAVE_API_KEY not configured".to_string();
        }
        let resp = self
            .client
            .get("https://api.search.brave.com/res/v1/web/search")
            .query(&[("q", query), ("count", &n.to_string())])
            .header("Accept", "application/json")
            .header("X-Subscription-Token", &self.api_key)
            .send()
            .await;
        let resp = match resp {
            Ok(r) => r,
            Err(e) => return format!("Error: {e}"),
        };
        let data: Value = match resp.json().await {
            Ok(v) => v,
            Err(e) => return format!("Error: {e}"),
        };
        let results = data
            .get("web")
            .and_then(|v| v.get("results"))
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();
        if results.is_empty() {
            return format!("No results for: {query}");
        }
        let mut lines = vec![format!("Results for: {query}\n")];
        for (i, item) in results.iter().take(n).enumerate() {
            let title = item.get("title").and_then(|v| v.as_str()).unwrap_or("");
            let url = item.get("url").and_then(|v| v.as_str()).unwrap_or("");
            lines.push(format!("{}. {}\n   {}", i + 1, title, url));
            if let Some(desc) = item.get("description").and_then(|v| v.as_str()) {
                lines.push(format!("   {desc}"));
            }
        }
        lines.join("\n")
    }
}

pub struct WebFetchTool {
    max_chars: usize,
    client: Client,
}

impl WebFetchTool {
    pub fn new(max_chars: usize) -> Self {
        let client = Client::builder()
            .user_agent(USER_AGENT)
            .redirect(reqwest::redirect::Policy::limited(MAX_REDIRECTS))
            .timeout(Duration::from_secs(30))
            .build()
            .expect("reqwest client");
        Self { max_chars, client }
    }

    fn extract_readable_html(&self, html: &str) -> String {
        let document = Html::parse_document(html);
        let selectors = [
            "article",
            "main",
            "#content",
            ".content",
            ".post",
            ".post-content",
            ".entry-content",
            ".article",
        ];
        for selector in selectors {
            if let Ok(sel) = Selector::parse(selector) {
                if let Some(node) = document.select(&sel).next() {
                    let inner = node.inner_html();
                    if !inner.trim().is_empty() {
                        return inner;
                    }
                }
            }
        }
        let body = Selector::parse("body").ok().and_then(|sel| document.select(&sel).next());
        body.map(|b| b.inner_html()).unwrap_or_else(|| html.to_string())
    }

    fn to_markdown(&self, html: &str) -> String {
        let content = self.extract_readable_html(html);
        let markdown = html2md::parse_html(&content);
        normalize(&markdown)
    }

    fn to_text(&self, html: &str) -> String {
        let content = self.extract_readable_html(html);
        normalize(&strip_tags(&content))
    }
}

#[async_trait]
impl Tool for WebFetchTool {
    fn name(&self) -> &str {
        "web_fetch"
    }

    fn description(&self) -> &str {
        "Fetch URL and extract readable content (HTML -> markdown/text)."
    }

    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "url": {"type": "string", "description": "URL to fetch"},
                "extractMode": {"type": "string", "enum": ["markdown", "text"], "default": "markdown"},
                "maxChars": {"type": "integer", "minimum": 100}
            },
            "required": ["url"]
        })
    }

    async fn execute(&self, params: Value) -> String {
        let url = params.get("url").and_then(|v| v.as_str()).unwrap_or("");
        let extract_mode = params.get("extractMode").and_then(|v| v.as_str()).unwrap_or("markdown");
        let max_chars = params.get("maxChars").and_then(|v| v.as_u64()).map(|v| v as usize).unwrap_or(self.max_chars);
        if let Err(e) = validate_url(url) {
            return json!({"error": format!("URL validation failed: {e}"), "url": url}).to_string();
        }
        let resp = match self.client.get(url).send().await {
            Ok(r) => r,
            Err(e) => return json!({"error": e.to_string(), "url": url}).to_string(),
        };
        let status = resp.status().as_u16();
        let final_url = resp.url().to_string();
        let ctype = resp.headers().get("content-type").and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
        let text = match resp.text().await {
            Ok(t) => t,
            Err(e) => return json!({"error": e.to_string(), "url": url}).to_string(),
        };

        let (mut content, extractor) = if ctype.contains("application/json") {
            (serde_json::to_string_pretty(&serde_json::from_str::<Value>(&text).unwrap_or(Value::String(text.clone()))).unwrap_or(text), "json".to_string())
        } else if ctype.contains("text/html") || text.to_lowercase().starts_with("<!doctype") || text.to_lowercase().starts_with("<html") {
            if extract_mode == "text" {
                (self.to_text(&text), "readability".to_string())
            } else {
                (self.to_markdown(&text), "readability".to_string())
            }
        } else {
            (text, "raw".to_string())
        };

        let truncated = content.len() > max_chars;
        if truncated {
            content.truncate(max_chars);
        }

        json!({
            "url": url,
            "finalUrl": final_url,
            "status": status,
            "extractor": extractor,
            "truncated": truncated,
            "length": content.len(),
            "text": content,
        })
        .to_string()
    }
}
