mod sections;
#[cfg(test)]
mod tests;

use crate::config::schema::AppConfig;
use crate::constants::DEFAULT_APP_NAME;
use sections::{
    apply_app_section, apply_php_section, apply_server_section, apply_window_section,
    parse_services_value,
};
use serde_json::{Map, Value};
use std::path::Path;

/*
 * Parser unificado de config.json (SRP / OCP).
 * Acepta tanto el formato moderno simplificado (app, window, server, php, services)
 * como el formato heredado (app, ui, runtime, build) y alias phpdesktop-chrome.
 */
pub fn parse_unified_config(raw_json: &str, base_dir: Option<&Path>) -> Result<AppConfig, String> {
    let root_val: Value =
        serde_json::from_str(raw_json).map_err(|e| format!("JSON inválido: {}", e))?;
    let Some(root) = root_val.as_object() else {
        return Err("La raíz de config.json debe ser un objeto JSON".to_string());
    };

    let mut cfg = parse_legacy_base(root)?;

    if let Some(app_obj) = root
        .get("app")
        .or_else(|| root.get("application"))
        .and_then(Value::as_object)
    {
        apply_app_section(&mut cfg.app, app_obj);
    }

    if let Some(dbg_obj) = root.get("debugging").and_then(Value::as_object) {
        if let Some(v) = dbg_obj
            .get("debug")
            .or_else(|| dbg_obj.get("show_console"))
            .and_then(Value::as_bool)
        {
            cfg.app.debug = v;
        }
        if let Some(v) = get_str(dbg_obj, "log_file") {
            cfg.app.log_file = v.trim().to_string();
        }
        if let Some(v) = get_str(dbg_obj, "log_level") {
            cfg.app.log_level = v.trim().to_lowercase();
        }
    }

    apply_derived_name_defaults(root, &mut cfg);

    if let Some(win_obj) = root
        .get("window")
        .or_else(|| root.get("main_window"))
        .and_then(Value::as_object)
    {
        apply_window_section(&mut cfg, win_obj)?;
    }
    if let Some(pop_obj) = root.get("popup_window").and_then(Value::as_object) {
        if let Some((w, h)) =
            parse_u32_pair(pop_obj.get("default_size").or_else(|| pop_obj.get("size")))
        {
            cfg.ui.popup_window.width = w;
            cfg.ui.popup_window.height = h;
        }
        if let Some(v) = pop_obj
            .get("center_relative_to_parent")
            .or_else(|| pop_obj.get("center"))
            .and_then(Value::as_bool)
        {
            cfg.ui.popup_window.center = v;
        }
        if let Some(v) = get_str(pop_obj, "fixed_title") {
            cfg.ui.popup_window.fixed_title = v;
        }
        if let Some(v) = get_str(pop_obj, "icon") {
            cfg.ui.popup_window.icon = v;
        }
    }

    if let Some(chrome_obj) = root.get("chrome").and_then(Value::as_object) {
        if let Some(cache) = get_str(chrome_obj, "cache_path") {
            let trimmed = cache.trim();
            cfg.ui.webview.cache_path = if trimmed.is_empty() {
                None
            } else {
                Some(trimmed.to_string())
            };
        }
        if let Some(v) = chrome_obj.get("external_navigation").and_then(Value::as_bool) {
            cfg.ui.webview.external_navigation = v;
        }
        if let Some(v) = chrome_obj.get("external_drag").and_then(Value::as_bool) {
            cfg.ui.webview.external_drag = v;
        }
        if let Some(v) = chrome_obj.get("enable_downloads").and_then(Value::as_bool) {
            cfg.ui.webview.enable_downloads = v;
        }
        if let Some(cm_obj) = chrome_obj.get("context_menu").and_then(Value::as_object) {
            if let Some(v) = cm_obj.get("enable_menu").and_then(Value::as_bool) {
                cfg.ui.webview.context_menu.enabled = v;
            }
            if let Some(v) = cm_obj.get("navigation").and_then(Value::as_bool) {
                cfg.ui.webview.context_menu.allow_navigation = v;
            }
            if let Some(v) = cm_obj.get("print").and_then(Value::as_bool) {
                cfg.ui.webview.context_menu.allow_print = v;
            }
            if let Some(v) = cm_obj.get("devtools").and_then(Value::as_bool) {
                cfg.ui.webview.context_menu.allow_inspect = v;
            }
            if let Some(v) = cm_obj
                .get("open_in_external_browser")
                .and_then(Value::as_bool)
            {
                cfg.ui.webview.context_menu.allow_open_external = v;
            }
        }
    }

    if let Some(srv_obj) = root
        .get("server")
        .or_else(|| root.get("web_server"))
        .and_then(Value::as_object)
    {
        apply_server_section(&mut cfg, srv_obj);
    }

    if let Some(php_obj) = root.get("php").and_then(Value::as_object) {
        apply_php_section(&mut cfg, php_obj);
    }

    if let Some(svc_val) = root.get("services") {
        let mut parsed_services = parse_services_value(svc_val, base_dir, &mut cfg.runtime.php.env)?;
        cfg.runtime.services.clear();
        cfg.runtime.services.append(&mut parsed_services);
    }

    Ok(cfg)
}

fn apply_derived_name_defaults(root: &Map<String, Value>, cfg: &mut AppConfig) {
    if cfg.app.name.trim().is_empty() {
        return;
    }
    let has_window_title = root
        .get("window")
        .and_then(|v| v.get("title"))
        .and_then(Value::as_str)
        .is_some()
        || root
            .get("ui")
            .and_then(|u| u.get("window"))
            .and_then(|w| w.get("title"))
            .and_then(Value::as_str)
            .is_some();
    if !has_window_title {
        cfg.ui.window.title = cfg.app.name.clone();
    }

    let has_tray_tooltip = root
        .get("window")
        .and_then(|v| v.get("tray"))
        .and_then(|t| t.get("tooltip"))
        .and_then(Value::as_str)
        .is_some()
        || root
            .get("ui")
            .and_then(|u| u.get("tray"))
            .and_then(|t| t.get("tooltip"))
            .and_then(Value::as_str)
            .is_some();
    if !has_tray_tooltip {
        cfg.ui.tray.tooltip = cfg.app.name.clone();
    }

    let has_short_name = root
        .get("app")
        .and_then(|a| a.get("short_name"))
        .and_then(Value::as_str)
        .is_some();
    if !has_short_name && cfg.app.name != DEFAULT_APP_NAME {
        cfg.app.short_name = cfg.app.name.clone();
    }
}

fn parse_legacy_base(root: &Map<String, Value>) -> Result<AppConfig, String> {
    let mut legacy_obj = Map::new();
    for key in ["ui", "runtime", "build"] {
        if let Some(val) = root.get(key) {
            legacy_obj.insert(key.to_string(), val.clone());
        }
    }
    if legacy_obj.is_empty() {
        return Ok(AppConfig::default());
    }
    serde_json::from_value::<AppConfig>(Value::Object(legacy_obj))
        .map_err(|e| format!("Sección de configuración inválida: {}", e))
}

fn parse_u32_pair(val: Option<&Value>) -> Option<(u32, u32)> {
    let arr = val?.as_array()?;
    if arr.len() < 2 {
        return None;
    }
    Some((arr[0].as_u64()? as u32, arr[1].as_u64()? as u32))
}

fn get_str(obj: &Map<String, Value>, key: &str) -> Option<String> {
    obj.get(key).and_then(Value::as_str).map(ToString::to_string)
}

fn value_to_string(v: &Value) -> Option<String> {
    match v {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        Value::Bool(b) => Some(if *b { "true" } else { "false" }.to_string()),
        _ => None,
    }
}
