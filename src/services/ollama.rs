use reqwest::Client;
use serde_json::json;
use crate::models::message::Message;
use tokio_stream::StreamExt;

pub struct OllamaService {
    client: Client,
    base_url: String,
}

impl OllamaService {
    pub fn new() -> Self {
        OllamaService {
            client: Client::new(),
            base_url: "http://127.0.0.1:11434".to_string(),
        }
    }

    pub async fn check_status(&self) -> Result<bool, reqwest::Error> {
        let res = self.client.get(&self.base_url).send().await?;
        Ok(res.status().is_success())
    }

    pub async fn chat_stream(&self, model: &str, messages: Vec<Message>) -> Result<impl tokio_stream::Stream<Item = Result<String, String>>, String> {
        let url = format!("{}/api/chat", self.base_url);
        
        let api_messages: Vec<_> = messages.into_iter().map(|m| {
            json!({
                "role": m.role,
                "content": m.content
            })
        }).collect();

        let payload = json!({
            "model": model,
            "messages": api_messages,
            "stream": true
        });

        let res = self.client.post(&url)
            .json(&payload)
            .send()
            .await
            .map_err(|e| e.to_string())?;

        if !res.status().is_success() {
            return Err(format!("Ollama error: {}", res.status()));
        }

        let stream = res.bytes_stream().map(|chunk| {
            match chunk {
                Ok(bytes) => {
                    let text = String::from_utf8_lossy(&bytes).to_string();
                    let mut content = String::new();
                    for line in text.lines() {
                        if line.trim().is_empty() { continue; }
                        if let Ok(v) = serde_json::from_str::<serde_json::Value>(line) {
                            if let Some(msg) = v.get("message") {
                                if let Some(c) = msg.get("content") {
                                    if let Some(c_str) = c.as_str() {
                                        content.push_str(c_str);
                                    }
                                }
                            }
                        }
                    }
                    Ok(content)
                },
                Err(e) => Err(e.to_string())
            }
        });

        Ok(stream)
    }
}
