use crate::config::schema::AppConfig;
use crate::config::unified::parse_unified_config;
use crate::constants::{BASE_DIR_MARKER, CONFIG_FILE_NAME, DIR_SRC_TAURI, DIR_WWW};
use std::fs;
use std::path::{Path, PathBuf};

/*
 * Abstracción para cargar la configuración (DIP / OCP).
 */
pub trait ConfigLoader {
    fn load(&self, path: &Path) -> Result<AppConfig, String>;
}

#[derive(Debug, Default, Clone, Copy)]
pub struct JsonFileConfigLoader;

impl ConfigLoader for JsonFileConfigLoader {
    fn load(&self, path: &Path) -> Result<AppConfig, String> {
        let content = fs::read_to_string(path).map_err(|e| {
            crate::i18n::textf("config.read_failed", &[path.display().to_string(), e.to_string()])
        })?;

        parse_unified_config(&content, path.parent()).map_err(|e| {
            crate::i18n::textf("config.parse_failed", &[path.display().to_string(), e.to_string()])
        })
    }
}

pub fn resolve_base_dir() -> Result<PathBuf, String> {
    let exe = std::env::current_exe()
        .map_err(|e| crate::i18n::textf("config.executable_path_failed", &[e.to_string()]))?;

    let parent = exe
        .parent()
        .ok_or_else(|| crate::i18n::text("config.executable_base_missing"))?;

    let exe_base = parent.to_path_buf();
    if exe_base.join(CONFIG_FILE_NAME).exists() {
        return Ok(exe_base);
    }

    /*
     * Fallback para desarrollo:
     * cuando se ejecuta `cargo run` o `target/debug/...`, config.json suele estar
     * en la raíz del workspace y no junto al binario compilado.
     */
    if let Ok(cwd) = std::env::current_dir() {
        let mut candidates: Vec<PathBuf> = vec![cwd.clone(), cwd.join(".."), cwd.join("../..")];

        if let Some(workspace_guess) = cwd.ancestors().find(|p| {
            p.join(CONFIG_FILE_NAME).exists()
                && p.join(DIR_SRC_TAURI).exists()
                && p.join(DIR_WWW).exists()
        }) {
            candidates.push(workspace_guess.to_path_buf());
        }

        for candidate in candidates {
            if candidate.join(CONFIG_FILE_NAME).exists() {
                return Ok(candidate.canonicalize().unwrap_or(candidate));
            }
        }
    }

    Ok(exe_base)
}

pub fn resolve_path(base_dir: &Path, value: &str) -> PathBuf {
    let replaced = replace_base_dir_marker(value, base_dir);
    let path = PathBuf::from(replaced);
    if path.is_absolute() {
        path
    } else {
        base_dir.join(path)
    }
}

pub fn replace_base_dir_marker(value: &str, base_dir: &Path) -> String {
    value.replace(BASE_DIR_MARKER, &base_dir.to_string_lossy())
}

#[cfg(test)]
mod tests {
    use super::{replace_base_dir_marker, resolve_path};
    use std::path::Path;

    #[test]
    fn replaces_base_dir_marker_and_resolves_relative_paths() {
        let base = Path::new("/opt/myapp");
        assert_eq!(
            replace_base_dir_marker("${BASE_DIR}/www/storage/db.sqlite", base),
            "/opt/myapp/www/storage/db.sqlite"
        );
        assert_eq!(
            resolve_path(base, "server/frankenphp"),
            Path::new("/opt/myapp/server/frankenphp")
        );
    }
}
