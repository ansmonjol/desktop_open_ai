use anyhow::Result;
use tauri::AppHandle;
use tauri_plugin_store::StoreExt;

const STORE_FILE: &str = "settings.json";
const API_KEY_FIELD: &str = "openai_api_key";

/// Save the API key to encrypted storage
pub fn save_api_key(app: &AppHandle, api_key: String) -> Result<()> {
    let store = app.store(STORE_FILE)?;

    store.set(API_KEY_FIELD, serde_json::Value::String(api_key));
    store.save()?;

    Ok(())
}

/// Retrieve the stored API key
pub fn get_api_key(app: &AppHandle) -> Result<Option<String>> {
    let store = app.store(STORE_FILE)?;

    match store.get(API_KEY_FIELD) {
        Some(value) => {
            if let Some(key) = value.as_str() {
                Ok(Some(key.to_string()))
            } else {
                Ok(None)
            }
        }
        None => Ok(None),
    }
}

/// Delete the stored API key
pub fn delete_api_key(app: &AppHandle) -> Result<()> {
    let store = app.store(STORE_FILE)?;

    store.delete(API_KEY_FIELD);
    store.save()?;

    Ok(())
}

/// Validate an API key by making a test request to OpenAI
pub async fn validate_api_key(api_key: &str) -> Result<bool> {
    let client = reqwest::Client::new();

    let response = client
        .get("https://api.openai.com/v1/models")
        .header("Authorization", format!("Bearer {}", api_key))
        .send()
        .await?;

    Ok(response.status().is_success())
}
