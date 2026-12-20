use crate::config::schema::ServiceConfig;
use crate::constants::DIR_SERVER;
use crate::runtime::service_cli::ServiceRecipe;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use crate::config::unified::{get_str, value_to_string};

pub(crate) fn parse_services_value(
    value: &Value,
    base_dir: Option<&Path>,
    php_env: &mut BTreeMap<String, String>,
) -> Result<Vec<ServiceConfig>, String> {
    let mut services = Vec::new();
    match value {
        Value::Object(entries) => {
            for (name, entry) in entries {
                let service = hydrate_service_from_map_entry(name, entry, base_dir, php_env)?;
                services.push(service);
            }
        }
        Value::Array(entries) => {
            for entry in entries {
                let mut service: ServiceConfig = serde_json::from_value(entry.clone())
                    .map_err(|error| format!("Elemento inválido en services[]: {}", error))?;
                if let Some(recipe) = base_dir.and_then(|dir| load_recipe_for_service(dir, &service.name)) {
                    let mut hydrated = service_config_from_recipe(&service.name, &recipe);
                    hydrated.enabled = service.enabled;
                    hydrated.required = service.required;
                    if !service.preset.is_empty() { hydrated.preset = service.preset; }
                    if service.health_check_port > 0 {
                        hydrated.health_check_port = service.health_check_port;
                        replace_port_in_args(&mut hydrated.args, recipe.default_port, service.health_check_port);
                    }
                    if !service.binary.is_empty() { hydrated.binary = service.binary; }
                    if !service.args.is_empty() { hydrated.args = service.args; }
                    if !service.working_dir.is_empty() { hydrated.working_dir = service.working_dir; }
                    if service.shutdown_binary.is_some() { hydrated.shutdown_binary = service.shutdown_binary; }
                    if !service.shutdown_args.is_empty() { hydrated.shutdown_args = service.shutdown_args; }
                    if !service.health_check_type.is_empty() { hydrated.health_check_type = service.health_check_type; }
                    if !service.health_check_host.is_empty() { hydrated.health_check_host = service.health_check_host; }
                    if service.startup_timeout_ms > 0 { hydrated.startup_timeout_ms = service.startup_timeout_ms; }
                    if !service.depends_on.is_empty() { hydrated.depends_on = service.depends_on; }
                    if !service.log_file.is_empty() { hydrated.log_file = service.log_file; }
                    if !service.env.is_empty() { hydrated.env.extend(service.env); }
                    service = hydrated;
                }
                services.push(service);
            }
        }
        _ => return Err("services debe ser un objeto o una lista".to_string()),
    }
    Ok(services)
}

fn hydrate_service_from_map_entry(
    name: &str,
    value: &Value,
    base_dir: Option<&Path>,
    php_env: &mut BTreeMap<String, String>,
) -> Result<ServiceConfig, String> {
    let recipe = base_dir.and_then(|dir| load_recipe_for_service(dir, name));
    let mut service = recipe.as_ref()
        .map(|recipe| service_config_from_recipe(name, recipe))
        .unwrap_or_else(|| ServiceConfig { name: name.to_string(), ..ServiceConfig::default() });

    match value {
        Value::Bool(enabled) => service.enabled = *enabled,
        Value::Object(fields) => {
            service.enabled = fields.get("enabled").and_then(Value::as_bool).unwrap_or(true);
            if let Some(value) = get_str(fields, "binary") { service.binary = value; }
            if let Some(value) = get_str(fields, "working_dir") { service.working_dir = value; }
            if let Some(value) = fields.get("required").and_then(Value::as_bool) { service.required = value; }
            if let Some(value) = get_str(fields, "preset") { service.preset = value; }
            if let Some(value) = get_str(fields, "shutdown_binary") { service.shutdown_binary = Some(value); }
            if let Some(value) = get_str(fields, "health_check_type") { service.health_check_type = value; }
            if let Some(value) = fields.get("host").or_else(|| fields.get("health_check_host")).and_then(Value::as_str) {
                service.health_check_host = value.to_string();
            }
            if let Some(value) = fields.get("startup_timeout_ms").and_then(Value::as_u64) { service.startup_timeout_ms = value; }
            if let Some(value) = fields.get("log_file").and_then(Value::as_str) { service.log_file = value.to_string(); }
            if let Some(value) = fields.get("port").or_else(|| fields.get("health_check_port")).and_then(Value::as_u64) {
                let port = u16::try_from(value).map_err(|_| format!("Puerto inválido para el servicio '{}'.", name))?;
                if let Some(recipe) = recipe.as_ref() {
                    replace_port_in_args(&mut service.args, recipe.default_port, port);
                }
                service.health_check_port = port;
            }
            if let Some(value) = fields.get("args").and_then(Value::as_array) {
                service.args = value.iter().filter_map(Value::as_str).map(str::to_owned).collect();
            }
            if let Some(value) = fields.get("shutdown_args").and_then(Value::as_array) {
                service.shutdown_args = value.iter().filter_map(Value::as_str).map(str::to_owned).collect();
            }
            if let Some(value) = fields.get("env").and_then(Value::as_object) {
                for (key, value) in value {
                    if let Some(value) = value_to_string(value) { service.env.insert(key.clone(), value); }
                }
            }
            if let Some(value) = fields.get("depends_on").and_then(Value::as_array) {
                service.depends_on = value.iter().filter_map(Value::as_str).map(str::to_owned).collect();
            }
        }
        _ => return Err(format!("Configuración inválida para el servicio '{}'.", name)),
    }
    let _ = (recipe, php_env);
    Ok(service)
}

fn load_recipe_for_service(base_dir: &Path, name: &str) -> Option<ServiceRecipe> {
    let path = base_dir.join(DIR_SERVER).join(".recipes").join(format!("{}.json", name.to_lowercase()));
    let content = fs::read_to_string(path).ok()?;
    serde_json::from_str(&content).ok()
}

fn service_config_from_recipe(name: &str, recipe: &ServiceRecipe) -> ServiceConfig {
    ServiceConfig {
        name: name.to_lowercase(),
        preset: recipe.preset.clone(),
        enabled: false,
        required: false,
        binary: recipe.binary.clone(),
        args: recipe.args.clone(),
        working_dir: String::new(),
        shutdown_binary: (!recipe.shutdown_binary.is_empty()).then(|| recipe.shutdown_binary.clone()),
        shutdown_args: recipe.shutdown_args.clone(),
        health_check_type: recipe.health_check_type.clone(),
        health_check_host: recipe.health_check_host.clone(),
        health_check_port: recipe.default_port,
        startup_timeout_ms: recipe.startup_timeout_ms,
        depends_on: Vec::new(),
        log_file: format!("${{BASE_DIR}}/logs/{}.log", name.to_lowercase()),
        env: BTreeMap::new(),
    }
}

fn replace_port_in_args(args: &mut [String], old_port: u16, new_port: u16) {
    for arg in args {
        *arg = arg.replace(&format!("={}", old_port), &format!("={}", new_port))
            .replace(&format!(":{}", old_port), &format!(":{}", new_port));
    }
}
