use crate::constants::DESKTOP_TOKEN_QUERY_PARAM;
use crate::config::AppConfig;

/*
 * Políticas puras de ventana WebView (SRP: testeables sin Tauri/GTK).
 */
pub(super) fn build_initial_url(
    config: &AppConfig,
    base_url: &str,
    session_token: Option<&str>,
) -> String {
    if config.runtime.server.allow_external_browser {
        base_url.to_string()
    } else {
        match session_token {
            Some(token) if !token.is_empty() => {
                format!("{}/?{}={}", base_url, DESKTOP_TOKEN_QUERY_PARAM, token)
            }
            _ => base_url.to_string(),
        }
    }
}

pub(super) fn resolve_popup_title(
    fixed_title: &str,
    fallback_title: &str,
    doc_title: &str,
) -> String {
    let fixed = fixed_title.trim();
    if !fixed.is_empty() {
        return fixed.to_string();
    }
    let doc = doc_title.trim();
    let lower = doc.to_lowercase();
    if doc.is_empty() || lower.starts_with("http://") || lower.starts_with("https://") {
        fallback_title.to_string()
    } else {
        doc.to_string()
    }
}

pub(super) fn should_allow_in_webview(
    is_http_like: bool,
    same_origin: bool,
    external_navigation: bool,
) -> bool {
    if !is_http_like || same_origin {
        true
    } else {
        external_navigation
    }
}

pub(super) fn resolve_popup_dimensions(
    requested_w: Option<u32>,
    requested_h: Option<u32>,
    default_w: u32,
    default_h: u32,
) -> (f64, f64) {
    let w = match requested_w {
        Some(v) if v > 0 => v,
        _ => default_w,
    }
    .clamp(200, 4096);
    let h = match requested_h {
        Some(v) if v > 0 => v,
        _ => default_h,
    }
    .clamp(200, 4096);
    (w as f64, h as f64)
}

#[cfg(test)]
mod tests {
    use super::{resolve_popup_dimensions, resolve_popup_title, should_allow_in_webview};

    #[test]
    fn resolves_popup_title_with_fixed_and_url_fallbacks() {
        assert_eq!(resolve_popup_title("Fijo", "Main", "Pagina HTML"), "Fijo");
        assert_eq!(
            resolve_popup_title("", "Main", "http://127.0.0.1:8080/popup"),
            "Main"
        );
        assert_eq!(resolve_popup_title("", "Main", "  "), "Main");
        assert_eq!(
            resolve_popup_title("", "Main", "Detalle de factura"),
            "Detalle de factura"
        );
    }

    #[test]
    fn resolves_external_navigation_semantics() {
        assert!(should_allow_in_webview(true, true, false));
        assert!(!should_allow_in_webview(true, false, false));
        assert!(should_allow_in_webview(true, false, true));
        assert!(should_allow_in_webview(false, false, false));
    }

    #[test]
    fn clamps_invalid_or_zero_popup_dimensions() {
        assert_eq!(
            resolve_popup_dimensions(Some(0), Some(0), 800, 600),
            (800.0, 600.0)
        );
        assert_eq!(
            resolve_popup_dimensions(Some(50), Some(99999), 800, 600),
            (200.0, 4096.0)
        );
        assert_eq!(
            resolve_popup_dimensions(Some(1024), Some(768), 800, 600),
            (1024.0, 768.0)
        );
    }
}
