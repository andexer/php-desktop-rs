use crate::config::{replace_base_dir_marker, resolve_path, ServiceConfig};
use crate::constants::{SERVICE_SHUTDOWN_POLL_MS, SERVICE_SHUTDOWN_TIMEOUT_MS};
use crate::infra::process::{
    build_background_command, resolve_env_map, send_graceful_terminate, wait_exit_or_kill,
};
use std::path::Path;
use std::process::Child;
use std::time::Duration;

/*
 * Propietario RAII de un proceso hijo de servicio auxiliar (SRP).
 */
pub(super) struct ManagedService {
    pub(super) config: ServiceConfig,
    pub(super) child: Option<Child>,
}

impl Drop for ManagedService {
    fn drop(&mut self) {
        if let Some(child) = self.child.as_mut() {
            send_graceful_terminate(child);
            wait_exit_or_kill(
                child,
                Duration::from_millis(SERVICE_SHUTDOWN_TIMEOUT_MS),
                Duration::from_millis(SERVICE_SHUTDOWN_POLL_MS),
            );
        }
    }
}

pub(super) fn try_graceful_shutdown(base_dir: &Path, managed: &ManagedService) -> bool {
    let Some(shutdown_binary) = managed.config.shutdown_binary.as_ref() else {
        return false;
    };

    if shutdown_binary.trim().is_empty() {
        return false;
    }

    let binary_path = resolve_path(base_dir, shutdown_binary);
    if !binary_path.exists() {
        return false;
    }

    let args: Vec<String> = managed
        .config
        .shutdown_args
        .iter()
        .map(|arg| replace_base_dir_marker(arg, base_dir))
        .collect();

    let mut command = build_background_command(&binary_path, base_dir);
    command.args(&args);
    command.envs(resolve_env_map(&managed.config.env, base_dir));

    matches!(command.status(), Ok(status) if status.success())
}
