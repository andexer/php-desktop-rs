mod process;

use crate::config::{resolve_path, AppConfig};
use crate::constants::{SERVER_SHUTDOWN_POLL_MS, SERVER_SHUTDOWN_TIMEOUT_MS};
use crate::infra::net::{resolve_port, HealthChecker};
use crate::infra::process::{send_graceful_terminate, wait_exit_or_kill};
use crate::runtime::log_stream::LogRingBuffer;
use crate::runtime::php_guard::{generate_session_token, PhpRuntimeFiles};
use process::{build_frankenphp_command, spawn_log_reader};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::process::Child;
use std::sync::Arc;
use std::time::Duration;
use tauri::AppHandle;

#[derive(Debug, Clone, Serialize)]
pub struct ServerStatus {
    pub running: bool,
    pub pid: Option<u32>,
    pub host: String,
    pub port: u16,
    pub url: String,
    pub document_root: String,
    pub binary: String,
    pub message: String,
}

/*
 * Gestiona exclusivamente el ciclo de vida del proceso FrankenPHP (SRP).
 */
pub struct FrankenPhpServer {
    child: Option<Child>,
    host: String,
    port: u16,
    base_dir: PathBuf,
    document_root: PathBuf,
    binary: PathBuf,
    runtime_files: Option<PhpRuntimeFiles>,
    session_token: Option<String>,
    initial_deep_link: Option<String>,
    health_checker: Arc<dyn HealthChecker>,
    log_buffer: LogRingBuffer,
    app_handle: Option<AppHandle>,
}

impl FrankenPhpServer {
    pub fn start_with_initial_deep_link(
        base_dir: &Path,
        config: &AppConfig,
        initial_deep_link: Option<&str>,
        log_buffer: LogRingBuffer,
        app_handle: Option<AppHandle>,
        health_checker: Arc<dyn HealthChecker>,
    ) -> Result<Self, String> {
        Self::start_with_token(
            base_dir,
            config,
            None,
            initial_deep_link,
            log_buffer,
            app_handle,
            health_checker,
        )
    }

    fn start_with_token(
        base_dir: &Path,
        config: &AppConfig,
        token_override: Option<String>,
        initial_deep_link: Option<&str>,
        log_buffer: LogRingBuffer,
        app_handle: Option<AppHandle>,
        health_checker: Arc<dyn HealthChecker>,
    ) -> Result<Self, String> {
        let host = config.runtime.server.host.clone();
        let port = resolve_port(&host, config.runtime.server.port)?;
        let binary = resolve_path(base_dir, &config.runtime.server.binary);
        if !binary.exists() {
            return Err(crate::i18n::textf(
                "server.binary_not_found",
                &[binary.display().to_string()],
            ));
        }

        let document_root = resolve_path(base_dir, config.runtime.server.document_root.trim());
        if !document_root.exists() {
            return Err(crate::i18n::textf(
                "server.document_root_not_found",
                &[document_root.display().to_string()],
            ));
        }

        let worker_script_path = if config.runtime.server.worker_mode {
            let worker_script = resolve_path(base_dir, config.runtime.server.worker_script.trim());
            if !worker_script.exists() {
                return Err(crate::i18n::textf(
                    "server.worker_script_not_found",
                    &[worker_script.display().to_string()],
                ));
            }
            Some(worker_script)
        } else {
            None
        };

        let session_token = if config.runtime.server.allow_external_browser {
            None
        } else {
            Some(token_override.unwrap_or_else(generate_session_token))
        };

        let runtime_files = PhpRuntimeFiles::create(
            config,
            &host,
            port,
            &document_root,
            worker_script_path.as_deref(),
        )?;

        let mut command = build_frankenphp_command(
            &binary,
            base_dir,
            config,
            &runtime_files,
            session_token.as_deref(),
            initial_deep_link,
        );
        let mut child = command.spawn().map_err(|e| {
            format!("No se pudo iniciar FrankenPHP ({}): {}", binary.display(), e)
        })?;

        let pid = child.id();
        if let Some(stdout) = child.stdout.take() {
            spawn_log_reader(stdout, false, log_buffer.clone(), app_handle.clone());
        }
        if let Some(stderr) = child.stderr.take() {
            spawn_log_reader(stderr, true, log_buffer.clone(), app_handle.clone());
        }

        if let Err(e) = health_checker.wait_until_ready(
            &host,
            port,
            Duration::from_millis(config.runtime.server.startup_timeout_ms),
            "frankenphp",
            Some(pid),
        ) {
            let _ = child.kill();
            let _ = child.wait();
            return Err(e);
        }

        Ok(Self {
            child: Some(child),
            host,
            port,
            base_dir: base_dir.to_path_buf(),
            document_root,
            binary,
            runtime_files: Some(runtime_files),
            session_token,
            initial_deep_link: initial_deep_link.map(ToString::to_string),
            health_checker,
            log_buffer,
            app_handle,
        })
    }

    pub fn stop(&mut self) {
        if let Some(child) = self.child.as_mut() {
            send_graceful_terminate(child);
            wait_exit_or_kill(
                child,
                Duration::from_millis(SERVER_SHUTDOWN_TIMEOUT_MS),
                Duration::from_millis(SERVER_SHUTDOWN_POLL_MS),
            );
        }
        self.child = None;
        self.runtime_files = None;
        self.session_token = None;
    }

    pub fn status(&mut self) -> ServerStatus {
        let mut running = false;
        let mut pid = None;
        let mut message = "No iniciado".to_string();
        let mut child_exited = false;

        if let Some(child) = self.child.as_mut() {
            pid = Some(child.id());
            match child.try_wait() {
                Ok(Some(exit)) => {
                    message = format!("Proceso terminado ({})", exit);
                    child_exited = true;
                }
                Ok(None) => {
                    running = self.health_checker.is_ready(&self.host, self.port);
                    message = if running {
                        crate::i18n::text("service.running")
                    } else {
                        "Proceso activo, puerto no disponible".to_string()
                    };
                }
                Err(e) => {
                    message = format!("No se pudo consultar estado: {}", e);
                }
            }
        }

        if child_exited {
            self.child = None;
            self.runtime_files = None;
            self.session_token = None;
        }

        ServerStatus {
            running,
            pid,
            host: self.host.clone(),
            port: self.port,
            url: self.url(),
            document_root: self.document_root.to_string_lossy().to_string(),
            binary: self.binary.to_string_lossy().to_string(),
            message,
        }
    }

    pub fn url(&self) -> String {
        format!("http://{}:{}", self.host, self.port)
    }

    pub fn session_token(&self) -> Option<&str> {
        self.session_token.as_deref()
    }

    pub fn runtime_dir(&self) -> Option<PathBuf> {
        self.runtime_files.as_ref().map(|f| f.dir().to_path_buf())
    }

    pub fn restart(&mut self, config: &AppConfig) -> Result<(), String> {
        let preferred_port = self.port;
        let existing_token = self.session_token.clone();
        let existing_deep_link = self.initial_deep_link.clone();
        let log_buffer = self.log_buffer.clone();
        let app_handle = self.app_handle.clone();
        let health_checker = Arc::clone(&self.health_checker);
        self.stop();

        let mut cfg = config.clone();
        if cfg.runtime.server.port == 0 {
            cfg.runtime.server.port = preferred_port;
        }

        let mut next = match Self::start_with_token(
            &self.base_dir,
            &cfg,
            existing_token.clone(),
            existing_deep_link.as_deref(),
            log_buffer.clone(),
            app_handle.clone(),
            Arc::clone(&health_checker),
        ) {
            Ok(v) => v,
            Err(_) if config.runtime.server.port == 0 => Self::start_with_token(
                &self.base_dir,
                config,
                existing_token,
                existing_deep_link.as_deref(),
                log_buffer,
                app_handle,
                health_checker,
            )?,
            Err(e) => return Err(e),
        };

        self.child = next.child.take();
        self.host = next.host.clone();
        self.port = next.port;
        self.document_root = next.document_root.clone();
        self.binary = next.binary.clone();
        self.runtime_files = next.runtime_files.take();
        self.session_token = next.session_token.take();
        self.initial_deep_link = next.initial_deep_link.take();
        Ok(())
    }
}

impl Drop for FrankenPhpServer {
    fn drop(&mut self) {
        self.stop();
    }
}
