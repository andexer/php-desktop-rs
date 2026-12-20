mod policy;

#[cfg(target_os = "linux")]
mod gtk_builder;

#[cfg(test)]
use policy::resolve_shortcut_hint;

use crate::config::AppConfig;
use crate::i18n::{LocaleCatalog, LocaleResolver};
use policy::ContextMenuPolicy;
use tauri::{AppHandle, WebviewWindow};

/*
 * Punto de entrada del menú contextual nativo en Rust puro (SRP / DIP).
 * Cero HTML, CSS ni JavaScript.
 */
pub fn attach_native_context_menu<C: LocaleCatalog + ?Sized>(
    app: &AppHandle,
    window: &WebviewWindow,
    config: &AppConfig,
    catalog: &C,
) {
    #[cfg(target_os = "linux")]
    {
        let policy = ContextMenuPolicy::from_config(config);
        let locale = LocaleResolver::normalize_bcp47(&config.app.locale);
        let labels = catalog.context_menu_labels(&locale);
        gtk_builder::attach(app, window, policy, labels);
    }

    #[cfg(not(target_os = "linux"))]
    {
        let _ = (app, window, config, catalog, ContextMenuPolicy::from_config(config), LocaleResolver::normalize_bcp47(&config.app.locale));
    }
}

#[cfg(test)]
mod tests {
    use super::resolve_shortcut_hint;

    #[test]
    fn resolves_configured_shortcut_or_falls_back_to_default() {
        assert_eq!(
            resolve_shortcut_hint(" Ctrl+Alt+K ", "Ctrl+Shift+K"),
            "Ctrl+Alt+K"
        );
        assert_eq!(resolve_shortcut_hint("", "Ctrl+Shift+K"), "Ctrl+Shift+K");
    }
}
