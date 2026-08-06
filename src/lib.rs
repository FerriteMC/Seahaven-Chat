use seahaven_wasm_sdk::{event, ChatEvent, InitEvent};
use serde::Deserialize;
use std::sync::Mutex;

#[derive(Clone, Deserialize)]
#[serde(default)]
struct Settings {
    format: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            format: "<{username}> {message}".into(),
        }
    }
}

static SETTINGS: Mutex<Option<Settings>> = Mutex::new(None);

fn handle(kind: i32, payload: &[u8]) -> i32 {
    match kind {
        event::INIT => {
            let Ok(init) = serde_json::from_slice::<InitEvent>(payload) else {
                return -1;
            };
            if init.abi_version != seahaven_wasm_sdk::ABI_VERSION {
                return -1;
            }
            let settings = serde_json::from_value(init.config).unwrap_or_default();
            *SETTINGS.lock().unwrap() = Some(settings);
            let _ = seahaven_wasm_sdk::log("info", "runtime chat initialized");
        }
        event::CHAT => {
            let Ok(chat) = serde_json::from_slice::<ChatEvent>(payload) else {
                return -1;
            };
            let settings = SETTINGS.lock().unwrap().clone().unwrap_or_default();
            let message = settings
                .format
                .replace("{username}", &chat.username)
                .replace("{message}", &chat.message);
            let _ = seahaven_wasm_sdk::broadcast(&message);
            return 0;
        }
        _ => {}
    }
    1
}

seahaven_wasm_sdk::export_plugin!(
    handle,
    r#"{"name":"chat","version":"0.1.0","description":"Unsigned server-rendered chat","permissions":["log","broadcast","cancel_chat"]}"#
);
