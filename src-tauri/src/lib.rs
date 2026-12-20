pub mod bridge;
pub mod desktop;
#[path = "../lib/mod.rs"]
pub mod lib;

use std::sync::OnceLock;
use tauri::Manager;

static APP_HANDLE: OnceLock<tauri::AppHandle> = OnceLock::new();

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let result = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_process::init())
        .manage(lib::types::log::LogState::default())
        .invoke_handler(tauri::generate_handler![
            lib::log::open_log_file,
            lib::log::write_log,
            lib::resources::read_resource,
            lib::resources::ensure_resources,
            lib::resources::resolve_data_path,
            lib::resources::resolve_skin_path,
            desktop::open_view_command,
            desktop::close_view,
            desktop::show_view,
            desktop::toggle_view,
            desktop::hide_view,
            desktop::set_view_always_on_top,
            desktop::set_view_ignore_cursor,
            desktop::start_dragging,
            desktop::quit_app,
            desktop::open_data_dir,
            bridge::get_config,
            bridge::set_config,
            bridge::get_state,
            bridge::save_state,
            bridge::action,
            bridge::bark,
            bridge::get_bubble,
            bridge::event_resolve,
            bridge::chat,
            bridge::publish_music_now,
            bridge::get_music_now,
            bridge::get_catalog,
            bridge::save_catalog,
            bridge::get_mods,
            bridge::add_mod,
            bridge::remove_mod,
            bridge::get_llm,
            bridge::set_llm,
            bridge::get_skins,
            bridge::save_calibration,
            bridge::repair_skins,
            bridge::data_info,
            bridge::get_files,
            bridge::get_photos,
            bridge::get_profiles,
        ])
        .setup(|app| {
            let _ = APP_HANDLE.set(app.handle().clone());
            let state = app.state::<lib::types::log::LogState>();
            if let Err(error) = lib::log::open_log_file(app.handle().clone(), state) {
                let _ = lib::log::write_fallback_error(
                    app.handle(),
                    &format!("Failed to open Vattir log file: {error}"),
                );
            }
            if let Err(error) = desktop::setup_tray(app.handle()) {
                let _ = lib::log::write_fallback_error(
                    app.handle(),
                    &format!("Failed to initialize Vattir tray: {error}"),
                );
            }
            if let Some(main_window) = app.get_webview_window("main") {
                let _ = main_window.show();
                let _ = main_window.set_focus();
                let _ = main_window.set_always_on_top(true);
            }
            if let Err(error) = desktop::position_main_bottom_right(app.handle()) {
                let _ = lib::log::write_fallback_error(
                    app.handle(),
                    &format!("Failed to position main window: {error}"),
                );
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() == "main" {
                if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .run(tauri::generate_context!());

    if let Err(error) = result {
        if let Some(app_handle) = APP_HANDLE.get() {
            let _ = lib::log::write_fallback_error(
                app_handle,
                &format!("Tauri application runtime failed: {error}"),
            );
        }
    }
}
