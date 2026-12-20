mod app;
mod runtime;
mod ui;

pub use app::{AppMetaConfig, BuildConfig, ProtocolConfig};
pub use runtime::{RuntimeConfig, ServiceConfig};
pub use ui::{
    ContextMenuConfig, PopupWindowConfig, ShortcutActionsConfig, ShortcutsConfig, TrayConfig,
    UiConfig,
};

use serde::Deserialize;

/*
 * Configuración raíz unificada de la aplicación (SRP).
 */
#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub app: AppMetaConfig,
    pub ui: UiConfig,
    pub runtime: RuntimeConfig,
    pub build: BuildConfig,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            app: AppMetaConfig::default(),
            ui: UiConfig::default(),
            runtime: RuntimeConfig::default(),
            build: BuildConfig::default(),
        }
    }
}
