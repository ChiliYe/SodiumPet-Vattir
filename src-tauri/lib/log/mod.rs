use std::{
    fs::{self, File},
    io::Write,
    path::PathBuf,
    sync::{Arc, Mutex},
};

use chrono::Local;
use tauri::{AppHandle, Manager, State};

pub use crate::lib::types::log::{LogLevel, LogState, OpenedLogType};

pub struct IConsole;

impl IConsole {
    fn write(log: &OpenedLogType, level: &str, message: &str) -> Result<(), String> {
        let file = log
            .log
            .as_ref()
            .ok_or_else(|| "Log file is not opened.".to_string())?;
        let mut file = file
            .lock()
            .map_err(|error| format!("Failed to lock log file: {error}"))?;
        let timestamp = Local::now().format("%Y-%m-%d %H:%M:%S%.3f");

        writeln!(file, "[{level}] {timestamp} {message}")
            .map_err(|error| format!("Failed to write to log file: {error}"))
    }

    fn note(log: &OpenedLogType, message: &str) -> Result<(), String> {
        Self::write(log, "NOTE", message)
    }

    fn warn(log: &OpenedLogType, message: &str) -> Result<(), String> {
        Self::write(log, "WARN", message)
    }

    fn error(log: &OpenedLogType, message: &str) -> Result<(), String> {
        Self::write(log, "ERROR", message)
    }

    fn fatal(log: &OpenedLogType, message: &str) -> Result<(), String> {
        Self::write(log, "FATAL", message)
    }
}

#[tauri::command]
pub fn open_log_file(app: AppHandle, state: State<'_, LogState>) -> Result<OpenedLogType, String> {
    let mut opened_log = state
        .opened_log
        .lock()
        .map_err(|error| format!("Failed to lock log state: {error}"))?;

    if let Some(log) = opened_log.as_ref() {
        return Ok(log.clone());
    }

    let mut log_dir: PathBuf = app
        .path()
        .app_data_dir()
        .map_err(|error| format!("Failed to resolve application data directory: {error}"))?;
    log_dir.push("Logs");
    fs::create_dir_all(&log_dir)
        .map_err(|error| format!("Failed to create log directory: {error}"))?;

    let timestamp = Local::now().format("%Y-%m-%d_%H-%M-%S%.3f");
    let path = log_dir.join(format!("{timestamp}.log"));
    let file = File::create(&path)
        .map_err(|error| format!("Failed to create log file at {}: {error}", path.display()))?;
    let log = OpenedLogType {
        path: path.to_string_lossy().into_owned(),
        log: Some(Arc::new(Mutex::new(file))),
    };

    *opened_log = Some(log.clone());
    Ok(log)
}

#[tauri::command]
pub fn write_log(
    level: LogLevel,
    message: String,
    state: State<'_, LogState>,
) -> Result<(), String> {
    let log = state
        .opened_log
        .lock()
        .map_err(|error| format!("Failed to lock log state: {error}"))?
        .clone()
        .ok_or_else(|| "Log file is not opened.".to_string())?;

    match level {
        LogLevel::Note => IConsole::note(&log, &message),
        LogLevel::Warn => IConsole::warn(&log, &message),
        LogLevel::Error => IConsole::error(&log, &message),
        LogLevel::Fatal => IConsole::fatal(&log, &message),
    }
}

/// 当应用运行时发生未能通过 Tauri State 正常处理的错误时，
/// 直接写入应用数据目录下的 Logs 目录，不依赖控制台输出。
pub fn write_fallback_error(app_handle: &tauri::AppHandle, message: &str) -> Result<(), String> {
    use tauri::Manager;

    let app_data_dir = app_handle
        .path()
        .app_data_dir()
        .map_err(|error| format!("Failed to resolve application data directory: {error}"))?;
    let log_dir = app_data_dir.join("Logs");
    fs::create_dir_all(&log_dir)
        .map_err(|error| format!("Failed to create log directory: {error}"))?;
    let timestamp = Local::now().format("%Y-%m-%d_%H-%M-%S%.3f");
    let path = log_dir.join(format!("{timestamp}.log"));
    let mut file = File::create(&path)
        .map_err(|error| format!("Failed to create log file at {}: {error}", path.display()))?;
    let timestamp = Local::now().format("%Y-%m-%d %H:%M:%S%.3f");
    writeln!(file, "[ERROR] {timestamp} {message}")
        .map_err(|error| format!("Failed to write fallback log: {error}"))
}
