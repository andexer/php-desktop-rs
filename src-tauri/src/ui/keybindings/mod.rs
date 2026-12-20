mod model;
mod registry;

#[cfg(target_os = "linux")]
mod gdk_map;
#[cfg(target_os = "linux")]
mod linux;

#[cfg(test)]
use model::{KeyBindingTarget, KeyCombo};
#[cfg(test)]
use registry::KeybindingRegistry;

use crate::config::AppConfig;
use tauri::{AppHandle, WebviewWindow};

/*
 * Conecta la captura de teclado nativa del SO directamente a la ventana (SRP / DIP).
 * Cero JavaScript inyectado, cero `keydown` en DOM.
 */
pub fn attach_native_keybindings(app: &AppHandle, window: &WebviewWindow, config: &AppConfig) {
    #[cfg(target_os = "linux")]
    {
        linux::attach(app, window, config);
    }

    #[cfg(not(target_os = "linux"))]
    {
        let _ = (app, window, config);
    }
}

#[cfg(test)]
mod tests {
    use super::{KeyBindingTarget, KeyCombo, KeybindingRegistry};
    use crate::config::AppConfig;

    #[test]
    fn parses_combos_and_blocks_inspect_when_debug_disabled() {
        let combo = KeyCombo::parse("Ctrl+Shift+K").expect("valid combo");
        assert!(combo.ctrl && combo.shift && !combo.alt && combo.key == "k");

        let plus = KeyCombo::parse("Ctrl++").expect("plus combo");
        assert!(plus.ctrl && plus.key == "+");

        let mut cfg = AppConfig::default();
        cfg.app.debug = false;
        let reg_prod = KeybindingRegistry::from_config(&cfg);
        assert!(reg_prod.should_block_native(&combo));
        assert!(reg_prod.lookup(&combo).is_none());

        cfg.app.debug = true;
        let reg_dev = KeybindingRegistry::from_config(&cfg);
        assert!(!reg_dev.should_block_native(&combo));
        assert!(matches!(
            reg_dev.lookup(&combo),
            Some(KeyBindingTarget::Action(a)) if a == "console"
        ));
    }
}
