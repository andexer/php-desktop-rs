mod ini;
mod token;

pub use token::generate_session_token;

use crate::config::AppConfig;
use crate::constants::{
    CADDYFILE_NAME, DESKTOP_SESSION_COOKIE_NAME, DESKTOP_TOKEN_QUERY_PARAM, ENV_PHP_DESKTOP_DEBUG,
    ENV_PHP_DESKTOP_TOKEN, PHP_GUARD_FILE_NAME, PHP_INI_FILE_NAME, TEMP_RUNTIME_PREFIX,
};
use crate::infra::temp_dir::resolve_writable_temp_dir;
use crate::runtime::caddy::CaddyfileGenerator;
use ini::build_effective_php_ini;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/*
 * Gestiona el directorio temporal del runtime PHP/FrankenPHP con limpieza RAII:
 * - 99-php-desktop.ini (directivas PHP + auto_prepend_file)
 * - runtime_guard.php (guardián de sesión + escudo contra errores fatales WSOD)
 * - Caddyfile (configuración dinámica de FrankenPHP)
 */
pub struct PhpRuntimeFiles {
    runtime_dir: PathBuf,
}

impl PhpRuntimeFiles {
    pub fn create(
        config: &AppConfig,
        host: &str,
        port: u16,
        document_root: &Path,
        worker_script: Option<&Path>,
    ) -> Result<Self, String> {
        let unique = format!(
            "{}-{}-{}",
            TEMP_RUNTIME_PREFIX,
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        );
        let base_fallback = document_root.parent().unwrap_or(document_root);
        let runtime_dir = resolve_writable_temp_dir(base_fallback).join(unique);
        fs::create_dir_all(&runtime_dir).map_err(|e| {
            format!(
                "No se pudo crear el directorio temporal de runtime PHP '{}': {}",
                runtime_dir.display(),
                e
            )
        })?;

        let guard_path = runtime_dir.join(PHP_GUARD_FILE_NAME);
        fs::write(&guard_path, build_runtime_guard_php()).map_err(|e| {
            crate::i18n::textf(
                "runtime.guard_write_failed",
                &[guard_path.display().to_string(), e.to_string()],
            )
        })?;

        let effective_ini = build_effective_php_ini(config);
        let mut ini_content = String::new();
        ini_content.push_str("auto_prepend_file=");
        ini_content.push_str(&guard_path.to_string_lossy());
        ini_content.push('\n');
        for (key, value) in &effective_ini {
            ini_content.push_str(key);
            ini_content.push('=');
            ini_content.push_str(value);
            ini_content.push('\n');
        }

        let ini_path = runtime_dir.join(PHP_INI_FILE_NAME);
        fs::write(&ini_path, ini_content).map_err(|e| {
            format!(
                "No se pudo escribir el archivo ini temporal '{}': {}",
                ini_path.display(),
                e
            )
        })?;

        let caddyfile_content = CaddyfileGenerator::generate(
            config,
            host,
            port,
            document_root,
            worker_script,
            &runtime_dir,
        );
        let caddyfile_path = runtime_dir.join(CADDYFILE_NAME);
        fs::write(&caddyfile_path, caddyfile_content).map_err(|e| {
            format!(
                "No se pudo escribir el Caddyfile temporal '{}': {}",
                caddyfile_path.display(),
                e
            )
        })?;

        Ok(Self { runtime_dir })
    }

    pub fn dir(&self) -> &Path {
        &self.runtime_dir
    }

    pub fn caddyfile_path(&self) -> PathBuf {
        self.runtime_dir.join(CADDYFILE_NAME)
    }

    pub fn cleanup(&self) {
        let _ = fs::remove_file(self.runtime_dir.join(PHP_INI_FILE_NAME));
        let _ = fs::remove_file(self.runtime_dir.join(PHP_GUARD_FILE_NAME));
        let _ = fs::remove_file(self.runtime_dir.join(CADDYFILE_NAME));
        let _ = fs::remove_dir(&self.runtime_dir);
    }
}

impl Drop for PhpRuntimeFiles {
    fn drop(&mut self) {
        self.cleanup();
    }
}

fn build_runtime_guard_php() -> String {
    format!(
        r#"<?php
/*
 * Guardián de runtime para php-desktop-rs (agnóstico del framework PHP):
 * 1. Protege el servidor local mediante token efímero de sesión (cuando PHP_DESKTOP_TOKEN está activo).
 * 2. Evita pantallas en blanco (WSOD) ante errores fatales no capturados por el framework.
 */
if (PHP_SAPI === 'cli' || PHP_SAPI === 'phpdbg') {{
    return;
}}
register_shutdown_function(static function (): void {{
    $err = error_get_last();
    if ($err === null) {{
        return;
    }}
    $fatalTypes = E_ERROR | E_PARSE | E_CORE_ERROR | E_COMPILE_ERROR | E_USER_ERROR;
    if (($err['type'] & $fatalTypes) === 0) {{
        return;
    }}
    if (headers_sent()) {{
        return;
    }}
    while (ob_get_level() > 0) {{
        @ob_end_clean();
    }}
    http_response_code(500);
    header('Content-Type: text/plain; charset=UTF-8');
    $debugRaw = strtolower(trim((string)(getenv('{env_debug}') ?: 'false')));
    $debug = in_array($debugRaw, ['1', 'true', 'yes', 'on'], true);
    if ($debug) {{
        echo "500 PHP Fatal Error\n" . (string)$err['message'] . "\nFile: " . (string)$err['file'] . ':' . (int)$err['line'] . "\n";
    }} else {{
        echo "500 Internal PHP Error\n";
    }}
}});

$__pdr_token = (string)(getenv('{env_token}') ?: '');
if ($__pdr_token === '') {{
    return;
}}
$__pdr_cookie_name = '{cookie_name}';
$__pdr_req_token = isset($_GET['{query_param}']) ? (string)$_GET['{query_param}'] : '';
$__pdr_cookie = isset($_COOKIE[$__pdr_cookie_name]) ? (string)$_COOKIE[$__pdr_cookie_name] : '';
if ($__pdr_req_token !== '' && hash_equals($__pdr_token, $__pdr_req_token)) {{
    setcookie($__pdr_cookie_name, $__pdr_token, [
        'expires' => 0,
        'path' => '/',
        'secure' => false,
        'httponly' => true,
        'samesite' => 'Strict',
    ]);
    $__pdr_params = $_GET;
    unset($__pdr_params['{query_param}']);
    $__pdr_path = (string)(parse_url($_SERVER['REQUEST_URI'] ?? '/', PHP_URL_PATH) ?: '/');
    $__pdr_query = http_build_query($__pdr_params);
    $__pdr_location = $__pdr_path . ($__pdr_query !== '' ? ('?' . $__pdr_query) : '');
    header('Location: ' . $__pdr_location, true, 302);
    exit;
}}
if ($__pdr_cookie !== '' && hash_equals($__pdr_token, $__pdr_cookie)) {{
    return;
}}
http_response_code(403);
header('Content-Type: text/plain; charset=UTF-8');
exit('403 Forbidden - Solo accesible desde la aplicación de escritorio');
"#,
        env_debug = ENV_PHP_DESKTOP_DEBUG,
        env_token = ENV_PHP_DESKTOP_TOKEN,
        cookie_name = DESKTOP_SESSION_COOKIE_NAME,
        query_param = DESKTOP_TOKEN_QUERY_PARAM,
    )
}
