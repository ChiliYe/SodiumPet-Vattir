use std::{
    fs,
    path::{Component, Path},
};
use tauri::{path::BaseDirectory, Manager};

#[tauri::command]
pub fn read_resource(app: tauri::AppHandle, path: String) -> Result<Vec<u8>, String> {
    let relative_path = Path::new(&path);
    if relative_path.as_os_str().is_empty()
        || relative_path
            .components()
            .any(|component| !matches!(component, Component::Normal(_)))
    {
        return Err("Resource path must be a non-empty relative path.".into());
    }

    let resource_root = app
        .path()
        .resolve("resources", BaseDirectory::Resource)
        .map_err(|error| format!("Failed to resolve resource directory: {error}"))?;
    let canonical_root = resource_root
        .canonicalize()
        .map_err(|error| format!("Failed to access resource directory: {error}"))?;
    let resource_path = resource_root.join(relative_path);
    let canonical_path = resource_path
        .canonicalize()
        .map_err(|error| format!("Failed to resolve resource {path}: {error}"))?;

    if !canonical_path.starts_with(&canonical_root) {
        return Err("Resource path must remain inside the resource directory.".into());
    }

    fs::read(canonical_path).map_err(|error| format!("Failed to read resource {path}: {error}"))
}
