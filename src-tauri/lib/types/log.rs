use std::{
    fs::File,
    sync::{Arc, Mutex},
};

use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize)]
pub struct OpenedLogType {
    pub path: String,
    #[serde(skip)]
    pub(crate) log: Option<Arc<Mutex<File>>>,
}

#[derive(Default)]
pub struct LogState {
    pub(crate) opened_log: Mutex<Option<OpenedLogType>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LogLevel {
    Note,
    Warn,
    Error,
    Fatal,
}
