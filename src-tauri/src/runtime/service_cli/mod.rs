mod config_store;
mod fs_flatten;
mod install;
mod recipe;

pub use recipe::{discover_recipe_names, ServiceInstallOutcome, ServiceRecipe};

use crate::constants::DIR_SERVER;
use crate::infra::net::{HealthChecker, TcpHealthChecker};
use config_store::{
    extract_configured_services, extract_service_status_entries, load_config_json, save_config_json,
};
use fs_flatten::auto_flatten_extracted_subdir;
use recipe::load_recipes;
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/*
 * Motor CLI de servicios 100% Rust puro y 100% portable (SRP / OCP).
 */
pub struct ServiceCliEngine;

impl ServiceCliEngine {
    pub fn execute(base_dir: &Path, args: &[String]) -> Result<String, String> {
        if args.is_empty() || matches!(args[0].as_str(), "-h" | "--help" | "help") {
            return Ok(Self::help_text());
        }

        match args[0].trim().to_lowercase().as_str() {
            "list" => Self::cmd_list(base_dir),
            "status" => Self::cmd_status(base_dir),
            "install" => {
                let name = args
                    .get(1)
                    .ok_or_else(|| crate::i18n::text("services_cli.name_required_install"))?;
                Self::install_portable(base_dir, name).map(|o| o.log_output)
            }
            "remove" => {
                let name = args
                    .get(1)
                    .ok_or_else(|| crate::i18n::text("services_cli.name_required_remove"))?;
                let purge = args.iter().skip(2).any(|a| a == "--purge");
                Self::cmd_remove(base_dir, name, purge)
            }
            other => Err(crate::i18n::textf(
                "services_cli.unknown_command",
                &[other.to_string()],
            )),
        }
    }

    fn help_text() -> String {
        [
            "services_cli.help_title",
            "services_cli.commands",
            "services_cli.help_list",
            "services_cli.help_status",
            "services_cli.help_install",
            "services_cli.help_remove",
        ]
        .into_iter()
        .map(crate::i18n::text)
        .collect::<Vec<_>>()
        .join("\n")
    }

    fn cmd_list(base_dir: &Path) -> Result<String, String> {
        let recipes = load_recipes(base_dir);
        let (_, cfg) = load_config_json(base_dir)?;
        let configured = extract_configured_services(&cfg);

        let mut lines = vec![crate::i18n::textf(
            "services_cli.available",
            &[
                std::env::consts::OS.to_string(),
                std::env::consts::ARCH.to_string(),
            ],
        )];

        for (name, recipe) in &recipes {
            let bin_exists = !recipe.binary.is_empty() && base_dir.join(&recipe.binary).exists();
            let state = match configured.get(name) {
                Some(enabled) if *enabled => crate::i18n::text("services_cli.active"),
                Some(_) => crate::i18n::text("services_cli.pending"),
                None if bin_exists => crate::i18n::text("services_cli.ready"),
                None => crate::i18n::text("services_cli.available_badge"),
            };
            lines.push(format!(
                "  {:<13} {:<12} {}:{:<5}  {}",
                state,
                name,
                crate::i18n::text("services_cli.port"),
                recipe.default_port,
                recipe.description
            ));
        }
        Ok(lines.join("\n"))
    }

    fn cmd_status(base_dir: &Path) -> Result<String, String> {
        Self::cmd_status_with_checker(base_dir, &TcpHealthChecker)
    }

    pub(crate) fn cmd_status_with_checker(
        base_dir: &Path,
        checker: &dyn HealthChecker,
    ) -> Result<String, String> {
        let (_, cfg) = load_config_json(base_dir)?;
        let recipes = load_recipes(base_dir);
        let configured = extract_service_status_entries(&cfg, &recipes);
        if configured.is_empty() {
            return Ok(crate::i18n::text("services_cli.none_configured"));
        }

        let mut lines = vec![crate::i18n::text("services_cli.configured")];

        for (name, enabled, host, port, bin_rel) in configured {
            let bin_expanded = bin_rel.replace("${BASE_DIR}", &base_dir.to_string_lossy());
            let p = PathBuf::from(&bin_expanded);
            let bin_path = if p.is_absolute() { p } else { base_dir.join(p) };
            let bin_ok = !bin_rel.is_empty() && bin_path.exists();
            let listening = port > 0 && checker.is_ready(&host, port);

            let badge = if enabled && listening {
                "[OK]"
            } else if enabled {
                "[WARN]"
            } else {
                "[INFO]"
            };
            let port_txt = if port > 0 {
                let st = if listening {
                    crate::i18n::text("services_cli.active")
                } else {
                    crate::i18n::text("services_cli.stopped")
                };
                format!("{}:{} ({})", host, port, st)
            } else {
                crate::i18n::text("services_cli.no_port")
            };
            let bin_txt = if bin_ok {
                crate::i18n::text("services_cli.binary_ok")
            } else {
                crate::i18n::textf("services_cli.binary_missing", &[bin_rel.clone()])
            };
            lines.push(format!(
                "  {} {:<12} {}={:<5} {:<24} {}",
                badge,
                name,
                crate::i18n::text("services_cli.enabled"),
                enabled,
                port_txt,
                bin_txt
            ));
        }
        Ok(lines.join("\n"))
    }

    pub fn install_portable(base_dir: &Path, name: &str) -> Result<ServiceInstallOutcome, String> {
        install::install_portable(base_dir, name)
    }

    fn cmd_remove(base_dir: &Path, name: &str, purge: bool) -> Result<String, String> {
        let key = name.trim().to_lowercase();
        let (cfg_path, mut cfg) = load_config_json(base_dir)?;
        let mut removed = false;

        if let Some(obj) = cfg.get_mut("services").and_then(Value::as_object_mut) {
            removed |= obj.remove(&key).is_some();
        }
        if let Some(arr) = cfg.get_mut("services").and_then(Value::as_array_mut) {
            removed |= remove_service_from_array(arr, &key);
        }
        if let Some(arr) = cfg
            .get_mut("runtime")
            .and_then(|r| r.get_mut("services"))
            .and_then(Value::as_array_mut)
        {
            removed |= remove_service_from_array(arr, &key);
        }

        save_config_json(&cfg_path, &cfg)?;
        let mut out = vec![if removed {
            crate::i18n::textf("services_cli.removed", &[key.clone()])
        } else {
            crate::i18n::textf("services_cli.not_registered", &[key.clone()])
        }];

        if purge {
            let data_dir = base_dir.join(DIR_SERVER).join(&key).join("data");
            if data_dir.exists() {
                fs::remove_dir_all(&data_dir)
                    .map_err(|e| crate::i18n::textf("services_cli.purge_failed", &[e.to_string()]))?;
                out.push(crate::i18n::textf("services_cli.purged", &[key]));
            }
        }
        Ok(out.join("\n"))
    }
}

fn remove_service_from_array(arr: &mut Vec<Value>, key: &str) -> bool {
    let before = arr.len();
    arr.retain(|s| {
        !s.get("name")
            .and_then(Value::as_str)
            .map(|n| n.eq_ignore_ascii_case(key))
            .unwrap_or(false)
    });
    arr.len() != before
}

#[cfg(test)]
mod tests {
    use super::ServiceCliEngine;
    use std::fs;

    #[test]
    fn lists_and_installs_portable_service_with_direct_download_url() {
        let tmp = std::env::temp_dir().join(format!("pdr-svc-cli-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(tmp.join("server/.recipes")).unwrap();
        fs::write(
            tmp.join("config.json"),
            r#"{"runtime":{"services":[],"php":{"env":{}}}}"#,
        )
        .unwrap();
        fs::write(
            tmp.join("server/.recipes/redis.json"),
            r#"{"name":"redis","preset":"redis","description":"Redis","default_port":6379,"binary":"server/redis/bin/redis-server","extract_dir":"server/redis","downloads":{"linux_x86_64":"https://example.org/redis.tar.gz"}}"#,
        )
        .unwrap();

        let list_out = ServiceCliEngine::execute(&tmp, &["list".to_string()]).unwrap();
        assert!(list_out.contains("redis"));

        let outcome = ServiceCliEngine::install_portable(&tmp, "redis").unwrap();
        assert!(!outcome.binary_ready);
        assert_eq!(outcome.extract_dir_rel, "server/redis");
        assert!(outcome.log_output.contains("[OK] Paso 3/3"));

        let _ = fs::remove_dir_all(&tmp);
    }
}
