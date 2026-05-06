// Prevents additional console window on Windows in release
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::Manager;
use voidvault_core::VaultContainer;
use std::sync::Mutex;

struct AppState {
    container: Mutex<Option<VaultContainer>>,
}

#[tauri::command]
fn open_vault(state: tauri::State<AppState>, path: String, password: String) -> Result<bool, String> {
    let container = VaultContainer::open(&path, &password).map_err(|e| e.to_string())?;
    *state.container.lock().unwrap() = Some(container);
    Ok(true)
}

#[tauri::command]
fn get_entry(state: tauri::State<AppState>, name: String) -> Result<String, String> {
    let guard = state.container.lock().unwrap();
    let container = guard.as_ref().ok_or("容器未打开")?;
    match container.get_entry(&name) {
        Some(data) => {
            let mut result = String::new();
            data.expose(|bytes| result = String::from_utf8_lossy(bytes).to_string());
            Ok(result)
        }
        None => Err("未找到条目".into()),
    }
}

#[tauri::command]
fn add_entry(state: tauri::State<AppState>, name: String, data: String) -> Result<(), String> {
    let mut guard = state.container.lock().unwrap();
    let container = guard.as_mut().ok_or("容器未打开")?;
    container.add_entry(&name, data.as_bytes()).map_err(|e| e.to_string())
}

fn main() {
    tauri::Builder::default()
        .manage(AppState {
            container: Mutex::new(None),
        })
        .invoke_handler(tauri::generate_handler![open_vault, get_entry, add_entry])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}