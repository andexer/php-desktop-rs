use crate::config::AppConfig;
use crate::constants::{
    MAIN_TRAY_ID, MAIN_WINDOW_LABEL, TRAY_ITEM_HIDE, TRAY_ITEM_QUIT, TRAY_ITEM_SHOW,
};
use crate::i18n::LocaleCatalog;
use crate::ui::icons::IconLoader;
use std::path::Path;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager};

/*
 * Gestiona el ícono y menú de bandeja del sistema usando inyección de LocaleCatalog.
 */
pub struct TrayManager;

impl TrayManager {
    pub fn setup<C: LocaleCatalog + ?Sized>(
        app: &AppHandle,
        config: &AppConfig,
        base_dir: &Path,
        catalog: &C,
    ) -> Result<(), String> {
        if !config.ui.tray.enabled {
            return Ok(());
        }

        let labels = catalog.tray_labels(&config.app.locale);
        let show_item = MenuItem::with_id(app, TRAY_ITEM_SHOW, labels.show.clone(), true, None::<&str>)
            .map_err(|e| format!("No se pudo crear item de tray '{}': {}", labels.show, e))?;
        let hide_item = MenuItem::with_id(app, TRAY_ITEM_HIDE, labels.hide.clone(), true, None::<&str>)
            .map_err(|e| format!("No se pudo crear item de tray '{}': {}", labels.hide, e))?;
        let quit_item = MenuItem::with_id(app, TRAY_ITEM_QUIT, labels.quit.clone(), true, None::<&str>)
            .map_err(|e| format!("No se pudo crear item de tray '{}': {}", labels.quit, e))?;

        let menu = Menu::with_items(app, &[&show_item, &hide_item, &quit_item])
            .map_err(|e| crate::i18n::textf("tray.create_menu_failed", &[e.to_string()]))?;

        let mut tray_builder = TrayIconBuilder::with_id(MAIN_TRAY_ID)
            .tooltip(&config.ui.tray.tooltip)
            .menu(&menu)
            .show_menu_on_left_click(false)
            .on_menu_event(|app, event| match event.id.as_ref() {
                TRAY_ITEM_SHOW => {
                    if let Some(window) = app.get_webview_window(MAIN_WINDOW_LABEL) {
                        let _ = window.show();
                        let _ = window.set_focus();
                    }
                }
                TRAY_ITEM_HIDE => {
                    if let Some(window) = app.get_webview_window(MAIN_WINDOW_LABEL) {
                        let _ = window.hide();
                    }
                }
                TRAY_ITEM_QUIT => {
                    app.exit(0);
                }
                _ => {}
            })
            .on_tray_icon_event(|tray, event| {
                if let TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                } = event
                {
                    let app = tray.app_handle();
                    if let Some(window) = app.get_webview_window(MAIN_WINDOW_LABEL) {
                        let is_visible = window.is_visible().unwrap_or(true);
                        if is_visible {
                            let _ = window.hide();
                        } else {
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
                    }
                }
            });

        if let Some(icon) = IconLoader::load_tray_icon(config, base_dir)
            .or_else(|| app.default_window_icon().cloned())
        {
            tray_builder = tray_builder.icon(icon);
        }

        tray_builder
            .build(app)
            .map_err(|e| format!("No se pudo crear el tray icon: {}", e))?;

        Ok(())
    }
}
