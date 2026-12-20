use crate::i18n::LocaleResolver;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct ContextMenuLabels {
    pub copy: String,
    pub paste: String,
    pub cut: String,
    #[serde(rename = "selectAll")]
    pub select_all: String,
    pub undo: String,
    pub redo: String,
    #[serde(rename = "copyLink")]
    pub copy_link: String,
    pub reload: String,
    #[serde(rename = "forceReload")]
    pub force_reload: String,
    pub print: String,
    pub back: String,
    pub forward: String,
    #[serde(rename = "zoomIn")]
    pub zoom_in: String,
    #[serde(rename = "zoomOut")]
    pub zoom_out: String,
    #[serde(rename = "zoomReset")]
    pub zoom_reset: String,
    pub fullscreen: String,
    pub inspect: String,
    pub console: String,
    pub toolkit: String,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct TrayLabels {
    pub show: String,
    pub hide: String,
    pub quit: String,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct ToolkitLabels {
    pub title: String,
    pub tab_logs: String,
    pub tab_terminal: String,
    pub tab_env: String,
    pub pane_logs: String,
    pub pane_terminal: String,
    pub btn_clear: String,
    pub btn_restart: String,
    pub terminal_ready: String,
    pub terminal_placeholder: String,
    pub restarting_server: String,
    pub server_restarted: String,
    pub exit_code: String,
    pub loading: String,
    pub status_running: String,
    pub status_stopped: String,
    pub no_services: String,
    pub card_runtime: String,
    pub card_services: String,
    pub card_paths: String,
    #[serde(flatten)]
    pub extra: BTreeMap<String, String>,
}

impl ToolkitLabels {
    pub fn message(&self, key: &str) -> String {
        self.extra
            .get(key)
            .cloned()
            .unwrap_or_else(|| format!("[{}]", key))
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct ErrorPageLabels {
    pub server_title: String,
    pub server_heading: String,
    pub server_hint_prod: String,
    pub server_hint_dev: String,
    pub startup_title: String,
    pub startup_heading: String,
    pub startup_hint_prod: String,
    pub reload_btn: String,
    pub home_btn: String,
    pub debug_badge: String,
    pub prod_badge: String,
    pub runtime_diag: String,
    pub framework: String,
    pub document_root: String,
    pub entry_point: String,
    pub requested_route: String,
    pub http_status: String,
    pub startup_detail: String,
    pub base_dir: String,
    pub binary: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct LocaleData {
    context_menu: ContextMenuLabels,
    tray: TrayLabels,
    toolkit: ToolkitLabels,
    #[serde(rename = "errorPage")]
    error_page: ErrorPageLabels,
    messages: BTreeMap<String, String>,
}

pub trait LocaleCatalog: Send + Sync {
    fn context_menu_labels(&self, locale: &str) -> ContextMenuLabels;
    fn tray_labels(&self, locale: &str) -> TrayLabels;
    fn toolkit_labels(&self, locale: &str) -> ToolkitLabels;
    fn error_page_labels(&self, locale: &str) -> ErrorPageLabels;
}

pub fn translated(locale: &str, key: &str) -> String {
    let catalog = StaticLocaleCatalog::load(locale);
    catalog
        .messages
        .get(key)
        .or_else(|| key.strip_prefix("toolkit.").and_then(|name| catalog.toolkit.extra.get(name)))
        .cloned()
        .unwrap_or_else(|| format!("[{}]", key))
}

pub fn translated_format(locale: &str, key: &str, values: &[String]) -> String {
    let mut message = translated(locale, key);
    for value in values {
        message = message.replacen("{}", value, 1);
    }
    message
}

#[derive(Debug, Default, Clone, Copy)]
pub struct StaticLocaleCatalog;

impl StaticLocaleCatalog {
    fn load(locale: &str) -> LocaleData {
        let language = LocaleResolver::language_prefix(locale);
        let source = match language.as_str() {
            "en" => include_str!("locales/en.json"),
            "ja" => include_str!("locales/ja.json"),
            "de" => include_str!("locales/de.json"),
            "pt" => include_str!("locales/pt.json"),
            "fr" => include_str!("locales/fr.json"),
            _ => include_str!("locales/es.json"),
        };
        serde_json::from_str(source).unwrap_or_else(|_| {
            serde_json::from_str(include_str!("locales/es.json"))
                .expect("bundled Spanish locale catalog must be valid")
        })
    }
}

impl LocaleCatalog for StaticLocaleCatalog {
    fn context_menu_labels(&self, locale: &str) -> ContextMenuLabels {
        Self::load(locale).context_menu
    }

    fn tray_labels(&self, locale: &str) -> TrayLabels {
        Self::load(locale).tray
    }

    fn toolkit_labels(&self, locale: &str) -> ToolkitLabels {
        Self::load(locale).toolkit
    }

    fn error_page_labels(&self, locale: &str) -> ErrorPageLabels {
        Self::load(locale).error_page
    }
}

#[cfg(test)]
mod tests {
    use super::{translated, LocaleCatalog, StaticLocaleCatalog};

    #[test]
    fn every_bundled_locale_has_complete_labels() {
        let catalog = StaticLocaleCatalog;
        for locale in ["es", "en", "ja", "de", "pt", "fr"] {
            assert!(!catalog.context_menu_labels(locale).copy.is_empty());
            assert!(!catalog.context_menu_labels(locale).force_reload.is_empty());
            assert!(!catalog.tray_labels(locale).show.is_empty());
            assert!(!catalog.toolkit_labels(locale).title.is_empty());
            assert!(!catalog.error_page_labels(locale).startup_title.is_empty());
            for key in [
                "navigate",
                "route_hint",
                "nav_forward",
                "nav_reload",
                "navigate_to",
                "server_restarted_at",
                "logs_cleared",
                "status_ok",
            ] {
                assert!(
                    !catalog.toolkit_labels(locale).message(key).starts_with('['),
                    "missing Toolkit translation {locale}:{key}"
                );
            }
            for key in [
                "log.runtime_error",
                "log.message",
                "log.error",
                "log.warning",
                "log.info",
                "ipc.malformed_request",
                "ipc.serialize_failed",
                "ipc.send_failed",
                "ipc.flush_failed",
                "ipc.read_failed",
                "service.start_failed",
                "service.process_ended",
                "service.status_check_failed",
                "toolkit.controller_unavailable",
                "toolkit.executable_path_failed",
                "toolkit.window_open_failed",
                "toolkit.ipc_socket_open_failed",
                "toolkit.ipc_port_read_failed",
            ] {
                assert_ne!(translated(locale, key), format!("[{}]", key), "missing {locale}:{key}");
            }
        }
    }

    #[test]
    fn unsupported_locale_falls_back_to_spanish() {
        let catalog = StaticLocaleCatalog;
        assert_eq!(catalog.tray_labels("xx-ZZ").show, catalog.tray_labels("es").show);
    }
}
