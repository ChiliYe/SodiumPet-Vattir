use std::{
    fs,
    path::{Component, Path, PathBuf},
};
use tauri::{path::BaseDirectory, Manager};

fn safe_relative_path(path: &str) -> Result<&Path, String> {
    let relative_path = Path::new(path);
    if relative_path.as_os_str().is_empty()
        || relative_path
            .components()
            .any(|component| !matches!(component, Component::Normal(_)))
    {
        return Err("Resource path must be a non-empty relative path.".into());
    }
    Ok(relative_path)
}

fn application_home(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    if let Some(home) = std::env::var_os("SODIUM_PET_HOME") {
        return Ok(PathBuf::from(home));
    }
    let app_data = app
        .path()
        .app_data_dir()
        .map_err(|error| format!("Failed to resolve application data directory: {error}"))?;
    Ok(app_data.join("SodiumPet"))
}

fn copy_directory(source: &Path, destination: &Path) -> Result<(), String> {
    fs::create_dir_all(destination)
        .map_err(|error| format!("Failed to create {}: {error}", destination.display()))?;
    for entry in fs::read_dir(source)
        .map_err(|error| format!("Failed to read {}: {error}", source.display()))?
    {
        let entry = entry.map_err(|error| format!("Failed to read resource entry: {error}"))?;
        let source_path = entry.path();
        let destination_path = destination.join(entry.file_name());
        let file_type = entry
            .file_type()
            .map_err(|error| format!("Failed to inspect resource entry: {error}"))?;
        if file_type.is_dir() {
            copy_directory(&source_path, &destination_path)?;
        } else if file_type.is_file() && !destination_path.exists() {
            fs::copy(&source_path, &destination_path).map_err(|error| {
                format!(
                    "Failed to copy {} to {}: {error}",
                    source_path.display(),
                    destination_path.display()
                )
            })?;
        }
    }
    Ok(())
}

#[tauri::command]
pub fn read_resource(app: tauri::AppHandle, path: String) -> Result<Vec<u8>, String> {
    let relative_path = safe_relative_path(&path)?;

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

#[tauri::command]
pub fn ensure_resources(app: tauri::AppHandle) -> Result<Vec<String>, String> {
    let home = application_home(&app)?;
    fs::create_dir_all(home.join("data/mods"))
        .map_err(|error| format!("Failed to create MOD directory: {error}"))?;
    fs::create_dir_all(home.join("skins"))
        .map_err(|error| format!("Failed to create skin directory: {error}"))?;
    fs::create_dir_all(home.join("save"))
        .map_err(|error| format!("Failed to create save directory: {error}"))?;

    let bundled_skins = app
        .path()
        .resolve("skins", BaseDirectory::Resource)
        .map_err(|error| format!("Failed to resolve bundled skins: {error}"))?;
    if bundled_skins.exists() {
        copy_directory(&bundled_skins, &home.join("skins"))?;
    }

    let mut created = Vec::new();
    for directory in ["data/mods", "skins", "save"] {
        created.push(home.join(directory).to_string_lossy().into_owned());
    }
    Ok(created)
}

#[tauri::command]
pub fn resolve_data_path(app: tauri::AppHandle, path: String) -> Result<String, String> {
    let relative_path = safe_relative_path(&path)?;
    let home = application_home(&app)?;
    let root = home.join("data");
    fs::create_dir_all(&root)
        .map_err(|error| format!("Failed to create data directory: {error}"))?;
    let result = root.join(relative_path);
    Ok(result.to_string_lossy().into_owned())
}

#[tauri::command]
pub fn resolve_skin_path(app: tauri::AppHandle, skin: String) -> Result<String, String> {
    let skin_name = safe_relative_path(&skin)?;
    let home = application_home(&app)?;
    let skin_dir = home.join("skins").join(skin_name);
    if skin_dir.is_dir() {
        Ok(skin_dir.to_string_lossy().into_owned())
    } else {
        Err(format!("Skin directory not found: {}", skin_dir.display()))
    }
}
