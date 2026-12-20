use crate::config::AppConfig;

#[cfg(target_os = "linux")]
thread_local! {
    static MAIN_GTK_WEBVIEW: std::cell::RefCell<Option<webkit2gtk::WebView>> =
        const { std::cell::RefCell::new(None) };
}

/*
 * Ejecuta `f` directamente sobre el `webkit2gtk::WebView` principal si estamos en el
 * hilo GTK (0ms, sin pasar por la cola de mensajes de tao). En cualquier otro hilo
 * devuelve `false` para usar el fallback seguro `window.with_webview(...)`.
 */
#[cfg(target_os = "linux")]
pub(crate) fn clone_main_gtk_webview() -> Option<webkit2gtk::WebView> {
    MAIN_GTK_WEBVIEW.with(|slot| slot.borrow().clone())
}

#[cfg(target_os = "linux")]
pub(crate) fn with_main_gtk_webview<F: FnOnce(&webkit2gtk::WebView)>(f: F) -> bool {
    MAIN_GTK_WEBVIEW.with(|slot| {
        if let Some(wv) = slot.borrow().as_ref() {
            f(wv);
            true
        } else {
            false
        }
    })
}

pub(super) fn configure_native_webview_settings(
    window: &tauri::WebviewWindow,
    config: &AppConfig,
    is_main: bool,
) {
    #[cfg(target_os = "linux")]
    {
        use webkit2gtk::{SettingsExt, WebViewExt};
        let enable_extras = config.app.debug || config.ui.webview.devtools;
        let _ = window.with_webview(move |platform_webview| {
            let wv = platform_webview.inner();
            if let Some(settings) = WebViewExt::settings(&wv) {
                settings.set_enable_developer_extras(enable_extras);
            }
            if is_main {
                MAIN_GTK_WEBVIEW.with(|slot| {
                    *slot.borrow_mut() = Some(wv);
                });
            }
        });
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (window, config, is_main);
    }
}

#[cfg(target_os = "linux")]
pub fn apply_linux_identity(config: &AppConfig) {
    let app_id = config.app.id.trim();
    if !app_id.is_empty() {
        glib::set_prgname(Some(app_id));
    }
    if !config.app.name.trim().is_empty() {
        glib::set_application_name(&config.app.name);
    }
}
