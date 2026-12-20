mod linux;
mod windows;

use crate::config::AppConfig;
use crate::constants::DEFAULT_APP_ID;
use std::path::{Path, PathBuf};
use std::process::Command;

/*
 * Contratos segregados de integración con el sistema operativo (ISP / DIP).
 */
pub trait SchemeRegistrar: Send + Sync {
    fn register_scheme(&self, config: &AppConfig, base_dir: &Path) -> Result<(), String>;
}

pub trait DesktopEntryManager: Send + Sync {
    fn ensure_desktop_entry(
        &self,
        config: &AppConfig,
        base_dir: &Path,
    ) -> Result<Option<PathBuf>, String>;
}

pub trait UrlLauncher: Send + Sync {
    fn open_external_url(&self, url: &str) -> Result<(), String>;
}

pub trait DesktopIntegrator: SchemeRegistrar + DesktopEntryManager + UrlLauncher {}

impl<T: SchemeRegistrar + DesktopEntryManager + UrlLauncher> DesktopIntegrator for T {}

#[derive(Debug, Default, Clone, Copy)]
pub struct SystemDesktopIntegrator;

impl SchemeRegistrar for SystemDesktopIntegrator {
    fn register_scheme(&self, config: &AppConfig, base_dir: &Path) -> Result<(), String> {
        if !config.app.protocol.enabled || !config.app.protocol.register_on_startup {
            return Ok(());
        }

        let scheme = config.app.protocol.scheme.trim();
        if scheme.is_empty() {
            return Err(crate::i18n::text("protocol.scheme_empty"));
        }

        #[cfg(target_os = "linux")]
        {
            let _ = self.ensure_desktop_entry(config, base_dir)?;
        }

        #[cfg(target_os = "windows")]
        {
            windows::register_windows_scheme(config, scheme)?;
        }

        #[cfg(target_os = "macos")]
        {
            let _ = (config, base_dir, scheme);
        }

        Ok(())
    }
}

impl DesktopEntryManager for SystemDesktopIntegrator {
    fn ensure_desktop_entry(
        &self,
        config: &AppConfig,
        base_dir: &Path,
    ) -> Result<Option<PathBuf>, String> {
        #[cfg(not(target_os = "linux"))]
        {
            let _ = (config, base_dir);
            return Ok(None);
        }

        #[cfg(target_os = "linux")]
        {
            linux::ensure_linux_desktop_entry(config, base_dir)
        }
    }
}

impl UrlLauncher for SystemDesktopIntegrator {
    fn open_external_url(&self, url: &str) -> Result<(), String> {
        open_external_url(url)
    }
}

pub fn open_external_url(url: &str) -> Result<(), String> {
    let trimmed = url.trim();
    let lower = trimmed.to_lowercase();
    if !(lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.starts_with("mailto:"))
    {
        return Err("Solo se permiten esquemas http://, https:// o mailto:".to_string());
    }
    open_os_target(trimmed)
}

pub fn open_os_target(target: &str) -> Result<(), String> {
    let trimmed = target.trim();
    if trimmed.is_empty() {
        return Err(crate::i18n::text("protocol.destination_empty"));
    }

    #[cfg(target_os = "linux")]
    let spawn = Command::new("xdg-open").arg(trimmed).spawn();

    #[cfg(target_os = "macos")]
    let spawn = Command::new("open").arg(trimmed).spawn();

    #[cfg(target_os = "windows")]
    let spawn = Command::new("cmd")
        .args(["/C", "start", "", trimmed])
        .spawn();

    spawn
        .map(|_| ())
        .map_err(|e| format!("No se pudo abrir '{}': {}", trimmed, e))
}

pub fn extract_deep_link_from_args<I, S>(args: I, scheme: &str) -> Option<String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let prefix = format!("{}://", scheme.to_lowercase());
    for arg in args {
        let value = arg.as_ref().trim().to_string();
        if value.to_lowercase().starts_with(&prefix) {
            return Some(value);
        }
    }
    None
}

pub(super) fn sanitize_id(value: &str) -> String {
    let mut out = String::new();
    for ch in value.chars() {
        if ch.is_ascii_alphanumeric() || ch == '.' || ch == '-' || ch == '_' {
            out.push(ch);
        } else {
            out.push('-');
        }
    }
    let trimmed = out.trim_matches('-').to_string();
    if trimmed.is_empty() {
        DEFAULT_APP_ID.to_string()
    } else {
        trimmed
    }
}

#[cfg(test)]
mod tests {
    use super::{extract_deep_link_from_args, open_external_url, sanitize_id};

    #[test]
    fn extracts_deep_link_and_sanitizes_app_id() {
        let args = vec!["app", "--flag", "phpdesktop://open/note/1"];
        assert_eq!(
            extract_deep_link_from_args(args, "phpdesktop"),
            Some("phpdesktop://open/note/1".to_string())
        );
        assert_eq!(sanitize_id("com.mi app/1"), "com.mi-app-1");
        assert_eq!(sanitize_id("   "), "com.phpdesktop.app");
    }

    #[test]
    fn open_external_url_rejects_disallowed_schemes() {
        assert!(open_external_url("javascript:alert(1)").is_err());
        assert!(open_external_url("file:///etc/passwd").is_err());
    }
}
