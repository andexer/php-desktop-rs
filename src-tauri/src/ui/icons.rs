use crate::config::{resolve_path, AppConfig};
use crate::constants::{LOG_PREFIX, TRAY_ICON_SIZE, WINDOW_ICON_SIZE};
use image::imageops::FilterType;
use std::path::{Path, PathBuf};

/*
 * Carga iconos desde una ruta simple (ej. logo/logo.png o logo/logo.svg)
 * y los escala automáticamente al tamaño requerido para ventana o bandeja.
 */
pub struct IconLoader;

impl IconLoader {
    pub fn load_toolkit_icon(config: &AppConfig, base_dir: &Path) -> Option<eframe::egui::viewport::IconData> {
        let icon_path = resolve_raster_candidate(&resolve_path(base_dir, &config.app.icons.app));
        if !icon_path.exists() {
            eprintln!("{} Icono no encontrado: {}", LOG_PREFIX, icon_path.display());
            return None;
        }

        match image::open(&icon_path) {
            Ok(image) => {
                let rgba = image
                    .resize_exact(WINDOW_ICON_SIZE, WINDOW_ICON_SIZE, FilterType::Lanczos3)
                    .to_rgba8();
                let (width, height) = rgba.dimensions();
                Some(eframe::egui::viewport::IconData {
                    rgba: rgba.into_raw(),
                    width,
                    height,
                })
            }
            Err(error) => {
                eprintln!(
                    "{} No se pudo cargar icono '{}': {}",
                    LOG_PREFIX,
                    icon_path.display(),
                    error
                );
                None
            }
        }
    }

    pub fn load_window_icon(
        config: &AppConfig,
        base_dir: &Path,
    ) -> Option<tauri::image::Image<'static>> {
        let icon_path = resolve_raster_candidate(&resolve_path(base_dir, &config.app.icons.app));
        Self::load_scaled(&icon_path, WINDOW_ICON_SIZE)
    }

    pub fn load_tray_icon(
        config: &AppConfig,
        base_dir: &Path,
    ) -> Option<tauri::image::Image<'static>> {
        let icon_path = resolve_raster_candidate(&resolve_path(base_dir, &config.app.icons.tray));
        Self::load_scaled(&icon_path, TRAY_ICON_SIZE)
    }

    fn load_scaled(path: &Path, target_size: u32) -> Option<tauri::image::Image<'static>> {
        if !path.exists() {
            eprintln!("{} Icono no encontrado: {}", LOG_PREFIX, path.display());
            return None;
        }

        match image::open(path) {
            Ok(img) => {
                let resized = if img.width() != target_size || img.height() != target_size {
                    img.resize_exact(target_size, target_size, FilterType::Lanczos3)
                } else {
                    img
                };
                let rgba = resized.to_rgba8();
                let (width, height) = rgba.dimensions();
                Some(tauri::image::Image::new_owned(
                    rgba.into_raw(),
                    width,
                    height,
                ))
            }
            Err(e) => {
                eprintln!(
                    "{} No se pudo cargar icono '{}': {}",
                    LOG_PREFIX,
                    path.display(),
                    e
                );
                None
            }
        }
    }
}

/*
 * Si config.json apunta a un .svg (ej. logo/logo.svg), busca automáticamente
 * su contraparte rasterizada hermana (.png) para decodificación directa.
 */
fn resolve_raster_candidate(path: &Path) -> PathBuf {
    let is_svg = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("svg"))
        .unwrap_or(false);

    if is_svg {
        let png_sibling = path.with_extension("png");
        if png_sibling.exists() {
            return png_sibling;
        }
    }

    path.to_path_buf()
}
