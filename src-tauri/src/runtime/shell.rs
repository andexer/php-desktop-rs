use crate::config::{resolve_path, AppConfig};
use crate::constants::{
    DIR_WWW, ENV_BASE_DIR, ENV_PHP_INI_SCAN_DIR, TEMP_RUNTIME_PREFIX,
};
use serde::Serialize;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Serialize)]
pub struct ShellCommandResult {
    pub stdout: String,
    pub stderr: String,
    pub exit_code: i32,
    pub shell: String,
    pub cwd: String,
}

/*
 * Ejecutor de comandos en la shell nativa del usuario (bash, zsh, fish en Unix;
 * PowerShell/CMD en Windows) con wrappers temporales para `php` y `services`.
 */
pub struct ShellExecutor;

impl ShellExecutor {
    pub fn execute(
        base_dir: &Path,
        config: &AppConfig,
        php_ini_dir: Option<&Path>,
        raw_command: &str,
        cwd_mode: Option<&str>,
    ) -> Result<ShellCommandResult, String> {
        let cwd = resolve_working_dir(base_dir, raw_command.trim(), cwd_mode);
        Self::execute_internal(base_dir, &cwd, config, php_ini_dir, raw_command)
    }

    fn execute_internal(
        base_dir: &Path,
        cwd: &Path,
        config: &AppConfig,
        php_ini_dir: Option<&Path>,
        raw_command: &str,
    ) -> Result<ShellCommandResult, String> {
        let trimmed = raw_command.trim();
        if trimmed.is_empty() {
            return Ok(ShellCommandResult {
                stdout: String::new(),
                stderr: String::new(),
                exit_code: 0,
                shell: detect_shell_name(),
                cwd: cwd.to_string_lossy().to_string(),
            });
        }

        let shim_dir = create_shim_bin_dir(base_dir, config)?;

        let mut env_map = BTreeMap::new();
        env_map.insert(
            ENV_BASE_DIR.to_string(),
            base_dir.to_string_lossy().to_string(),
        );
        if let Some(ini_dir) = php_ini_dir {
            env_map.insert(
                ENV_PHP_INI_SCAN_DIR.to_string(),
                ini_dir.to_string_lossy().to_string(),
            );
        }

        let existing_path = std::env::var("PATH").unwrap_or_default();
        let path_sep = if cfg!(windows) { ";" } else { ":" };
        let new_path = format!(
            "{}{}{}",
            shim_dir.dir.to_string_lossy(),
            path_sep,
            existing_path
        );
        env_map.insert("PATH".to_string(), new_path);

        let (shell_bin, shell_args) = detect_native_shell(trimmed);
        let shell_name = Path::new(&shell_bin)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or(&shell_bin)
            .to_string();

        let mut cmd = Command::new(&shell_bin);
        cmd.args(&shell_args);
        cmd.current_dir(&cwd);
        cmd.envs(&env_map);

        #[cfg(windows)]
        {
            use crate::constants::WINDOWS_CREATE_NO_WINDOW;
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(WINDOWS_CREATE_NO_WINDOW);
        }

        let output = cmd.output().map_err(|e| {
            format!(
                "No se pudo ejecutar comando con shell '{}': {}",
                shell_bin, e
            )
        })?;

        Ok(ShellCommandResult {
            stdout: String::from_utf8_lossy(&output.stdout).to_string(),
            stderr: String::from_utf8_lossy(&output.stderr).to_string(),
            exit_code: output.status.code().unwrap_or(-1),
            shell: shell_name,
            cwd: cwd.to_string_lossy().to_string(),
        })
    }
}

struct TempShimDir {
    dir: PathBuf,
}

impl Drop for TempShimDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

fn create_shim_bin_dir(base_dir: &Path, config: &AppConfig) -> Result<TempShimDir, String> {
    let unique = format!(
        "{}-bin-{}-{}",
        TEMP_RUNTIME_PREFIX,
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    );
    let dir = std::env::temp_dir().join(unique);
    fs::create_dir_all(&dir)
        .map_err(|e| format!("No se pudo crear directorio bin temporal: {}", e))?;

    let frankenphp_bin = resolve_path(base_dir, &config.runtime.server.binary);
    let current_exe = std::env::current_exe().unwrap_or_else(|_| base_dir.join("app"));

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;

        let php_shim = dir.join("php");
        let php_content = format!(
            "#!/usr/bin/env sh\nexec '{}' php-cli \"$@\"\n",
            frankenphp_bin.to_string_lossy().replace('\'', "'\\''")
        );
        fs::write(&php_shim, php_content)
            .map_err(|e| format!("No se pudo escribir wrapper php: {}", e))?;
        let _ = fs::set_permissions(&php_shim, fs::Permissions::from_mode(0o755));

        let services_shim = dir.join("services");
        let services_content = format!(
            "#!/usr/bin/env sh\nexec '{}' services \"$@\"\n",
            current_exe.to_string_lossy().replace('\'', "'\\''")
        );
        fs::write(&services_shim, services_content)
            .map_err(|e| format!("No se pudo escribir wrapper services: {}", e))?;
        let _ = fs::set_permissions(&services_shim, fs::Permissions::from_mode(0o755));
    }

    #[cfg(windows)]
    {
        let php_shim = dir.join("php.cmd");
        let php_content = format!("@echo off\r\n\"{}\" php-cli %*\r\n", frankenphp_bin.display());
        let _ = fs::write(&php_shim, php_content);

        let services_shim = dir.join("services.cmd");
        let services_content = format!("@echo off\r\n\"{}\" services %*\r\n", current_exe.display());
        let _ = fs::write(&services_shim, services_content);
    }

    Ok(TempShimDir { dir })
}

fn resolve_working_dir(base_dir: &Path, command: &str, cwd_mode: Option<&str>) -> PathBuf {
    if let Some(mode) = cwd_mode {
        if mode.eq_ignore_ascii_case("base") || mode.eq_ignore_ascii_case("root") {
            return base_dir.to_path_buf();
        }
    }

    if command.starts_with("./services") || command.starts_with("services ") || command == "services" {
        return base_dir.to_path_buf();
    }

    let www = base_dir.join(DIR_WWW);
    if www.exists() {
        www
    } else {
        base_dir.to_path_buf()
    }
}

fn detect_shell_name() -> String {
    #[cfg(unix)]
    {
        std::env::var("SHELL")
            .ok()
            .and_then(|s| {
                Path::new(&s)
                    .file_name()
                    .and_then(|n| n.to_str())
                    .map(|n| n.to_string())
            })
            .unwrap_or_else(|| "sh".to_string())
    }
    #[cfg(windows)]
    {
        "powershell".to_string()
    }
}

fn detect_native_shell(command: &str) -> (String, Vec<String>) {
    #[cfg(unix)]
    {
        if let Ok(shell_env) = std::env::var("SHELL") {
            let trimmed = shell_env.trim();
            if !trimmed.is_empty() && Path::new(trimmed).exists() {
                return (trimmed.to_string(), vec!["-c".to_string(), command.to_string()]);
            }
        }
        ("/bin/sh".to_string(), vec!["-c".to_string(), command.to_string()])
    }

    #[cfg(windows)]
    {
        (
            "powershell".to_string(),
            vec![
                "-NoProfile".to_string(),
                "-NonInteractive".to_string(),
                "-Command".to_string(),
                command.to_string(),
            ],
        )
    }
}

#[cfg(test)]
mod tests {
    use super::resolve_working_dir;
    use std::path::Path;

    #[test]
    fn chooses_base_dir_for_services_commands() {
        let base = Path::new("/tmp/php-desktop-test");
        assert_eq!(resolve_working_dir(base, "./services list", None), base);
        assert_eq!(resolve_working_dir(base, "services status", None), base);
        assert_eq!(resolve_working_dir(base, "php -v", Some("base")), base);
    }
}
