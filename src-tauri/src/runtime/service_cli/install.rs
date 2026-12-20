use super::*;

pub(super) fn install_portable(base_dir: &Path, name: &str) -> Result<ServiceInstallOutcome, String> {
        let recipes = load_recipes(base_dir);
        let key = name.trim().to_lowercase();
        let recipe = recipes.get(&key).ok_or_else(|| {
            crate::i18n::textf("services_cli.recipe_unknown", &[name.to_string()])
        })?;

        let extract_dir_rel = recipe.resolved_extract_dir(&key);
        let extract_dir_abs = base_dir.join(&extract_dir_rel);
        let download_url = recipe.direct_download_url();

        let svc_dir = base_dir.join(DIR_SERVER).join(&key);
        let bin_dir = svc_dir.join("bin");
        let data_dir = svc_dir.join("data");
        fs::create_dir_all(&bin_dir)
            .map_err(|e| crate::i18n::textf("services_cli.create_bin_failed", &[e.to_string()]))?;
        fs::create_dir_all(&data_dir)
            .map_err(|e| crate::i18n::textf("services_cli.create_data_failed", &[e.to_string()]))?;
        fs::create_dir_all(&extract_dir_abs)
            .map_err(|e| crate::i18n::textf("services_cli.create_extract_failed", &[e.to_string()]))?;

        let mut out = Vec::new();
        out.push(crate::i18n::textf(
            "service.install_started",
            &[key.clone(), std::env::consts::OS.to_string(), std::env::consts::ARCH.to_string()],
        ));

        /* Si el usuario descomprimió un tar.gz/zip con subcarpeta raíz, normalizamos automáticamente */
        let mut bin_exists = !recipe.binary.is_empty() && base_dir.join(&recipe.binary).exists();
        if !bin_exists && !recipe.binary.is_empty() {
            if let Some(moved_from) = auto_flatten_extracted_subdir(base_dir, &svc_dir, &recipe.binary) {
                bin_exists = base_dir.join(&recipe.binary).exists();
                out.push(crate::i18n::textf("services_cli.archive_integrated", &[moved_from, key.clone()]));
            }
        }

        if bin_exists {
            out.push(crate::i18n::textf("services_cli.binary_found", &[recipe.binary.clone()]));
        } else {
            out.push(crate::i18n::textf("services_cli.binary_missing_step", &[recipe.binary.clone()]));
            if !download_url.is_empty() {
                out.push(crate::i18n::textf("services_cli.direct_download", &[download_url.clone()]));
            }
            out.push(crate::i18n::textf("services_cli.extract_and_retry", &[extract_dir_rel.clone()]));
        }

        /* Paso 2/3: Inicialización portable de datos si aplica y el binario ya existe */
        if bin_exists && !recipe.init_binary.is_empty() {
            let init_path = base_dir.join(&recipe.init_binary);
            let data_empty = fs::read_dir(&data_dir)
                .map(|mut it| it.next().is_none())
                .unwrap_or(true);
            if init_path.exists() && data_empty {
                let resolved_args: Vec<String> = recipe
                    .init_args
                    .iter()
                    .map(|a| a.replace("${BASE_DIR}", &base_dir.to_string_lossy()))
                    .collect();
                let status = Command::new(&init_path)
                    .args(&resolved_args)
                    .current_dir(base_dir)
                    .output();
                match status {
                    Ok(res) if res.status.success() => {
                        out.push(crate::i18n::textf("services_cli.data_initialized", &[key.clone()]));
                    }
                    Ok(res) => {
                        out.push(crate::i18n::textf(
                            "service.init_failed",
                            &[format!("{:?}", res.status.code()), String::from_utf8_lossy(&res.stderr).trim().to_string()],
                        ));
                    }
                    Err(e) => {
                        out.push(crate::i18n::textf("services_cli.init_exec_failed", &[e.to_string()]));
                    }
                }
            } else if !data_empty {
                out.push(crate::i18n::textf("services_cli.data_already_initialized", &[key.clone()]));
            } else {
                out.push(crate::i18n::textf("services_cli.data_ready", &[key.clone()]));
            }
        } else if bin_exists {
            out.push(crate::i18n::textf("services_cli.data_ready", &[key.clone()]));
        } else {
            out.push(crate::i18n::text("service.waiting_binary"));
        }

        /* Paso 3/3: Registro limpio en config.json (formato unificado conciso). */
        let (cfg_path, mut cfg) = load_config_json(base_dir)?;
        let root_obj = cfg
            .as_object_mut()
            .ok_or_else(|| crate::i18n::text("config.json_invalid"))?;

        let use_legacy = root_obj.contains_key("runtime") && !root_obj.contains_key("services");
        if use_legacy {
            let shutdown_val = if recipe.shutdown_binary.trim().is_empty() {
                Value::Null
            } else {
                Value::String(recipe.shutdown_binary.clone())
            };
            let new_entry = json!({
                "name": key,
                "preset": recipe.preset,
                "enabled": bin_exists,
                "required": false,
                "binary": recipe.binary,
                "args": recipe.args,
                "working_dir": "",
                "shutdown_binary": shutdown_val,
                "shutdown_args": recipe.shutdown_args,
                "health_check_type": recipe.health_check_type,
                "health_check_host": recipe.health_check_host,
                "health_check_port": recipe.default_port,
                "startup_timeout_ms": recipe.startup_timeout_ms,
                "depends_on": [],
                "log_file": format!("${{BASE_DIR}}/logs/{}.log", key),
                "env": {}
            });

            let runtime_obj = root_obj
                .entry("runtime")
                .or_insert_with(|| json!({}))
                .as_object_mut()
                .ok_or_else(|| crate::i18n::text("config.runtime_invalid"))?;
            let services_arr = runtime_obj
                .entry("services")
                .or_insert_with(|| json!([]))
                .as_array_mut()
                .ok_or_else(|| crate::i18n::text("config.runtime_services_invalid"))?;

            if let Some(existing) = services_arr.iter_mut().find(|s| {
                s.get("name")
                    .and_then(Value::as_str)
                    .map(|n| n.eq_ignore_ascii_case(&key))
                    .unwrap_or(false)
            }) {
                *existing = new_entry;
            } else {
                services_arr.push(new_entry);
            }

            if !recipe.php_env.is_empty() {
                let php_env_obj = runtime_obj
                    .entry("php")
                    .or_insert_with(|| json!({}))
                    .as_object_mut()
                    .ok_or_else(|| crate::i18n::text("config.runtime_php_invalid"))?
                    .entry("env")
                    .or_insert_with(|| json!({}))
                    .as_object_mut()
                    .ok_or_else(|| crate::i18n::text("config.runtime_php_env_invalid"))?;
                for (k, v) in &recipe.php_env {
                    php_env_obj.insert(k.clone(), Value::String(v.clone()));
                }
            }
        } else {
            let services_obj = root_obj
                .entry("services")
                .or_insert_with(|| json!({}))
                .as_object_mut()
                .ok_or_else(|| crate::i18n::text("config.services_invalid"))?;
            let entry_val = if recipe.default_port > 0 {
                json!({ "enabled": bin_exists, "port": recipe.default_port })
            } else {
                Value::Bool(bin_exists)
            };
            services_obj.insert(key.clone(), entry_val);

            if !recipe.php_env.is_empty() {
                let php_env_obj = root_obj
                    .entry("php")
                    .or_insert_with(|| json!({}))
                    .as_object_mut()
                    .ok_or_else(|| crate::i18n::text("config.php_invalid"))?
                    .entry("env")
                    .or_insert_with(|| json!({}))
                    .as_object_mut()
                    .ok_or_else(|| crate::i18n::text("config.php_env_invalid"))?;
                for (k, v) in &recipe.php_env {
                    php_env_obj.insert(k.clone(), Value::String(v.clone()));
                }
            }
        }

        save_config_json(&cfg_path, &cfg)?;
        if bin_exists {
            out.push(crate::i18n::textf("services_cli.service_enabled", &[key.clone(), recipe.default_port.to_string()]));
        } else {
            out.push(crate::i18n::textf("services_cli.service_pending", &[key.clone()]));
        }

        Ok(ServiceInstallOutcome {
            service_name: key,
            description: recipe.description.clone(),
            binary_ready: bin_exists,
            extract_dir_rel,
            extract_dir_abs,
            expected_binary_rel: recipe.binary.clone(),
            download_url,
            log_output: out.join("\n"),
        })
    
}
