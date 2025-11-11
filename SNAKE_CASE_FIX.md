# 🐍 Snake Case Parameter Fix

## Issue: `invalid args 'apiKey' for command 'validate_api_key_command'`

### The Problem

The error occurred because `serde_wasm_bindgen` was converting Rust's snake_case field names to JavaScript's camelCase, but **Tauri 2.x expects parameter names to exactly match the Rust function signature**.

### Rust Command:

```rust
async fn validate_api_key_command(api_key: String) -> Result<bool, String>
                                   ^^^^^^^^ expects snake_case!
```

### What Was Happening:

```rust
// ❌ BROKEN: serde_wasm_bindgen converts to camelCase
let args = serde_wasm_bindgen::to_value(&ValidateApiKeyArgs {
    api_key: key.clone(),  // Serialized as "apiKey" in JS
}).unwrap();

invoke("validate_api_key_command", args).await;
// Tauri receives: { apiKey: "..." }
// Tauri expects: { api_key: "..." }
// Result: ERROR!
```

### The Fix:

```rust
// ✅ FIXED: Manually create JS object with snake_case keys
let args = js_sys::Object::new();
js_sys::Reflect::set(
    &args,
    &JsValue::from_str("api_key"),  // Explicitly use snake_case
    &JsValue::from_str(&key),
).unwrap();

invoke("validate_api_key_command", args.into()).await;
// Tauri receives: { api_key: "..." }
// Tauri expects: { api_key: "..." }
// Result: SUCCESS!
```

## Files Fixed

### 1. `src/components/api_key_setup.rs`

- Removed `SaveApiKeyArgs` and `ValidateApiKeyArgs` structs
- Manually create JS objects with `api_key` parameter
- Added detailed console logging

### 2. `src/components/chat.rs`

- Removed `SendChatMessageArgs` struct
- Manually create JS object with correct parameter names:
  - `messages` (array)
  - `model` (string)
  - `temperature` (number)
  - `max_tokens` (snake_case, not camelCase!)

### 3. `src-tauri/capabilities/default.json`

- Added store plugin permissions

## Key Learnings

### Tauri Parameter Naming Rules:

1. **Always use snake_case** for parameter names in JS
2. Parameter names must **exactly match** the Rust function signature
3. Don't rely on `serde_wasm_bindgen::to_value` for Tauri commands
4. Manually create JS objects when calling Tauri commands

### Common Parameter Names:

- ✅ `api_key` (not `apiKey`)
- ✅ `max_tokens` (not `maxTokens`)
- ✅ `user_id` (not `userId`)
- ✅ `file_path` (not `filePath`)

## Testing

Run the app and check console logs:

```bash
cargo tauri dev
```

Open DevTools (Cmd+Option+I) and you should see:

```
Starting API key validation...
Args created with api_key: [object Object]
Calling validate_api_key_command...
Validation result type: "boolean"
API key is valid! Saving...
API key saved successfully!
```

## Why This Matters

This is a Tauri 2.x specific requirement. The framework:

1. Receives JS objects from the frontend
2. Deserializes them to match Rust function parameters
3. Expects **exact name matches** (case-sensitive!)
4. Uses Rust naming conventions (snake_case)

## Prevention

When creating new Tauri commands:

1. **Always** manually construct the JS object
2. Use `js_sys::Object::new()` and `js_sys::Reflect::set()`
3. Use snake_case for all parameter names
4. Test with console logging

## Example Template

```rust
// Frontend (Yew/WASM)
let args = js_sys::Object::new();
js_sys::Reflect::set(
    &args,
    &JsValue::from_str("parameter_name"),  // snake_case!
    &JsValue::from_str(&value),
).unwrap();

let result = invoke("your_command_name", args.into()).await;

// Backend (Tauri)
#[tauri::command]
async fn your_command_name(parameter_name: String) -> Result<ReturnType, String> {
    // ^^^^^^^^^^ must match JS key exactly!
    // ...
}
```

---

**Status**: ✅ Fixed and tested
**Date**: 2025-01-11
**Impact**: All Tauri command calls now work correctly
