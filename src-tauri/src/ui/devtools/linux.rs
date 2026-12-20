use super::tab_switch::dispatch_native_tab_shortcut;
use super::{debug_events_enabled, is_current_request, DevtoolsPanel};
use crate::constants::{
    DEVTOOLS_COLD_BOOT_DELAYS_MS, DEVTOOLS_WARM_SWITCH_DELAYS_MS, DEVTOOLS_WEBVIEW_MAX_ATTEMPTS,
    DEVTOOLS_WEBVIEW_POLL_MS,
};
use glib::translate::{from_glib_none, ToGlibPtr};
use gtk::prelude::WidgetExt;
use std::time::Duration;
use tauri::WebviewWindow;
use webkit2gtk::{SettingsExt, WebInspectorExt, WebViewExt};

/*
 * Orquestador GTK3/Wayland para abrir WebKitWebInspector en Elements o Console (SRP).
 * Difiere la apertura con `glib::idle_add_local_once` para liberar grabs de menú/teclado.
 */
pub(super) fn open_panel(window: &WebviewWindow, panel: DevtoolsPanel, request_id: u64) {
    if debug_events_enabled() {
        eprintln!(
            "[php-desktop-rs][devtools] open_panel({}) req={}",
            panel.label(),
            request_id
        );
    }

    if let Some(wv) = crate::ui::window::clone_main_gtk_webview() {
        glib::idle_add_local_once(move || {
            open_panel_on_gtk_webview(&wv, panel, request_id);
        });
        return;
    }

    let _ = window.with_webview(move |platform_webview| {
        let wv = platform_webview.inner();
        glib::idle_add_local_once(move || {
            open_panel_on_gtk_webview(&wv, panel, request_id);
        });
    });
}

fn open_panel_on_gtk_webview(wv: &webkit2gtk::WebView, panel: DevtoolsPanel, request_id: u64) {
    if !is_current_request(request_id) {
        return;
    }
    if let Some(settings) = WebViewExt::settings(wv) {
        if !settings.enables_developer_extras() {
            settings.set_enable_developer_extras(true);
        }
    }
    let Some(inspector) = wv.inspector() else {
        if debug_events_enabled() {
            eprintln!("[php-desktop-rs][devtools] wv.inspector() returned None");
        }
        return;
    };

    let existing_widget = ready_inspector_widget(&inspector);
    let already_open = existing_widget.is_some();

    if debug_events_enabled() {
        eprintln!(
            "[php-desktop-rs][devtools] inspector.show() already_open={} attached={} can_attach={}",
            already_open,
            inspector.is_attached(),
            inspector.can_attach()
        );
    }

    inspector.show();

    if let Some(widget) = existing_widget {
        schedule_tab_switches(widget, panel, request_id, &DEVTOOLS_WARM_SWITCH_DELAYS_MS);
        return;
    }

    wait_for_inspector_widget(inspector, panel, request_id, DEVTOOLS_WEBVIEW_MAX_ATTEMPTS);
}

/*
 * Lee el widget `WebKitWebViewBase` del inspector sin robar jamás una referencia flotante.
 * En GTK3 (`GInitiallyUnowned`), `webkit2gtk::WebInspectorExt::web_view()` invoca
 * `from_glib_none` (`g_object_ref_sink`): si WebKit aún no empaquetó el widget en su
 * contenedor (`is_floating != 0` o `parent == NULL`), `ref_sink` roba la referencia única
 * y el `Drop` de Rust invoca `g_object_unref`, destruyendo el inspector recién creado.
 */
fn ready_inspector_widget(inspector: &webkit2gtk::WebInspector) -> Option<gtk::Widget> {
    unsafe {
        let raw = webkit2gtk::ffi::webkit_web_inspector_get_web_view(inspector.to_glib_none().0);
        if raw.is_null() {
            return None;
        }
        if glib::gobject_ffi::g_object_is_floating(raw as *mut glib::gobject_ffi::GObject) != 0 {
            return None;
        }
        let gtk_raw = raw as *mut gtk::ffi::GtkWidget;
        if gtk::ffi::gtk_widget_get_parent(gtk_raw).is_null() {
            return None;
        }
        if gtk::ffi::gtk_widget_get_mapped(gtk_raw) == 0 {
            return None;
        }
        let widget: gtk::Widget = from_glib_none(gtk_raw);
        if widget.window().is_none() {
            return None;
        }
        Some(widget)
    }
}

fn schedule_tab_switches(
    widget: gtk::Widget,
    panel: DevtoolsPanel,
    request_id: u64,
    delays_ms: &[u64],
) {
    for &delay_ms in delays_ms {
        if delay_ms == 0 {
            dispatch_native_tab_shortcut(&widget, panel);
        } else {
            let w = widget.clone();
            glib::timeout_add_local_once(Duration::from_millis(delay_ms), move || {
                if is_current_request(request_id) {
                    dispatch_native_tab_shortcut(&w, panel);
                }
            });
        }
    }
}

fn wait_for_inspector_widget(
    inspector: webkit2gtk::WebInspector,
    panel: DevtoolsPanel,
    request_id: u64,
    attempts_left: u8,
) {
    if !is_current_request(request_id) {
        return;
    }

    if let Some(widget) = ready_inspector_widget(&inspector) {
        if debug_events_enabled() {
            let alloc = widget.allocation();
            eprintln!(
                "[php-desktop-rs][devtools] inspector mapped {}x{}, scheduling {}",
                alloc.width(),
                alloc.height(),
                panel.label()
            );
        }
        schedule_tab_switches(widget, panel, request_id, &DEVTOOLS_COLD_BOOT_DELAYS_MS);
        return;
    }

    if attempts_left == 0 {
        if debug_events_enabled() {
            eprintln!("[php-desktop-rs][devtools] timeout waiting for inspector widget");
        }
        return;
    }

    glib::timeout_add_local_once(Duration::from_millis(DEVTOOLS_WEBVIEW_POLL_MS), move || {
        wait_for_inspector_widget(inspector, panel, request_id, attempts_left - 1);
    });
}
