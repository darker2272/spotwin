mod commands;
mod indexer;
mod logging;
mod platform;

use indexer::AppEntry;
use log::{info, warn};
use std::path::PathBuf;
use std::sync::RwLock;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Emitter, Manager, WindowEvent};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

pub struct AppState {
    apps: RwLock<Vec<AppEntry>>,
    cache_path: PathBuf,
}

impl AppState {
    fn new(cache_path: PathBuf, apps: Vec<AppEntry>) -> Self {
        Self { apps: RwLock::new(apps), cache_path }
    }
}

fn install_tray(app: &mut tauri::App) -> tauri::Result<()> {
    let show = MenuItem::with_id(app, "open", "Открыть SpotWin", true, None::<&str>)?;
    let reload = MenuItem::with_id(app, "reload", "Обновить индекс", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Выход", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show, &reload, &quit])?;

    let mut tray_builder = TrayIconBuilder::new()
        .menu(&menu)
        .show_menu_on_left_click(true)
        .tooltip("SpotWin · Alt+Space");
    if let Some(icon) = app.default_window_icon() {
        tray_builder = tray_builder.icon(icon.clone());
    }
    tray_builder
        .on_menu_event(|app, event| match event.id().as_ref() {
            "open" => {
                if let Some(window) = app.get_webview_window("main") {
                    platform::show_launcher(app, &window);
                }
            }
            "reload" => {
                let state = app.state::<AppState>();
                match indexer::rebuild(&state.cache_path) {
                    Ok(entries) => {
                        let count = entries.len();
                        *state.apps.write().unwrap_or_else(|poisoned| poisoned.into_inner()) = entries;
                        info!("Tray requested index refresh: {count} shortcuts");
                        let _ = app.emit("spotwin:index-updated", ());
                    }
                    Err(error) => warn!("Tray index refresh failed: {error}"),
                }
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .build(app)?;
    Ok(())
}

fn register_hotkey(app: &AppHandle) {
    // Alt+Space is the preferred shortcut. A conflict is a recoverable condition.
    match app.global_shortcut().register("alt+space") {
        Ok(()) => info!("Global hotkey registered: Alt+Space"),
        Err(error) => {
            warn!("Alt+Space is unavailable ({error}); trying Ctrl+Shift+Space");
            match app.global_shortcut().register("ctrl+shift+space") {
                Ok(()) => info!("Fallback hotkey registered: Ctrl+Shift+Space"),
                Err(fallback_error) => warn!("No global hotkey registered: {fallback_error}"),
            }
        }
    }
}

pub fn run() {
    tauri::Builder::default()
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    if event.state() == ShortcutState::Pressed {
                        platform::toggle_launcher(app);
                    }
                })
                .build(),
        )
        .setup(|app| {
            let data_dir = dirs::data_local_dir()
                .unwrap_or_else(std::env::temp_dir)
                .join("SpotWin");
            if let Err(error) = logging::init(&data_dir) {
                eprintln!("SpotWin logging initialization failed: {error}");
            }

            let cache_path = indexer::cache_path();
            let cached_apps = indexer::load_cache(&cache_path);
            info!("Loaded {} cached Start Menu shortcuts", cached_apps.len());
            app.manage(AppState::new(cache_path.clone(), cached_apps));

            install_tray(app)?;
            register_hotkey(app.handle());

            if let Some(window) = app.get_webview_window("main") {
                let blur_window = window.clone();
                window.on_window_event(move |event| {
                    if matches!(event, WindowEvent::Focused(false)) {
                        let delayed_window = blur_window.clone();
                        std::thread::spawn(move || {
                            std::thread::sleep(std::time::Duration::from_millis(55));
                            if delayed_window.is_visible().unwrap_or(false)
                                && !delayed_window.is_focused().unwrap_or(false)
                            {
                                let _ = delayed_window.emit("spotwin:will-hide", ());
                                std::thread::sleep(std::time::Duration::from_millis(150));
                                if delayed_window.is_visible().unwrap_or(false)
                                    && !delayed_window.is_focused().unwrap_or(false)
                                {
                                    let _ = delayed_window.hide();
                                    let _ = delayed_window.emit("spotwin:hidden", ());
                                }
                            }
                        });
                    }
                });
            }

            // Refresh only the two Start Menu trees after launch; never enumerate an entire drive.
            let handle = app.handle().clone();
            std::thread::spawn(move || {
                match indexer::rebuild(&cache_path) {
                    Ok(entries) => {
                        let count = entries.len();
                        if let Some(state) = handle.try_state::<AppState>() {
                            *state.apps.write().unwrap_or_else(|poisoned| poisoned.into_inner()) = entries;
                        }
                        info!("Background Start Menu scan completed: {count} shortcuts");
                        let _ = handle.emit("spotwin:index-updated", ());
                    }
                    Err(error) => warn!("Background Start Menu scan failed: {error}"),
                }
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::search_apps,
            commands::rebuild_index,
            commands::launch_app,
            commands::copy_text,
            commands::hide_launcher,
            commands::set_window_height,
            commands::quit_app
        ])
        .run(tauri::generate_context!())
        .expect("error while running SpotWin");
}
