use crate::config::schema::{AppConfig, ContextMenuConfig, PopupWindowConfig, ShortcutsConfig, TrayConfig};
use serde_json::{Map, Value};
use crate::config::unified::{get_str, parse_u32_pair};

pub(crate) fn apply_window_section(cfg: &mut AppConfig, obj: &Map<String, Value>) -> Result<(), String> {
    let win = &mut cfg.ui.window;
    if let Some(v) = get_str(obj, "title") {
        win.title = v;
    }
    if let Some((w, h)) = parse_u32_pair(obj.get("size").or_else(|| obj.get("default_size"))) {
        win.width = w;
        win.height = h;
    }
    if let Some(w) = obj.get("width").and_then(Value::as_u64) {
        win.width = w as u32;
    }
    if let Some(h) = obj.get("height").and_then(Value::as_u64) {
        win.height = h as u32;
    }
    if let Some((mw, mh)) = parse_u32_pair(obj.get("min_size").or_else(|| obj.get("minimum_size"))) {
        win.min_width = Some(mw);
        win.min_height = Some(mh);
    }
    if let Some(mw) = obj.get("min_width").and_then(Value::as_u64) {
        win.min_width = Some(mw as u32);
    }
    if let Some(mh) = obj.get("min_height").and_then(Value::as_u64) {
        win.min_height = Some(mh as u32);
    }
    if let Some((xw, xh)) = parse_u32_pair(obj.get("max_size").or_else(|| obj.get("maximum_size"))) {
        win.max_width = (xw > 0).then_some(xw);
        win.max_height = (xh > 0).then_some(xh);
    }
    if let Some(xw) = obj.get("max_width").and_then(Value::as_u64) {
        win.max_width = (xw > 0).then_some(xw as u32);
    }
    if let Some(xh) = obj.get("max_height").and_then(Value::as_u64) {
        win.max_height = (xh > 0).then_some(xh as u32);
    }
    if let Some(v) = obj
        .get("center")
        .or_else(|| obj.get("center_on_screen"))
        .and_then(Value::as_bool)
    {
        win.center = v;
    }
    if let Some(v) = obj.get("resizable").and_then(Value::as_bool) {
        win.resizable = v;
    }
    if let Some(v) = obj.get("minimizable").and_then(Value::as_bool) {
        win.minimizable = v;
    }
    if let Some(v) = obj.get("maximizable").and_then(Value::as_bool) {
        win.maximizable = v;
    }
    if let Some(v) = obj.get("disable_maximize_button").and_then(Value::as_bool) {
        win.maximizable = !v;
    }
    if let Some(v) = obj.get("closable").and_then(Value::as_bool) {
        win.closable = v;
    }
    if let Some(v) = obj
        .get("maximized")
        .or_else(|| obj.get("start_maximized"))
        .and_then(Value::as_bool)
    {
        win.maximized = v;
    }
    if let Some(v) = obj
        .get("fullscreen")
        .or_else(|| obj.get("start_fullscreen"))
        .and_then(Value::as_bool)
    {
        win.fullscreen = v;
    }
    if let Some(v) = obj.get("decorations").and_then(Value::as_bool) {
        win.decorations = v;
    }
    if let Some(v) = obj.get("always_on_top").and_then(Value::as_bool) {
        win.always_on_top = v;
    }

    if let Some(devtools) = obj.get("devtools").and_then(Value::as_bool) {
        cfg.ui.webview.devtools = devtools;
        if devtools {
            cfg.ui.webview.block_inspect_shortcuts = false;
            cfg.ui.webview.context_menu.allow_inspect = true;
            cfg.ui.webview.context_menu.allow_console = true;
        }
    }
    if let Some(block) = obj.get("block_inspect_shortcuts").and_then(Value::as_bool) {
        cfg.ui.webview.block_inspect_shortcuts = block;
    }
    if let Some(cache) = get_str(obj, "cache_path") {
        let trimmed = cache.trim();
        cfg.ui.webview.cache_path = if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.to_string())
        };
    }
    if let Some(ext_nav) = obj.get("external_navigation").and_then(Value::as_bool) {
        cfg.ui.webview.external_navigation = ext_nav;
    }
    if let Some(ext_drag) = obj.get("external_drag").and_then(Value::as_bool) {
        cfg.ui.webview.external_drag = ext_drag;
    }
    if let Some(downloads) = obj.get("enable_downloads").and_then(Value::as_bool) {
        cfg.ui.webview.enable_downloads = downloads;
    }

    if let Some(cm_val) = obj.get("context_menu") {
        match cm_val {
            Value::Bool(enabled) => {
                cfg.ui.webview.context_menu.enabled = *enabled;
            }
            Value::Object(_) => {
                cfg.ui.webview.context_menu =
                    serde_json::from_value::<ContextMenuConfig>(cm_val.clone())
                        .map_err(|e| format!("window.context_menu inválido: {}", e))?;
            }
            _ => {}
        }
    }

    if let Some(tray_val) = obj.get("tray") {
        match tray_val {
            Value::Bool(enabled) => {
                cfg.ui.tray.enabled = *enabled;
                if *enabled && cfg.ui.tray.tooltip.trim().is_empty() {
                    cfg.ui.tray.tooltip = cfg.ui.window.title.clone();
                }
            }
            Value::Object(_) => {
                cfg.ui.tray = serde_json::from_value::<TrayConfig>(tray_val.clone())
                    .map_err(|e| format!("window.tray inválido: {}", e))?;
            }
            _ => {}
        }
    }

    if let Some(popup_val) = obj.get("popup").or_else(|| obj.get("popup_window")) {
        match popup_val {
            Value::Bool(enabled) => {
                cfg.ui.popup_window.enabled = *enabled;
            }
            Value::Object(_) => {
                cfg.ui.popup_window = serde_json::from_value::<PopupWindowConfig>(popup_val.clone())
                    .map_err(|e| format!("window.popup inválido: {}", e))?;
            }
            _ => {}
        }
    }

    if let Some(sc_val) = obj.get("shortcuts") {
        match sc_val {
            Value::Bool(enabled) => {
                cfg.ui.shortcuts.enabled = *enabled;
            }
            Value::Object(_) => {
                cfg.ui.shortcuts = serde_json::from_value::<ShortcutsConfig>(sc_val.clone())
                    .map_err(|e| format!("window.shortcuts inválido: {}", e))?;
            }
            _ => {}
        }
    }

    Ok(())
}
