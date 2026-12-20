use crate::config::ServiceConfig;
use crate::constants::{DEFAULT_HEALTH_CHECK_TYPE_NONE, DEFAULT_HEALTH_CHECK_TYPE_TCP};
use std::collections::{HashMap, HashSet};

/*
 * Contrato abierto a extensión (OCP) para presets amigables de servicios auxiliares.
 */
pub trait ServicePreset: Send + Sync {
    fn apply_defaults(&self, service: &ServiceConfig) -> ServiceConfig;
}

struct CustomServicePreset;
struct MariaDbPreset;
struct MySqlPreset;
struct PostgreSqlPreset;
struct RedisPreset;
struct MailpitPreset;
struct QueueWorkerPreset;

impl ServicePreset for CustomServicePreset {
    fn apply_defaults(&self, service: &ServiceConfig) -> ServiceConfig {
        service.clone()
    }
}

impl ServicePreset for MariaDbPreset {
    fn apply_defaults(&self, service: &ServiceConfig) -> ServiceConfig {
        with_tcp_default_port(service, 3306)
    }
}

impl ServicePreset for MySqlPreset {
    fn apply_defaults(&self, service: &ServiceConfig) -> ServiceConfig {
        with_tcp_default_port(service, 3306)
    }
}

impl ServicePreset for PostgreSqlPreset {
    fn apply_defaults(&self, service: &ServiceConfig) -> ServiceConfig {
        with_tcp_default_port(service, 5432)
    }
}

impl ServicePreset for RedisPreset {
    fn apply_defaults(&self, service: &ServiceConfig) -> ServiceConfig {
        with_tcp_default_port(service, 6379)
    }
}

impl ServicePreset for MailpitPreset {
    fn apply_defaults(&self, service: &ServiceConfig) -> ServiceConfig {
        with_tcp_default_port(service, 1025)
    }
}

impl ServicePreset for QueueWorkerPreset {
    fn apply_defaults(&self, service: &ServiceConfig) -> ServiceConfig {
        let mut out = service.clone();
        if out.health_check_port == 0 {
            out.health_check_type = DEFAULT_HEALTH_CHECK_TYPE_NONE.to_string();
        }
        out
    }
}

fn with_tcp_default_port(service: &ServiceConfig, default_port: u16) -> ServiceConfig {
    let mut out = service.clone();
    if out.health_check_type.trim().is_empty() {
        out.health_check_type = DEFAULT_HEALTH_CHECK_TYPE_TCP.to_string();
    }
    if out.health_check_port == 0 {
        out.health_check_port = default_port;
    }
    out
}

pub fn resolve_service_preset(service: &ServiceConfig) -> ServiceConfig {
    let preset: Box<dyn ServicePreset> = match service.preset.trim().to_lowercase().as_str() {
        "mariadb" => Box::new(MariaDbPreset),
        "mysql" => Box::new(MySqlPreset),
        "postgresql" | "postgres" | "pgsql" => Box::new(PostgreSqlPreset),
        "redis" => Box::new(RedisPreset),
        "mailpit" => Box::new(MailpitPreset),
        "queue_worker" | "worker" | "messenger" => Box::new(QueueWorkerPreset),
        _ => Box::new(CustomServicePreset),
    };
    preset.apply_defaults(service)
}

/*
 * Ordena servicios habilitados respetando `depends_on` (ordenamiento topológico).
 */
pub fn order_services_by_dependencies(
    services: &[ServiceConfig],
) -> Result<Vec<ServiceConfig>, String> {
    let enabled: Vec<ServiceConfig> = services
        .iter()
        .filter(|s| s.enabled)
        .map(resolve_service_preset)
        .collect();

    let by_name: HashMap<String, usize> = enabled
        .iter()
        .enumerate()
        .map(|(idx, s)| (s.name.clone(), idx))
        .collect();

    let mut visited = HashSet::new();
    let mut visiting = HashSet::new();
    let mut ordered = Vec::with_capacity(enabled.len());

    fn visit(
        idx: usize,
        enabled: &[ServiceConfig],
        by_name: &HashMap<String, usize>,
        visited: &mut HashSet<usize>,
        visiting: &mut HashSet<usize>,
        ordered: &mut Vec<ServiceConfig>,
    ) -> Result<(), String> {
        if visited.contains(&idx) {
            return Ok(());
        }
        if !visiting.insert(idx) {
            return Err(format!(
                "Dependencia circular detectada en runtime.services cerca de '{}'",
                enabled[idx].name
            ));
        }

        for dep in &enabled[idx].depends_on {
            if let Some(&dep_idx) = by_name.get(dep) {
                visit(dep_idx, enabled, by_name, visited, visiting, ordered)?;
            }
        }

        visiting.remove(&idx);
        visited.insert(idx);
        ordered.push(enabled[idx].clone());
        Ok(())
    }

    for idx in 0..enabled.len() {
        visit(idx, &enabled, &by_name, &mut visited, &mut visiting, &mut ordered)?;
    }

    Ok(ordered)
}

#[cfg(test)]
mod tests {
    use super::{order_services_by_dependencies, resolve_service_preset};
    use crate::config::ServiceConfig;

    #[test]
    fn resolves_presets_and_sorts_dependencies_topologically() {
        let mut worker = ServiceConfig::default();
        worker.name = "queue".to_string();
        worker.preset = "queue_worker".to_string();
        worker.enabled = true;
        worker.depends_on = vec!["redis".to_string()];

        let mut redis = ServiceConfig::default();
        redis.name = "redis".to_string();
        redis.preset = "redis".to_string();
        redis.enabled = true;

        let ordered = order_services_by_dependencies(&[worker, redis]).expect("valid DAG");
        assert_eq!(ordered[0].name, "redis");
        assert_eq!(ordered[0].health_check_port, 6379);
        assert_eq!(ordered[1].name, "queue");
        assert_eq!(ordered[1].health_check_type, "none");

        let resolved_pg = resolve_service_preset(&ServiceConfig {
            preset: "postgresql".to_string(),
            ..ServiceConfig::default()
        });
        assert_eq!(resolved_pg.health_check_port, 5432);
    }
}
