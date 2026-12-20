use crate::config::AppConfig;
use crate::constants::{
    ENV_PHP_DESKTOP_DEBUG, ENV_PHP_DESKTOP_DEEP_LINK, ENV_PHP_DESKTOP_TOKEN, ENV_PHP_INI_SCAN_DIR,
    RUNTIME_LOG_EVENT,
};
use crate::infra::process::build_background_command;
use crate::infra::temp_dir::resolve_writable_temp_dir;
use crate::runtime::log_stream::{parse_runtime_log_line, LogRingBuffer};
use crate::runtime::php_guard::PhpRuntimeFiles;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Command, Stdio};
use tauri::{AppHandle, Emitter};

/*
 * Construcción del comando FrankenPHP y captura de flujos de logs (SRP).
 * FrankenPHP NO inyecta variables .env de la aplicación PHP.
 */
pub(super) fn build_frankenphp_command(
    binary: &Path,
    base_dir: &Path,
    config: &AppConfig,
    runtime_files: &PhpRuntimeFiles,
    session_token: Option<&str>,
    initial_deep_link: Option<&str>,
) -> Command {
    let mut command = build_background_command(binary, base_dir);
    command.stdout(Stdio::piped());
    command.stderr(Stdio::piped());
    command.args([
        "run",
        "--config",
        &runtime_files.caddyfile_path().to_string_lossy(),
        "--adapter",
        "caddyfile",
    ]);

    if let Some(link) = initial_deep_link {
        if !link.trim().is_empty() {
            command.env(ENV_PHP_DESKTOP_DEEP_LINK, link);
        }
    }
    command.env(
        ENV_PHP_DESKTOP_DEBUG,
        if config.app.debug { "true" } else { "false" },
    );
    if let Some(token) = session_token {
        command.env(ENV_PHP_DESKTOP_TOKEN, token);
    }
    let runtime_version = if config.app.version.trim().is_empty() {
        env!("CARGO_PKG_VERSION")
    } else {
        config.app.version.trim()
    };
    command.env("PHPDESKTOP_VERSION", runtime_version);
    command.env("PHP_DESKTOP_VERSION", runtime_version);
    let temp_dir = resolve_writable_temp_dir(base_dir);
    command.env("TMP", &temp_dir);
    command.env("TEMP", &temp_dir);
    command.env("TMPDIR", &temp_dir);
    command.env(ENV_PHP_INI_SCAN_DIR, runtime_files.dir());
    command
}

pub(super) fn spawn_log_reader<R: std::io::Read + Send + 'static>(
    stream: R,
    is_stderr: bool,
    buffer: LogRingBuffer,
    app_handle: Option<AppHandle>,
) {
    std::thread::spawn(move || {
        let reader = BufReader::new(stream);
        for line in reader.lines().map_while(Result::ok) {
            if let Some(entry) = parse_runtime_log_line(&line, is_stderr) {
                buffer.push(entry.clone());
                if let Some(handle) = &app_handle {
                    let _ = handle.emit(RUNTIME_LOG_EVENT, entry);
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::build_frankenphp_command;
    use crate::config::AppConfig;
    use crate::runtime::php_guard::PhpRuntimeFiles;
    use std::path::Path;

    #[test]
    fn injects_version_and_temp_dir_environment_variables() {
        let mut cfg = AppConfig::default();
        cfg.app.version = "1.2.3".to_string();
        let runtime_files = PhpRuntimeFiles::create(
            &cfg,
            "127.0.0.1",
            8199,
            Path::new("/tmp"),
            None,
        )
        .expect("runtime files");
        let cmd = build_frankenphp_command(
            Path::new("frankenphp"),
            Path::new("/tmp"),
            &cfg,
            &runtime_files,
            Some("tok"),
            None,
        );
        let envs: std::collections::BTreeMap<_, _> = cmd
            .get_envs()
            .filter_map(|(k, v)| Some((k.to_string_lossy().to_string(), v?.to_string_lossy().to_string())))
            .collect();
        assert_eq!(envs.get("PHPDESKTOP_VERSION").map(String::as_str), Some("1.2.3"));
        assert_eq!(envs.get("PHP_DESKTOP_VERSION").map(String::as_str), Some("1.2.3"));
        assert!(envs.contains_key("TMPDIR"));
        assert!(envs.contains_key("TMP"));
        assert!(envs.contains_key("TEMP"));
    }
}
