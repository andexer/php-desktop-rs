use crate::constants::LOG_BUFFER_CAPACITY;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::VecDeque;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

/*
 * Representa una entrada normalizada de log o petición HTTP del runtime FrankenPHP.
 */
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuntimeLogEntry {
    pub timestamp_ms: u64,
    pub level: String,
    pub status: Option<u16>,
    pub method: Option<String>,
    pub uri: Option<String>,
    pub duration_ms: Option<f64>,
    pub remote_ip: Option<String>,
    pub message: String,
}

struct LogBufferState {
    next_id: u64,
    entries: VecDeque<(u64, RuntimeLogEntry)>,
}

struct FileLogSink {
    path: PathBuf,
    min_level: u8,
}

/*
 * Buffer circular seguro para hilos con cursor incremental O(1) y salida opcional a archivo.
 */
#[derive(Clone)]
pub struct LogRingBuffer {
    inner: Arc<Mutex<LogBufferState>>,
    capacity: usize,
    file_sink: Option<Arc<FileLogSink>>,
}

impl Default for LogRingBuffer {
    fn default() -> Self {
        Self::with_capacity(LOG_BUFFER_CAPACITY)
    }
}

impl LogRingBuffer {
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            inner: Arc::new(Mutex::new(LogBufferState {
                next_id: 1,
                entries: VecDeque::with_capacity(capacity),
            })),
            capacity,
            file_sink: None,
        }
    }

    pub fn with_file_sink(mut self, path: PathBuf, level: &str) -> Self {
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        self.file_sink = Some(Arc::new(FileLogSink {
            path,
            min_level: parse_log_level_rank(level),
        }));
        self
    }

    pub fn push(&self, entry: RuntimeLogEntry) {
        if let Some(sink) = self.file_sink.as_ref() {
            if parse_log_level_rank(&entry.level) >= sink.min_level {
                append_entry_to_file(&sink.path, &entry);
            }
        }
        if let Ok(mut guard) = self.inner.lock() {
            let id = guard.next_id;
            guard.next_id = guard.next_id.saturating_add(1);
            if guard.entries.len() >= self.capacity {
                guard.entries.pop_front();
            }
            guard.entries.push_back((id, entry));
        }
    }

    pub fn snapshot(&self) -> Vec<RuntimeLogEntry> {
        self.inner
            .lock()
            .map(|guard| guard.entries.iter().map(|(_, e)| e.clone()).collect())
            .unwrap_or_default()
    }

    pub fn snapshot_since(&self, last_id: u64) -> (u64, Vec<RuntimeLogEntry>) {
        self.inner
            .lock()
            .map(|guard| {
                let mut newest = last_id;
                let mut out = Vec::new();
                for (id, entry) in &guard.entries {
                    if *id > last_id {
                        newest = *id;
                        out.push(entry.clone());
                    }
                }
                (newest, out)
            })
            .unwrap_or((last_id, Vec::new()))
    }

    pub fn clear(&self) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.entries.clear();
        }
    }
}

fn parse_log_level_rank(level: &str) -> u8 {
    match level.trim().to_lowercase().as_str() {
        "debug" | "debug1" | "debug2" | "debug3" | "debug4" | "trace" => 1,
        "info" | "http" => 2,
        "warn" | "warning" => 3,
        "error" | "fatal" => 4,
        _ => 2,
    }
}

fn append_entry_to_file(path: &Path, entry: &RuntimeLogEntry) {
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(
            file,
            "[{}] [{}] {}",
            entry.timestamp_ms,
            entry.level.to_uppercase(),
            entry.message
        );
    }
}

/*
 * Parsea líneas JSON de Caddy/FrankenPHP o texto plano en RuntimeLogEntry.
 */
pub fn parse_runtime_log_line(raw_line: &str, is_stderr: bool) -> Option<RuntimeLogEntry> {
    let trimmed = raw_line.trim();
    if trimmed.is_empty() {
        return None;
    }

    let now_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64;

    if let Ok(json) = serde_json::from_str::<Value>(trimmed) {
        let status = json
            .get("status")
            .and_then(|v| v.as_u64())
            .map(|v| v as u16);

        if let Some(req) = json.get("request") {
            let method = req
                .get("method")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
            let uri = req
                .get("uri")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
            let remote_ip = req
                .get("remote_ip")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
            let duration_ms = json
                .get("duration")
                .and_then(|v| v.as_f64())
                .map(|sec| (sec * 1000.0 * 10.0).round() / 10.0);

            if status.is_some() || uri.is_some() {
                let raw_msg = json
                    .get("error")
                    .and_then(|v| v.as_str())
                    .or_else(|| json.get("msg").and_then(|v| v.as_str()))
                    .unwrap_or("");
                let err_msg = if raw_msg.eq_ignore_ascii_case("handled request")
                    && status.unwrap_or(200) < 400
                {
                    String::new()
                } else {
                    raw_msg.to_string()
                };
                let level = match status {
                    Some(code) if code >= 500 => "error",
                    Some(code) if code >= 400 => "warn",
                    _ => "http",
                };
                return Some(RuntimeLogEntry {
                    timestamp_ms: now_ms,
                    level: level.to_string(),
                    status,
                    method,
                    uri,
                    duration_ms,
                    remote_ip,
                    message: err_msg,
                });
            }
        }

        let level = json
            .get("level")
            .and_then(|v| v.as_str())
            .unwrap_or(if is_stderr { "error" } else { "info" })
            .to_lowercase();
        let msg = json
            .get("msg")
            .and_then(|v| v.as_str())
            .unwrap_or(trimmed)
            .to_string();
        let err_detail = json.get("error").and_then(|v| v.as_str());
        let full_msg = match err_detail {
            Some(detail) if !detail.is_empty() => format!("{} — {}", msg, detail),
            _ => msg,
        };

        return Some(RuntimeLogEntry {
            timestamp_ms: now_ms,
            level,
            status: None,
            method: None,
            uri: None,
            duration_ms: None,
            remote_ip: None,
            message: full_msg,
        });
    }

    Some(RuntimeLogEntry {
        timestamp_ms: now_ms,
        level: if is_stderr {
            "error".to_string()
        } else {
            "info".to_string()
        },
        status: None,
        method: None,
        uri: None,
        duration_ms: None,
        remote_ip: None,
        message: trimmed.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::{parse_runtime_log_line, LogRingBuffer};

    #[test]
    fn parses_caddy_http_access_and_info_logs() {
        let http_line = r#"{"level":"info","logger":"http.log.access","request":{"remote_ip":"127.0.0.1","method":"GET","uri":"/api/health"},"duration":0.0042,"status":200}"#;
        let entry = parse_runtime_log_line(http_line, false).expect("should parse http entry");
        assert_eq!(entry.status, Some(200));
        assert_eq!(entry.method.as_deref(), Some("GET"));
        assert_eq!(entry.uri.as_deref(), Some("/api/health"));
        assert_eq!(entry.duration_ms, Some(4.2));

        let buf = LogRingBuffer::with_capacity(2);
        buf.push(entry.clone());
        buf.push(entry.clone());
        buf.push(entry);
        assert_eq!(buf.snapshot().len(), 2);
    }

    #[test]
    fn file_sink_filters_by_level_and_writes_entries() {
        let log_path = std::env::temp_dir().join(format!("pdr-log-sink-{}.log", std::process::id()));
        let _ = std::fs::remove_file(&log_path);

        let buf = LogRingBuffer::with_capacity(8).with_file_sink(log_path.clone(), "warn");
        if let Some(info_entry) = parse_runtime_log_line("hello info", false) {
            buf.push(info_entry);
        }
        if let Some(err_entry) = parse_runtime_log_line("fatal boom", true) {
            buf.push(err_entry);
        }

        let content = std::fs::read_to_string(&log_path).expect("log file should exist");
        assert!(!content.contains("hello info"));
        assert!(content.contains("fatal boom"));
        let _ = std::fs::remove_file(&log_path);
    }
}
