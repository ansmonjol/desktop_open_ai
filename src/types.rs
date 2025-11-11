use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Message {
    pub role: String,
    pub content: String,
    pub timestamp: f64,
}

impl Message {
    pub fn new(role: String, content: String) -> Self {
        let timestamp = js_sys::Date::now();
        Self {
            role,
            content,
            timestamp,
        }
    }

    pub fn user(content: String) -> Self {
        Self::new("user".to_string(), content)
    }

    pub fn assistant(content: String) -> Self {
        Self::new("assistant".to_string(), content)
    }

    pub fn system(content: String) -> Self {
        Self::new("system".to_string(), content)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChatSettings {
    pub model: String,
    pub temperature: f32,
    pub max_tokens: u32,
    pub system_prompt: String,
}

impl Default for ChatSettings {
    fn default() -> Self {
        Self {
            model: "gpt-4o-mini".to_string(), // The cheapest and fastest available model
            temperature: 0.7,
            max_tokens: 2000,
            system_prompt: String::new(),
        }
    }
}

impl ChatSettings {
    pub fn load_from_storage() -> Self {
        if let Some(window) = web_sys::window() {
            if let Ok(Some(storage)) = window.local_storage() {
                if let Ok(Some(settings_str)) = storage.get_item("chat_settings") {
                    if let Ok(settings) = serde_json::from_str(&settings_str) {
                        return settings;
                    }
                }
            }
        }
        Self::default()
    }

    pub fn save_to_storage(&self) {
        if let Some(window) = web_sys::window() {
            if let Ok(Some(storage)) = window.local_storage() {
                if let Ok(settings_str) = serde_json::to_string(self) {
                    let _ = storage.set_item("chat_settings", settings_str.as_str());
                }
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ApiKeyStatus {
    Unchecked,
    Checking,
    Valid,
    Invalid,
    NotSet,
}
