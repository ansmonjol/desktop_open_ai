use crate::types::ApiKeyStatus;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"])]
    async fn invoke(cmd: &str, args: JsValue) -> JsValue;
}

#[derive(Properties, PartialEq)]
pub struct ApiKeySetupProps {
    pub on_key_saved: Callback<()>,
    pub on_cancel: Callback<()>,
    pub has_existing_key: bool,
}

#[function_component(ApiKeySetup)]
pub fn api_key_setup(props: &ApiKeySetupProps) -> Html {
    let api_key_input = use_state(|| String::new());
    let status = use_state(|| ApiKeyStatus::NotSet);
    let error_message = use_state(|| String::new());

    let on_input = {
        let api_key_input = api_key_input.clone();
        Callback::from(move |e: InputEvent| {
            let input: web_sys::HtmlInputElement = e.target_unchecked_into();
            api_key_input.set(input.value());
        })
    };

    let on_save = {
        let api_key_input = api_key_input.clone();
        let status = status.clone();
        let error_message = error_message.clone();
        let on_key_saved = props.on_key_saved.clone();

        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            let key = (*api_key_input).clone();

            if key.is_empty() {
                error_message.set("Please enter an API key".to_string());
                return;
            }

            let status = status.clone();
            let error_message = error_message.clone();
            let on_key_saved = on_key_saved.clone();
            let api_key_input = api_key_input.clone();

            status.set(ApiKeyStatus::Checking);
            error_message.set(String::new());

            spawn_local(async move {
                // Create args as a JS object manually with camelCase key (Tauri v2 convention)
                let validate_args = js_sys::Object::new();
                js_sys::Reflect::set(
                    &validate_args,
                    &JsValue::from_str("apiKey"), // Use camelCase for Tauri v2
                    &JsValue::from_str(&key),
                )
                .unwrap();

                let is_valid_result =
                    invoke("validate_api_key_command", validate_args.into()).await;

                // Tauri unwraps the Result, so we just get bool on success
                match serde_wasm_bindgen::from_value::<bool>(is_valid_result.clone()) {
                    Ok(true) => {
                        // Key is valid, now save it
                        let save_args = js_sys::Object::new();
                        js_sys::Reflect::set(
                            &save_args,
                            &JsValue::from_str("apiKey"), // Use camelCase for Tauri v2
                            &JsValue::from_str(&key),
                        )
                        .unwrap();

                        let save_result = invoke("save_api_key_command", save_args.into()).await;

                        // Check if save was successful (Tauri returns null/undefined on Ok(()))
                        if save_result.is_null() || save_result.is_undefined() {
                            status.set(ApiKeyStatus::Valid);
                            api_key_input.set(String::new());
                            on_key_saved.emit(());
                        } else {
                            // Try to get error message
                            let err_msg = if let Ok(err) =
                                serde_wasm_bindgen::from_value::<String>(save_result)
                            {
                                format!("Failed to save: {}", err)
                            } else {
                                "Failed to save API key".to_string()
                            };
                            error_message.set(err_msg);
                            status.set(ApiKeyStatus::Invalid);
                        }
                    }
                    Ok(false) => {
                        status.set(ApiKeyStatus::Invalid);
                        error_message
                            .set("Invalid API key. Please check and try again.".to_string());
                    }
                    Err(e) => {
                        // This means the invoke failed or returned an error
                        let err_msg =
                            format!("Validation failed: {}. Check your internet connection.", e);
                        status.set(ApiKeyStatus::Invalid);
                        error_message.set(err_msg);
                    }
                }
            });
        })
    };

    let on_delete = {
        let error_message = error_message.clone();
        let on_key_saved = props.on_key_saved.clone();

        Callback::from(move |_| {
            let error_message = error_message.clone();
            let on_key_saved = on_key_saved.clone();

            spawn_local(async move {
                let result = invoke("delete_api_key_command", JsValue::NULL).await;

                if serde_wasm_bindgen::from_value::<Result<(), String>>(result).is_ok() {
                    on_key_saved.emit(());
                } else {
                    error_message.set("Failed to delete API key".to_string());
                }
            });
        })
    };

    let on_cancel = {
        let on_cancel = props.on_cancel.clone();
        Callback::from(move |_: MouseEvent| {
            on_cancel.emit(());
        })
    };

    let is_checking = matches!(*status, ApiKeyStatus::Checking);

    html! {
        <div class="api-key-setup">
            <div class="api-key-setup-content">
                <h2>{"OpenAI API Key Setup"}</h2>
                <p class="instructions">
                    {"To use this application, you need an OpenAI API key. "}
                    <a href="https://platform.openai.com/api-keys" target="_blank">
                        {"Get your API key here"}
                    </a>
                </p>

                if props.has_existing_key {
                    <div class="existing-key-notice">
                        <p class="existing-key-notice-text">{"✓ API key is configured"}</p>
                        <div class="button-group">
                            <button
                                type="button"
                                class="cancel-button"
                                onclick={on_cancel.clone()}
                            >
                                {"Back to Chat"}
                            </button>
                            <button
                                type="button"
                                class="delete-button"
                                onclick={on_delete}
                            >
                                {"Delete API Key"}
                            </button>
                        </div>
                    </div>
                } else {
                    <form onsubmit={on_save}>
                        <div class="form-group">
                            <label for="api-key-input">{"API Key:"}</label>
                            <input
                                id="api-key-input"
                                type="password"
                                value={(*api_key_input).clone()}
                                oninput={on_input}
                                placeholder="sk-..."
                                disabled={is_checking}
                                class="api-key-input"
                            />
                        </div>

                        if !error_message.is_empty() {
                            <div class="error-message">
                                {(*error_message).clone()}
                            </div>
                        }

                        <div class="button-group">
                            <button
                                type="submit"
                                disabled={is_checking}
                                class="save-button"
                            >
                                if is_checking {
                                    {"Validating..."}
                                } else {
                                    {"Save and Validate"}
                                }
                            </button>

                            if props.has_existing_key {
                                <button
                                    type="button"
                                    class="cancel-button"
                                    onclick={on_cancel.clone()}
                                    disabled={is_checking}
                                >
                                    {"Cancel"}
                                </button>
                            }
                        </div>
                    </form>
                }

                <div class="security-notice">
                    <small>
                        {"🔒 Your API key is stored securely and encrypted on your device. "}
                        {"It never leaves your computer except to communicate with OpenAI's API."}
                    </small>
                </div>
            </div>
        </div>
    }
}
