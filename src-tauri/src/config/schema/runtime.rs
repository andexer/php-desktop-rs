use crate::constants::{
    DEFAULT_DOCUMENT_ROOT, DEFAULT_ENTRY_POINT, DEFAULT_FRAMEWORK, DEFAULT_HEALTH_CHECK_TYPE_TCP,
    DEFAULT_SERVER_BINARY, DEFAULT_SERVER_HOST, DEFAULT_SERVER_STARTUP_TIMEOUT_MS,
    DEFAULT_SERVICE_NAME, DEFAULT_SERVICE_PRESET, DEFAULT_SERVICE_STARTUP_TIMEOUT_MS,
    DEFAULT_WORKER_SCRIPT,
};
use serde::Deserialize;
use std::collections::BTreeMap;

/*
 * Configuración de runtime: servidor FrankenPHP, PHP INI y servicios auxiliares (SRP).
 */
#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct RuntimeConfig {
    pub framework: String,
    pub server: ServerConfig,
    pub php: PhpConfig,
    pub services: Vec<ServiceConfig>,
}

impl Default for RuntimeConfig {
    fn default() -> Self {
        Self {
            framework: DEFAULT_FRAMEWORK.to_string(),
            server: ServerConfig::default(),
            php: PhpConfig::default(),
            services: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct ServerConfig {
    pub binary: String,
    pub host: String,
    pub port: u16,
    pub document_root: String,
    pub entry_point: String,
    pub index_files: Vec<String>,
    pub error_404_handler: Option<String>,
    pub hide_files: Vec<String>,
    pub worker_mode: bool,
    pub worker_script: String,
    pub startup_timeout_ms: u64,
    pub allow_external_browser: bool,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            binary: DEFAULT_SERVER_BINARY.to_string(),
            host: DEFAULT_SERVER_HOST.to_string(),
            port: 0,
            document_root: DEFAULT_DOCUMENT_ROOT.to_string(),
            entry_point: DEFAULT_ENTRY_POINT.to_string(),
            index_files: Vec::new(),
            error_404_handler: None,
            hide_files: Vec::new(),
            worker_mode: false,
            worker_script: DEFAULT_WORKER_SCRIPT.to_string(),
            startup_timeout_ms: DEFAULT_SERVER_STARTUP_TIMEOUT_MS,
            allow_external_browser: false,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct PhpConfig {
    pub ini: BTreeMap<String, String>,
    pub env: BTreeMap<String, String>,
}

impl Default for PhpConfig {
    fn default() -> Self {
        Self {
            ini: BTreeMap::new(),
            env: BTreeMap::new(),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct ServiceConfig {
    pub name: String,
    pub preset: String,
    pub enabled: bool,
    pub required: bool,
    pub binary: String,
    pub args: Vec<String>,
    pub working_dir: String,
    pub shutdown_binary: Option<String>,
    pub shutdown_args: Vec<String>,
    pub health_check_type: String,
    pub health_check_host: String,
    pub health_check_port: u16,
    pub startup_timeout_ms: u64,
    pub depends_on: Vec<String>,
    pub log_file: String,
    pub env: BTreeMap<String, String>,
}

impl Default for ServiceConfig {
    fn default() -> Self {
        Self {
            name: DEFAULT_SERVICE_NAME.to_string(),
            preset: DEFAULT_SERVICE_PRESET.to_string(),
            enabled: false,
            required: false,
            binary: String::new(),
            args: Vec::new(),
            working_dir: String::new(),
            shutdown_binary: None,
            shutdown_args: Vec::new(),
            health_check_type: DEFAULT_HEALTH_CHECK_TYPE_TCP.to_string(),
            health_check_host: DEFAULT_SERVER_HOST.to_string(),
            health_check_port: 0,
            startup_timeout_ms: DEFAULT_SERVICE_STARTUP_TIMEOUT_MS,
            depends_on: Vec::new(),
            log_file: String::new(),
            env: BTreeMap::new(),
        }
    }
}
