use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, WebviewWindow};

pub fn toggle_launcher(app: &AppHandle) {
    let Some(window) = app.get_webview_window("main") else { return; };
    if window.is_visible().unwrap_or(false) {
        request_hide(&window);
    } else {
        show_launcher(app, &window);
    }
}

pub fn show_launcher(app: &AppHandle, window: &WebviewWindow) {
    center_on_cursor_monitor(app, window);
    let _ = window.show();
    let _ = window.set_focus();
    let _ = window.emit("spotwin:shown", ());
}

pub fn request_hide(window: &WebviewWindow) {
    let _ = window.emit("spotwin:will-hide", ());
    let delayed_window = window.clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(150));
        let _ = delayed_window.hide();
        let _ = delayed_window.emit("spotwin:hidden", ());
    });
}

pub fn center_on_cursor_monitor(app: &AppHandle, window: &WebviewWindow) {
    let cursor = app.cursor_position().unwrap_or(PhysicalPosition::new(0.0, 0.0));
    let monitor = app
        .monitor_from_point(cursor.x, cursor.y)
        .ok()
        .flatten()
        .or_else(|| app.primary_monitor().ok().flatten());

    let Some(monitor) = monitor else { return; };
    let monitor_position = monitor.position();
    let monitor_size = monitor.size();
    let target_scale = monitor.scale_factor();
    let current_scale = window.scale_factor().unwrap_or(target_scale).max(0.1);
    let current_size = window.outer_size().unwrap_or_else(|_| tauri::PhysicalSize::new(760_u32, 180_u32));
    // Tauri reports window size in physical pixels; remap its logical dimensions to the target DPI.
    let target_width = ((current_size.width as f64 / current_scale) * target_scale).round() as i32;
    let target_height = ((current_size.height as f64 / current_scale) * target_scale).round() as i32;

    let x = monitor_position.x + ((monitor_size.width as i32 - target_width) / 2);
    let y = monitor_position.y + ((monitor_size.height as i32 - target_height) / 2);
    let _ = window.set_position(PhysicalPosition::new(x, y));
}

pub fn set_height(app: &AppHandle, height: f64) -> Result<(), String> {
    let window = app.get_webview_window("main").ok_or_else(|| "Окно main не найдено".to_string())?;
    let clamped = height.clamp(126.0, 590.0);
    window
        .set_size(tauri::LogicalSize::new(760.0, clamped))
        .map_err(|error| error.to_string())?;
    center_on_cursor_monitor(app, &window);
    Ok(())
}

pub fn hide_now(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.hide();
        let _ = window.emit("spotwin:hidden", ());
    }
}
