use crate::config::{resolve_path, AppConfig};
use crate::constants::{ENV_BASE_DIR, ENV_PHP_INI_SCAN_DIR, TEMP_RUNTIME_PREFIX};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/*
 * Prepara las variables de entorno mínimas y los shims CLI (`php`, `services`)
 * inyectados dentro de la terminal PTY embebida del Developer Toolkit.
 * No sobreescribe el .env de la aplicación PHP.
 */
pub(crate) fn build_terminal_env(
    base_dir: &Path,
    _config: &AppConfig,
    php_ini_dir: Option<&Path>,
    shim_dir: &Path,
) -> BTreeMap<String, String> {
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
    env_map.insert(
        "PATH".to_string(),
        format!("{}{}{}", shim_dir.to_string_lossy(), path_sep, existing_path),
    );
    env_map
}

pub(crate) fn ensure_persistent_shim_dir(
    base_dir: &Path,
    config: &AppConfig,
) -> Result<PathBuf, String> {
    let dir = std::env::temp_dir().join(format!(
        "{}-cli-{}",
        TEMP_RUNTIME_PREFIX,
        std::process::id()
    ));
    fs::create_dir_all(&dir)
        .map_err(|e| format!("No se pudo crear directorio de shims CLI: {}", e))?;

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
            .map_err(|e| format!("No se pudo escribir shim php: {}", e))?;
        let _ = fs::set_permissions(&php_shim, fs::Permissions::from_mode(0o755));

        let services_shim = dir.join("services");
        let services_content = format!(
            "#!/usr/bin/env sh\nexec '{}' services \"$@\"\n",
            current_exe.to_string_lossy().replace('\'', "'\\''")
        );
        fs::write(&services_shim, services_content)
            .map_err(|e| format!("No se pudo escribir shim services: {}", e))?;
        let _ = fs::set_permissions(&services_shim, fs::Permissions::from_mode(0o755));
    }

    #[cfg(windows)]
    {
        let php_shim = dir.join("php.cmd");
        let _ = fs::write(
            &php_shim,
            format!(
                "@echo off\r\n\"{}\" php-cli %*\r\n",
                frankenphp_bin.display()
            ),
        );
        let services_shim = dir.join("services.cmd");
        let _ = fs::write(
            &services_shim,
            format!("@echo off\r\n\"{}\" services %*\r\n", current_exe.display()),
        );
    }

    Ok(dir)
}
