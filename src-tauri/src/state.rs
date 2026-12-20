use crate::config::AppConfig;
use crate::constants::{ZOOM_DEFAULT, ZOOM_MAX, ZOOM_MIN, ZOOM_STEP};
use crate::i18n::LocaleCatalog;
use crate::platform::desktop::DesktopIntegrator;
use crate::runtime::log_stream::LogRingBuffer;
use crate::runtime::server::FrankenPhpServer;
use crate::runtime::services::ServiceManager;
use crate::ui::shortcuts::ShortcutDispatcher;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

/*
 * Encapsula la lógica de escala de zoom con límites seguros.
 */
#[derive(Debug, Clone, Copy)]
pub struct ZoomController {
    level: f64,
}

impl Default for ZoomController {
    fn default() -> Self {
        Self {
            level: ZOOM_DEFAULT,
        }
    }
}

impl ZoomController {
    pub fn zoom_in(&mut self) -> f64 {
        self.set_clamped(self.level + ZOOM_STEP)
    }

    pub fn zoom_out(&mut self) -> f64 {
        self.set_clamped(self.level - ZOOM_STEP)
    }

    pub fn reset(&mut self) -> f64 {
        self.level = ZOOM_DEFAULT;
        self.level
    }

    fn set_clamped(&mut self, value: f64) -> f64 {
        let rounded = (value * 10.0).round() / 10.0;
        self.level = rounded.clamp(ZOOM_MIN, ZOOM_MAX);
        self.level
    }
}

/*
 * Estado global compartido de la aplicación en Tauri con dependencias inyectadas (DIP).
 */
pub struct AppState {
    pub base_dir: PathBuf,
    pub config: AppConfig,
    pub services: Mutex<ServiceManager>,
    pub server: Mutex<Option<FrankenPhpServer>>,
    pub initial_deep_link: Mutex<Option<String>>,
    pub zoom: Mutex<ZoomController>,
    pub logs: LogRingBuffer,
    pub locale_catalog: Arc<dyn LocaleCatalog>,
    pub desktop: Arc<dyn DesktopIntegrator>,
    pub shortcut_dispatcher: Arc<ShortcutDispatcher>,
}

impl AppState {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        base_dir: PathBuf,
        config: AppConfig,
        services: ServiceManager,
        server: FrankenPhpServer,
        initial_deep_link: Option<String>,
        logs: LogRingBuffer,
        locale_catalog: Arc<dyn LocaleCatalog>,
        desktop: Arc<dyn DesktopIntegrator>,
        shortcut_dispatcher: Arc<ShortcutDispatcher>,
    ) -> Self {
        Self {
            base_dir,
            config,
            services: Mutex::new(services),
            server: Mutex::new(Some(server)),
            initial_deep_link: Mutex::new(initial_deep_link),
            zoom: Mutex::new(ZoomController::default()),
            logs,
            locale_catalog,
            desktop,
            shortcut_dispatcher,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ZoomController;
    use crate::constants::{ZOOM_DEFAULT, ZOOM_MAX, ZOOM_MIN};

    #[test]
    fn zoom_controller_respects_bounds_and_reset() {
        let mut zoom = ZoomController::default();
        assert_eq!(zoom.zoom_in(), 1.1);
        assert_eq!(zoom.zoom_out(), 1.0);

        for _ in 0..50 {
            zoom.zoom_in();
        }
        assert_eq!(zoom.zoom_in(), ZOOM_MAX);

        for _ in 0..50 {
            zoom.zoom_out();
        }
        assert_eq!(zoom.zoom_out(), ZOOM_MIN);

        assert_eq!(zoom.reset(), ZOOM_DEFAULT);
    }
}
