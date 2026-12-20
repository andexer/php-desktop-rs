use crate::config::schema::{AppMetaConfig, ProtocolConfig};
use serde_json::{Map, Value};
use crate::config::unified::get_str;

pub(crate) fn apply_app_section(app: &mut AppMetaConfig, obj: &Map<String, Value>) {
    if let Some(v) = get_str(obj, "id") {
        app.id = v;
    }
    if let Some(v) = get_str(obj, "name") {
        app.name = v;
    }
    if let Some(v) = get_str(obj, "short_name") {
        app.short_name = v;
    }
    if let Some(v) = get_str(obj, "version") {
        app.version = v;
    }
    if let Some(v) = get_str(obj, "author") {
        app.author = v;
    }
    if let Some(v) = get_str(obj, "description") {
        app.description = v;
    }
    if let Some(v) = get_str(obj, "copyright") {
        app.copyright = v;
    }
    if let Some(v) = get_str(obj, "locale") {
        app.locale = v;
    }
    if let Some(v) = obj.get("debug").and_then(Value::as_bool) {
        app.debug = v;
    }
    if let Some(v) = obj.get("single_instance").and_then(Value::as_bool) {
        app.single_instance = v;
    }

    /* Atajo amigable: `app.icon: "logo/logo.png"` configura ambos iconos. */
    if let Some(icon) = get_str(obj, "icon") {
        app.icons.app = icon.clone();
        app.icons.tray = icon;
    }
    if let Some(icons_obj) = obj.get("icons").and_then(Value::as_object) {
        if let Some(v) = get_str(icons_obj, "app") {
            app.icons.app = v;
        }
        if let Some(v) = get_str(icons_obj, "tray") {
            app.icons.tray = v;
        }
    }

    /* Atajo amigable: `app.protocol: "miapp"` o `false` o `{ enabled, scheme, ... }`. */
    if let Some(proto_val) = obj.get("protocol") {
        match proto_val {
            Value::Bool(enabled) => {
                app.protocol.enabled = *enabled;
            }
            Value::String(scheme) => {
                let clean = scheme.trim();
                app.protocol.enabled = !clean.is_empty();
                if !clean.is_empty() {
                    app.protocol.scheme = clean.to_string();
                }
            }
            Value::Object(_) => {
                if let Ok(parsed) = serde_json::from_value::<ProtocolConfig>(proto_val.clone()) {
                    app.protocol = parsed;
                }
            }
            _ => {}
        }
    }
}
