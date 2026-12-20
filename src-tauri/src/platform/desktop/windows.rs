#[cfg(target_os = "windows")]
use crate::config::AppConfig;
#[cfg(target_os = "windows")]
use std::process::Command;

#[cfg(target_os = "windows")]
pub(super) fn register_windows_scheme(config: &AppConfig, scheme: &str) -> Result<(), String> {
    let exe = std::env::current_exe()
        .map_err(|e| format!("No se pudo resolver el ejecutable actual: {}", e))?;
    let exe_str = exe.to_string_lossy().to_string();
    let base_key = format!("HKCU\\Software\\Classes\\{}", scheme);

    let status = Command::new("reg")
        .args([
            "add",
            &base_key,
            "/ve",
            "/d",
            &format!("URL:{} Protocol", config.app.name),
            "/f",
        ])
        .status()
        .map_err(|e| format!("No se pudo ejecutar reg.exe para registrar el esquema: {}", e))?;
    if !status.success() {
        return Err(crate::i18n::text("protocol.registry_base_failed"));
    }

    let _ = Command::new("reg")
        .args(["add", &base_key, "/v", "URL Protocol", "/d", "", "/f"])
        .status();

    let icon_key = format!("{}\\DefaultIcon", base_key);
    let _ = Command::new("reg")
        .args(["add", &icon_key, "/ve", "/d", &exe_str, "/f"])
        .status();

    let command_key = format!("{}\\shell\\open\\command", base_key);
    let command_value = format!("\"{}\" \"%1\"", exe_str);
    let status = Command::new("reg")
        .args(["add", &command_key, "/ve", "/d", &command_value, "/f"])
        .status()
        .map_err(|e| {
            format!(
                "No se pudo ejecutar reg.exe para registrar el comando del protocolo: {}",
                e
            )
        })?;
    if !status.success() {
        return Err(crate::i18n::text("protocol.registry_command_failed"));
    }

    Ok(())
}
