use tauri::{AppHandle, Manager, WebviewWindow};

use crate::config::AppConfig;

pub fn get_main_window(app: &AppHandle) -> Option<WebviewWindow> {
    app.get_webview_window("main")
}

pub fn apply_window_position(app: &AppHandle, cfg: &AppConfig) {
    if let Some(win) = get_main_window(app) {
        let _ = win.set_position(tauri::LogicalPosition::new(cfg.window.x, cfg.window.y));
    }
}

pub fn remember_window_position(app: &AppHandle, cfg: &mut AppConfig) {
    if let Some(win) = get_main_window(app) {
        if let Ok(pos) = win.outer_position() {
            cfg.window.x = pos.x as f64;
            cfg.window.y = pos.y as f64;
        }
    }
}

pub fn show_window(app: &AppHandle) {
    if let Some(win) = get_main_window(app) {
        let _ = win.show();
        let _ = win.unminimize();
        let _ = win.set_focus();
    }
}

pub fn hide_window(app: &AppHandle) {
    if let Some(win) = get_main_window(app) {
        let _ = win.hide();
    }
}

pub fn toggle_window(app: &AppHandle) {
    if let Some(win) = get_main_window(app) {
        if win.is_visible().unwrap_or(false) {
            let _ = win.hide();
        } else {
            let _ = win.show();
            let _ = win.set_focus();
        }
    }
}

pub fn show_about_window(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("about") {
        let _ = win.show();
        let _ = win.unminimize();
        let _ = win.set_focus();
    }
}
