use crate::constants::DIR_SERVER;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/*
 * Receta declarativa de un servicio portable leída desde server/.recipes (SRP).
 */
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct ServiceRecipe {
    pub name: String,
    pub preset: String,
    pub description: String,
    pub default_port: u16,
    pub binary: String,
    pub init_binary: String,
    pub init_args: Vec<String>,
    pub args: Vec<String>,
    pub shutdown_binary: String,
    pub shutdown_args: Vec<String>,
    pub health_check_type: String,
    pub health_check_host: String,
    pub startup_timeout_ms: u64,
    pub extract_dir: String,
    pub download_hint: String,
    pub downloads: BTreeMap<String, String>,
    pub php_env: BTreeMap<String, String>,
}

impl Default for ServiceRecipe {
    fn default() -> Self {
        Self {
            name: String::new(),
            preset: "custom".to_string(),
            description: String::new(),
            default_port: 0,
            binary: String::new(),
            init_binary: String::new(),
            init_args: Vec::new(),
            args: Vec::new(),
            shutdown_binary: String::new(),
            shutdown_args: Vec::new(),
            health_check_type: "tcp".to_string(),
            health_check_host: "127.0.0.1".to_string(),
            startup_timeout_ms: 10_000,
            extract_dir: String::new(),
            download_hint: String::new(),
            downloads: BTreeMap::new(),
            php_env: BTreeMap::new(),
        }
    }
}

impl ServiceRecipe {
    pub fn direct_download_url(&self) -> String {
        let platform_key = format!("{}_{}", std::env::consts::OS, std::env::consts::ARCH);
        if let Some(url) = self.downloads.get(&platform_key) {
            if let Some(clean) = url.split_whitespace().next() {
                if !clean.is_empty() {
                    return clean.to_string();
                }
            }
        }
        self.download_hint
            .split_whitespace()
            .next()
            .unwrap_or("")
            .to_string()
    }

    pub fn resolved_extract_dir(&self, key: &str) -> String {
        if self.extract_dir.trim().is_empty() {
            format!("{}/{}", DIR_SERVER, key)
        } else {
            self.extract_dir.trim().to_string()
        }
    }
}

/*
 * Resultado estructurado de una instalación portable paso a paso (SRP).
 */
#[derive(Debug, Clone)]
pub struct ServiceInstallOutcome {
    pub service_name: String,
    pub description: String,
    pub binary_ready: bool,
    pub extract_dir_rel: String,
    pub extract_dir_abs: PathBuf,
    pub expected_binary_rel: String,
    pub download_url: String,
    pub log_output: String,
}

pub(super) fn load_recipes(base_dir: &Path) -> BTreeMap<String, ServiceRecipe> {
    let mut map = BTreeMap::new();
    let recipes_dir = base_dir.join(DIR_SERVER).join(".recipes");
    if let Ok(entries) = fs::read_dir(recipes_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) == Some("json") {
                if let Ok(content) = fs::read_to_string(&path) {
                    if let Ok(mut recipe) = serde_json::from_str::<ServiceRecipe>(&content) {
                        if recipe.name.trim().is_empty() {
                            recipe.name = path
                                .file_stem()
                                .and_then(|s| s.to_str())
                                .unwrap_or("service")
                                .to_string();
                        }
                        map.insert(recipe.name.to_lowercase(), recipe);
                    }
                }
            }
        }
    }
    map
}

pub fn discover_recipe_names(base_dir: &Path) -> Vec<String> {
    let dir = base_dir.join(DIR_SERVER).join(".recipes");
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .flatten()
        .filter_map(|e| {
            let p = e.path();
            if p.extension().and_then(|x| x.to_str()) == Some("json") {
                p.file_stem()
                    .and_then(|s| s.to_str())
                    .map(ToString::to_string)
            } else {
                None
            }
        })
        .collect();
    names.sort();
    names
}
