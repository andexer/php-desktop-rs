use super::model::{KeyBindingTarget, KeyCombo};
use crate::config::AppConfig;
use std::collections::HashMap;

/*
 * Registro declarativo de atajos nativos derivado de AppConfig (SRP / OCP).
 */
#[derive(Debug, Clone)]
pub struct KeybindingRegistry {
    bindings: HashMap<KeyCombo, KeyBindingTarget>,
    allow_reload: bool,
    allow_navigation: bool,
    allow_inspect: bool,
    allow_console: bool,
    block_inspect_shortcuts: bool,
}

impl KeybindingRegistry {
    pub fn from_config(config: &AppConfig) -> Self {
        let cm = &config.ui.webview.context_menu;
        let sc = &config.ui.shortcuts;
        let debug = config.app.debug;

        let allow_inspect = debug
            && (cm.allow_inspect
                || config.ui.webview.devtools
                || (sc.enabled && !sc.actions.inspect.trim().is_empty()));
        let allow_console = debug
            && (cm.allow_console
                || config.ui.webview.devtools
                || (sc.enabled && !sc.actions.console.trim().is_empty()));
        let block_inspect_shortcuts = !debug
            || (config.ui.webview.block_inspect_shortcuts && !allow_inspect && !allow_console);

        let mut bindings = HashMap::new();
        if sc.enabled {
            let pairs: [(&str, &str); 12] = [
                ("fullscreen", &sc.actions.fullscreen),
                ("reload", &sc.actions.reload),
                ("force_reload", &sc.actions.force_reload),
                ("print", &sc.actions.print),
                ("zoom_in", &sc.actions.zoom_in),
                ("zoom_out", &sc.actions.zoom_out),
                ("zoom_reset", &sc.actions.zoom_reset),
                ("inspect", if debug { &sc.actions.inspect } else { "" }),
                ("console", if debug { &sc.actions.console } else { "" }),
                ("toolkit", if debug { &sc.actions.toolkit } else { "" }),
                ("minimize_to_tray", &sc.actions.minimize_to_tray),
                ("quit", &sc.actions.quit),
            ];
            for (action, combo_raw) in pairs {
                if let Some(combo) = KeyCombo::parse(combo_raw) {
                    bindings.insert(combo, KeyBindingTarget::Action(action.to_string()));
                }
            }
            for custom in &sc.custom {
                if !custom.route.trim().is_empty() {
                    if let Some(combo) = KeyCombo::parse(&custom.keys) {
                        bindings.insert(
                            combo,
                            KeyBindingTarget::CustomRoute(custom.route.trim().to_string()),
                        );
                    }
                }
            }
        }

        Self {
            bindings,
            allow_reload: cm.allow_reload,
            allow_navigation: cm.allow_navigation,
            allow_inspect,
            allow_console,
            block_inspect_shortcuts,
        }
    }

    #[cfg(target_os = "linux")]
    pub(super) fn iter_bindings(&self) -> impl Iterator<Item = (&KeyCombo, &KeyBindingTarget)> {
        self.bindings.iter()
    }

    #[cfg(target_os = "linux")]
    pub(super) fn allow_reload(&self) -> bool {
        self.allow_reload
    }

    pub fn lookup(&self, combo: &KeyCombo) -> Option<&KeyBindingTarget> {
        if let Some(target) = self.bindings.get(combo) {
            return Some(target);
        }
        /* En teclados donde '+' requiere Shift, normaliza Ctrl+Shift++ a Ctrl++ */
        if combo.ctrl && !combo.alt && combo.shift && combo.key == "+" {
            let fallback = KeyCombo {
                ctrl: true,
                alt: false,
                shift: false,
                key: "+".to_string(),
            };
            return self.bindings.get(&fallback);
        }
        None
    }

    pub fn should_block_native(&self, combo: &KeyCombo) -> bool {
        if self.block_inspect_shortcuts {
            if combo.key == "f12" {
                return true;
            }
            if combo.ctrl
                && combo.shift
                && matches!(combo.key.as_str(), "i" | "j" | "k" | "c")
            {
                return true;
            }
            if combo.ctrl && !combo.shift && combo.key == "u" {
                return true;
            }
        }
        if !self.allow_navigation
            && combo.alt
            && matches!(combo.key.as_str(), "arrowleft" | "arrowright")
        {
            return true;
        }
        if !self.allow_reload && (combo.key == "f5" || (combo.ctrl && combo.key == "r")) {
            return true;
        }
        false
    }

    pub fn f12_action(&self) -> Option<&'static str> {
        if self.block_inspect_shortcuts {
            return None;
        }
        if self.allow_inspect {
            Some("inspect")
        } else if self.allow_console {
            Some("console")
        } else {
            None
        }
    }
}
