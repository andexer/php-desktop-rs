use super::protocol::{IpcEnvelope, ToolkitCommand, ToolkitResponse};
use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;
use std::time::Duration;

/*
 * Cliente IPC ligero usado por el proceso nativo Rust del Developer Toolkit (SRP).
 */
#[derive(Debug, Clone)]
pub struct ToolkitIpcClient {
    port: u16,
    token: String,
}

impl ToolkitIpcClient {
    pub fn new(port: u16, token: String) -> Self {
        Self { port, token }
    }

    pub fn send(&self, command: ToolkitCommand) -> Result<ToolkitResponse, String> {
        let addr = format!("127.0.0.1:{}", self.port);
        let parsed = addr
            .parse::<std::net::SocketAddr>()
            .map_err(|e| crate::i18n::textf("ipc.address_invalid", &[e.to_string()]))?;
        let mut stream = TcpStream::connect_timeout(&parsed, Duration::from_millis(800))
            .map_err(|e| crate::i18n::textf("ipc.connection_closed", &[e.to_string()]))?;

        let _ = stream.set_read_timeout(Some(Duration::from_secs(15)));
        let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));

        let env = IpcEnvelope {
            token: self.token.clone(),
            command,
        };
        let payload = serde_json::to_string(&env)
            .map_err(|e| crate::i18n::textf("ipc.serialize_failed", &[e.to_string()]))?;
        writeln!(stream, "{}", payload)
            .map_err(|e| crate::i18n::textf("ipc.send_failed", &[e.to_string()]))?;
        stream
            .flush()
            .map_err(|e| crate::i18n::textf("ipc.flush_failed", &[e.to_string()]))?;

        let mut reader = BufReader::new(stream);
        let mut line = String::new();
        reader
            .read_line(&mut line)
            .map_err(|e| crate::i18n::textf("ipc.read_failed", &[e.to_string()]))?;
        serde_json::from_str::<ToolkitResponse>(&line)
            .map_err(|e| crate::i18n::textf("ipc.response_invalid", &[e.to_string()]))
    }
}
