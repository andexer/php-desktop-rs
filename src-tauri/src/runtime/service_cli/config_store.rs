use super::recipe::ServiceRecipe;
use crate::constants::CONFIG_FILE_NAME;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/*
 * Lectura, escritura e inspección de la sección `services` en config.json (SRP).
 */
pub(super) fn load_config_json(base_dir: &Path) -> Result<(PathBuf, Value), String> {
    let path = base_dir.join(CONFIG_FILE_NAME);
    let content = fs::read_to_string(&path).map_err(|e| {
        crate::i18n::textf("config.read_failed", &[path.display().to_string(), e.to_string()])
    })?;
    let val: Value = serde_json::from_str(&content).map_err(|e| {
        crate::i18n::textf("config.parse_failed", &[path.display().to_string(), e.to_string()])
    })?;
    Ok((path, val))
}

pub(super) fn save_config_json(path: &Path, value: &Value) -> Result<(), String> {
    let pretty = serde_json::to_string_pretty(value)
        .map_err(|e| crate::i18n::textf("services_cli.config_serialize_failed", &[e.to_string()]))?;
    fs::write(path, format!("{}\n", pretty))
        .map_err(|e| crate::i18n::textf("services_cli.config_save_failed", &[e.to_string()]))
}

pub(super) fn extract_configured_services(cfg: &Value) -> BTreeMap<String, bool> {
    let mut map = BTreeMap::new();
    if let Some(obj) = cfg.get("services").and_then(Value::as_object) {
        for (name, val) in obj {
            let enabled = match val {
                Value::Bool(b) => *b,
                Value::Object(m) => m.get("enabled").and_then(Value::as_bool).unwrap_or(true),
                _ => false,
            };
            map.insert(name.to_lowercase(), enabled);
        }
    }
    let arr_opt = cfg
        .get("services")
        .and_then(Value::as_array)
        .or_else(|| {
            cfg.get("runtime")
                .and_then(|r| r.get("services"))
                .and_then(Value::as_array)
        });
    if let Some(arr) = arr_opt {
        for item in arr {
            if let Some(name) = item.get("name").and_then(Value::as_str) {
                let enabled = item.get("enabled").and_then(Value::as_bool).unwrap_or(false);
                map.insert(name.to_lowercase(), enabled);
            }
        }
    }
    map
}

pub(super) fn extract_service_status_entries(
    cfg: &Value,
    recipes: &BTreeMap<String, ServiceRecipe>,
) -> Vec<(String, bool, String, u16, String)> {
    let mut out = Vec::new();
    if let Some(obj) = cfg.get("services").and_then(Value::as_object) {
        for (name, val) in obj {
            let key = name.to_lowercase();
            let recipe = recipes.get(&key);
            let default_host = recipe
                .map(|r| r.health_check_host.clone())
                .unwrap_or_else(|| "127.0.0.1".to_string());
            let default_port = recipe.map(|r| r.default_port).unwrap_or(0);
            let default_bin = recipe.map(|r| r.binary.clone()).unwrap_or_default();

            let (enabled, host, port, bin_rel) = match val {
                Value::Bool(b) => (*b, default_host, default_port, default_bin),
                Value::Object(m) => (
                    m.get("enabled").and_then(Value::as_bool).unwrap_or(true),
                    m.get("host")
                        .or_else(|| m.get("health_check_host"))
                        .and_then(Value::as_str)
                        .map(ToString::to_string)
                        .unwrap_or(default_host),
                    m.get("port")
                        .or_else(|| m.get("health_check_port"))
                        .and_then(Value::as_u64)
                        .map(|p| p as u16)
                        .unwrap_or(default_port),
                    m.get("binary")
                        .and_then(Value::as_str)
                        .map(ToString::to_string)
                        .unwrap_or(default_bin),
                ),
                _ => continue,
            };
            out.push((key, enabled, host, port, bin_rel));
        }
        return out;
    }

    let arr_opt = cfg
        .get("services")
        .and_then(Value::as_array)
        .or_else(|| {
            cfg.get("runtime")
                .and_then(|r| r.get("services"))
                .and_then(Value::as_array)
        });
    if let Some(arr) = arr_opt {
        for svc in arr {
            let name = svc
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or("service")
                .to_string();
            let enabled = svc.get("enabled").and_then(Value::as_bool).unwrap_or(false);
            let host = svc
                .get("health_check_host")
                .and_then(Value::as_str)
                .unwrap_or("127.0.0.1")
                .to_string();
            let port = svc
                .get("health_check_port")
                .and_then(Value::as_u64)
                .unwrap_or(0) as u16;
            let bin_rel = svc
                .get("binary")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            out.push((name, enabled, host, port, bin_rel));
        }
    }
    out
}
