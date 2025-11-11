use crate::types::{ChatSettings, Message};
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlTextAreaElement;
use yew::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"])]
    async fn invoke(cmd: &str, args: JsValue) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "event"])]
    async fn listen(event: &str, handler: &JsValue) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "event"])]
    async fn once(event: &str, handler: &JsValue) -> JsValue;

    #[wasm_bindgen(js_namespace = console)]
    fn log(s: &str);
}

#[derive(Properties, PartialEq)]
pub struct ChatProps {
    pub settings: ChatSettings,
}

#[function_component(Chat)]
pub fn chat(props: &ChatProps) -> Html {
    let messages = use_state(|| Vec::<Message>::new());
    let input_value = use_state(|| String::new());
    let is_loading = use_state(|| false);
    let is_streaming = use_state(|| false);
    let error_message = use_state(|| String::new());
    let textarea_ref = use_node_ref();
    let messages_end_ref = use_node_ref();

    // Auto-scroll to bottom when messages change (new messages or content updates)
    {
        let messages_end_ref = messages_end_ref.clone();
        let messages_clone = messages.clone();
        use_effect_with(messages_clone, move |_| {
            if let Some(element) = messages_end_ref.cast::<web_sys::HtmlElement>() {
                element.scroll_into_view();
            }
            || ()
        });
    }

    let on_input = {
        let input_value = input_value.clone();
        Callback::from(move |e: InputEvent| {
            let textarea: HtmlTextAreaElement = e.target_unchecked_into();
            input_value.set(textarea.value());
        })
    };

    let send_message = {
        let input_value = input_value.clone();
        let messages = messages.clone();
        let is_loading = is_loading.clone();
        let is_streaming = is_streaming.clone();
        let error_message = error_message.clone();
        let settings = props.settings.clone();

        Callback::from(move |_| {
            let content = (*input_value).trim().to_string();

            if content.is_empty() || *is_loading || *is_streaming {
                return;
            }

            let user_message = Message::user(content);
            let mut conversation = (*messages).clone();
            conversation.push(user_message.clone());

            // Add placeholder for assistant message IMMEDIATELY
            conversation.push(Message::assistant(String::new()));

            messages.set(conversation.clone());
            input_value.set(String::new());
            is_loading.set(true);
            is_streaming.set(true); // Set streaming true immediately
            error_message.set(String::new());

            // Clone the conversation Vec (with placeholder) to use as base in chunk handler
            let conversation_base = conversation.clone();

            let messages_for_chunk = messages.clone();
            let is_loading = is_loading.clone();
            let is_streaming = is_streaming.clone();
            let error_message = error_message.clone();
            let settings = settings.clone();

            spawn_local(async move {
                // Build messages for API (include system prompt if set)
                let mut api_messages = Vec::new();

                if !settings.system_prompt.is_empty() {
                    api_messages.push(Message::system(settings.system_prompt.clone()));
                }

                api_messages.extend(conversation_base.clone());

                log("🚀 Starting stream setup...");
                log(&format!(
                    "📊 Conversation base count: {}",
                    conversation_base.len()
                ));

                // Setup event listeners for streaming
                // Use Rc<RefCell> to share mutable state across chunk handler invocations
                let conversation_state = Rc::new(RefCell::new(conversation_base.clone()));

                let chunk_handler = {
                    let conversation_state = conversation_state.clone();
                    let messages_for_chunk = messages_for_chunk.clone();

                    Closure::wrap(Box::new(move |event: JsValue| {
                        log("🔥 Chunk received!");

                        // Extract payload from event
                        if let Ok(payload) =
                            js_sys::Reflect::get(&event, &JsValue::from_str("payload"))
                        {
                            if let Ok(chunk) = serde_wasm_bindgen::from_value::<String>(payload) {
                                log(&format!("📦 Chunk content: '{}'", chunk));

                                // Borrow the shared conversation state mutably
                                let mut conv = conversation_state.borrow_mut();
                                log(&format!("📊 Messages count: {}", conv.len()));

                                // Get the last message (assistant) and append the chunk
                                if let Some(last) = conv.last_mut() {
                                    log(&format!(
                                        "🎯 Last message role: {}, current content length: {}",
                                        last.role,
                                        last.content.len()
                                    ));
                                    if last.role.as_str() == "assistant" {
                                        // Append the chunk to accumulate content
                                        last.content.push_str(&chunk);
                                        log(&format!(
                                            "✅ New content length: {}",
                                            last.content.len()
                                        ));
                                    } else {
                                        log(&format!(
                                            "⚠️ Last message is NOT assistant, it's: {}",
                                            last.role
                                        ));
                                    }
                                } else {
                                    log("❌ No last message found!");
                                }

                                // Trigger Yew re-render by setting the state
                                messages_for_chunk.set(conv.clone());
                                log("✨ Messages updated and set!");
                            } else {
                                log("❌ Failed to deserialize chunk");
                            }
                        } else {
                            log("❌ Failed to get payload from event");
                        }
                    }) as Box<dyn Fn(JsValue)>)
                };

                let is_loading_for_done = is_loading.clone();
                let is_streaming_for_done = is_streaming.clone();

                let done_handler = Closure::wrap(Box::new(move |_event: JsValue| {
                    log("🏁 Stream done!");
                    is_loading_for_done.set(false);
                    is_streaming_for_done.set(false);
                }) as Box<dyn Fn(JsValue)>);

                let messages_for_error = messages_for_chunk.clone();
                let is_loading_for_error = is_loading.clone();
                let is_streaming_for_error = is_streaming.clone();
                let error_message_for_error = error_message.clone();

                let error_handler = Closure::wrap(Box::new(move |event: JsValue| {
                    log("❌ Stream error!");
                    is_loading_for_error.set(false);
                    is_streaming_for_error.set(false);

                    // Remove the empty assistant message on error
                    let mut conv = (*messages_for_error).clone();
                    if let Some(last) = conv.last() {
                        if last.role.as_str() == "assistant" && last.content.is_empty() {
                            log("🗑️ Removing empty assistant message");
                            conv.pop();
                            messages_for_error.set(conv);
                        }
                    }

                    if let Ok(payload) = js_sys::Reflect::get(&event, &JsValue::from_str("payload"))
                    {
                        if let Ok(err) = serde_wasm_bindgen::from_value::<String>(payload) {
                            log(&format!("💥 Error message: {}", err));
                            error_message_for_error.set(format!("Streaming error: {}", err));
                        }
                    }
                }) as Box<dyn Fn(JsValue)>);

                // Register event listeners
                let _ = listen("chat-stream-chunk", chunk_handler.as_ref().unchecked_ref()).await;
                let _ = once("chat-stream-done", done_handler.as_ref().unchecked_ref()).await;
                let _ = once("chat-stream-error", error_handler.as_ref().unchecked_ref()).await;

                // Keep closures alive
                chunk_handler.forget();
                done_handler.forget();
                error_handler.forget();

                // Manually create args object with camelCase keys for Tauri v2
                let args = js_sys::Object::new();

                // Serialize messages array
                let messages_js = serde_wasm_bindgen::to_value(&api_messages).unwrap();
                js_sys::Reflect::set(&args, &JsValue::from_str("messages"), &messages_js).unwrap();

                js_sys::Reflect::set(
                    &args,
                    &JsValue::from_str("model"),
                    &JsValue::from_str(&settings.model),
                )
                .unwrap();

                js_sys::Reflect::set(
                    &args,
                    &JsValue::from_str("temperature"),
                    &JsValue::from_f64(settings.temperature as f64),
                )
                .unwrap();

                js_sys::Reflect::set(
                    &args,
                    &JsValue::from_str("maxTokens"), // camelCase for Tauri v2
                    &JsValue::from_f64(settings.max_tokens as f64),
                )
                .unwrap();

                // Call streaming command
                let result = invoke("send_chat_message_stream", args.into()).await;

                // Check if the command was initiated successfully
                if let Err(e) = serde_wasm_bindgen::from_value::<()>(result) {
                    error_message.set(format!("Failed to start streaming: {}", e));
                    is_loading.set(false);
                }
            });
        })
    };

    let on_keydown = {
        let send_message = send_message.clone();
        Callback::from(move |e: KeyboardEvent| {
            if e.key() == "Enter" && !e.shift_key() {
                e.prevent_default();
                send_message.emit(());
            }
        })
    };

    let on_submit = {
        let send_message = send_message.clone();
        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            send_message.emit(());
        })
    };

    let clear_chat = {
        let messages = messages.clone();
        let error_message = error_message.clone();
        Callback::from(move |_| {
            messages.set(Vec::new());
            error_message.set(String::new());
        })
    };

    html! {
        <div class="chat-container">
            <div class="chat-header">
                <h2>{"Chat"}</h2>
                <button
                    type="button"
                    class="clear-button"
                    onclick={clear_chat}
                    disabled={messages.is_empty()}
                >
                    {"Clear Chat"}
                </button>
            </div>

            <div class="messages-container">
                if messages.is_empty() && !*is_loading {
                    <div class="empty-state">
                        <p>{"Start a conversation with ChatGPT"}</p>
                        <p class="model-info">{format!("Model: {}", props.settings.model)}</p>
                    </div>
                }

                {for messages.iter().enumerate().map(|(idx, msg)| {
                    let is_user = msg.role == "user";
                    let is_system = msg.role == "system";
                    let is_last = idx == messages.len() - 1;
                    let is_streaming_this = is_last && *is_streaming;

                    html! {
                        <div class={classes!("message", if is_user { "user-message" } else if is_system { "system-message" } else { "assistant-message" })}>
                            <div class="message-role">
                                {if is_user { "You" } else if is_system { "System" } else { "Assistant" }}
                            </div>
                            <div class="message-content">
                                {msg.content.clone()}
                                {if is_streaming_this {
                                    html! { <span class="cursor-blink">{"▊"}</span> }
                                } else {
                                    html! {}
                                }}
                            </div>
                        </div>
                    }
                })}

                if *is_loading && !*is_streaming {
                    <div class="message assistant-message loading">
                        <div class="message-role">{"Assistant"}</div>
                        <div class="message-content">
                            <div class="loading-dots">
                                <span>{"."}</span>
                                <span>{"."}</span>
                                <span>{"."}</span>
                            </div>
                        </div>
                    </div>
                }

                <div ref={messages_end_ref}></div>
            </div>

            if !error_message.is_empty() {
                <div class="chat-error">
                    {(*error_message).clone()}
                </div>
            }

            <form class="chat-input-form" onsubmit={on_submit}>
                <textarea
                    ref={textarea_ref}
                    class="chat-input"
                    placeholder={if *is_streaming { "Receiving response..." } else { "Type your message... (Enter to send, Shift+Enter for new line)" }}
                    value={(*input_value).clone()}
                    oninput={on_input}
                    onkeydown={on_keydown}
                    disabled={*is_loading || *is_streaming}
                    rows="3"
                />
                <button
                    type="submit"
                    class="send-button"
                    disabled={input_value.trim().is_empty() || *is_loading || *is_streaming}
                >
                    {if *is_streaming { "Receiving..." } else { "Send" }}
                </button>
            </form>
        </div>
    }
}
