mod bridge;
mod cli;
mod config;
mod constants;
mod error;
mod i18n;
mod infra;
mod lifecycle;
mod platform;
mod runtime;
mod state;
mod ui;

use crate::config::{resolve_base_dir, ConfigLoader, JsonFileConfigLoader};
use crate::constants::{CONFIG_FILE_NAME, DEFAULT_PROTOCOL_SCHEME, MAIN_WINDOW_LABEL};
use crate::i18n::{LocaleResolver, StaticLocaleCatalog};
use crate::infra::net::TcpHealthChecker;
use crate::lifecycle::{
    focus_main_window, handle_incoming_deep_link, show_startup_error, shutdown_app,
    spawn_runtime_bootstrap, RuntimeDependencies,
};
use crate::platform::desktop::{extract_deep_link_from_args, SystemDesktopIntegrator};
use crate::state::AppState;
use crate::ui::shortcuts::ShortcutDispatcher;
use crate::ui::toolkit::DevToolkitWindow;
use std::sync::Arc;
use tauri::{Manager, RunEvent};

/*
 * Composition root de la aplicación: conecta plugins, comandos IPC y ciclo de vida Tauri (SRP).
 */
pub fn try_run_embedded_cli() -> Option<i32> {
    crate::cli::try_run_embedded_cli()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    #[cfg(unix)]
    platform::signals::block_process_signals();

    let preloaded = resolve_base_dir().and_then(|base_dir| {
        let config = JsonFileConfigLoader.load(&base_dir.join(CONFIG_FILE_NAME))?;
        Ok((base_dir, config))
    });

    if let Ok((_, config)) = &preloaded {
        LocaleResolver::configure_process_locale(config);
    }

    let startup_deep_link = preloaded.as_ref().ok().and_then(|(_, config)| {
        if config.app.protocol.enabled {
            extract_deep_link_from_args(std::env::args(), &config.app.protocol.scheme)
        } else {
            None
        }
    });

    let mut builder = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build());

    let single_instance_enabled = preloaded
        .as_ref()
        .map(|(_, config)| config.app.single_instance)
        .unwrap_or(true);

    if single_instance_enabled {
        let protocol_scheme = preloaded
            .as_ref()
            .map(|(_, config)| config.app.protocol.scheme.clone())
            .unwrap_or_else(|_| DEFAULT_PROTOCOL_SCHEME.to_string());
        let protocol_enabled = preloaded
            .as_ref()
            .map(|(_, config)| config.app.protocol.enabled)
            .unwrap_or(false);

        builder = builder.plugin(tauri_plugin_single_instance::init(
            move |app, args, _cwd| {
                if protocol_enabled {
                    if let Some(link) = extract_deep_link_from_args(args.clone(), &protocol_scheme)
                    {
                        handle_incoming_deep_link(app, link);
                        return;
                    }
                }
                focus_main_window(app);
            },
        ));
    }

    let app = builder
        .invoke_handler(tauri::generate_handler![
            bridge::pick_file,
            bridge::save_file,
            bridge::get_app_paths,
            bridge::get_services_status,
            bridge::restart_server,
            bridge::get_initial_deep_link,
            bridge::execute_shortcut_action,
            bridge::exec_runtime_shell,
            bridge::get_runtime_logs,
            bridge::clear_runtime_logs,
            bridge::open_external_url,
            bridge::open_subwindow
        ])
        .setup(move |app| {
            let handle = app.handle().clone();
            let deps = RuntimeDependencies {
                locale_catalog: Arc::new(StaticLocaleCatalog),
                desktop: Arc::new(SystemDesktopIntegrator),
                health_checker: Arc::new(TcpHealthChecker),
                shortcut_dispatcher: Arc::new(ShortcutDispatcher::default()),
            };
            let (base_dir, config) = match preloaded {
                Ok(v) => v,
                Err(e) => {
                    show_startup_error(&handle, None, deps.locale_catalog.as_ref(), &e);
                    return Ok(());
                }
            };

            #[cfg(unix)]
            platform::signals::install_unix_signal_handlers(&handle, shutdown_app);

            #[cfg(target_os = "linux")]
            ui::window::apply_linux_identity(&config);

            spawn_runtime_bootstrap(handle, base_dir, config, startup_deep_link, deps);
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building tauri application");

    app.run(|app_handle, event| match event {
        RunEvent::ExitRequested { .. } | RunEvent::Exit => {
            shutdown_app(app_handle);
        }
        RunEvent::WindowEvent {
            label,
            event: tauri::WindowEvent::Destroyed,
            ..
        } if label == MAIN_WINDOW_LABEL => {
            DevToolkitWindow::close_if_open(app_handle);
            let tray_enabled = app_handle
                .try_state::<AppState>()
                .map(|s| s.config.ui.tray.enabled)
                .unwrap_or(false);
            if !tray_enabled {
                shutdown_app(app_handle);
                app_handle.exit(0);
            }
        }
        #[cfg(any(target_os = "macos", target_os = "ios"))]
        RunEvent::Opened { urls } => {
            if let Some(url) = urls.first() {
                handle_incoming_deep_link(app_handle, url.to_string());
            }
        }
        _ => {}
    });
}
