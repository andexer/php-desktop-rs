#[cfg(target_os = "linux")]
use super::sanitize_id;
#[cfg(target_os = "linux")]
use crate::config::{resolve_path, AppConfig};
#[cfg(target_os = "linux")]
use std::fs;
#[cfg(target_os = "linux")]
use std::path::{Path, PathBuf};
#[cfg(target_os = "linux")]
use std::process::Command;

#[cfg(target_os = "linux")]
pub(super) fn ensure_linux_desktop_entry(
    config: &AppConfig,
    base_dir: &Path,
) -> Result<Option<PathBuf>, String> {
    let app_id = sanitize_id(&config.app.id);
    let applications_dir = resolve_linux_applications_dir()?;
    fs::create_dir_all(&applications_dir).map_err(|e| {
        format!(
            "No se pudo crear el directorio de aplicaciones '{}': {}",
            applications_dir.display(),
            e
        )
    })?;

    let desktop_path = applications_dir.join(format!("{}.desktop", app_id));
    let exec_path = std::env::current_exe()
        .map_err(|e| format!("No se pudo resolver el ejecutable actual: {}", e))?;
    let icon_path = resolve_path(base_dir, &config.app.icons.app);

    let mut desktop = String::new();
    desktop.push_str("[Desktop Entry]\n");
    desktop.push_str("Type=Application\n");
    desktop.push_str("Version=1.0\n");
    desktop.push_str(&format!("Name={}\n", escape_desktop_value(&config.app.name)));
    if !config.app.short_name.trim().is_empty() {
        desktop.push_str(&format!(
            "GenericName={}\n",
            escape_desktop_value(&config.app.short_name)
        ));
    }
    desktop.push_str(&format!(
        "Comment={}\n",
        escape_desktop_value(&config.app.description)
    ));
    desktop.push_str(&format!("Exec={} %u\n", escape_exec_path(&exec_path)));
    desktop.push_str(&format!("TryExec={}\n", escape_exec_path(&exec_path)));
    desktop.push_str(&format!("Icon={}\n", icon_path.to_string_lossy()));
    desktop.push_str("Terminal=false\n");
    desktop.push_str("Categories=Utility;Network;\n");
    desktop.push_str(&format!("StartupWMClass={}\n", app_id));
    desktop.push_str(&format!("X-GNOME-WMClass={}\n", app_id));
    if config.app.protocol.enabled && !config.app.protocol.scheme.trim().is_empty() {
        desktop.push_str(&format!(
            "MimeType=x-scheme-handler/{};\n",
            config.app.protocol.scheme.trim().to_lowercase()
        ));
    }

    fs::write(&desktop_path, desktop).map_err(|e| {
        format!(
            "No se pudo escribir el archivo desktop '{}': {}",
            desktop_path.display(),
            e
        )
    })?;

    if config.app.protocol.enabled && config.app.protocol.register_on_startup {
        let scheme = config.app.protocol.scheme.trim().to_lowercase();
        let desktop_file_name = format!("{}.desktop", app_id);
        let _ = Command::new("xdg-mime")
            .arg("default")
            .arg(&desktop_file_name)
            .arg(format!("x-scheme-handler/{}", scheme))
            .status();
    }

    let _ = Command::new("update-desktop-database")
        .arg(&applications_dir)
        .status();

    Ok(Some(desktop_path))
}

#[cfg(target_os = "linux")]
fn resolve_linux_applications_dir() -> Result<PathBuf, String> {
    if let Ok(xdg_data_home) = std::env::var("XDG_DATA_HOME") {
        if !xdg_data_home.trim().is_empty() {
            return Ok(PathBuf::from(xdg_data_home).join("applications"));
        }
    }
    let home = std::env::var("HOME")
        .map_err(|_| "No se pudo resolver HOME para registrar el .desktop".to_string())?;
    Ok(PathBuf::from(home).join(".local/share/applications"))
}

#[cfg(target_os = "linux")]
fn escape_desktop_value(value: &str) -> String {
    value.replace('\\', "\\\\").replace('\n', " ")
}

#[cfg(target_os = "linux")]
fn escape_exec_path(path: &Path) -> String {
    let raw = path.to_string_lossy().to_string();
    format!("'{}'", raw.replace('\'', "'\\''"))
}
