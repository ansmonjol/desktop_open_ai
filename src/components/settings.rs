use crate::types::ChatSettings;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct SettingsProps {
    pub settings: ChatSettings,
    pub on_settings_change: Callback<ChatSettings>,
    pub on_close: Callback<()>,
    pub on_manage_api_key: Callback<()>,
}

#[function_component(Settings)]
pub fn settings(props: &SettingsProps) -> Html {
    let local_settings = use_state(|| props.settings.clone());

    let on_model_change = {
        let local_settings = local_settings.clone();
        Callback::from(move |e: yew::Event| {
            let select: web_sys::HtmlSelectElement = e.target_unchecked_into();
            let mut settings = (*local_settings).clone();
            settings.model = select.value();
            local_settings.set(settings);
        })
    };

    let on_temperature_change = {
        let local_settings = local_settings.clone();
        Callback::from(move |e: InputEvent| {
            let input: web_sys::HtmlInputElement = e.target_unchecked_into();
            if let Ok(temp) = input.value().parse::<f32>() {
                let mut settings = (*local_settings).clone();
                settings.temperature = temp;
                local_settings.set(settings);
            }
        })
    };

    let on_max_tokens_change = {
        let local_settings = local_settings.clone();
        Callback::from(move |e: yew::Event| {
            let input: web_sys::HtmlInputElement = e.target_unchecked_into();
            if let Ok(tokens) = input.value().parse::<u32>() {
                let mut settings = (*local_settings).clone();
                settings.max_tokens = tokens;
                local_settings.set(settings);
            }
        })
    };

    let on_system_prompt_change = {
        let local_settings = local_settings.clone();
        Callback::from(move |e: InputEvent| {
            let textarea: web_sys::HtmlTextAreaElement = e.target_unchecked_into();
            let mut settings = (*local_settings).clone();
            settings.system_prompt = textarea.value();
            local_settings.set(settings);
        })
    };

    let on_save = {
        let local_settings = local_settings.clone();
        let on_settings_change = props.on_settings_change.clone();
        let on_close = props.on_close.clone();
        Callback::from(move |e: MouseEvent| {
            e.prevent_default();
            let settings = (*local_settings).clone();
            settings.save_to_storage();
            on_settings_change.emit(settings);
            on_close.emit(());
        })
    };

    let on_reset = {
        let local_settings = local_settings.clone();
        Callback::from(move |_| {
            local_settings.set(ChatSettings::default());
        })
    };

    let on_close_click = {
        let on_close = props.on_close.clone();
        Callback::from(move |_| {
            on_close.emit(());
        })
    };

    let on_manage_key = {
        let on_manage_api_key = props.on_manage_api_key.clone();
        Callback::from(move |_| {
            on_manage_api_key.emit(());
        })
    };

    html! {
        <div class="settings-overlay">
            <div class="settings-panel">
                <div class="settings-header">
                    <h2>{"Settings"}</h2>
                    <button
                        type="button"
                        class="close-button"
                        onclick={on_close_click}
                    >
                        {"×"}
                    </button>
                </div>

                <div class="settings-content">
                    <div class="setting-group">
                        <label for="model-select">{"Model"}</label>
                        <select
                            id="model-select"
                            value={local_settings.model.clone()}
                            onchange={on_model_change}
                        >
                            <option value="gpt-4o-mini">{"GPT-4o Mini (Cheapest & Fast)"}</option>
                            <option value="gpt-4o">{"GPT-4o (Best Quality)"}</option>
                            <option value="gpt-3.5-turbo">{"GPT-3.5 Turbo (Legacy)"}</option>
                            <option value="gpt-4-turbo">{"GPT-4 Turbo (Legacy)"}</option>
                        </select>
                        <small>{"Choose the AI model to use for conversations"}</small>
                    </div>

                    <div class="setting-group">
                        <label for="temperature-input">
                            {format!("Temperature: {:.1}", local_settings.temperature)}
                        </label>
                        <input
                            id="temperature-input"
                            type="range"
                            min="0"
                            max="2"
                            step="0.1"
                            value={local_settings.temperature.to_string()}
                            oninput={on_temperature_change}
                        />
                        <small>
                            {"Lower values make output more focused and deterministic. "}
                            {"Higher values make it more creative and random."}
                        </small>
                    </div>

                    <div class="setting-group">
                        <label for="max-tokens-input">{"Max Tokens"}</label>
                        <input
                            id="max-tokens-input"
                            type="number"
                            min="100"
                            max="4096"
                            step="100"
                            value={local_settings.max_tokens.to_string()}
                            onchange={on_max_tokens_change}
                        />
                        <small>{"Maximum length of the response (100-4096)"}</small>
                    </div>

                    <div class="setting-group">
                        <label for="system-prompt-input">{"System Prompt (Optional)"}</label>
                        <textarea
                            id="system-prompt-input"
                            rows="4"
                            value={local_settings.system_prompt.clone()}
                            oninput={on_system_prompt_change}
                            placeholder="e.g., You are a helpful assistant that speaks like a pirate..."
                        />
                        <small>
                            {"Set custom instructions that apply to every conversation"}
                        </small>
                    </div>

                    <div class="setting-group">
                        <label>{"API Key Management"}</label>
                        <button
                            type="button"
                            class="manage-key-button"
                            onclick={on_manage_key}
                        >
                            {"Manage API Key"}
                        </button>
                        <small>{"View, update, or delete your stored OpenAI API key"}</small>
                    </div>
                </div>

                <div class="settings-footer">
                    <button
                        type="button"
                        class="reset-button"
                        onclick={on_reset}
                    >
                        {"Reset to Defaults"}
                    </button>
                    <button
                        type="button"
                        class="save-button"
                        onclick={on_save}
                    >
                        {"Save Settings"}
                    </button>
                </div>
            </div>
        </div>
    }
}
