use crate::components::{api_key_setup::ApiKeySetup, chat::Chat, settings::Settings};
use crate::types::{ApiKeyStatus, ChatSettings};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"])]
    async fn invoke(cmd: &str, args: JsValue) -> JsValue;
}

#[function_component(App)]
pub fn app() -> Html {
    let api_key_status = use_state(|| ApiKeyStatus::Unchecked);
    let show_settings = use_state(|| false);
    let show_api_key_setup = use_state(|| false);
    let settings = use_state(|| ChatSettings::load_from_storage());

    // Check for existing API key on mount (only once)
    {
        let api_key_status = api_key_status.clone();
        use_effect_with((), move |_| {
            // Only check if status is still Unchecked (initial state)
            if matches!(*api_key_status, ApiKeyStatus::Unchecked) {
                spawn_local(async move {
                    let result = invoke("get_api_key_command", JsValue::NULL).await;

                    // Tauri unwraps the Result, so we get Option<String> directly
                    match serde_wasm_bindgen::from_value::<Option<String>>(result) {
                        Ok(Some(_)) => {
                            api_key_status.set(ApiKeyStatus::Valid);
                        }
                        Ok(None) => {
                            api_key_status.set(ApiKeyStatus::NotSet);
                        }
                        Err(_) => {
                            // Failed to deserialize - probably an error from backend
                            api_key_status.set(ApiKeyStatus::Invalid);
                        }
                    }
                });
            }

            || {}
        });
    }

    let on_key_saved = {
        let api_key_status = api_key_status.clone();
        let show_api_key_setup = show_api_key_setup.clone();
        Callback::from(move |_| {
            show_api_key_setup.set(false);
            // Set to Valid immediately since we just validated and saved it
            api_key_status.set(ApiKeyStatus::Valid);
        })
    };

    let toggle_settings = {
        let show_settings = show_settings.clone();
        Callback::from(move |_| {
            show_settings.set(!*show_settings);
        })
    };

    let on_settings_change = {
        let settings = settings.clone();
        Callback::from(move |new_settings: ChatSettings| {
            settings.set(new_settings);
        })
    };

    let on_manage_api_key = {
        let show_api_key_setup = show_api_key_setup.clone();
        let show_settings = show_settings.clone();
        Callback::from(move |_| {
            show_settings.set(false);
            show_api_key_setup.set(true);
        })
    };

    let close_settings = {
        let show_settings = show_settings.clone();
        Callback::from(move |_| {
            show_settings.set(false);
        })
    };

    let on_cancel_api_key_setup = {
        let show_api_key_setup = show_api_key_setup.clone();
        Callback::from(move |_| {
            show_api_key_setup.set(false);
        })
    };

    let has_valid_key = matches!(*api_key_status, ApiKeyStatus::Valid);
    let needs_setup = matches!(
        *api_key_status,
        ApiKeyStatus::NotSet | ApiKeyStatus::Invalid
    );

    html! {
        <div class="app">
            <header class="app-header">
                <h1>{"OpenAI Chat"}</h1>
                if has_valid_key {
                    <button
                        class="settings-button"
                        onclick={toggle_settings}
                        title="Settings"
                    >
                        {"⚙️"}
                    </button>
                }
            </header>

            <main class="app-main">
                if *show_api_key_setup || needs_setup {
                    <ApiKeySetup
                        on_key_saved={on_key_saved}
                        on_cancel={on_cancel_api_key_setup}
                        has_existing_key={has_valid_key}
                    />
                } else if has_valid_key {
                    <Chat settings={(*settings).clone()} />
                } else {
                    <div class="loading-state">
                        <p>{"Loading..."}</p>
                    </div>
                }
            </main>

            if *show_settings {
                <Settings
                    settings={(*settings).clone()}
                    on_settings_change={on_settings_change}
                    on_close={close_settings}
                    on_manage_api_key={on_manage_api_key}
                />
            }
        </div>
    }
}
