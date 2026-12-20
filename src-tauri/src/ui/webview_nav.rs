use tauri::WebviewWindow;
use url::Url;

/*
 * Contrato desacoplado (DIP / SRP) para navegación nativa del WebView en Rust puro.
 * Elimina por completo la necesidad de `eval(...)` o JavaScript para controlar la vista.
 */
pub trait WebviewNavigator: Send + Sync {
    fn navigate_path(&self, window: &WebviewWindow, path: &str) -> Result<String, String>;
    fn go_back(&self, window: &WebviewWindow);
    fn go_forward(&self, window: &WebviewWindow);
    fn reload(&self, window: &WebviewWindow);
    fn force_reload(&self, window: &WebviewWindow);
}

#[derive(Debug, Default, Clone, Copy)]
pub struct PlatformWebviewNavigator;

impl WebviewNavigator for PlatformWebviewNavigator {
    fn navigate_path(&self, window: &WebviewWindow, path: &str) -> Result<String, String> {
        let current = window
            .url()
            .map_err(|e| crate::i18n::textf("window.url_invalid", &[path.to_string(), e.to_string()]))?;
        let target = resolve_navigation_url(&current, path)?;
        let normalized = target.path().to_string();
        window
            .navigate(target)
            .map_err(|e| crate::i18n::textf("window.url_invalid", &[path.to_string(), e.to_string()]))?;
        Ok(normalized)
    }

    fn go_back(&self, window: &WebviewWindow) {
        #[cfg(target_os = "linux")]
        {
            use webkit2gtk::WebViewExt;
            if crate::ui::window::with_main_gtk_webview(|wv| wv.go_back()) {
                return;
            }
            let _ = window.with_webview(|wv| {
                wv.inner().go_back();
            });
        }
        #[cfg(not(target_os = "linux"))]
        {
            let _ = window;
        }
    }

    fn go_forward(&self, window: &WebviewWindow) {
        #[cfg(target_os = "linux")]
        {
            use webkit2gtk::WebViewExt;
            if crate::ui::window::with_main_gtk_webview(|wv| wv.go_forward()) {
                return;
            }
            let _ = window.with_webview(|wv| {
                wv.inner().go_forward();
            });
        }
        #[cfg(not(target_os = "linux"))]
        {
            let _ = window;
        }
    }

    fn reload(&self, window: &WebviewWindow) {
        #[cfg(target_os = "linux")]
        {
            use webkit2gtk::WebViewExt;
            if crate::ui::window::with_main_gtk_webview(|wv| wv.reload()) {
                return;
            }
            let _ = window.with_webview(|wv| {
                wv.inner().reload();
            });
        }
        #[cfg(not(target_os = "linux"))]
        {
            if let Ok(url) = window.url() {
                let _ = window.navigate(url);
            }
        }
    }

    fn force_reload(&self, window: &WebviewWindow) {
        #[cfg(target_os = "linux")]
        {
            use webkit2gtk::WebViewExt;
            if crate::ui::window::with_main_gtk_webview(|wv| wv.reload_bypass_cache()) {
                return;
            }
            let _ = window.with_webview(|wv| {
                wv.inner().reload_bypass_cache();
            });
        }
        #[cfg(not(target_os = "linux"))]
        {
            self.reload(window);
        }
    }
}

pub fn resolve_navigation_url(current: &Url, raw_path: &str) -> Result<Url, String> {
    let trimmed = raw_path.trim();
    if trimmed.is_empty() {
        return Ok(current.clone());
    }
    if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        return Url::parse(trimmed)
            .map_err(|e| crate::i18n::textf("window.url_invalid", &[trimmed.to_string(), e.to_string()]));
    }
    let normalized = if trimmed.starts_with('/') {
        trimmed.to_string()
    } else {
        format!("/{}", trimmed)
    };
    current
        .join(&normalized)
        .map_err(|e| crate::i18n::textf("window.url_invalid", &[normalized, e.to_string()]))
}

#[cfg(test)]
mod tests {
    use super::resolve_navigation_url;
    use url::Url;

    #[test]
    fn resolves_relative_and_absolute_paths_against_current_origin() {
        let base = Url::parse("http://127.0.0.1:8080/dashboard").unwrap();
        let next = resolve_navigation_url(&base, "users?page=2").unwrap();
        assert_eq!(next.as_str(), "http://127.0.0.1:8080/users?page=2");

        let root = resolve_navigation_url(&base, "/settings").unwrap();
        assert_eq!(root.as_str(), "http://127.0.0.1:8080/settings");
    }
}
