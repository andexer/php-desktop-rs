use crate::config::AppConfig;
use crate::constants::{
    DEEP_LINK_EVENT, DEFAULT_APP_NAME, DEFAULT_LOCALE, LOG_PREFIX, MAIN_WINDOW_LABEL,
};
use crate::i18n::LocaleCatalog;
use crate::infra::net::HealthChecker;
use crate::platform::desktop::DesktopIntegrator;
use crate::runtime::log_stream::LogRingBuffer;
use crate::runtime::server::FrankenPhpServer;
use crate::runtime::services::ServiceManager;
use crate::state::AppState;
use crate::ui::shortcuts::{register_global_toggle_shortcut, ShortcutDispatcher};
use crate::ui::toolkit::DevToolkitWindow;
use crate::ui::tray::TrayManager;
use crate::ui::window::MainWindowFactory;
use std::path::PathBuf;
use std::sync::Arc;
use tauri::{AppHandle, Emitter, Manager};

/*
 * Dependencias de infraestructura inyectadas desde el composition root (DIP).
 */
pub struct RuntimeDependencies {
    pub locale_catalog: Arc<dyn LocaleCatalog>,
    pub desktop: Arc<dyn DesktopIntegrator>,
    pub health_checker: Arc<dyn HealthChecker>,
    pub shortcut_dispatcher: Arc<ShortcutDispatcher>,
}

/*
 * Orquestación de arranque, apagado limpio, deep links y errores fatales (SRP).
 */
pub fn show_startup_error(
    app: &AppHandle,
    config: Option<&AppConfig>,
    catalog: &dyn LocaleCatalog,
    message: &str,
) {
    eprintln!("{} {}", LOG_PREFIX, message);
    let locale = config
        .map(|value| value.app.locale.as_str())
        .unwrap_or(DEFAULT_LOCALE);
    let app_name = config
        .map(|value| value.app.name.as_str())
        .unwrap_or(DEFAULT_APP_NAME);
    let labels = catalog.error_page_labels(locale);
    let title = format!("{} — {}", labels.startup_title, app_name);
    let handle = app.clone();
    let msg_owned = message.to_string();
    let title_owned = title.clone();

    let dispatched = app.run_on_main_thread(move || {
        use tauri_plugin_dialog::DialogExt;
        handle
            .dialog()
            .message(msg_owned)
            .title(title_owned)
            .blocking_show();
        shutdown_app(&handle);
        std::process::exit(1);
    });

    if dispatched.is_err() {
        use tauri_plugin_dialog::DialogExt;
        app.dialog()
            .message(message.to_string())
            .title(title)
            .blocking_show();
        shutdown_app(app);
        std::process::exit(1);
    }
}

pub fn focus_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN_WINDOW_LABEL) {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

pub fn handle_incoming_deep_link(app: &AppHandle, url: String) {
    if let Some(state) = app.try_state::<AppState>() {
        if let Ok(mut guard) = state.initial_deep_link.lock() {
            *guard = Some(url.clone());
        }
    }
    let _ = app.emit(DEEP_LINK_EVENT, url);
    focus_main_window(app);
}

pub fn shutdown_app(app: &AppHandle) {
    DevToolkitWindow::close_if_open(app);

    let Some(state) = app.try_state::<AppState>() else {
        return;
    };

    if let Ok(mut server_guard) = state.server.lock() {
        if let Some(server) = server_guard.as_mut() {
            server.stop();
        }
        *server_guard = None;
    }

    if let Ok(mut services_guard) = state.services.lock() {
        services_guard.shutdown_all(&state.base_dir);
    }
}

pub fn spawn_runtime_bootstrap(
    handle: AppHandle,
    base_dir: PathBuf,
    config: AppConfig,
    startup_deep_link: Option<String>,
    deps: RuntimeDependencies,
) {
    std::thread::spawn(move || {
        let error_catalog = Arc::clone(&deps.locale_catalog);
        let boot = bootstrap_runtime(&handle, &base_dir, &config, startup_deep_link, deps);
        if let Err(e) = boot {
            show_startup_error(
                &handle,
                Some(&config),
                error_catalog.as_ref(),
                &format!("Error al iniciar php-desktop-rs: {}", e),
            );
        }
    });
}

fn bootstrap_runtime(
    handle: &AppHandle,
    base_dir: &PathBuf,
    config: &AppConfig,
    startup_deep_link: Option<String>,
    deps: RuntimeDependencies,
) -> Result<(), String> {
    if let Err(e) = deps.desktop.register_scheme(config, base_dir) {
        eprintln!("{} No se pudo registrar el protocolo: {}", LOG_PREFIX, e);
    }
    #[cfg(target_os = "linux")]
    {
        if let Err(e) = deps.desktop.ensure_desktop_entry(config, base_dir) {
            eprintln!("{} No se pudo crear/actualizar .desktop: {}", LOG_PREFIX, e);
        }
    }

    let mut service_manager = ServiceManager::with_health_checker(Arc::clone(&deps.health_checker));
    service_manager.start_enabled_services(base_dir, config)?;

    let log_buffer = if config.app.log_file.trim().is_empty() {
        LogRingBuffer::default()
    } else {
        let log_path = crate::config::resolve_path(base_dir, &config.app.log_file);
        LogRingBuffer::default().with_file_sink(log_path, &config.app.log_level)
    };
    let server = FrankenPhpServer::start_with_initial_deep_link(
        base_dir,
        config,
        startup_deep_link.as_deref(),
        log_buffer.clone(),
        Some(handle.clone()),
        Arc::clone(&deps.health_checker),
    )?;
    let url = server.url();
    let session_token = server.session_token().map(ToString::to_string);

    let catalog_ui = Arc::clone(&deps.locale_catalog);
    let state = AppState::new(
        base_dir.clone(),
        config.clone(),
        service_manager,
        server,
        startup_deep_link.clone(),
        log_buffer,
        deps.locale_catalog,
        deps.desktop,
        deps.shortcut_dispatcher,
    );
    handle.manage(state);

    let handle_ui = handle.clone();
    let config_ui = config.clone();
    let base_dir_ui = base_dir.clone();
    handle
        .run_on_main_thread(move || {
            register_global_toggle_shortcut(&handle_ui, &config_ui);
            if let Err(e) =
                TrayManager::setup(&handle_ui, &config_ui, &base_dir_ui, catalog_ui.as_ref())
            {
                show_startup_error(&handle_ui, Some(&config_ui), catalog_ui.as_ref(), &e);
                return;
            }
            if let Err(e) = MainWindowFactory::create(
                &handle_ui,
                &config_ui,
                &base_dir_ui,
                &url,
                session_token.as_deref(),
                catalog_ui.as_ref(),
            ) {
                show_startup_error(
                    &handle_ui,
                    Some(&config_ui),
                    catalog_ui.as_ref(),
                    &format!("No se pudo crear la ventana principal: {}", e),
                );
                return;
            }
            if config_ui.app.debug {
                let _ = DevToolkitWindow::open(&handle_ui, &config_ui, &base_dir_ui);
            }
            if let Some(link) = startup_deep_link {
                let _ = handle_ui.emit(DEEP_LINK_EVENT, link);
            }
        })
        .map_err(|e| crate::i18n::textf("startup.window_thread_failed", &[e.to_string()]))
}
