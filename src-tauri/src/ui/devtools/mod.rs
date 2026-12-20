#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
mod tab_switch;

use std::sync::atomic::{AtomicU64, Ordering};
use tauri::WebviewWindow;

/*
 * Panel objetivo de las herramientas de depuración del WebView (SRP).
 */
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DevtoolsPanel {
    Elements,
    Console,
}

impl DevtoolsPanel {
    /*
     * Dígito del atajo nativo interno de WebKit Inspector (`Ctrl+Alt+1` / `Ctrl+Alt+2`,
     * definido en `WI._showTabAtIndexKeyboardShortcuts` de WebKit2GTK).
     */
    #[cfg(any(target_os = "linux", test))]
    pub(crate) fn inspector_tab_digit(self) -> char {
        match self {
            DevtoolsPanel::Elements => '1',
            DevtoolsPanel::Console => '2',
        }
    }

    #[cfg(target_os = "linux")]
    pub(crate) fn label(self) -> &'static str {
        match self {
            DevtoolsPanel::Elements => "Elements",
            DevtoolsPanel::Console => "Console",
        }
    }
}

/*
 * Contrato desacoplado (DIP / OCP) para controlar DevTools nativamente en Rust puro.
 */
pub trait DevtoolsController: Send + Sync {
    fn open_panel(&self, window: &WebviewWindow, panel: DevtoolsPanel);
}

#[derive(Debug, Default, Clone, Copy)]
pub struct PlatformDevtoolsController;

static INSPECTOR_PANEL_REQUEST: AtomicU64 = AtomicU64::new(0);

pub(crate) fn next_request_id() -> u64 {
    INSPECTOR_PANEL_REQUEST.fetch_add(1, Ordering::SeqCst) + 1
}

pub(crate) fn is_current_request(request_id: u64) -> bool {
    INSPECTOR_PANEL_REQUEST.load(Ordering::SeqCst) == request_id
}

#[cfg(target_os = "linux")]
pub(crate) fn debug_events_enabled() -> bool {
    std::env::var_os("PDR_DEBUG_EVENTS")
        .map(|v| !v.is_empty() && v != "0")
        .unwrap_or(false)
}

impl DevtoolsController for PlatformDevtoolsController {
    fn open_panel(&self, window: &WebviewWindow, panel: DevtoolsPanel) {
        let request_id = next_request_id();

        #[cfg(target_os = "linux")]
        {
            linux::open_panel(window, panel, request_id);
        }

        #[cfg(not(target_os = "linux"))]
        {
            let _ = (panel, request_id);
            window.open_devtools();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{is_current_request, next_request_id, DevtoolsPanel};

    #[test]
    fn monotonic_request_ids_supersede_previous_pending_requests() {
        let first = next_request_id();
        assert!(is_current_request(first));

        let second = next_request_id();
        assert!(second > first);
        assert!(!is_current_request(first));
        assert!(is_current_request(second));
    }

    #[test]
    fn maps_panels_to_distinct_webkit_inspector_tab_digits() {
        assert_eq!(DevtoolsPanel::Elements.inspector_tab_digit(), '1');
        assert_eq!(DevtoolsPanel::Console.inspector_tab_digit(), '2');
    }
}
