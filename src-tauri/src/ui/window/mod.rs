mod linux;
mod policy;

#[cfg(target_os = "linux")]
pub use linux::apply_linux_identity;
#[cfg(target_os = "linux")]
pub(crate) use linux::{clone_main_gtk_webview, with_main_gtk_webview};

use crate::config::{resolve_path, AppConfig};
use crate::constants::{LOG_PREFIX, MAIN_WINDOW_LABEL, POPUP_WINDOW_PREFIX};
use crate::i18n::{LocaleCatalog, StaticLocaleCatalog};
use crate::platform::desktop::open_os_target;
use crate::ui::context_menu::attach_native_context_menu;
use crate::ui::icons::IconLoader;
use crate::ui::keybindings::attach_native_keybindings;
use linux::configure_native_webview_settings;
use policy::{
    build_initial_url, resolve_popup_dimensions, resolve_popup_title, should_allow_in_webview,
};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use tauri::{AppHandle, WebviewUrl, WebviewWindowBuilder, WindowEvent};
use url::Url;

static SUBWINDOW_COUNTER: AtomicU64 = AtomicU64::new(1);

/*
 * Construye y configura ventanas WebView 100% en Rust puro (SRP / DIP).
 * Cero scripts JS inyectados, cero HTML/CSS embebido.
 */
pub struct MainWindowFactory;

impl MainWindowFactory {
    pub fn create<C: LocaleCatalog + ?Sized>(
        app: &AppHandle,
        config: &AppConfig,
        base_dir: &Path,
        base_url: &str,
        session_token: Option<&str>,
        catalog: &C,
    ) -> Result<(), String> {
        let url = build_initial_url(config, base_url, session_token);
        let parsed_url = Url::parse(&url)
            .map_err(|e| crate::i18n::textf("window.url_invalid", &[url.clone(), e.to_string()]))?;
        let allowed_origin = parsed_url.origin();

        let mut builder = WebviewWindowBuilder::new(
            app,
            MAIN_WINDOW_LABEL,
            WebviewUrl::External(parsed_url),
        )
        .title(&config.ui.window.title)
        .inner_size(
            config.ui.window.width as f64,
            config.ui.window.height as f64,
        )
        .resizable(config.ui.window.resizable)
        .minimizable(config.ui.window.minimizable)
        .maximizable(config.ui.window.maximizable)
        .closable(config.ui.window.closable)
        .maximized(config.ui.window.maximized)
        .fullscreen(config.ui.window.fullscreen)
        .decorations(config.ui.window.decorations)
        .always_on_top(config.ui.window.always_on_top)
        .devtools(config.app.debug || config.ui.webview.devtools)
        .visible(true);

        if let Some(icon) = IconLoader::load_window_icon(config, base_dir) {
            builder = builder
                .icon(icon)
                .map_err(|e| crate::i18n::textf("window.icon_apply_failed", &[e.to_string()]))?;
        }

        if config.ui.window.center {
            builder = builder.center();
        }

        if let (Some(min_w), Some(min_h)) =
            (config.ui.window.min_width, config.ui.window.min_height)
        {
            builder = builder.min_inner_size(min_w as f64, min_h as f64);
        }

        if let (Some(max_w), Some(max_h)) =
            (config.ui.window.max_width, config.ui.window.max_height)
        {
            if max_w > 0 && max_h > 0 {
                builder = builder.max_inner_size(max_w as f64, max_h as f64);
            }
        }

        if let Some(cache_path) = config.ui.webview.cache_path.as_deref() {
            let resolved_cache = resolve_path(base_dir, cache_path);
            let _ = std::fs::create_dir_all(&resolved_cache);
            builder = builder.data_directory(resolved_cache);
        }

        /* Navegación nativa en Rust (paridad phpdesktop-chrome):
         * external_navigation = true  -> permite abrir URLs externas dentro del WebView.
         * external_navigation = false -> abre URLs externas en el navegador del SO.
         */
        let nav_origin = allowed_origin.clone();
        let allow_external_nav = config.ui.webview.external_navigation;
        builder = builder.on_navigation(move |target_url| {
            let is_http = matches!(target_url.scheme(), "http" | "https" | "mailto");
            let same_origin = target_url.origin() == nav_origin;
            if should_allow_in_webview(is_http, same_origin, allow_external_nav) {
                true
            } else {
                let _ = open_os_target(target_url.as_str());
                false
            }
        });

        let allow_downloads = config.ui.webview.enable_downloads;
        builder = builder.on_download(move |_webview, event| {
            match &event {
                tauri::webview::DownloadEvent::Requested { url, destination } => {
                    eprintln!(
                        "{} Descarga {}: {} -> {}",
                        LOG_PREFIX,
                        if allow_downloads {
                            "iniciada"
                        } else {
                            "bloqueada"
                        },
                        url,
                        destination.display()
                    );
                }
                tauri::webview::DownloadEvent::Finished { url, path, success } => {
                    eprintln!(
                        "{} Descarga {} (ok={}): {} -> {:?}",
                        LOG_PREFIX,
                        if *success {
                            "completada"
                        } else {
                            "fallida/cancelada"
                        },
                        success,
                        url,
                        path
                    );
                }
                _ => {}
            }
            allow_downloads
        });

        if !config.ui.webview.external_drag {
            builder = builder.disable_drag_drop_handler();
        }

        /* Ventanas emergentes nativas (_blank) sin JS */
        let popup_app = app.clone();
        let popup_cfg = config.clone();
        let popup_dir = base_dir.to_path_buf();
        let popup_origin = allowed_origin;
        builder = builder.on_new_window(move |target_url, _features| {
            let is_http = matches!(target_url.scheme(), "http" | "https" | "mailto");
            let same_origin = target_url.origin() == popup_origin;
            if !should_allow_in_webview(is_http, same_origin, allow_external_nav) {
                let _ = open_os_target(target_url.as_str());
                return tauri::webview::NewWindowResponse::Deny;
            }
            if popup_cfg.ui.popup_window.enabled {
                let cat = StaticLocaleCatalog;
                let _ = MainWindowFactory::create_subwindow(
                    &popup_app,
                    &popup_cfg,
                    &popup_dir,
                    target_url.as_str(),
                    None,
                    None,
                    None,
                    &cat,
                );
            }
            tauri::webview::NewWindowResponse::Deny
        });

        let window = builder
            .build()
            .map_err(|e| crate::i18n::textf("window.main_create_failed", &[e.to_string()]))?;

        configure_native_webview_settings(&window, config, true);
        attach_native_keybindings(app, &window, config);
        attach_native_context_menu(app, &window, config, catalog);

        if config.app.debug && config.ui.webview.devtools {
            window.open_devtools();
        }

        if config.ui.tray.enabled && config.ui.tray.minimize_to_tray {
            let window_clone = window.clone();
            let app_clone = app.clone();
            window.on_window_event(move |event| {
                if let WindowEvent::CloseRequested { api, .. } = event {
                    use tauri::Manager;
                    for (label, popup) in app_clone.webview_windows() {
                        if label.starts_with(POPUP_WINDOW_PREFIX) {
                            let _ = popup.close();
                        }
                    }
                    api.prevent_close();
                    let _ = window_clone.hide();
                }
            });
        }

        Ok(())
    }

    pub fn create_subwindow<C: LocaleCatalog + ?Sized>(
        app: &AppHandle,
        config: &AppConfig,
        base_dir: &Path,
        url: &str,
        title: Option<&str>,
        width: Option<u32>,
        height: Option<u32>,
        catalog: &C,
    ) -> Result<String, String> {
        if !config.ui.popup_window.enabled {
            return Err(crate::i18n::text("window.popup_disabled"));
        }

        let parsed_url = Url::parse(url).map_err(|e| {
            crate::i18n::textf("window.popup_url_invalid", &[url.to_string(), e.to_string()])
        })?;

        let seq = SUBWINDOW_COUNTER.fetch_add(1, Ordering::Relaxed);
        let label = format!("{}{}", POPUP_WINDOW_PREFIX, seq);
        let fixed_title = config.ui.popup_window.fixed_title.trim();
        let win_title = if !fixed_title.is_empty() {
            fixed_title
        } else {
            title
                .map(|t| t.trim())
                .filter(|t| !t.is_empty())
                .unwrap_or(&config.ui.window.title)
        };
        let (win_w, win_h) = resolve_popup_dimensions(
            width,
            height,
            config.ui.popup_window.width,
            config.ui.popup_window.height,
        );

        let mut builder = WebviewWindowBuilder::new(app, &label, WebviewUrl::External(parsed_url))
            .title(win_title)
            .inner_size(win_w, win_h)
            .resizable(config.ui.popup_window.resizable)
            .decorations(config.ui.popup_window.decorations)
            .always_on_top(config.ui.popup_window.always_on_top)
            .devtools(config.app.debug || config.ui.webview.devtools)
            .visible(true);

        if let Some(cache_path) = config.ui.webview.cache_path.as_deref() {
            let resolved_cache = resolve_path(base_dir, cache_path);
            let _ = std::fs::create_dir_all(&resolved_cache);
            builder = builder.data_directory(resolved_cache);
        }

        if config.ui.popup_window.center {
            builder = builder.center();
        }

        let popup_icon_cfg = if !config.ui.popup_window.icon.trim().is_empty() {
            let mut cloned = config.clone();
            cloned.app.icons.app = config.ui.popup_window.icon.clone();
            cloned
        } else {
            config.clone()
        };
        if let Some(icon) = IconLoader::load_window_icon(&popup_icon_cfg, base_dir) {
            builder = builder.icon(icon).map_err(|e| {
                crate::i18n::textf("window.popup_icon_failed", &[e.to_string()])
            })?;
        }

        let fixed_for_title = config.ui.popup_window.fixed_title.clone();
        let fallback_for_title = config.ui.window.title.clone();
        builder = builder.on_document_title_changed(move |window, doc_title| {
            let next_title = resolve_popup_title(&fixed_for_title, &fallback_for_title, &doc_title);
            let _ = window.set_title(&next_title);
        });

        let window = builder.build().map_err(|e| {
            crate::i18n::textf("window.popup_create_failed", &[label.clone(), e.to_string()])
        })?;

        configure_native_webview_settings(&window, config, false);
        attach_native_keybindings(app, &window, config);
        attach_native_context_menu(app, &window, config, catalog);

        Ok(label)
    }
}
