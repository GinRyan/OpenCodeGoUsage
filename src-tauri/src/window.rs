use tauri::{AppHandle, Manager, WebviewWindow, WebviewUrl, WindowEvent};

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

/// Show the About window. The window is created lazily on first use so that
/// startup is not blocked by loading the about page.
pub fn show_about_window(app: &AppHandle) {
    // If the window already exists, just show it.
    if let Some(win) = app.get_webview_window("about") {
        let _ = win.show();
        let _ = win.unminimize();
        let _ = win.set_focus();
        return;
    }

    // Otherwise create it lazily.
    let builder = tauri::WebviewWindowBuilder::new(
        app,
        "about",
        WebviewUrl::App("about.html".into()),
    )
    .title("关于 OpenCode Go Usage")
    .inner_size(420.0, 520.0)
    .min_inner_size(360.0, 460.0)
    .resizable(false)
    .decorations(true)
    .always_on_top(true)
    .skip_taskbar(true)
    .center();

    match builder.build() {
        Ok(win) => {
            // Intercept close -> hide so it can be re-shown later.
            let about_win = win.clone();
            win.on_window_event(move |event| {
                if let WindowEvent::CloseRequested { api, .. } = event {
                    api.prevent_close();
                    let _ = about_win.hide();
                }
            });
            let _ = win.show();
            let _ = win.set_focus();
        }
        Err(_) => {}
    }
}
