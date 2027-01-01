use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter};

const MAX_LOG_ENTRIES: usize = 1000;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LogEntry {
    pub id: u64,
    pub timestamp: String,
    pub level: String,
    pub scope: String,
    pub message: String,
    pub detail: Option<String>,
}

#[derive(Clone)]
pub struct AppLogger {
    inner: Arc<LoggerInner>,
}

struct LoggerInner {
    next_id: AtomicU64,
    entries: Mutex<VecDeque<LogEntry>>,
    log_file: Mutex<Option<PathBuf>>,
    app_handle: Mutex<Option<AppHandle>>,
}

impl Default for AppLogger {
    fn default() -> Self {
        Self {
            inner: Arc::new(LoggerInner {
                next_id: AtomicU64::new(1),
                entries: Mutex::new(VecDeque::with_capacity(MAX_LOG_ENTRIES)),
                log_file: Mutex::new(None),
                app_handle: Mutex::new(None),
            }),
        }
    }
}

impl AppLogger {
    pub fn init(&self, app_handle: AppHandle, log_file_path: PathBuf) -> Result<(), String> {
        if let Ok(mut h) = self.inner.app_handle.lock() {
            *h = Some(app_handle);
        }
        if let Some(parent) = log_file_path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent).map_err(|e| {
                format!("Failed to create log directory {}: {e}", parent.display())
            })?;
        }
        OpenOptions::new()
            .create(true)
            .append(true)
            .open(&log_file_path)
            .map_err(|e| format!("Failed to open log file {}: {e}", log_file_path.display()))?;
        if let Ok(mut f) = self.inner.log_file.lock() {
            *f = Some(log_file_path);
        }
        Ok(())
    }

    pub fn log(&self, level: &str, scope: &str, message: impl Into<String>, detail: Option<String>) {
        let entry = LogEntry {
            id: self.inner.next_id.fetch_add(1, Ordering::Relaxed),
            timestamp: format_now_utc(),
            level: level.to_ascii_uppercase(),
            scope: scope.to_string(),
            message: message.into(),
            detail,
        };

        if let Ok(mut entries) = self.inner.entries.lock() {
            if entries.len() >= MAX_LOG_ENTRIES {
                entries.pop_front();
            }
            entries.push_back(entry.clone());
        }

        if let Ok(path_guard) = self.inner.log_file.lock()
            && let Some(path) = path_guard.as_deref()
        {
            append_to_file(path, &entry);
        }

        if let Ok(handle_guard) = self.inner.app_handle.lock()
            && let Some(handle) = handle_guard.as_ref()
        {
            let _ = handle.emit("app-log", &entry);
        }
    }

    pub fn info(&self, scope: &str, message: impl Into<String>, detail: Option<String>) {
        self.log("INFO", scope, message, detail);
    }

    pub fn warn(&self, scope: &str, message: impl Into<String>, detail: Option<String>) {
        self.log("WARN", scope, message, detail);
    }

    pub fn error(&self, scope: &str, message: impl Into<String>, detail: Option<String>) {
        self.log("ERROR", scope, message, detail);
    }

    pub fn get_all(&self) -> Vec<LogEntry> {
        self.inner
            .entries
            .lock()
            .map(|e| e.iter().cloned().collect())
            .unwrap_or_default()
    }

    pub fn clear(&self) {
        if let Ok(mut entries) = self.inner.entries.lock() {
            entries.clear();
        }
        if let Ok(path_guard) = self.inner.log_file.lock()
            && let Some(path) = path_guard.as_deref()
        {
            let _ = fs::write(path, b"");
        }
    }

    pub fn log_file_path(&self) -> Option<String> {
        self.inner
            .log_file
            .lock()
            .ok()
            .and_then(|g| g.as_ref().map(|p| p.to_string_lossy().to_string()))
    }
}

fn append_to_file(path: &Path, entry: &LogEntry) {
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
        if let Some(detail) = &entry.detail {
            let _ = writeln!(
                file,
                "[{}] [{}] [{}] {} | {}",
                entry.timestamp, entry.level, entry.scope, entry.message, detail
            );
        } else {
            let _ = writeln!(
                file,
                "[{}] [{}] [{}] {}",
                entry.timestamp, entry.level, entry.scope, entry.message
            );
        }
    }
}

/// Formats current UTC timestamp as `YYYY-MM-DD HH:MM:SS.mmm` without extra crates.
fn format_now_utc() -> String {
    let dur = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let total_secs = dur.as_secs();
    let millis = dur.subsec_millis();
    let secs_of_day = total_secs % 86_400;
    let hour = secs_of_day / 3600;
    let minute = (secs_of_day % 3600) / 60;
    let second = secs_of_day % 60;
    let days = (total_secs / 86_400) as i64;
    let (year, month, day) = civil_from_days(days);
    format!("{year:04}-{month:02}-{day:02} {hour:02}:{minute:02}:{second:02}.{millis:03}")
}

/// Howard Hinnant's civil-from-days algorithm (days since 1970-01-01).
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };
    (year, m as u32, d as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn in_memory_logging_works_without_log_file() {
        let logger = AppLogger::default();
        logger.info("app", "Started", None);
        logger.warn("paths", "Read-only folder", Some("C:\\Program Files\\TinySub".into()));
        logger.error("io", "Write failed", None);

        let entries = logger.get_all();
        assert_eq!(entries.len(), 3);
        assert_eq!(entries[0].level, "INFO");
        assert_eq!(entries[1].level, "WARN");
        assert_eq!(entries[2].level, "ERROR");
        assert!(logger.log_file_path().is_none());

        logger.clear();
        assert!(logger.get_all().is_empty());
    }
}
