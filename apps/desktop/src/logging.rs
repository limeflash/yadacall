use std::path::PathBuf;

use tracing_appender::non_blocking::WorkerGuard;
use tracing_appender::rolling::{Builder, Rotation};
use tracing_subscriber::EnvFilter;
use yc_app::paths;

use crate::services;

const KEPT_DAYS: usize = 7;
/// ONNX Runtime reports every allocation at `info`.
const FILTER: &str = "info,ort=warn";

/// Logs to a daily file. Headless and demo runs, and a log folder that is not writable, use stderr.
pub fn init() -> Option<WorkerGuard> {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(FILTER));
    let dir = directory();
    let to_file = !rune::is_headless() && !services::is_demo();
    let ready = to_file && std::fs::create_dir_all(&dir).is_ok();
    let appender = ready.then_some(()).and_then(|()| {
        Builder::new()
            .rotation(Rotation::DAILY)
            .filename_prefix("yadacall.log")
            .max_log_files(KEPT_DAYS)
            .build(&dir)
            .ok()
    });
    let logs = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_ansi(false);
    match appender {
        Some(appender) => {
            let (writer, guard) = tracing_appender::non_blocking(appender);
            logs.with_writer(writer).init();
            Some(guard)
        }
        None => {
            logs.with_writer(std::io::stderr).init();
            None
        }
    }
}

fn directory() -> PathBuf {
    if services::is_set_apart() {
        return services::data_dir().join("logs");
    }
    let home = paths::home_dir();
    if cfg!(target_os = "macos") {
        home.join("Library/Logs/YadaCall")
    } else if cfg!(windows) {
        std::env::var_os("LOCALAPPDATA")
            .map_or_else(|| home.join("AppData/Local"), PathBuf::from)
            .join("YadaCall/logs")
    } else {
        std::env::var_os("XDG_STATE_HOME")
            .map_or_else(|| home.join(".local/state"), PathBuf::from)
            .join("yadacall")
    }
}
