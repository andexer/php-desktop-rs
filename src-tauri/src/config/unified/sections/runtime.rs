use crate::config::schema::AppConfig;
use serde_json::{Map, Value};
use crate::config::unified::{get_str, value_to_string};

pub(crate) fn apply_server_section(cfg: &mut AppConfig, obj: &Map<String, Value>) {
    if let Some(value) = get_str(obj, "framework") {
        cfg.runtime.framework = value;
    }
    if let Some(value) = get_str(obj, "binary") {
        cfg.runtime.server.binary = value;
    }
    if let Some(value) = get_str(obj, "root").or_else(|| get_str(obj, "www_directory")) {
        cfg.runtime.server.document_root = value;
    }
    if let Some(value) = get_str(obj, "entry") {
        cfg.runtime.server.entry_point = value;
    }
    if let Some(files) = obj.get("index_files").and_then(Value::as_array) {
        let parsed: Vec<String> = files
            .iter()
            .filter_map(Value::as_str)
            .map(|s| s.trim().trim_start_matches('/').to_string())
            .filter(|s| !s.is_empty())
            .collect();
        if !parsed.is_empty() {
            if get_str(obj, "entry").is_none() {
                cfg.runtime.server.entry_point = parsed[0].clone();
            }
            cfg.runtime.server.index_files = parsed;
        }
    }
    if let Some(value) = get_str(obj, "error_404_handler").or_else(|| get_str(obj, "404_handler")) {
        let trimmed = value.trim();
        cfg.runtime.server.error_404_handler = if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.to_string())
        };
    }
    if let Some(hidden) = obj.get("hide_files").and_then(Value::as_array) {
        cfg.runtime.server.hide_files = hidden
            .iter()
            .filter_map(Value::as_str)
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
    }
    if let Some(value) = get_str(obj, "worker_script") {
        cfg.runtime.server.worker_script = value;
    }
    if let Some(value) = obj.get("worker_mode").and_then(Value::as_bool) {
        cfg.runtime.server.worker_mode = value;
    }
    if let Some(value) = obj.get("allow_external_browser").and_then(Value::as_bool) {
        cfg.runtime.server.allow_external_browser = value;
    }
    if let Some(value) = obj.get("startup_timeout_ms").and_then(Value::as_u64) {
        cfg.runtime.server.startup_timeout_ms = value;
    }
    if let Some((host, port)) = obj
        .get("listen")
        .or_else(|| obj.get("listen_on"))
        .and_then(|value| {
            let values = value.as_array()?;
            let host = values.first()?.as_str()?.to_string();
            let port = values.get(1)?.as_u64()?;
            Some((host, port))
        })
    {
        cfg.runtime.server.host = host;
        cfg.runtime.server.port = u16::try_from(port).unwrap_or(0);
    }
}

pub(crate) fn apply_php_section(cfg: &mut AppConfig, obj: &Map<String, Value>) {
    if let Some(values) = obj.get("ini").and_then(Value::as_object) {
        for (key, value) in values {
            if let Some(value) = value_to_string(value) {
                cfg.runtime.php.ini.insert(key.clone(), value);
            }
        }
    }
    if let Some(values) = obj.get("env").and_then(Value::as_object) {
        for (key, value) in values {
            if let Some(value) = value_to_string(value) {
                cfg.runtime.php.env.insert(key.clone(), value);
            }
        }
    }
}
