mod managed;

use crate::config::{replace_base_dir_marker, resolve_path, AppConfig, ServiceConfig};
use crate::constants::{
    DEFAULT_HEALTH_CHECK_TYPE_NONE, LOG_PREFIX, SERVICE_SHUTDOWN_POLL_MS,
    SERVICE_SHUTDOWN_TIMEOUT_MS,
};
use crate::infra::net::{HealthChecker, TcpHealthChecker};
use crate::infra::process::{
    build_background_command, resolve_env_map, send_graceful_terminate, wait_exit_or_kill,
};
use crate::runtime::service_presets::order_services_by_dependencies;
use managed::{try_graceful_shutdown, ManagedService};
use serde::Serialize;
use std::fs::OpenOptions;
use std::path::Path;
use std::process::Stdio;
use std::sync::Arc;
use std::time::Duration;

#[derive(Debug, Clone, Serialize)]
pub struct ServiceStatus {
    pub name: String,
    pub enabled: bool,
    pub running: bool,
    pub pid: Option<u32>,
    pub port: u16,
    pub host: String,
    pub message: String,
}

/*
 * Orquesta el ciclo de vida de servicios auxiliares con HealthChecker inyectado (DIP / SRP).
 */
pub struct ServiceManager {
    services: Vec<ManagedService>,
    health_checker: Arc<dyn HealthChecker>,
}

impl Default for ServiceManager {
    fn default() -> Self {
        Self::with_health_checker(Arc::new(TcpHealthChecker))
    }
}

impl ServiceManager {
    pub fn with_health_checker(health_checker: Arc<dyn HealthChecker>) -> Self {
        Self {
            services: Vec::new(),
            health_checker,
        }
    }

    pub fn start_enabled_services(
        &mut self,
        base_dir: &Path,
        config: &AppConfig,
    ) -> Result<(), String> {
        let ordered = order_services_by_dependencies(&config.runtime.services)?;
        for service in &ordered {
            self.start_service(base_dir, service)?;
        }
        Ok(())
    }

    fn start_service(&mut self, base_dir: &Path, service: &ServiceConfig) -> Result<(), String> {
        if service.binary.trim().is_empty() {
            let msg = format!(
                "El servicio '{}' no tiene 'binary' configurado",
                service.name
            );
            if service.required {
                return Err(msg);
            }
            eprintln!("{} WARN: {}. Se omite porque required=false.", LOG_PREFIX, msg);
            return Ok(());
        }

        let binary_path = resolve_path(base_dir, &service.binary);
        if !binary_path.exists() {
            let msg = crate::i18n::textf(
                "service.binary_not_found",
                &[service.name.clone(), binary_path.display().to_string()],
            );
            if service.required {
                return Err(msg);
            }
            eprintln!("{} WARN: {}. Se omite porque required=false.", LOG_PREFIX, msg);
            return Ok(());
        }

        let resolved_args: Vec<String> = service
            .args
            .iter()
            .map(|arg| replace_base_dir_marker(arg, base_dir))
            .collect();

        let work_dir = if service.working_dir.trim().is_empty() {
            base_dir.to_path_buf()
        } else {
            resolve_path(base_dir, &service.working_dir)
        };

        let mut command = build_background_command(&binary_path, &work_dir);
        command.args(&resolved_args);
        command.envs(resolve_env_map(&service.env, base_dir));

        if !service.log_file.trim().is_empty() {
            let log_path = resolve_path(base_dir, &service.log_file);
            if let Some(parent) = log_path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            if let Ok(file) = OpenOptions::new().create(true).append(true).open(&log_path) {
                if let Ok(err_file) = file.try_clone() {
                    command.stdout(Stdio::from(file));
                    command.stderr(Stdio::from(err_file));
                }
            }
        }

        let child = command.spawn().map_err(|e| {
            crate::i18n::textf(
                "service.start_failed",
                &[
                    service.name.clone(),
                    binary_path.display().to_string(),
                    e.to_string(),
                ],
            )
        })?;

        let pid = child.id();
        self.services.push(ManagedService {
            config: service.clone(),
            child: Some(child),
        });

        if requires_tcp_health_check(service) {
            self.health_checker.wait_until_ready(
                &service.health_check_host,
                service.health_check_port,
                Duration::from_millis(service.startup_timeout_ms),
                &service.name,
                Some(pid),
            )?;
        }

        Ok(())
    }

    pub fn status(&mut self) -> Vec<ServiceStatus> {
        let mut statuses = Vec::new();
        for managed in &mut self.services {
            let mut running = false;
            let mut pid = None;
            let mut message = "No iniciado".to_string();
            let mut child_exited = false;

            if let Some(child) = managed.child.as_mut() {
                pid = Some(child.id());
                match child.try_wait() {
                    Ok(Some(exit)) => {
                        running = false;
                        message = crate::i18n::textf("service.process_ended", &[exit.to_string()]);
                        child_exited = true;
                    }
                    Ok(None) => {
                        if !requires_tcp_health_check(&managed.config) {
                            running = true;
                            message = crate::i18n::text("service.worker_running");
                        } else {
                            running = self.health_checker.is_ready(
                                &managed.config.health_check_host,
                                managed.config.health_check_port,
                            );
                            message = if running {
                                crate::i18n::text("service.running")
                            } else {
                                "Proceso activo, puerto no disponible".to_string()
                            };
                        }
                    }
                    Err(e) => {
                        running = false;
                        message = crate::i18n::textf("service.status_check_failed", &[e.to_string()]);
                    }
                }
            } else if managed.config.enabled {
                message = "Habilitado, sin proceso (omitido o no iniciado)".to_string();
            }

            if child_exited {
                managed.child = None;
            }

            statuses.push(ServiceStatus {
                name: managed.config.name.clone(),
                enabled: managed.config.enabled,
                running,
                pid,
                port: managed.config.health_check_port,
                host: managed.config.health_check_host.clone(),
                message,
            });
        }
        statuses
    }

    pub fn shutdown_all(&mut self, base_dir: &Path) {
        /*
         * Se apagan en orden inverso para respetar dependencias entre servicios.
         */
        let mut services = std::mem::take(&mut self.services);
        for managed in services.iter_mut().rev() {
            let did_graceful = try_graceful_shutdown(base_dir, managed);
            if let Some(child) = managed.child.as_mut() {
                if !did_graceful {
                    send_graceful_terminate(child);
                }
                wait_exit_or_kill(
                    child,
                    Duration::from_millis(SERVICE_SHUTDOWN_TIMEOUT_MS),
                    Duration::from_millis(SERVICE_SHUTDOWN_POLL_MS),
                );
            }
            managed.child = None;
        }
    }
}

fn requires_tcp_health_check(service: &ServiceConfig) -> bool {
    !service
        .health_check_type
        .trim()
        .eq_ignore_ascii_case(DEFAULT_HEALTH_CHECK_TYPE_NONE)
        && service.health_check_port != 0
}

#[cfg(all(test, unix))]
mod process_lifecycle_tests;
