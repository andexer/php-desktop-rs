use super::ShortcutActionHandler;
use crate::state::AppState;
use crate::ui::devtools::{DevtoolsController, DevtoolsPanel, PlatformDevtoolsController};
use crate::ui::toolkit::DevToolkitWindow;
use crate::ui::webview_nav::{PlatformWebviewNavigator, WebviewNavigator};
use tauri::{AppHandle, WebviewWindow};

pub(super) struct WindowActionHandler;

impl ShortcutActionHandler for WindowActionHandler {
    fn supports(&self, action: &str) -> bool {
        matches!(action, "fullscreen" | "minimize_to_tray" | "quit" | "print")
    }

    fn execute(
        &self,
        action: &str,
        app: &AppHandle,
        window: &WebviewWindow,
        state: &AppState,
    ) -> Result<(), String> {
        match action {
            "fullscreen" => {
                let current = window.is_fullscreen().unwrap_or(false);
                window
                    .set_fullscreen(!current)
                    .map_err(|e| format!("No se pudo alternar pantalla completa: {}", e))
            }
            "minimize_to_tray" => {
                if state.config.ui.tray.enabled {
                    window
                        .hide()
                        .map_err(|e| format!("No se pudo ocultar la ventana en la bandeja: {}", e))
                } else {
                    window
                        .minimize()
                        .map_err(|e| format!("No se pudo minimizar la ventana: {}", e))
                }
            }
            "quit" => {
                app.exit(0);
                Ok(())
            }
            "print" => window
                .print()
                .map_err(|e| crate::i18n::textf("shortcut.print_failed", &[e.to_string()])),
            _ => Err(crate::i18n::textf(
                "shortcut.window_action_unsupported",
                &[action.to_string()],
            )),
        }
    }
}

pub(super) struct ZoomActionHandler;

impl ShortcutActionHandler for ZoomActionHandler {
    fn supports(&self, action: &str) -> bool {
        matches!(action, "zoom_in" | "zoom_out" | "zoom_reset")
    }

    fn execute(
        &self,
        action: &str,
        _app: &AppHandle,
        window: &WebviewWindow,
        state: &AppState,
    ) -> Result<(), String> {
        let next_zoom = {
            let mut guard = state
                .zoom
                .lock()
                .map_err(|_| "No se pudo bloquear el estado de zoom".to_string())?;
            match action {
                "zoom_in" => guard.zoom_in(),
                "zoom_out" => guard.zoom_out(),
                "zoom_reset" => guard.reset(),
                _ => {
                    return Err(crate::i18n::textf(
                        "shortcut.zoom_action_unsupported",
                        &[action.to_string()],
                    ))
                }
            }
        };

        window
            .set_zoom(next_zoom)
            .map_err(|e| format!("No se pudo aplicar zoom ({}): {}", next_zoom, e))
    }
}

pub(super) struct DevtoolsActionHandler {
    controller: Box<dyn DevtoolsController>,
}

impl Default for DevtoolsActionHandler {
    fn default() -> Self {
        Self {
            controller: Box::new(PlatformDevtoolsController),
        }
    }
}

impl ShortcutActionHandler for DevtoolsActionHandler {
    fn supports(&self, action: &str) -> bool {
        matches!(action, "inspect" | "devtools" | "console" | "toolkit")
    }

    fn execute(
        &self,
        action: &str,
        app: &AppHandle,
        window: &WebviewWindow,
        state: &AppState,
    ) -> Result<(), String> {
        let dev_mode = state.config.app.debug;

        match action {
            "inspect" | "devtools" => {
                if dev_mode {
                    self.controller.open_panel(window, DevtoolsPanel::Elements);
                }
                Ok(())
            }
            "console" => {
                if dev_mode {
                    self.controller.open_panel(window, DevtoolsPanel::Console);
                }
                Ok(())
            }
            "toolkit" => {
                if !dev_mode {
                    return Ok(());
                }
                let handle = app.clone();
                let cfg = state.config.clone();
                let dir = state.base_dir.clone();
                app.run_on_main_thread(move || {
                    let _ = DevToolkitWindow::toggle(&handle, &cfg, &dir);
                })
                .map_err(|e| format!("No se pudo alternar el Developer Toolkit nativo: {}", e))
            }
            _ => Err(crate::i18n::textf(
                "shortcut.devtools_action_unsupported",
                &[action.to_string()],
            )),
        }
    }
}

pub(super) struct NavigationActionHandler {
    navigator: Box<dyn WebviewNavigator>,
}

impl Default for NavigationActionHandler {
    fn default() -> Self {
        Self {
            navigator: Box::new(PlatformWebviewNavigator),
        }
    }
}

impl ShortcutActionHandler for NavigationActionHandler {
    fn supports(&self, action: &str) -> bool {
        matches!(action, "reload" | "force_reload" | "back" | "forward")
    }

    fn execute(
        &self,
        action: &str,
        _app: &AppHandle,
        window: &WebviewWindow,
        state: &AppState,
    ) -> Result<(), String> {
        let cm = &state.config.ui.webview.context_menu;
        match action {
            "reload" => {
                if cm.allow_reload {
                    self.navigator.reload(window);
                }
                Ok(())
            }
            "force_reload" => {
                if cm.allow_reload {
                    self.navigator.force_reload(window);
                }
                Ok(())
            }
            "back" => {
                if cm.allow_navigation {
                    self.navigator.go_back(window);
                }
                Ok(())
            }
            "forward" => {
                if cm.allow_navigation {
                    self.navigator.go_forward(window);
                }
                Ok(())
            }
            _ => Err(crate::i18n::textf(
                "shortcut.action_unsupported",
                &[action.to_string()],
            )),
        }
    }
}
