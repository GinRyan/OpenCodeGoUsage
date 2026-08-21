use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle,
};

use crate::usage::{UsageData, UsageWindow};

pub enum TrayAction {
    Refresh,
    ShowWindow,
    About,
    Quit,
    ToggleWindow,
}

/// Build the tray menu from current usage data, plus static items.
pub fn build_menu(
    app: &AppHandle,
    windows: &[UsageWindow],
) -> tauri::Result<Menu<tauri::Wry>> {
    let rolling = find_window(windows, "rolling");
    let weekly = find_window(windows, "weekly");
    let monthly = find_window(windows, "monthly");

    let item_rolling = MenuItem::with_id(
        app,
        "usage-rolling",
        format!("滚动额度: {}", format_percent(&rolling)),
        true,
        None::<&str>,
    )?;
    let item_weekly = MenuItem::with_id(
        app,
        "usage-weekly",
        format!("周额度: {}", format_percent(&weekly)),
        true,
        None::<&str>,
    )?;
    let item_monthly = MenuItem::with_id(
        app,
        "usage-monthly",
        format!("月额度: {}", format_percent(&monthly)),
        true,
        None::<&str>,
    )?;

    let separator = tauri::menu::PredefinedMenuItem::separator(app)?;
    let refresh = MenuItem::with_id(app, "tray-refresh", "刷新", true, None::<&str>)?;
    let show = MenuItem::with_id(app, "tray-show", "显示窗口", true, None::<&str>)?;
    let about = MenuItem::with_id(app, "tray-about", "关于", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "tray-quit", "退出", true, None::<&str>)?;

    let menu = Menu::with_items(
        app,
        &[
            &item_rolling,
            &item_weekly,
            &item_monthly,
            &separator,
            &refresh,
            &show,
            &about,
            &separator,
            &quit,
        ],
    )?;
    Ok(menu)
}

fn find_window<'a>(windows: &'a [UsageWindow], key: &str) -> Option<&'a UsageWindow> {
    windows.iter().find(|w| w.key == key)
}

fn format_percent(w: &Option<&UsageWindow>) -> String {
    match w {
        None => "—".to_string(),
        Some(win) => {
            let pct = match win.percent {
                Some(p) => format!("{:.1}%", p),
                None => "—".to_string(),
            };
            let warn = if win.status != "ok" { " ⚠" } else { "" };
            format!("{}{}", pct, warn)
        }
    }
}

pub fn tooltip_for(_app: &AppHandle, windows: &[UsageWindow]) -> String {
    // Finder tooltip: the highest usage window and its percent.
    let mut best: Option<&UsageWindow> = None;
    for w in windows {
        if let Some(p) = w.percent {
            if let Some(b) = best {
                if let Some(bp) = b.percent {
                    if p > bp {
                        best = Some(w);
                    }
                }
            } else {
                best = Some(w);
            }
        }
    }
    match best {
        Some(w) => format!(
            "{} {:.1}% · 滚动额度 · 周额度 · 月额度",
            w.label,
            w.percent.unwrap_or(0.0)
        ),
        None => "OpenCode Go Usage".to_string(),
    }
}

pub fn setup_tray(app: &AppHandle) -> tauri::Result<()> {
    let empty: Vec<UsageWindow> = Vec::new();
    let menu = build_menu(app, &empty)?;

    let mut builder = TrayIconBuilder::with_id("main-tray")
        .icon(app.default_window_icon().cloned().unwrap_or_else(|| {
            // Fallback: a blank 1x1 RGBA icon
            tauri::image::Image::new_owned(
                vec![0, 0, 0, 0],
                1,
                1,
            )
        }))
        .tooltip("OpenCode Go Usage")
        .menu(&menu)
        .show_menu_on_left_click(false);

    builder = builder.on_menu_event(|app, event| {
        let id = event.id().as_ref();
        let action = match id {
            "tray-refresh" => TrayAction::Refresh,
            "tray-show" => TrayAction::ShowWindow,
            "tray-about" => TrayAction::About,
            "tray-quit" => TrayAction::Quit,
            _ => return,
        };
        crate::handle_tray_action(app.clone(), action);
    });

    builder = builder.on_tray_icon_event(|tray, event| {
        if let TrayIconEvent::Click {
            button: MouseButton::Left,
            button_state: MouseButtonState::Up,
            ..
        } = event
        {
            let app = tray.app_handle();
            crate::handle_tray_action(app.clone(), TrayAction::ToggleWindow);
        }
    });

    builder.build(app)?;
    Ok(())
}

pub fn rebuild_menu(app: &AppHandle, data: &UsageData) -> tauri::Result<()> {
    let menu = build_menu(app, &data.windows)?;
    if let Some(tray) = app.tray_by_id("main-tray") {
        tray.set_menu(Some(menu))?;
        tray.set_tooltip(Some(tooltip_for(app, &data.windows)))?;
    }
    Ok(())
}
