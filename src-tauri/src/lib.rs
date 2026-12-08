#[path = "../lib/mod.rs"]
pub mod lib;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_process::init())
        .manage(lib::types::log::LogState::default())
        .invoke_handler(tauri::generate_handler![
            lib::log::open_log_file,
            lib::log::write_log,
            lib::resources::read_resource
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
