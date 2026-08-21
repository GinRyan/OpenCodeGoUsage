pub mod cli;
pub mod config;
pub mod tray;
pub mod usage;
pub mod window;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};
use usage::UsageData;

use config::{load_config, save_config, AppConfig};

#[derive(Default)]
pub struct AppState {
    pub config: Mutex<AppConfig>,
    pub last_usage: Mutex<Option<UsageData>>,
    pub auto_refresh_started: AtomicBool,
    pub quitting: AtomicBool,
}

/// Config view model exposed to the frontend (never contains the key).
#[derive(Serialize)]
pub struct ConfigView {
    pub has_key: bool,
    pub auto_refresh: bool,
    pub refresh_seconds: u64,
    pub theme: String,
}

impl From<&AppConfig> for ConfigView {
    fn from(cfg: &AppConfig) -> Self {
        Self {
            has_key: cfg.has_key(),
            auto_refresh: cfg.auto_refresh,
            refresh_seconds: cfg.refresh_seconds,
            theme: cfg.theme.clone(),
        }
    }
}

fn is_quitting(app: &AppHandle) -> bool {
    let st: State<'_, AppState> = app.state();
    st.quitting.load(Ordering::SeqCst)
}

/// Perform one usage query: read key from config, request, update cache, tray & emit events.
pub async fn do_query(app: AppHandle) -> Result<UsageData, String> {
    let api_key = {
        let state: State<'_, AppState> = app.state();
        let mut cfg = state.config.lock().map_err(|e| e.to_string())?;
        window::remember_window_position(&app, &mut cfg);
        match cfg.get_api_key() {
            Some(k) if !k.trim().is_empty() => k,
            _ => return Err("未配置 API Key".to_string()),
        }
    };

    match usage::query_usage(&api_key, 15).await {
        Ok(data) => {
            {
                let state: State<'_, AppState> = app.state();
                let mut last = state.last_usage.lock().map_err(|e| e.to_string())?;
                *last = Some(data.clone());
            }
            let _ = tray::rebuild_menu(&app, &data);
            let _ = app.emit("usage-updated", &data);
            Ok(data)
        }
        Err(e) => {
            let msg = e.user_message();
            let _ = app.emit("usage-error", &msg);
            Err(msg)
        }
    }
}

/// Start periodic auto-refresh in a background thread (lightweight). If already
/// started, this function simply returns (changing interval requires app relaunch
/// for the timer thread; the interval is read on next tick anyway).
pub fn start_auto_refresh(app: AppHandle) {
    let state: State<'_, AppState> = app.state();
    if state.auto_refresh_started.swap(true, Ordering::SeqCst) {
        return;
    }

    std::thread::Builder::new()
        .name("auto-refresh".to_string())
        .spawn(move || loop {
            // Sleep in small slices to notice quit promptly.
            let interval = {
                let st: State<'_, AppState> = app.state();
                let cfg = st.config.lock().unwrap();
                cfg.refresh_seconds
            };
            let mut slept = 0u64;
            while slept < interval {
                if is_quitting(&app) {
                    return;
                }
                std::thread::sleep(Duration::from_millis(500));
                slept += 1;
            }
            if is_quitting(&app) {
                return;
            }
            let enabled = {
                let st: State<'_, AppState> = app.state();
                let cfg = st.config.lock().unwrap();
                cfg.auto_refresh
            };
            if enabled {
                let app_clone = app.clone();
                tauri::async_runtime::spawn(async move {
                    let _ = do_query(app_clone).await;
                });
            }
        })
        .expect("failed to spawn auto-refresh thread");
}

/// Handle tray menu / icon events on the main thread.
pub fn handle_tray_action(app: AppHandle, action: tray::TrayAction) {
    match action {
        tray::TrayAction::Refresh => {
            let app_clone = app.clone();
            tauri::async_runtime::spawn(async move {
                let _ = do_query(app_clone).await;
            });
        }
        tray::TrayAction::ShowWindow => window::show_window(&app),
        tray::TrayAction::About => window::show_about_window(&app),
        tray::TrayAction::ToggleWindow => window::toggle_window(&app),
        tray::TrayAction::Quit => {
            let _ = app_exit(&app);
        }
    }
}

fn app_exit(app: &AppHandle) {
    {
        let st: State<'_, AppState> = app.state();
        st.quitting.store(true, Ordering::SeqCst);
        let mut cfg = st.config.lock().unwrap();
        window::remember_window_position(app, &mut cfg);
        let _ = save_config(&cfg);
    }
    app.exit(0);
}

#[tauri::command]
fn get_config(state: State<'_, AppState>) -> ConfigView {
    let cfg = state.config.lock().unwrap();
    ConfigView::from(&*cfg)
}

/// Apply config changes from the frontend. The API key is passed only from the
/// frontend input directly into this command; it never travels back.
#[tauri::command]
fn set_config(
    app: AppHandle,
    state: State<'_, AppState>,
    changes: serde_json::Value,
) -> Result<ConfigView, String> {
    let mut cfg = state.config.lock().unwrap();

    if changes.get("update_key").and_then(|v| v.as_bool()).unwrap_or(false) {
        if let Some(key) = changes.get("api_key").and_then(|v| v.as_str()) {
            let key = key.trim();
            if key.is_empty() {
                return Err("API Key 不能为空".to_string());
            }
            cfg.set_api_key(key);
        }
    }

    if changes.get("clear_key").and_then(|v| v.as_bool()).unwrap_or(false) {
        cfg.clear_api_key();
    }

    let auto_refresh_changed = changes.get("auto_refresh").and_then(|v| v.as_bool());
    if let Some(v) = auto_refresh_changed {
        cfg.auto_refresh = v;
    }

    if let Some(v) = changes.get("refresh_seconds").and_then(|v| v.as_u64()) {
        const VALID: &[u64] = &[60, 120, 300, 600, 1800, 3600];
        if VALID.contains(&v) {
            cfg.refresh_seconds = v;
        }
    }

    if let Some(v) = changes.get("theme").and_then(|v| v.as_str()) {
        if ["auto", "dark", "light"].contains(&v) {
            cfg.theme = v.to_string();
        }
    }

    window::remember_window_position(&app, &mut cfg);
    save_config(&cfg)?;

    // According to spec: turning auto refresh ON queries immediately; changing
    // other settings (theme/interval) must not trigger an extra request.
    let auto_just_enabled = auto_refresh_changed == Some(true);
    let view = ConfigView::from(&*cfg);
    drop(cfg);

    if auto_just_enabled {
        start_auto_refresh(app.clone());
        let app_clone = app.clone();
        tauri::async_runtime::spawn(async move {
            let _ = do_query(app_clone).await;
        });
    }

    Ok(view)
}

#[tauri::command]
async fn query_usage(app: AppHandle) -> Result<UsageData, String> {
    do_query(app).await
}

#[tauri::command]
fn hide_window(app: AppHandle) {
    window::hide_window(&app);
}

#[tauri::command]
fn quit(app: AppHandle) {
    app_exit(&app);
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // CLI mode: handle before building any GUI.
    let args = cli::CliArgs::parse().unwrap_or_else(|e| {
        eprintln!("参数错误: {e}");
        std::process::exit(3);
    });

    if args.help {
        cli::print_help();
        std::process::exit(0);
    }
    if args.version {
        println!("opencode-go-usage {}", env!("CARGO_PKG_VERSION"));
        std::process::exit(0);
    }
    if args.set_key.is_some() || args.cli {
        let code = tauri::async_runtime::block_on(async move { cli::run_cli(args).await });
        std::process::exit(code);
    }

    // GUI mode.
    let initial_cfg = load_config();

    tauri::Builder::default()
        .manage(AppState {
            config: Mutex::new(initial_cfg.clone()),
            last_usage: Mutex::new(None),
            auto_refresh_started: AtomicBool::new(false),
            quitting: AtomicBool::new(false),
        })
        .invoke_handler(tauri::generate_handler![
            get_config,
            set_config,
            query_usage,
            hide_window,
            quit
        ])
        .setup(move |app| {
            let handle = app.handle().clone();

            // Restore window position and persist defaults so the config file
            // exists from the first run (atomic write; Unix 0600).
            {
                let st: State<'_, AppState> = app.state();
                let cfg = st.config.lock().unwrap();
                crate::window::apply_window_position(&handle, &cfg);
                let _ = save_config(&cfg);
            }

            crate::tray::setup_tray(&handle)?;

            // Intercept close-requested -> hide to tray.
            if let Some(win) = crate::window::get_main_window(&handle) {
                let app_handle = handle.clone();
                win.on_window_event(move |event| {
                    if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                        api.prevent_close();
                        crate::window::hide_window(&app_handle);
                    }
                });
            }

            // Intercept about window close -> hide (so it can be re-shown later).
            if let Some(win) = handle.get_webview_window("about") {
                let about_win = win.clone();
                win.on_window_event(move |event| {
                    if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                        api.prevent_close();
                        let _ = about_win.hide();
                    }
                });
            }

            // Initial query + start auto refresh if enabled.
            {
                let st: State<'_, AppState> = app.state();
                let cfg = st.config.lock().unwrap();
                let has_key = cfg.has_key();
                let auto = cfg.auto_refresh;
                drop(cfg);
                if has_key {
                    let app_clone = handle.clone();
                    tauri::async_runtime::spawn(async move {
                        let _ = do_query(app_clone).await;
                    });
                }
                if auto && has_key {
                    start_auto_refresh(handle.clone());
                }
            }

            Ok(())
        })
        .on_window_event(|w, event| {
            if let tauri::WindowEvent::Moved(_) = event {
                let app = w.app_handle();
                if let Some(st) = app.try_state::<AppState>() {
                    if let Ok(mut cfg) = st.config.lock() {
                        crate::window::remember_window_position(&app, &mut cfg);
                    }
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
