use super::{requires_tcp_health_check, ManagedService, ServiceConfig, ServiceManager};
use crate::infra::net::HealthChecker;
use std::process::Command;
use std::sync::Arc;
use std::time::Duration;

struct FakeHealthChecker {
    ready: bool,
}

impl HealthChecker for FakeHealthChecker {
    fn is_ready(&self, _host: &str, _port: u16) -> bool {
        self.ready
    }

    fn wait_until_ready(
        &self,
        _host: &str,
        _port: u16,
        _timeout: Duration,
        _service_name: &str,
        _pid: Option<u32>,
    ) -> Result<(), String> {
        if self.ready {
            Ok(())
        } else {
            Err("fake timeout".to_string())
        }
    }
}

#[test]
fn dropping_a_managed_service_terminates_and_reaps_its_child() {
    let child = Command::new("sleep")
        .arg("60")
        .spawn()
        .expect("spawn sleep child");
    let pid = child.id();
    let managed = ManagedService {
        config: ServiceConfig::default(),
        child: Some(child),
    };

    drop(managed);

    let result = unsafe { libc::kill(pid as i32, 0) };
    assert_eq!(result, -1, "child process should be reaped after owner drop");
}

#[test]
fn service_manager_uses_injected_health_checker_and_tcp_policy() {
    let mut cfg = ServiceConfig::default();
    cfg.name = "redis-test".to_string();
    cfg.enabled = true;
    cfg.health_check_type = "tcp".to_string();
    cfg.health_check_port = 6379;
    assert!(requires_tcp_health_check(&cfg));

    let child = Command::new("sleep")
        .arg("10")
        .spawn()
        .expect("spawn sleep child");
    let mut manager =
        ServiceManager::with_health_checker(Arc::new(FakeHealthChecker { ready: true }));
    manager.services.push(ManagedService {
        config: cfg.clone(),
        child: Some(child),
    });
    let statuses = manager.status();
    assert_eq!(statuses.len(), 1);
    assert!(statuses[0].running);

    let mut worker_cfg = cfg;
    worker_cfg.health_check_type = "none".to_string();
    assert!(!requires_tcp_health_check(&worker_cfg));
}
