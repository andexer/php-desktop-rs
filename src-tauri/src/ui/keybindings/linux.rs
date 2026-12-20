use super::gdk_map::{combo_to_gdk_keyvals, combo_to_gdk_modifiers, gdk_event_to_combo};
use super::model::KeyBindingTarget;
use super::registry::KeybindingRegistry;
use crate::config::AppConfig;
use crate::state::AppState;
use crate::ui::devtools::debug_events_enabled;
use crate::ui::shortcuts::ShortcutDispatcher;
use crate::ui::webview_nav::{PlatformWebviewNavigator, WebviewNavigator};
use gtk::prelude::{AccelGroupExtManual, GtkWindowExt, WidgetExt};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Manager, WebviewWindow};

const DEDUP_WINDOW_MS: u64 = 45;

/*
 * Deduplicador thread-safe compartido entre GtkAccelGroup, GtkWindow y WebKitWebView (SRP).
 * Impide que una misma pulsación física dispare dos veces la misma acción,
 * sin retrasar cambios inmediatos entre acciones distintas (p. ej. inspect -> console).
 */
#[derive(Clone, Default)]
pub(super) struct ActionDeduplicator {
    last: Arc<Mutex<Option<(Instant, String)>>>,
}

impl ActionDeduplicator {
    pub(super) fn should_dispatch(&self, key: &str) -> bool {
        let now = Instant::now();
        let Ok(mut guard) = self.last.lock() else {
            return true;
        };
        if let Some((prev_time, prev_key)) = guard.as_ref() {
            if prev_key == key
                && now.duration_since(*prev_time) < Duration::from_millis(DEDUP_WINDOW_MS)
            {
                return false;
            }
        }
        *guard = Some((now, key.to_string()));
        true
    }
}

/*
 * Adaptador Linux GTK3/Wayland para atajos nativos (SRP / DIP).
 * Conecta captura unificada en GtkAccelGroup, GtkWindow y WebKitWebView compartiendo dedup.
 */
pub(super) fn attach(app: &AppHandle, window: &WebviewWindow, config: &AppConfig) {
    let registry = Arc::new(KeybindingRegistry::from_config(config));
    let dedup = ActionDeduplicator::default();

    if let Ok(gtk_win) = window.gtk_window() {
        install_accel_group(&gtk_win, app, window, &registry, &dedup);
        install_widget_key_handler(
            &gtk_win,
            app.clone(),
            window.clone(),
            Arc::clone(&registry),
            dedup.clone(),
            "gtk_win",
        );
    }

    let app_wv = app.clone();
    let win_wv = window.clone();
    let reg_wv = Arc::clone(&registry);
    let dedup_wv = dedup;
    let _ = window.with_webview(move |platform_webview| {
        let webview = platform_webview.inner();
        install_widget_key_handler(&webview, app_wv, win_wv, reg_wv, dedup_wv, "webview");
    });
}

fn install_accel_group(
    gtk_win: &gtk::ApplicationWindow,
    app: &AppHandle,
    window: &WebviewWindow,
    registry: &KeybindingRegistry,
    dedup: &ActionDeduplicator,
) {
    let accel_group = gtk::AccelGroup::new();
    let allow_reload = registry.allow_reload();

    for (combo, target) in registry.iter_bindings() {
        let mods = combo_to_gdk_modifiers(combo);
        for keyval in combo_to_gdk_keyvals(&combo.key, combo.shift) {
            let app_c = app.clone();
            let win_c = window.clone();
            let target_c = target.clone();
            let dedup_c = dedup.clone();
            accel_group.connect_accel_group(
                *keyval,
                mods,
                gtk::AccelFlags::empty(),
                move |_, _, kv, st| {
                    if debug_events_enabled() {
                        eprintln!(
                            "[php-desktop-rs][keys] accel_group kv=0x{:x} mods={:?} target={:?}",
                            kv, st, target_c
                        );
                    }
                    execute_target_dedup(&app_c, &win_c, &target_c, allow_reload, &dedup_c);
                    true
                },
            );
        }
    }
    gtk_win.add_accel_group(&accel_group);
}

fn install_widget_key_handler<W: WidgetExt>(
    widget: &W,
    app: AppHandle,
    window: WebviewWindow,
    registry: Arc<KeybindingRegistry>,
    dedup: ActionDeduplicator,
    source: &'static str,
) {
    widget.connect_key_press_event(move |_, event| {
        let Some(combo) = gdk_event_to_combo(event) else {
            return glib::Propagation::Proceed;
        };

        if registry.should_block_native(&combo) {
            return glib::Propagation::Stop;
        }

        if combo.key == "f12" {
            if let Some(action) = registry.f12_action() {
                if dedup.should_dispatch(action) {
                    schedule_native_action(&app, action);
                }
                return glib::Propagation::Stop;
            }
        }

        if let Some(target) = registry.lookup(&combo) {
            if debug_events_enabled() {
                eprintln!(
                    "[php-desktop-rs][keys] {} combo={:?} target={:?}",
                    source, combo, target
                );
            }
            execute_target_dedup(&app, &window, target, registry.allow_reload(), &dedup);
            return glib::Propagation::Stop;
        }

        glib::Propagation::Proceed
    });
}

fn execute_target_dedup(
    app: &AppHandle,
    window: &WebviewWindow,
    target: &KeyBindingTarget,
    allow_reload: bool,
    dedup: &ActionDeduplicator,
) {
    match target {
        KeyBindingTarget::Action(action) => {
            if matches!(action.as_str(), "reload" | "force_reload") && !allow_reload {
                return;
            }
            if dedup.should_dispatch(action) {
                schedule_native_action(app, action);
            }
        }
        KeyBindingTarget::CustomRoute(route) => {
            let key = format!("route:{}", route);
            if dedup.should_dispatch(&key) {
                let nav = PlatformWebviewNavigator;
                let _ = nav.navigate_path(window, route);
            }
        }
    }
}

fn schedule_native_action(app: &AppHandle, action: &str) {
    let app_c = app.clone();
    let action_owned = action.to_string();
    glib::idle_add_local_once(move || {
        if let Some(state) = app_c.try_state::<AppState>() {
            let dispatcher = ShortcutDispatcher::default();
            let _ = dispatcher.dispatch(&action_owned, &app_c, &state);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::ActionDeduplicator;

    #[test]
    fn deduplicates_identical_action_but_allows_immediate_panel_switch() {
        let dedup = ActionDeduplicator::default();
        assert!(dedup.should_dispatch("inspect"));
        assert!(!dedup.should_dispatch("inspect"));
        assert!(dedup.should_dispatch("console"));
        assert!(!dedup.should_dispatch("console"));
        assert!(dedup.should_dispatch("inspect"));
    }
}
