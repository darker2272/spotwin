use crate::indexer::{self, AppEntry, SearchHit};
use crate::platform;
use crate::AppState;
use log::{error, info};
use tauri::{AppHandle, Emitter, State};

#[tauri::command]
pub fn search_apps(query: String, state: State<'_, AppState>) -> Vec<SearchHit> {
    let apps = state.apps.read().unwrap_or_else(|poisoned| poisoned.into_inner());
    indexer::search(&apps, &query, 6)
}

#[tauri::command]
pub fn rebuild_index(app: AppHandle, state: State<'_, AppState>) -> Result<usize, String> {
    let entries = indexer::rebuild(&state.cache_path)?;
    let count = entries.len();
    *state.apps.write().unwrap_or_else(|poisoned| poisoned.into_inner()) = entries;
    info!("Start Menu index rebuilt: {count} shortcuts");
    let _ = app.emit("spotwin:index-updated", ());
    Ok(count)
}

#[tauri::command]
pub fn launch_app(id: String, app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    let entry: AppEntry = {
        let apps = state.apps.read().unwrap_or_else(|poisoned| poisoned.into_inner());
        apps.iter().find(|entry| entry.id == id).cloned().ok_or_else(|| "Приложение не найдено в индексе. Выполните > reload".to_string())?
    };

    open::that(&entry.path).map_err(|error| {
        error!("Failed to launch {}: {error}", entry.path);
        format!("Не удалось запустить {}: {error}", entry.name)
    })?;
    info!("Launched {}", entry.name);
    platform::hide_now(&app);
    Ok(())
}

#[tauri::command]
pub fn copy_text(text: String) -> Result<(), String> {
    let mut clipboard = arboard::Clipboard::new().map_err(|error| error.to_string())?;
    clipboard.set_text(text).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn hide_launcher(app: AppHandle) {
    platform::hide_now(&app);
}

#[tauri::command]
pub fn set_window_height(app: AppHandle, height: f64) -> Result<(), String> {
    platform::set_height(&app, height)
}

#[tauri::command]
pub fn quit_app(app: AppHandle) {
    info!("Quit requested from launcher");
    app.exit(0);
}
