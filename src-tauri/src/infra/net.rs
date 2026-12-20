use crate::constants::{TCP_CONNECT_TIMEOUT_MS, TCP_POLL_INTERVAL_MS};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::time::{Duration, Instant};

/*
 * Contrato segregado para verificaciones de disponibilidad de red (ISP / DIP).
 */
pub trait HealthChecker: Send + Sync {
    fn is_ready(&self, host: &str, port: u16) -> bool;

    fn wait_until_ready(
        &self,
        host: &str,
        port: u16,
        timeout: Duration,
        service_name: &str,
        pid: Option<u32>,
    ) -> Result<(), String>;
}

#[derive(Debug, Default, Clone, Copy)]
pub struct TcpHealthChecker;

impl HealthChecker for TcpHealthChecker {
    fn is_ready(&self, host: &str, port: u16) -> bool {
        let addr = format!("{}:{}", host, port);
        match addr.parse::<SocketAddr>() {
            Ok(socket_addr) => {
                TcpStream::connect_timeout(&socket_addr, Duration::from_millis(TCP_CONNECT_TIMEOUT_MS))
                    .is_ok()
            }
            Err(_) => false,
        }
    }

    fn wait_until_ready(
        &self,
        host: &str,
        port: u16,
        timeout: Duration,
        service_name: &str,
        pid: Option<u32>,
    ) -> Result<(), String> {
        let start = Instant::now();
        let addr = format!("{}:{}", host, port);
        let socket_addr = addr.parse::<SocketAddr>().map_err(|e| {
            crate::i18n::textf("network.health_check_address_invalid", &[service_name.to_string(), addr.clone(), e.to_string()])
        })?;

        while start.elapsed() < timeout {
            if TcpStream::connect_timeout(&socket_addr, Duration::from_millis(TCP_CONNECT_TIMEOUT_MS))
                .is_ok()
            {
                return Ok(());
            }
            std::thread::sleep(Duration::from_millis(TCP_POLL_INTERVAL_MS));
        }

        Err(format!(
            "Timeout esperando a que '{}' (pid: {:?}) escuche en {}:{}",
            service_name, pid, host, port
        ))
    }
}

pub fn resolve_port(host: &str, configured_port: u16) -> Result<u16, String> {
    if configured_port != 0 {
        return Ok(configured_port);
    }

    let listener = TcpListener::bind((host, 0))
        .map_err(|e| format!("No se pudo asignar un puerto libre en {}: {}", host, e))?;
    let port = listener
        .local_addr()
        .map_err(|e| format!("No se pudo leer el puerto asignado: {}", e))?
        .port();
    drop(listener);
    Ok(port)
}

#[cfg(test)]
mod tests {
    use super::{resolve_port, HealthChecker, TcpHealthChecker};

    #[test]
    fn allocates_non_zero_ephemeral_port_and_handles_invalid_host_safely() {
        let port = resolve_port("127.0.0.1", 0).expect("should allocate ephemeral port");
        assert!(port > 0);
        assert_eq!(resolve_port("127.0.0.1", 8080).unwrap(), 8080);

        let checker = TcpHealthChecker;
        assert!(!checker.is_ready("invalid-host-without-ip", 9999));
    }
}
