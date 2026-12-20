use serde_json::{json, Value};
use std::{
    fs,
    path::{Component, Path, PathBuf},
};
use tauri::{AppHandle, Emitter, Manager};

fn application_home(app: &AppHandle) -> Result<PathBuf, String> {
    if let Some(home) = std::env::var_os("SODIUM_PET_HOME") {
        return Ok(PathBuf::from(home));
    }
    Ok(app
        .path()
        .app_data_dir()
        .map_err(|error| format!("Failed to resolve application data directory: {error}"))?
        .join("SodiumPet"))
}

fn safe_name(name: &str) -> Result<&str, String> {
    let path = Path::new(name);
    if name.is_empty()
        || path
            .components()
            .any(|component| !matches!(component, Component::Normal(_)))
    {
        return Err("Invalid resource name.".into());
    }
    Ok(name)
}

fn read_json(path: &Path, default: Value) -> Result<Value, String> {
    if !path.exists() {
        return Ok(default);
    }
    let text = fs::read_to_string(path)
        .map_err(|error| format!("Failed to read {}: {error}", path.display()))?;
    serde_json::from_str(&text)
        .map_err(|error| format!("Failed to parse {}: {error}", path.display()))
}

fn write_json(path: &Path, value: &Value) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("Failed to create {}: {error}", parent.display()))?;
    }
    let text = serde_json::to_string_pretty(value)
        .map_err(|error| format!("Failed to serialize JSON: {error}"))?;
    fs::write(path, text).map_err(|error| format!("Failed to write {}: {error}", path.display()))
}

#[tauri::command]
pub fn get_config(app: AppHandle) -> Result<Value, String> {
    let path = application_home(&app)?.join("data/config.json");
    read_json(&path, json!({}))
}

#[tauri::command]
pub fn set_config(app: AppHandle, patch: Value) -> Result<Value, String> {
    let path = application_home(&app)?.join("data/config.json");
    let mut current = read_json(&path, json!({}))?;
    if let (Some(current), Some(patch)) = (current.as_object_mut(), patch.as_object()) {
        for (key, value) in patch {
            current.insert(key.clone(), value.clone());
        }
    }
    write_json(&path, &current)?;
    Ok(current)
}

#[tauri::command]
pub fn get_state(app: AppHandle) -> Result<Value, String> {
    let home = application_home(&app)?;
    let path = home.join("save/current.json");
    read_json(&path, json!(null))
}

#[tauri::command]
pub fn save_state(app: AppHandle, state: Value) -> Result<Value, String> {
    let home = application_home(&app)?;
    let path = home.join("save/current.json");
    write_json(&path, &state)?;
    Ok(state)
}

#[tauri::command]
pub fn action(app: AppHandle, name: String, _payload: Option<Value>) -> Result<Value, String> {
    let path = application_home(&app)?.join("save/current.json");
    let mut state = read_json(&path, default_state())?;
    let now = chrono::Utc::now().timestamp_millis();
    let result = apply_action(&mut state, &name, now)?;
    if result["ok"] == true {
        write_json(&path, &state)?;
        app.emit("pet:state:update", &state)
            .map_err(|error| format!("Failed to publish pet state update: {error}"))?;
        if name == "sleep" {
            let sleeping = state["sleeping"] == true;
            app.emit("pet:toast", result["message"].as_str().unwrap_or_default())
                .map_err(|error| format!("Failed to publish action feedback: {error}"))?;
            app.emit("pet:motion", if sleeping { "Sleep" } else { "Idle" })
                .map_err(|error| format!("Failed to publish pet motion: {error}"))?;
        }
    }
    Ok(result)
}

fn apply_action(state: &mut Value, name: &str, now: i64) -> Result<Value, String> {
    let Some(state_obj) = state.as_object_mut() else {
        return Err("Saved pet state is not a JSON object.".into());
    };
    let result = match name {
        "pet" => {
            let cooldown = state_obj
                .get("cooldowns")
                .and_then(|value| value.get("pet"))
                .and_then(Value::as_i64)
                .unwrap_or_default();
            if now < cooldown {
                json!({"ok": false, "message": "再摸就秃了"})
            } else {
                let exp = state_obj
                    .get("exp")
                    .and_then(Value::as_i64)
                    .unwrap_or_default();
                let mut level = 1_i64;
                let mut accumulated = 0_i64;
                while level < 500 {
                    let needed = 50 + (level - 1) * 15;
                    if exp < accumulated + needed {
                        break;
                    }
                    accumulated += needed;
                    level += 1;
                }
                let stat_cap = 100
                    + [5, 15, 30, 50, 75, 105, 140, 180, 225, 275]
                        .iter()
                        .filter(|&&threshold| level >= threshold)
                        .count() as i64
                        * 10;
                let stats = state_obj
                    .get_mut("stats")
                    .and_then(Value::as_object_mut)
                    .ok_or_else(|| "Saved pet state has no valid stats object.".to_string())?;
                let mood = stats
                    .get("mood")
                    .and_then(Value::as_i64)
                    .unwrap_or_default();
                let bond = stats
                    .get("bond")
                    .and_then(Value::as_i64)
                    .unwrap_or_default();
                stats.insert("mood".into(), json!((mood + 4).min(stat_cap)));
                stats.insert("bond".into(), json!((bond + 1).min(stat_cap)));
                state_obj
                    .entry("cooldowns")
                    .or_insert_with(|| json!({}))
                    .as_object_mut()
                    .ok_or_else(|| "Saved pet cooldowns are invalid.".to_string())?
                    .insert("pet".into(), json!(now + 20_000));
                json!({"ok": true, "message": "嘿嘿"})
            }
        }
        "sleep" => {
            if state_obj.get("stats").and_then(Value::as_object).is_none() {
                return Err("Saved pet state has no valid stats object.".into());
            }
            let sleeping = !state_obj
                .get("sleeping")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            state_obj.insert("sleeping".into(), json!(sleeping));
            json!({"ok": true, "message": if sleeping { "晚安……" } else { "我醒了" }})
        }
        "canceljob" => {
            if state_obj.get("job").is_none_or(Value::is_null) {
                json!({"ok": false, "message": "现在没有进行中的活动"})
            } else {
                state_obj.insert("job".into(), Value::Null);
                json!({"ok": true, "message": "已取消当前活动"})
            }
        }
        _ => json!({"ok": false, "message": format!("此操作尚未迁移：{name}")}),
    };
    if result["ok"] == true {
        let sleeping = state_obj
            .get("sleeping")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let log_entry = match name {
            "pet" => "被摸了摸头",
            "sleep" => {
                if sleeping {
                    "睡着了"
                } else {
                    "醒了"
                }
            }
            "canceljob" => "取消了当前活动",
            _ => "",
        };
        if !log_entry.is_empty() {
            let log = state_obj
                .entry("log")
                .or_insert_with(|| json!([]))
                .as_array_mut()
                .ok_or_else(|| "Saved pet activity log is invalid.".to_string())?;
            log.insert(0, json!(log_entry));
            log.truncate(60);
        }
    }
    Ok(result)
}

fn default_state() -> Value {
    json!({
        "version": 2, "name": "小钠", "createdAt": 0, "lastTick": 0,
        "stats": {"satiety": 80, "paraffin": 75, "electron": 82, "mood": 78, "oxidation": 12, "bond": 10},
        "money": 60, "exp": 0, "job": null, "sleeping": false, "dailyGiftDay": "",
        "accidentForgiven": false, "inventory": {"riceball": 2, "oil": 2}, "cooldowns": {},
        "jobsDone": 0, "counters": {}, "playtimeMs": 0, "birthday": "", "birthdaySetAt": 0,
        "achievements": {}, "log": []
    })
}

#[cfg(test)]
mod tests {
    use super::{apply_action, default_state};

    #[test]
    fn pet_action_updates_mood_bond_and_cooldown() {
        let mut state = default_state();
        let result = apply_action(&mut state, "pet", 1_000).expect("action should be valid");

        assert_eq!(result["ok"], true);
        assert_eq!(state["stats"]["mood"], 82);
        assert_eq!(state["stats"]["bond"], 11);
        assert_eq!(state["cooldowns"]["pet"], 21_000);
        assert_eq!(state["log"][0], "被摸了摸头");
    }

    #[test]
    fn pet_action_respects_cooldown_without_changing_state() {
        let mut state = default_state();
        state["cooldowns"]["pet"] = 20_000.into();

        let result = apply_action(&mut state, "pet", 1_000).expect("action should be valid");

        assert_eq!(result["ok"], false);
        assert_eq!(state["stats"]["mood"], 78);
        assert_eq!(state["stats"]["bond"], 10);
    }

    #[test]
    fn sleep_action_toggles_and_records_state() {
        let mut state = default_state();

        let asleep = apply_action(&mut state, "sleep", 1_000).expect("sleep should be valid");
        assert_eq!(asleep["ok"], true);
        assert_eq!(state["sleeping"], true);

        let awake = apply_action(&mut state, "sleep", 2_000).expect("wake should be valid");
        assert_eq!(awake["ok"], true);
        assert_eq!(state["sleeping"], false);
    }
}

#[tauri::command]
pub fn bark(app: AppHandle, kind: String) -> Result<(), String> {
    let (text, duration) = match kind.as_str() {
        "click" => ("嘿嘿，好舒服！", 4200_u64),
        _ => return Err(format!("Unsupported pet reaction: {kind}")),
    };
    let now = chrono::Utc::now().timestamp_millis();
    let bubble = json!({"text": text, "duration": duration, "at": now});
    let path = application_home(&app)?.join("data/current-bubble.json");
    write_json(&path, &bubble)?;
    crate::desktop::open_view(&app, "bubble", None, None)?;
    app.emit("pet:bubble", json!({"text": text, "duration": duration}))
        .map_err(|error| format!("Failed to publish pet bubble: {error}"))
}

#[tauri::command]
pub fn get_bubble(app: AppHandle) -> Result<Value, String> {
    let path = application_home(&app)?.join("data/current-bubble.json");
    read_json(&path, Value::Null)
}

#[tauri::command]
pub fn event_resolve(app: AppHandle, id: String) -> Result<(), String> {
    if id.trim().is_empty() {
        return Err("Event id cannot be empty.".into());
    }
    app.emit("pet:event", Value::Null)
        .map_err(|error| format!("Failed to clear pet event: {error}"))?;
    app.emit("pet:toast", "事件已处理")
        .map_err(|error| format!("Failed to publish event feedback: {error}"))
}

#[tauri::command]
pub fn chat(_text: String) -> Result<Value, String> {
    Err("聊天服务尚未迁移到 Vattir。".into())
}

#[tauri::command]
pub fn publish_music_now(app: AppHandle, payload: Value) -> Result<(), String> {
    let path = application_home(&app)?.join("data/music-now.json");
    write_json(&path, &payload)?;
    app.emit("pet:music:now", &payload)
        .map_err(|error| format!("Failed to publish current music state: {error}"))
}

#[tauri::command]
pub fn get_music_now(app: AppHandle) -> Result<Value, String> {
    let path = application_home(&app)?.join("data/music-now.json");
    read_json(&path, Value::Null)
}

#[tauri::command]
pub fn get_catalog(app: AppHandle) -> Result<Value, String> {
    let path = application_home(&app)?.join("data/catalog.json");
    read_json(&path, json!({}))
}

#[tauri::command]
pub fn save_catalog(app: AppHandle, data: Value) -> Result<Value, String> {
    let path = application_home(&app)?.join("data/catalog.json");
    write_json(&path, &data)?;
    Ok(json!({"ok": true, "message": "目录已保存"}))
}

#[tauri::command]
pub fn get_mods(app: AppHandle) -> Result<Vec<String>, String> {
    let dir = application_home(&app)?.join("data/mods");
    fs::create_dir_all(&dir).map_err(|error| format!("Failed to create MOD directory: {error}"))?;
    let mut mods = Vec::new();
    for entry in
        fs::read_dir(&dir).map_err(|error| format!("Failed to read MOD directory: {error}"))?
    {
        let entry = entry.map_err(|error| format!("Failed to read MOD entry: {error}"))?;
        let path = entry.path();
        if path.is_file() && path.extension().and_then(|value| value.to_str()) == Some("json") {
            if let Some(name) = path.file_name().and_then(|value| value.to_str()) {
                mods.push(name.to_string());
            }
        }
    }
    mods.sort();
    Ok(mods)
}

#[tauri::command]
pub fn add_mod(app: AppHandle, source: String) -> Result<Value, String> {
    let source = PathBuf::from(source);
    let name = source
        .file_name()
        .and_then(|value| value.to_str())
        .ok_or_else(|| "MOD path has no file name.".to_string())?;
    let name = safe_name(name)?;
    if source.extension().and_then(|value| value.to_str()) != Some("json") {
        return Ok(
            json!({"ok": false, "message": "只支持 JSON MOD", "mods": get_mods(app.clone())?}),
        );
    }
    let value: Value = serde_json::from_slice(
        &fs::read(&source).map_err(|error| format!("Failed to read MOD: {error}"))?,
    )
    .map_err(|error| format!("MOD JSON parse failed: {error}"))?;
    if value.get("items").is_none() && value.get("jobs").is_none() {
        return Ok(
            json!({"ok": false, "message": "这个 MOD 里没有物品或活动", "mods": get_mods(app.clone())?}),
        );
    }
    let target_dir = application_home(&app)?.join("data/mods");
    fs::create_dir_all(&target_dir)
        .map_err(|error| format!("Failed to create MOD directory: {error}"))?;
    let target = target_dir.join(name);
    fs::copy(source, target).map_err(|error| format!("Failed to copy MOD: {error}"))?;
    Ok(json!({"ok": true, "message": "MOD 已添加", "mods": get_mods(app)?}))
}

#[tauri::command]
pub fn remove_mod(app: AppHandle, name: String) -> Result<Vec<String>, String> {
    let name = safe_name(&name)?;
    let path = application_home(&app)?.join("data/mods").join(name);
    if path.exists() {
        fs::remove_file(path).map_err(|error| format!("Failed to remove MOD: {error}"))?;
    }
    get_mods(app)
}

#[tauri::command]
pub fn get_llm(app: AppHandle) -> Result<Value, String> {
    let path = application_home(&app)?.join("data/llm.json");
    read_json(&path, json!({}))
}

#[tauri::command]
pub fn set_llm(app: AppHandle, patch: Value) -> Result<Value, String> {
    let path = application_home(&app)?.join("data/llm.json");
    let mut current = read_json(&path, json!({}))?;
    if let (Some(current), Some(patch)) = (current.as_object_mut(), patch.as_object()) {
        for (key, value) in patch {
            current.insert(key.clone(), value.clone());
        }
    }
    write_json(&path, &current)?;
    Ok(current)
}

#[tauri::command]
pub fn get_skins(app: AppHandle) -> Result<Vec<Value>, String> {
    let dir = application_home(&app)?.join("skins");
    fs::create_dir_all(&dir)
        .map_err(|error| format!("Failed to create skin directory: {error}"))?;
    let mut skins = Vec::new();
    for entry in
        fs::read_dir(&dir).map_err(|error| format!("Failed to read skin directory: {error}"))?
    {
        let entry = entry.map_err(|error| format!("Failed to read skin entry: {error}"))?;
        let path = entry.path();
        if path.is_dir() {
            let manifest = path.join("skin.json");
            if let Ok(text) = fs::read_to_string(&manifest) {
                if let Ok(value) = serde_json::from_str::<Value>(&text) {
                    let id = value
                        .get("id")
                        .and_then(Value::as_str)
                        .or_else(|| path.file_name().and_then(|name| name.to_str()))
                        .unwrap_or("unknown");
                    let name = value.get("name").and_then(Value::as_str).unwrap_or(id);
                    skins.push(json!({"id": id, "name": name, "active": false}));
                }
            }
        }
    }
    skins.sort_by(|a, b| a["id"].as_str().cmp(&b["id"].as_str()));
    Ok(skins)
}

#[tauri::command]
pub fn save_calibration(app: AppHandle, id: String, calibration: Value) -> Result<(), String> {
    let id = safe_name(&id)?;
    let manifest = application_home(&app)?
        .join("skins")
        .join(id)
        .join("skin.json");
    if !manifest.exists() {
        return Ok(());
    }
    let mut value = read_json(&manifest, json!({}))?;
    if let (Some(avatar), Some(calibration)) = (
        value.get_mut("avatar").and_then(Value::as_object_mut),
        calibration.as_object(),
    ) {
        let _ = calibration;
        avatar.insert(
            "calibration".into(),
            serde_json::Value::Object(calibration.clone()),
        );
    }
    write_json(&manifest, &value)
}

#[tauri::command]
pub fn repair_skins(app: AppHandle) -> Result<Value, String> {
    let dir = application_home(&app)?.join("skins");
    fs::create_dir_all(&dir)
        .map_err(|error| format!("Failed to create skin directory: {error}"))?;
    Ok(json!({"ok": true, "repaired": [], "missing": []}))
}

#[tauri::command]
pub fn data_info(app: AppHandle) -> Result<Value, String> {
    let home = application_home(&app)?;
    Ok(json!({
        "home": home.to_string_lossy(),
        "portable": std::env::var_os("SODIUM_PET_HOME").is_some()
    }))
}

#[tauri::command]
pub fn get_files(app: AppHandle) -> Result<Vec<Value>, String> {
    let dir = application_home(&app)?.join("data/workspace");
    fs::create_dir_all(&dir).ok();
    let mut files = Vec::new();
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() {
                let name = path
                    .file_name()
                    .and_then(|value| value.to_str())
                    .unwrap_or("");
                files.push(json!({"name": name, "size": fs::metadata(&path).map(|m| m.len()).unwrap_or(0)}));
            }
        }
    }
    Ok(files)
}

#[tauri::command]
pub fn get_photos(app: AppHandle) -> Result<Vec<Value>, String> {
    let dir = application_home(&app)?.join("data/photos");
    fs::create_dir_all(&dir).ok();
    let mut photos = Vec::new();
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() {
                let file = path
                    .file_name()
                    .and_then(|value| value.to_str())
                    .unwrap_or("");
                photos.push(json!({"id": file, "file": file, "cat": "默认"}));
            }
        }
    }
    Ok(photos)
}

#[tauri::command]
pub fn get_profiles(app: AppHandle) -> Result<Vec<Value>, String> {
    let dir = application_home(&app)?.join("data/profiles");
    fs::create_dir_all(&dir).ok();
    let mut profiles = Vec::new();
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            if entry.path().is_dir() {
                let id = entry.file_name().to_string_lossy().into_owned();
                profiles.push(json!({"id": id, "name": id, "active": false, "level": "0"}));
            }
        }
    }
    if profiles.is_empty() {
        profiles.push(json!({"id": "xiaona", "name": "小钠", "active": true, "level": "0"}));
    }
    Ok(profiles)
}
