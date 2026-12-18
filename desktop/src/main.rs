#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use agan::{
    agent,
    provider::{Client, Provider},
};
use serde::Deserialize;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    service: String,
    endpoint: String,
    consent: bool,
    model: String,
    mode: String,
    task: String,
    source: Option<String>,
    history: Vec<(String, String)>,
}
fn process(r: Request) -> Result<String, String> {
    let service = match r.service.as_str() {
        "local" => Provider::Local,
        "openai" => Provider::Openai,
        "openrouter" => Provider::Openrouter,
        _ => return Err("Unknown service".into()),
    };
    let client = Client::new(service, &r.endpoint, r.consent).map_err(|e| e.to_string())?;
    if r.mode == "models" {
        return client
            .models()
            .map(|ids| ids.join("\n"))
            .map_err(|e| e.to_string());
    }
    if r.mode == "agent" {
        return agent::run(&client, &r.model, &r.task, r.source.as_deref())
            .map_err(|e| e.to_string());
    }
    if r.mode != "chat"
        || r.source.is_some()
        || r.history.len() > 12
        || r.task.len() > 8192
        || r.task.trim().is_empty()
    {
        return Err("Check the message or start a new chat.".into());
    }
    let mut turns = vec![
        serde_json::json!({"role":"system","content":"You are Agan. No tools are available in chat."}),
    ];
    for (q, a) in r.history {
        turns.push(serde_json::json!({"role":"user","content":q}));
        turns.push(serde_json::json!({"role":"assistant","content":a}));
    }
    turns.push(serde_json::json!({"role":"user","content":r.task}));
    if serde_json::to_vec(&turns).unwrap().len() > 32768 {
        return Err("Context full. Start a new chat.".into());
    }
    client.complete(&r.model, &turns).map_err(|e| e.to_string())
}
#[tauri::command]
async fn submit(window: tauri::Window, request: Request) -> Result<String, String> {
    if window.label() != "main" {
        return Err("Unknown window".into());
    }
    tauri::async_runtime::spawn_blocking(move || process(request))
        .await
        .map_err(|_| "Worker stopped".to_string())?
}
fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![submit])
        .run(tauri::generate_context!())
        .expect("AGAN could not open the desktop window");
}
