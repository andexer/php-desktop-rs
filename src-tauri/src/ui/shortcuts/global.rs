use crate::config::AppConfig;
use crate::constants::{LOG_PREFIX, MAIN_WINDOW_LABEL};
use tauri::{AppHandle, Manager};

/*
 * Registra el atajo global del sistema operativo si está habilitado en config.json.
 */
pub fn register_global_toggle_shortcut(app: &AppHandle, config: &AppConfig) {
    if !config.ui.shortcuts.enabled {
        return;
    }

    let raw = config.ui.shortcuts.global_toggle.trim();
    if raw.is_empty() {
        return;
    }

    use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};
    let shortcut_str = raw.to_string();
    let result = app
        .global_shortcut()
        .on_shortcut(shortcut_str.as_str(), move |app_handle, _shortcut, event| {
            if event.state() != ShortcutState::Pressed {
                return;
            }
            if let Some(window) = app_handle.get_webview_window(MAIN_WINDOW_LABEL) {
                let is_visible = window.is_visible().unwrap_or(false);
                let is_focused = window.is_focused().unwrap_or(false);
                if is_visible && is_focused {
                    let _ = window.hide();
                } else {
                    let _ = window.show();
                    let _ = window.unminimize();
                    let _ = window.set_focus();
                }
            }
        });

    if let Err(e) = result {
        eprintln!(
            "{} Advertencia: no se pudo registrar el atajo global '{}': {}",
            LOG_PREFIX, shortcut_str, e
        );
    }
}
