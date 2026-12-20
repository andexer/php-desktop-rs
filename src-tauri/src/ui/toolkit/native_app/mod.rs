mod actions;
mod sidebar;
mod state;
mod views;
mod widgets;

use crate::config::{resolve_base_dir, ConfigLoader, JsonFileConfigLoader};
use crate::constants::{CONFIG_FILE_NAME, DEFAULT_TOOLKIT_HEIGHT, DEFAULT_TOOLKIT_WIDTH};
use crate::i18n::{LocaleCatalog, StaticLocaleCatalog};
use crate::ui::icons::IconLoader;
use crate::ui::toolkit::ipc::{
    ServiceInstallDto, ToolkitIpcClient, ToolkitSnapshot, ENV_TOOLKIT_BASE_DIR,
    ENV_TOOLKIT_IPC_PORT, ENV_TOOLKIT_IPC_TOKEN, ENV_TOOLKIT_PHP_INI_DIR,
};
use crate::ui::toolkit::theme::{install_system_unicode_fonts, EnterpriseTheme};
use eframe::egui;
use state::DevToolkitApp;
use std::path::PathBuf;

/*
 * Secciones de navegación del panel nativo Developer Toolkit (SRP).
 */
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum NavSection {
    Overview,
    Terminal,
    Logs,
    Services,
    Navigation,
    Config,
}

/*
 * Eventos asíncronos recibidos desde hilos de fondo (IPC, instalador, CLI).
 */
pub(super) enum BgEvent {
    Snapshot(ToolkitSnapshot),
    ParentClosed,
    ActionMessage { ok: bool, text: String },
    ServiceOutput { title: String, ok: bool, output: String },
    ServiceInstall(Result<ServiceInstallDto, String>),
}

/*
 * Punto de entrada del proceso nativo Rust del Developer Toolkit (`./app toolkit`).
 * Ventana 100% Rust puro (eframe/egui) sin tecnologías web (sin HTML/CSS/JS).
 */
pub fn run_native_toolkit_process() -> i32 {
    let base_dir = std::env::var(ENV_TOOLKIT_BASE_DIR)
        .ok()
        .map(PathBuf::from)
        .filter(|p| p.exists())
        .or_else(|| resolve_base_dir().ok())
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));

    let php_ini_dir = std::env::var(ENV_TOOLKIT_PHP_INI_DIR)
        .ok()
        .filter(|s| !s.trim().is_empty())
        .map(PathBuf::from);

    let ipc_client = match (
        std::env::var(ENV_TOOLKIT_IPC_PORT)
            .ok()
            .and_then(|p| p.parse::<u16>().ok()),
        std::env::var(ENV_TOOLKIT_IPC_TOKEN).ok(),
    ) {
        (Some(port), Some(token)) if port > 0 && !token.is_empty() => {
            Some(ToolkitIpcClient::new(port, token))
        }
        _ => None,
    };

    let config = JsonFileConfigLoader
        .load(&base_dir.join(CONFIG_FILE_NAME))
        .unwrap_or_default();
    crate::i18n::LocaleResolver::configure_process_locale(&config);

    let toolkit_title = StaticLocaleCatalog.toolkit_labels(&config.app.locale).title;
    let toolkit_locale = config.app.locale.clone();
    let window_title = format!("{} — {}", config.app.name, toolkit_title);
    let mut viewport = egui::ViewportBuilder::default()
        .with_title(window_title)
        .with_inner_size([
            DEFAULT_TOOLKIT_WIDTH.max(1080) as f32,
            DEFAULT_TOOLKIT_HEIGHT.max(660) as f32,
        ])
        .with_min_inner_size([840.0, 520.0]);
    if !config.app.id.trim().is_empty() {
        viewport = viewport.with_app_id(config.app.id.trim());
    }
    if let Some(icon) = IconLoader::load_toolkit_icon(&config, &base_dir) {
        viewport = viewport.with_icon(icon);
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    let run_result = eframe::run_native(
        &toolkit_title,
        options,
        Box::new(move |cc| {
            install_system_unicode_fonts(&cc.egui_ctx);
            let theme = EnterpriseTheme::Dark;
            theme.apply(&cc.egui_ctx);
            Ok(Box::new(DevToolkitApp::new(
                cc.egui_ctx.clone(),
                base_dir,
                php_ini_dir,
                config,
                ipc_client,
                theme,
            )))
        }),
    );

    match run_result {
        Ok(()) => 0,
        Err(e) => {
            let error = StaticLocaleCatalog
                .toolkit_labels(&toolkit_locale)
                .message("app_error")
                .replace("{error}", &e.to_string());
            eprintln!("[php-desktop-rs] {}", error);
            1
        }
    }
}
