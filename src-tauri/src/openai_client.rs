use anyhow::{anyhow, Result};
use futures::stream::{Stream, StreamExt};
use serde::{Deserialize, Serialize};
use std::pin::Pin;

const OPENAI_API_URL: &str = "https://api.openai.com/v1/chat/completions";

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Serialize)]
pub struct ChatCompletionRequest {
    pub model: String,
    pub messages: Vec<ChatMessage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<u32>,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
pub struct ChatCompletionResponse {
    pub id: String,
    pub object: String,
    pub created: u64,
    pub model: String,
    pub choices: Vec<Choice>,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
pub struct Choice {
    pub index: u32,
    pub message: ChatMessage,
    pub finish_reason: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ErrorResponse {
    pub error: ErrorDetail,
}

#[derive(Debug, Deserialize)]
pub struct ErrorDetail {
    pub message: String,
    #[serde(rename = "type")]
    pub error_type: String,
}

/// Send a chat completion request to OpenAI
pub async fn send_chat_completion(
    api_key: &str,
    messages: Vec<ChatMessage>,
    model: String,
    temperature: Option<f32>,
    max_tokens: Option<u32>,
) -> Result<String> {
    let client = reqwest::Client::new();

    let request = ChatCompletionRequest {
        model,
        messages,
        temperature,
        max_tokens,
    };

    let response = client
        .post(OPENAI_API_URL)
        .header("Authorization", format!("Bearer {}", api_key))
        .header("Content-Type", "application/json")
        .json(&request)
        .send()
        .await?;

    if !response.status().is_success() {
        let error_body = response.text().await?;

        // Try to parse as OpenAI error
        if let Ok(error_response) = serde_json::from_str::<ErrorResponse>(&error_body) {
            return Err(anyhow!(
                "OpenAI API Error ({}): {}",
                error_response.error.error_type,
                error_response.error.message
            ));
        }

        return Err(anyhow!("API request failed: {}", error_body));
    }

    let completion: ChatCompletionResponse = response.json().await?;

    if let Some(choice) = completion.choices.first() {
        Ok(choice.message.content.clone())
    } else {
        Err(anyhow!("No response from OpenAI"))
    }
}

// Streaming structures
#[derive(Debug, Serialize)]
pub struct ChatCompletionStreamRequest {
    pub model: String,
    pub messages: Vec<ChatMessage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<u32>,
    pub stream: bool,
}

#[derive(Debug, Deserialize)]
pub struct StreamResponse {
    pub choices: Vec<StreamChoice>,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
pub struct StreamChoice {
    pub delta: Delta,
    pub finish_reason: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct Delta {
    pub content: Option<String>,
}

pub type ChatCompletionStream = Pin<Box<dyn Stream<Item = Result<String>> + Send>>;

/// Send a streaming chat completion request to OpenAI
/// Returns a Stream of text chunks
pub async fn send_chat_completion_stream(
    api_key: &str,
    messages: Vec<ChatMessage>,
    model: String,
    temperature: Option<f32>,
    max_tokens: Option<u32>,
) -> Result<ChatCompletionStream> {
    let client = reqwest::Client::new();

    let request = ChatCompletionStreamRequest {
        model,
        messages,
        temperature,
        max_tokens,
        stream: true,
    };

    let response = client
        .post(OPENAI_API_URL)
        .header("Authorization", format!("Bearer {}", api_key))
        .header("Content-Type", "application/json")
        .json(&request)
        .send()
        .await?;

    if !response.status().is_success() {
        let error_body = response.text().await?;

        // Try to parse as OpenAI error
        if let Ok(error_response) = serde_json::from_str::<ErrorResponse>(&error_body) {
            return Err(anyhow!(
                "OpenAI API Error ({}): {}",
                error_response.error.error_type,
                error_response.error.message
            ));
        }

        return Err(anyhow!("API request failed: {}", error_body));
    }

    // Convert bytes stream to text chunks
    let stream = response.bytes_stream();

    let text_stream = stream
        .map(|chunk_result| {
            match chunk_result {
                Ok(bytes) => {
                    let text = String::from_utf8_lossy(&bytes).to_string();

                    // Parse SSE format: "data: {...}\n\n"
                    let mut content = String::new();

                    for line in text.lines() {
                        // Skip empty lines
                        if line.trim().is_empty() {
                            continue;
                        }

                        if line.starts_with("data: ") {
                            let data = &line[6..]; // Skip "data: "

                            // Check for [DONE] marker
                            if data.trim() == "[DONE]" {
                                continue;
                            }

                            // Try to parse the JSON chunk
                            if let Ok(stream_response) =
                                serde_json::from_str::<StreamResponse>(data)
                            {
                                if let Some(choice) = stream_response.choices.first() {
                                    if let Some(text) = &choice.delta.content {
                                        content.push_str(text);
                                    }
                                }
                            }
                        }
                    }

                    // Return content (can be empty, will be filtered later)
                    Ok(content)
                }
                Err(e) => Err(anyhow!("Stream error: {}", e)),
            }
        })
        .filter_map(|result| async move {
            match result {
                Ok(text) if !text.is_empty() => Some(Ok(text)),
                Ok(_) => None, // Skip empty chunks (normal - some chunks don't have content)
                Err(e) => Some(Err(e)),
            }
        });

    Ok(Box::pin(text_stream))
}
