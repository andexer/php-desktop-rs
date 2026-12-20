mod global;
mod handlers;

pub use global::register_global_toggle_shortcut;

use crate::constants::MAIN_WINDOW_LABEL;
use crate::state::AppState;
use handlers::{
    DevtoolsActionHandler, NavigationActionHandler, WindowActionHandler, ZoomActionHandler,
};
use tauri::{AppHandle, Manager, WebviewWindow};

/*
 * Contrato abierto a extensión para acciones ejecutadas desde atajos nativos (OCP / DIP).
 */
pub trait ShortcutActionHandler: Send + Sync {
    fn supports(&self, action: &str) -> bool;
    fn execute(
        &self,
        action: &str,
        app: &AppHandle,
        window: &WebviewWindow,
        state: &AppState,
    ) -> Result<(), String>;
}

/*
 * Despachador desacoplado que delega en manejadores especializados (OCP / DIP).
 */
pub struct ShortcutDispatcher {
    handlers: Vec<Box<dyn ShortcutActionHandler>>,
}

impl Default for ShortcutDispatcher {
    fn default() -> Self {
        Self::with_handlers(vec![
            Box::new(WindowActionHandler),
            Box::new(ZoomActionHandler),
            Box::new(NavigationActionHandler::default()),
            Box::new(DevtoolsActionHandler::default()),
        ])
    }
}

impl ShortcutDispatcher {
    pub fn with_handlers(handlers: Vec<Box<dyn ShortcutActionHandler>>) -> Self {
        Self { handlers }
    }

    pub fn resolve_handler_index(&self, raw_action: &str) -> Option<usize> {
        let action = raw_action.trim().to_lowercase();
        self.handlers
            .iter()
            .position(|handler| handler.supports(&action))
    }

    pub fn dispatch(
        &self,
        raw_action: &str,
        app: &AppHandle,
        state: &AppState,
    ) -> Result<(), String> {
        let action = raw_action.trim().to_lowercase();
        let window = app
            .get_webview_window(MAIN_WINDOW_LABEL)
            .ok_or_else(|| crate::i18n::text("window.main_not_found"))?;

        if let Some(idx) = self.resolve_handler_index(&action) {
            return self.handlers[idx].execute(&action, app, &window, state);
        }

        Err(crate::i18n::textf(
            "shortcut.action_unsupported",
            &[action.to_string()],
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::{ShortcutActionHandler, ShortcutDispatcher};
    use crate::state::AppState;
    use tauri::{AppHandle, WebviewWindow};

    struct StubHandler(&'static str);

    impl ShortcutActionHandler for StubHandler {
        fn supports(&self, action: &str) -> bool {
            action == self.0
        }

        fn execute(
            &self,
            _action: &str,
            _app: &AppHandle,
            _window: &WebviewWindow,
            _state: &AppState,
        ) -> Result<(), String> {
            Ok(())
        }
    }

    #[test]
    fn dispatcher_resolves_custom_injected_handlers_ocp() {
        let dispatcher = ShortcutDispatcher::with_handlers(vec![
            Box::new(StubHandler("alpha")),
            Box::new(StubHandler("beta")),
        ]);
        assert_eq!(dispatcher.resolve_handler_index(" Alpha "), Some(0));
        assert_eq!(dispatcher.resolve_handler_index("BETA"), Some(1));
        assert_eq!(dispatcher.resolve_handler_index("unknown"), None);
    }
}
