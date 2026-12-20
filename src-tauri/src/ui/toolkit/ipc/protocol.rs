use crate::runtime::log_stream::RuntimeLogEntry;
use crate::runtime::service_cli::ServiceInstallOutcome;
use serde::{Deserialize, Serialize};

pub const ENV_TOOLKIT_IPC_PORT: &str = "PDR_TOOLKIT_IPC_PORT";
pub const ENV_TOOLKIT_IPC_TOKEN: &str = "PDR_TOOLKIT_IPC_TOKEN";
pub const ENV_TOOLKIT_BASE_DIR: &str = "PDR_TOOLKIT_BASE_DIR";
pub const ENV_TOOLKIT_PHP_INI_DIR: &str = "PDR_TOOLKIT_PHP_INI_DIR";

/*
 * Contratos de mensajes y DTOs serializables del canal IPC local (SRP).
 */
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IpcEnvelope {
    pub token: String,
    pub command: ToolkitCommand,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ToolkitCommand {
    Snapshot { since_log_id: u64 },
    Navigate { path: String },
    NavBack,
    NavForward,
    NavReload,
    RestartServer,
    ClearLogs,
    ServiceCli { args: Vec<String> },
    ServiceInstall { name: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ToolkitResponse {
    Snapshot(ToolkitSnapshot),
    ActionOk { message: String },
    InstallOutcome(ServiceInstallDto),
    Error { message: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceInstallDto {
    pub service_name: String,
    pub description: String,
    pub binary_ready: bool,
    pub extract_dir_rel: String,
    pub extract_dir_abs: String,
    pub expected_binary_rel: String,
    pub download_url: String,
    pub log_output: String,
}

impl From<ServiceInstallOutcome> for ServiceInstallDto {
    fn from(o: ServiceInstallOutcome) -> Self {
        Self {
            service_name: o.service_name,
            description: o.description,
            binary_ready: o.binary_ready,
            extract_dir_rel: o.extract_dir_rel,
            extract_dir_abs: o.extract_dir_abs.to_string_lossy().to_string(),
            expected_binary_rel: o.expected_binary_rel,
            download_url: o.download_url,
            log_output: o.log_output,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ServerRuntimeDto {
    pub running: bool,
    pub pid: Option<u32>,
    pub url: String,
    pub document_root: String,
    pub host: String,
    pub port: u16,
    pub worker_mode: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceRuntimeDto {
    pub name: String,
    pub running: bool,
    pub pid: Option<u32>,
    pub host: String,
    pub port: u16,
    pub message: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ToolkitSnapshot {
    pub app_name: String,
    pub app_version: String,
    pub framework: String,
    pub locale: String,
    pub debug: bool,
    pub current_route: String,
    pub current_url: String,
    pub server: ServerRuntimeDto,
    pub services: Vec<ServiceRuntimeDto>,
    pub recipe_names: Vec<String>,
    pub newest_log_id: u64,
    pub new_logs: Vec<RuntimeLogEntry>,
}
