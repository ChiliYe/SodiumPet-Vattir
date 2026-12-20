use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager, PhysicalPosition, WebviewUrl, WebviewWindowBuilder,
};

fn log_error(app: &AppHandle, message: impl AsRef<str>) {
    let _ = crate::lib::log::write_fallback_error(app, message.as_ref());
}

fn view_geometry(view: &str) -> (&'static str, f64, f64, bool, bool) {
    match view {
        "bubble" => ("SodiumPet Bubble", 440.0, 96.0, true, false),
        "menu" => ("SodiumPet Menu", 400.0, 380.0, true, false),
        "chat" => ("SodiumPet Chat", 420.0, 54.0, true, false),
        "storage" => ("SodiumPet Storage", 780.0, 660.0, false, true),
        "detail" => ("SodiumPet Detail", 720.0, 520.0, false, true),
        "editor" => ("SodiumPet Editor", 780.0, 560.0, false, true),
        "music" => ("SodiumPet Music", 880.0, 600.0, false, true),
        "lyric" => ("SodiumPet Lyric", 560.0, 110.0, true, false),
        "panel" => ("SodiumPet Panel", 640.0, 430.0, false, true),
        _ => ("SodiumPet", 190.0, 450.0, true, false),
    }
}

pub fn open_view(
    app: &AppHandle,
    view: &str,
    tab: Option<&str>,
    arg: Option<&str>,
) -> Result<(), String> {
    let label = if view == "pet" { "main" } else { view };
    if let Some(window) = app.get_webview_window(label) {
        window
            .show()
            .map_err(|error| format!("Failed to show {label}: {error}"))?;
        window
            .set_focus()
            .map_err(|error| format!("Failed to focus {label}: {error}"))?;
        if view == "panel" {
            if let Some(tab) = tab {
                window
                    .emit("pet:navigate", serde_json::json!({"tab": tab, "arg": arg}))
                    .map_err(|error| format!("Failed to navigate panel: {error}"))?;
            }
        }
        return Ok(());
    }

    let (title, width, height, frameless, resizable) = view_geometry(view);
    let mut url = format!("index.html?view={view}");
    if let Some(tab) = tab {
        url.push_str(&format!("&tab={}", urlencoding::encode(tab)));
    }
    if let Some(arg) = arg {
        url.push_str(&format!("&arg={}", urlencoding::encode(arg)));
    }

    let mut builder = WebviewWindowBuilder::new(app, label, WebviewUrl::App(url.into()))
        .title(title)
        .inner_size(width, height)
        .decorations(!frameless)
        .transparent(frameless)
        .resizable(resizable)
        .visible(true);

    if frameless {
        builder = builder.shadow(false).skip_taskbar(true).always_on_top(true);
    }

    builder
        .build()
        .map(|_| ())
        .map_err(|error| format!("Failed to create {label}: {error}"))
}

pub fn setup_tray(app: &AppHandle) -> Result<(), String> {
    let panel = MenuItem::with_id(app, "open-panel", "打开面板", true, None::<&str>)
        .map_err(|error| format!("Failed to create tray panel item: {error}"))?;
    let toggle = MenuItem::with_id(app, "toggle-main", "显示 / 隐藏", true, None::<&str>)
        .map_err(|error| format!("Failed to create tray toggle item: {error}"))?;
    let quit = MenuItem::with_id(app, "quit", "退出", true, None::<&str>)
        .map_err(|error| format!("Failed to create tray quit item: {error}"))?;
    let menu = Menu::with_items(app, &[&panel, &toggle, &quit])
        .map_err(|error| format!("Failed to create tray menu: {error}"))?;

    let _tray =
        TrayIconBuilder::new()
            .tooltip("小钠 · 桌宠")
            .menu(&menu)
            .show_menu_on_left_click(false)
            .on_menu_event(|app, event| match event.id().as_ref() {
                "open-panel" => {
                    if let Err(error) = open_view(app, "panel", None, None) {
                        log_error(app, format!("Tray open panel failed: {error}"));
                    }
                }
                "toggle-main" => {
                    if let Some(window) = app.get_webview_window("main") {
                        let result = window
                            .is_visible()
                            .map_err(|error| {
                                format!("Failed to inspect main window visibility: {error}")
                            })
                            .and_then(|is_visible| {
                                if is_visible {
                                    window.hide().map_err(|error| {
                                        format!("Failed to hide main window: {error}")
                                    })
                                } else {
                                    window.show().and_then(|_| window.set_focus()).map_err(
                                        |error| format!("Failed to show main window: {error}"),
                                    )
                                }
                            });
                        if let Err(error) = result {
                            log_error(app, format!("Tray toggle main window failed: {error}"));
                        }
                    }
                }
                "quit" => app.exit(0),
                _ => {}
            })
            .on_tray_icon_event(|tray, event| {
                if let TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                } = event
                {
                    if let Some(window) = tray.app_handle().get_webview_window("main") {
                        let app = tray.app_handle();
                        let result = window
                            .is_visible()
                            .map_err(|error| {
                                format!("Failed to inspect main window visibility: {error}")
                            })
                            .and_then(|is_visible| {
                                if is_visible {
                                    window.hide().map_err(|error| {
                                        format!("Failed to hide main window: {error}")
                                    })
                                } else {
                                    window.show().and_then(|_| window.set_focus()).map_err(
                                        |error| format!("Failed to show main window: {error}"),
                                    )
                                }
                            });
                        if let Err(error) = result {
                            log_error(&app, format!("Tray click toggle failed: {error}"));
                        }
                    }
                }
            })
            .build(app)
            .map_err(|error| format!("Failed to create tray: {error}"))?;

    Ok(())
}

#[tauri::command]
pub fn open_view_command(
    app: AppHandle,
    view: String,
    tab: Option<String>,
    arg: Option<String>,
) -> Result<(), String> {
    open_view(&app, &view, tab.as_deref(), arg.as_deref())
}

#[tauri::command]
pub fn close_view(app: AppHandle, label: String) -> Result<(), String> {
    if let Some(window) = app.get_webview_window(&label) {
        window
            .close()
            .map_err(|error| format!("Failed to close {label}: {error}"))?;
    }
    Ok(())
}

#[tauri::command]
pub fn show_view(app: AppHandle, label: String) -> Result<(), String> {
    if let Some(window) = app.get_webview_window(&label) {
        window
            .show()
            .map_err(|error| format!("Failed to show {label}: {error}"))?;
        window
            .set_focus()
            .map_err(|error| format!("Failed to focus {label}: {error}"))?;
    }
    Ok(())
}

#[tauri::command]
pub fn toggle_view(app: AppHandle, label: String) -> Result<(), String> {
    if let Some(window) = app.get_webview_window(&label) {
        if window
            .is_visible()
            .map_err(|error| format!("Failed to inspect {label} visibility: {error}"))?
        {
            window
                .hide()
                .map_err(|error| format!("Failed to hide {label}: {error}"))
        } else {
            window
                .show()
                .map_err(|error| format!("Failed to show {label}: {error}"))?;
            window
                .set_focus()
                .map_err(|error| format!("Failed to focus {label}: {error}"))
        }
    } else {
        let view = if label == "main" {
            "pet"
        } else {
            label.as_str()
        };
        open_view(&app, view, None, None)
    }
}

#[tauri::command]
pub fn hide_view(app: AppHandle, label: String) -> Result<(), String> {
    if let Some(window) = app.get_webview_window(&label) {
        window
            .hide()
            .map_err(|error| format!("Failed to hide {label}: {error}"))?;
    }
    Ok(())
}

#[tauri::command]
pub fn set_view_always_on_top(app: AppHandle, label: String, enabled: bool) -> Result<(), String> {
    if let Some(window) = app.get_webview_window(&label) {
        window
            .set_always_on_top(enabled)
            .map_err(|error| format!("Failed to set {label} topmost: {error}"))?;
    }
    Ok(())
}

#[tauri::command]
pub fn set_view_ignore_cursor(app: AppHandle, label: String, ignore: bool) -> Result<(), String> {
    if let Some(window) = app.get_webview_window(&label) {
        window
            .set_ignore_cursor_events(ignore)
            .map_err(|error| format!("Failed to set {label} cursor mode: {error}"))?;
    }
    Ok(())
}

#[tauri::command]
pub fn start_dragging(window: tauri::Window) -> Result<(), String> {
    window
        .start_dragging()
        .map_err(|error| format!("Failed to start dragging: {error}"))
}

#[tauri::command]
pub fn quit_app(app: AppHandle) -> Result<(), String> {
    app.exit(0);
    Ok(())
}

#[tauri::command]
pub fn open_data_dir(app: AppHandle) -> Result<(), String> {
    let mut data_dir = app
        .path()
        .app_data_dir()
        .map_err(|error| format!("Failed to resolve application data directory: {error}"))?;
    std::fs::create_dir_all(&data_dir)
        .map_err(|error| format!("Failed to create application data directory: {error}"))?;
    data_dir.push("SodiumPet");
    std::fs::create_dir_all(&data_dir)
        .map_err(|error| format!("Failed to create SodiumPet data directory: {error}"))?;
    tauri_plugin_opener::open_path(data_dir, None::<&str>)
        .map_err(|error| format!("Failed to open application data directory: {error}"))
}

pub fn position_main_bottom_right(app: &AppHandle) -> Result<(), String> {
    let Some(window) = app.get_webview_window("main") else {
        return Ok(());
    };
    let Some(monitor) = app.primary_monitor().ok().flatten() else {
        return Ok(());
    };
    let scale = monitor.scale_factor();
    let work_pos = monitor.position();
    let work_size = monitor.size();
    let width = 190.0 * scale;
    let height = 450.0 * scale;
    let x = work_pos.x as f64 + work_size.width as f64 - width - 24.0 * scale;
    let y = work_pos.y as f64 + work_size.height as f64 - height;
    window
        .set_position(PhysicalPosition::new(x.round() as i32, y.round() as i32))
        .map_err(|error| format!("Failed to position main window: {error}"))
}
