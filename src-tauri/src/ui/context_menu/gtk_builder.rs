use super::policy::ContextMenuPolicy;
use crate::i18n::catalog::ContextMenuLabels;
use crate::state::AppState;
use crate::ui::devtools::debug_events_enabled;
use crate::ui::shortcuts::ShortcutDispatcher;
use glib::translate::ToGlibPtr;
use gtk::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;
use tauri::{AppHandle, Manager, WebviewWindow};
use webkit2gtk::{HitTestResultExt, WebViewExt};

/*
 * Constructor reutilizable de menús nativos GTK3 con etiquetas alineadas a izquierda
 * y atajos atenuados alineados a la derecha (SRP, Wayland + X11).
 */
struct GtkMenuBuilder {
    menu: gtk::Menu,
}

impl GtkMenuBuilder {
    fn new() -> Self {
        Self {
            menu: gtk::Menu::new(),
        }
    }

    fn separator(&self) {
        self.menu.append(&gtk::SeparatorMenuItem::new());
    }

    fn row<F: Fn() + 'static>(&self, label: &str, shortcut: &str, sensitive: bool, on_activate: F) {
        let item = gtk::MenuItem::new();
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 28);
        let lbl_left = gtk::Label::new(Some(label));
        lbl_left.set_halign(gtk::Align::Start);
        row.pack_start(&lbl_left, false, false, 0);

        let sc = shortcut.trim();
        if !sc.is_empty() {
            let lbl_right = gtk::Label::new(Some(sc));
            lbl_right.set_halign(gtk::Align::End);
            lbl_right.set_hexpand(true);
            lbl_right.set_opacity(0.55);
            row.pack_end(&lbl_right, true, true, 0);
        }

        item.add(&row);
        item.set_sensitive(sensitive);
        item.connect_activate(move |_| on_activate());
        self.menu.append(&item);
    }

    /*
     * Difiere el despacho al siguiente ciclo idle de GLib para que Wayland (KWin)
     * cierre por completo el popup y libere el grab de puntero/teclado antes de abrir
     * el Inspector o el Developer Toolkit.
     */
    fn dispatch_row(&self, app: &AppHandle, action: &'static str, label: &str, shortcut: &str) {
        let app_c = app.clone();
        self.row(label, shortcut, true, move || {
            if debug_events_enabled() {
                eprintln!("[php-desktop-rs][menu] activate action={}", action);
            }
            let app_idle = app_c.clone();
            glib::idle_add_local_once(move || {
                if let Some(state) = app_idle.try_state::<AppState>() {
                    let _ = ShortcutDispatcher::default().dispatch(action, &app_idle, &state);
                }
            });
        });
    }

    fn into_menu(self) -> gtk::Menu {
        self.menu
    }
}

pub(super) fn attach(
    app: &AppHandle,
    window: &WebviewWindow,
    policy: ContextMenuPolicy,
    labels: ContextMenuLabels,
) {
    let app_h = app.clone();
    let _ = window.with_webview(move |platform_webview| {
        let webview = platform_webview.inner();
        let active_menu: Rc<RefCell<Option<gtk::Menu>>> = Rc::new(RefCell::new(None));

        webview.connect_context_menu(move |wv, _wk_menu, event, hit_test| {
            if !policy.enabled {
                return true;
            }

            if let Some(prev) = active_menu.borrow_mut().take() {
                prev.popdown();
                if prev.attach_widget().is_some() {
                    prev.detach();
                }
            }

            let builder = GtkMenuBuilder::new();
            append_editing_section(&builder, wv, hit_test, &labels);
            append_navigation_section(&builder, wv, &policy, &labels);
            append_view_section(&builder, &app_h, &policy, &labels);
            append_runtime_section(&builder, wv, &app_h, &policy, &labels);

            let menu = builder.into_menu();
            /*
             * Asociar el GtkMenu al WebKitWebView garantiza que en Wayland (xdg_popup)
             * herede la superficie padre correcta y reciba todos los clics `activate`.
             */
            unsafe {
                gtk::ffi::gtk_menu_attach_to_widget(
                    menu.to_glib_none().0,
                    wv.upcast_ref::<gtk::Widget>().to_glib_none().0,
                    None,
                );
            }
            menu.show_all();
            menu.popup_at_pointer(Some(event));
            *active_menu.borrow_mut() = Some(menu);
            true
        });
    });
}

fn append_editing_section(
    b: &GtkMenuBuilder,
    wv: &webkit2gtk::WebView,
    hit_test: &webkit2gtk::HitTestResult,
    labels: &ContextMenuLabels,
) {
    let editable = hit_test.context_is_editable();
    let has_selection = hit_test.context_is_selection();
    let link_uri = if hit_test.context_is_link() {
        hit_test.link_uri().map(|s| s.to_string())
    } else {
        None
    };

    if editable {
        let wv_c = wv.clone();
        b.row(&labels.cut, "Ctrl+X", has_selection, move || {
            wv_c.execute_editing_command("Cut");
        });
    }
    let wv_cp = wv.clone();
    b.row(&labels.copy, "Ctrl+C", has_selection, move || {
        wv_cp.execute_editing_command("Copy");
    });
    if editable {
        let wv_p = wv.clone();
        b.row(&labels.paste, "Ctrl+V", true, move || {
            wv_p.execute_editing_command("Paste");
        });
    }
    let wv_sa = wv.clone();
    b.row(&labels.select_all, "Ctrl+A", true, move || {
        wv_sa.execute_editing_command("SelectAll");
    });

    if let Some(uri) = link_uri {
        b.separator();
        b.row(&labels.copy_link, "", true, move || {
            gtk::Clipboard::get(&gdk::SELECTION_CLIPBOARD).set_text(&uri);
        });
    }
}

fn append_navigation_section(
    b: &GtkMenuBuilder,
    wv: &webkit2gtk::WebView,
    policy: &ContextMenuPolicy,
    labels: &ContextMenuLabels,
) {
    if !policy.allow_navigation {
        return;
    }
    b.separator();
    let wv_b = wv.clone();
    b.row(&labels.back, "Alt+←", wv.can_go_back(), move || {
        wv_b.go_back();
    });
    let wv_f = wv.clone();
    b.row(&labels.forward, "Alt+→", wv.can_go_forward(), move || {
        wv_f.go_forward();
    });
}

fn append_view_section(
    b: &GtkMenuBuilder,
    app: &AppHandle,
    policy: &ContextMenuPolicy,
    labels: &ContextMenuLabels,
) {
    b.separator();
    b.dispatch_row(app, "zoom_in", &labels.zoom_in, &policy.zoom_in_sc);
    b.dispatch_row(app, "zoom_out", &labels.zoom_out, &policy.zoom_out_sc);
    b.dispatch_row(app, "zoom_reset", &labels.zoom_reset, &policy.zoom_reset_sc);
    b.dispatch_row(app, "fullscreen", &labels.fullscreen, &policy.fullscreen_sc);
}

fn append_runtime_section(
    b: &GtkMenuBuilder,
    wv: &webkit2gtk::WebView,
    app: &AppHandle,
    policy: &ContextMenuPolicy,
    labels: &ContextMenuLabels,
) {
    if policy.allow_reload || policy.allow_print || policy.allow_inspect || policy.allow_console {
        b.separator();
    }
    if policy.allow_reload {
        let wv_r = wv.clone();
        b.row(&labels.reload, &policy.reload_sc, true, move || {
            wv_r.reload();
        });
        let wv_fr = wv.clone();
        b.row(&labels.force_reload, &policy.force_reload_sc, true, move || {
            wv_fr.reload_bypass_cache();
        });
    }
    if policy.allow_print {
        b.dispatch_row(app, "print", &labels.print, &policy.print_sc);
    }
    if policy.allow_open_external {
        if let Some(uri) = wv.uri().map(|u| u.to_string()) {
            let label = if labels.copy_link.to_lowercase().contains("copy") {
                "Open in external browser"
            } else {
                "Abrir en navegador externo"
            };
            b.row(label, "", !uri.trim().is_empty(), move || {
                let _ = crate::platform::desktop::open_external_url(&uri);
            });
        }
    }
    if policy.allow_inspect {
        b.dispatch_row(app, "inspect", &labels.inspect, &policy.inspect_sc);
    }
    if policy.allow_console {
        b.dispatch_row(app, "console", &labels.console, &policy.console_sc);
    }
    if policy.allow_inspect || policy.allow_console {
        b.dispatch_row(app, "toolkit", &labels.toolkit, &policy.toolkit_sc);
    }
}
