use crate::config::schema::ShortcutActionsConfig;
use crate::config::AppConfig;
use crate::constants::{
    DEFAULT_SHORTCUT_CONSOLE, DEFAULT_SHORTCUT_FORCE_RELOAD, DEFAULT_SHORTCUT_FULLSCREEN,
    DEFAULT_SHORTCUT_INSPECT, DEFAULT_SHORTCUT_PRINT, DEFAULT_SHORTCUT_RELOAD,
    DEFAULT_SHORTCUT_TOOLKIT, DEFAULT_SHORTCUT_ZOOM_IN, DEFAULT_SHORTCUT_ZOOM_OUT,
    DEFAULT_SHORTCUT_ZOOM_RESET,
};

/*
 * Política de visibilidad y leyendas de atajos del menú contextual (SRP).
 */
#[derive(Debug, Clone)]
pub(super) struct ContextMenuPolicy {
    pub(super) enabled: bool,
    pub(super) allow_navigation: bool,
    pub(super) allow_reload: bool,
    pub(super) allow_print: bool,
    pub(super) allow_inspect: bool,
    pub(super) allow_console: bool,
    pub(super) allow_open_external: bool,
    pub(super) zoom_in_sc: String,
    pub(super) zoom_out_sc: String,
    pub(super) zoom_reset_sc: String,
    pub(super) fullscreen_sc: String,
    pub(super) reload_sc: String,
    pub(super) force_reload_sc: String,
    pub(super) print_sc: String,
    pub(super) inspect_sc: String,
    pub(super) console_sc: String,
    pub(super) toolkit_sc: String,
}

impl ContextMenuPolicy {
    pub(super) fn from_config(config: &AppConfig) -> Self {
        let cm = &config.ui.webview.context_menu;
        let sc: &ShortcutActionsConfig = &config.ui.shortcuts.actions;
        let debug = config.app.debug;

        let allow_inspect = debug
            && (cm.allow_inspect
                || config.ui.webview.devtools
                || (config.ui.shortcuts.enabled && !sc.inspect.trim().is_empty()));
        let allow_console = debug
            && (cm.allow_console
                || config.ui.webview.devtools
                || (config.ui.shortcuts.enabled && !sc.console.trim().is_empty()));

        Self {
            enabled: cm.enabled,
            allow_navigation: cm.allow_navigation,
            allow_reload: cm.allow_reload,
            allow_print: cm.allow_print,
            allow_inspect,
            allow_console,
            allow_open_external: cm.allow_open_external,
            zoom_in_sc: resolve_shortcut_hint(&sc.zoom_in, DEFAULT_SHORTCUT_ZOOM_IN),
            zoom_out_sc: resolve_shortcut_hint(&sc.zoom_out, DEFAULT_SHORTCUT_ZOOM_OUT),
            zoom_reset_sc: resolve_shortcut_hint(&sc.zoom_reset, DEFAULT_SHORTCUT_ZOOM_RESET),
            fullscreen_sc: resolve_shortcut_hint(&sc.fullscreen, DEFAULT_SHORTCUT_FULLSCREEN),
            reload_sc: resolve_shortcut_hint(&sc.reload, DEFAULT_SHORTCUT_RELOAD),
            force_reload_sc: resolve_shortcut_hint(&sc.force_reload, DEFAULT_SHORTCUT_FORCE_RELOAD),
            print_sc: resolve_shortcut_hint(&sc.print, DEFAULT_SHORTCUT_PRINT),
            inspect_sc: resolve_shortcut_hint(&sc.inspect, DEFAULT_SHORTCUT_INSPECT),
            console_sc: resolve_shortcut_hint(&sc.console, DEFAULT_SHORTCUT_CONSOLE),
            toolkit_sc: resolve_shortcut_hint(&sc.toolkit, DEFAULT_SHORTCUT_TOOLKIT),
        }
    }
}

pub(crate) fn resolve_shortcut_hint(configured: &str, fallback: &str) -> String {
    let trimmed = configured.trim();
    if trimmed.is_empty() {
        fallback.to_string()
    } else {
        trimmed.to_string()
    }
}
