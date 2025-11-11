mod api_key_manager;
mod openai_client;

use api_key_manager::{delete_api_key, get_api_key, save_api_key, validate_api_key};
use futures::StreamExt;
use openai_client::{send_chat_completion, send_chat_completion_stream, ChatMessage};
use tauri::{AppHandle, Emitter};

// API Key Management Commands

#[tauri::command]
async fn save_api_key_command(app: AppHandle, api_key: String) -> Result<(), String> {
    save_api_key(&app, api_key).map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_api_key_command(app: AppHandle) -> Result<Option<String>, String> {
    get_api_key(&app).map_err(|e| e.to_string())
}

#[tauri::command]
async fn validate_api_key_command(api_key: String) -> Result<bool, String> {
    validate_api_key(&api_key).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn delete_api_key_command(app: AppHandle) -> Result<(), String> {
    delete_api_key(&app).map_err(|e| e.to_string())
}

// Chat Commands

#[tauri::command]
async fn send_chat_message(
    app: AppHandle,
    messages: Vec<ChatMessage>,
    model: String,
    temperature: Option<f32>,
    max_tokens: Option<u32>,
) -> Result<String, String> {
    // Get the stored API key
    let api_key = match get_api_key(&app) {
        Ok(Some(key)) => key,
        Ok(None) => return Err("No API key configured".to_string()),
        Err(e) => return Err(e.to_string()),
    };

    // Send the chat completion request
    send_chat_completion(&api_key, messages, model, temperature, max_tokens)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn send_chat_message_stream(
    app: AppHandle,
    messages: Vec<ChatMessage>,
    model: String,
    temperature: Option<f32>,
    max_tokens: Option<u32>,
) -> Result<(), String> {
    // Get the stored API key
    let api_key = match get_api_key(&app) {
        Ok(Some(key)) => key,
        Ok(None) => return Err("No API key configured".to_string()),
        Err(e) => return Err(e.to_string()),
    };

    // Clone app for the async block
    let app_clone = app.clone();

    // Spawn a task to handle the stream
    tokio::spawn(async move {
        match send_chat_completion_stream(&api_key, messages, model, temperature, max_tokens).await
        {
            Ok(mut stream) => {
                // Process each chunk from the stream
                while let Some(chunk_result) = stream.next().await {
                    match chunk_result {
                        Ok(text) => {
                            // Emit chunk event to frontend
                            if let Err(e) = app_clone.emit("chat-stream-chunk", text) {
                                eprintln!("Failed to emit chunk: {}", e);
                                let _ = app_clone.emit("chat-stream-error", e.to_string());
                                return;
                            }
                        }
                        Err(e) => {
                            // Emit error event
                            let _ = app_clone.emit("chat-stream-error", e.to_string());
                            return;
                        }
                    }
                }
                // Emit done event when stream completes
                let _ = app_clone.emit("chat-stream-done", ());
            }
            Err(e) => {
                // Emit error event if stream creation fails
                let _ = app_clone.emit("chat-stream-error", e.to_string());
            }
        }
    });

    // Return immediately - chunks will be sent via events
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_store::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            save_api_key_command,
            get_api_key_command,
            validate_api_key_command,
            delete_api_key_command,
            send_chat_message,
            send_chat_message_stream,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
