use super::state::DevToolkitApp;
use super::BgEvent;
use crate::config::AppConfig;
use crate::runtime::pty_terminal::EmbeddedPtyTerminal;
use crate::runtime::service_cli::ServiceCliEngine;
use crate::ui::toolkit::ipc::{
    ServiceInstallDto, ToolkitCommand, ToolkitIpcClient, ToolkitResponse,
};
use eframe::egui;
use std::path::Path;
use std::sync::{mpsc, Arc};
use std::thread;
use std::time::Duration;

/*
 * Operaciones asíncronas de fondo del Developer Toolkit: IPC, servicios y PTY (SRP).
 */
impl DevToolkitApp {
    pub(super) fn dispatch_ipc_action(&self, command: ToolkitCommand) {
        let Some(client) = self.ipc.clone() else {
            let _ = self.tx.send(BgEvent::ActionMessage {
                ok: false,
                text: self.labels.message("detached"),
            });
            return;
        };
        let tx = self.tx.clone();
        let ctx = self.ctx.clone();
        thread::spawn(move || {
            match client.send(command) {
                Ok(ToolkitResponse::ActionOk { message }) => {
                    let _ = tx.send(BgEvent::ActionMessage {
                        ok: true,
                        text: message,
                    });
                }
                Ok(ToolkitResponse::Error { message }) => {
                    let _ = tx.send(BgEvent::ActionMessage {
                        ok: false,
                        text: message,
                    });
                }
                Err(e) => {
                    let _ = tx.send(BgEvent::ActionMessage { ok: false, text: e });
                }
                _ => {}
            }
            ctx.request_repaint();
        });
    }

    pub(super) fn run_service_cli(&self, args: Vec<String>) {
        let title = format!("services {}", args.join(" "));
        let tx = self.tx.clone();
        let ctx = self.ctx.clone();
        let ipc = self.ipc.clone();
        let base = self.base_dir.clone();
        let unexpected = self.labels.message("ipc_unexpected");

        thread::spawn(move || {
            let res = if let Some(client) = ipc {
                match client.send(ToolkitCommand::ServiceCli { args }) {
                    Ok(ToolkitResponse::ActionOk { message }) => Ok(message),
                    Ok(ToolkitResponse::Error { message }) => Err(message),
                    Err(e) => Err(e),
                    _ => Err(unexpected),
                }
            } else {
                ServiceCliEngine::execute(&base, &args)
            };

            match res {
                Ok(output) => {
                    let _ = tx.send(BgEvent::ServiceOutput {
                        title,
                        ok: true,
                        output,
                    });
                }
                Err(err) => {
                    let _ = tx.send(BgEvent::ServiceOutput {
                        title,
                        ok: false,
                        output: err,
                    });
                }
            }
            ctx.request_repaint();
        });
    }

    pub(super) fn run_service_install(&self, name: String) {
        let tx = self.tx.clone();
        let ctx = self.ctx.clone();
        let ipc = self.ipc.clone();
        let base = self.base_dir.clone();
        let unexpected = self.labels.message("installer_unexpected");

        thread::spawn(move || {
            let res = if let Some(client) = ipc {
                match client.send(ToolkitCommand::ServiceInstall { name }) {
                    Ok(ToolkitResponse::InstallOutcome(dto)) => Ok(dto),
                    Ok(ToolkitResponse::Error { message }) => Err(message),
                    Err(e) => Err(e),
                    _ => Err(unexpected),
                }
            } else {
                ServiceCliEngine::install_portable(&base, &name).map(ServiceInstallDto::from)
            };
            let _ = tx.send(BgEvent::ServiceInstall(res));
            ctx.request_repaint();
        });
    }
}

pub(super) fn spawn_embedded_terminal(
    base_dir: &Path,
    config: &AppConfig,
    php_ini_dir: Option<&Path>,
    ctx: egui::Context,
) -> (Option<EmbeddedPtyTerminal>, Option<String>) {
    let repaint_cb: Arc<dyn Fn() + Send + Sync> = Arc::new(move || {
        ctx.request_repaint();
    });
    match EmbeddedPtyTerminal::spawn(base_dir, config, php_ini_dir, 24, 96, Some(repaint_cb)) {
        Ok(term) => (Some(term), None),
        Err(err) => (None, Some(err)),
    }
}

pub(super) fn spawn_ipc_poller(
    client: ToolkitIpcClient,
    tx: mpsc::Sender<BgEvent>,
    ctx: egui::Context,
) {
    thread::spawn(move || {
        let mut last_log_id = 0u64;
        let mut consecutive_failures = 0u8;
        loop {
            match client.send(ToolkitCommand::Snapshot {
                since_log_id: last_log_id,
            }) {
                Ok(ToolkitResponse::Snapshot(snap)) => {
                    consecutive_failures = 0;
                    if snap.newest_log_id > last_log_id {
                        last_log_id = snap.newest_log_id;
                    }
                    if tx.send(BgEvent::Snapshot(snap)).is_err() {
                        break;
                    }
                    ctx.request_repaint();
                }
                Ok(_) => {
                    consecutive_failures = 0;
                }
                Err(_) => {
                    consecutive_failures = consecutive_failures.saturating_add(1);
                    if consecutive_failures >= 6 {
                        let _ = tx.send(BgEvent::ParentClosed);
                        ctx.request_repaint();
                        break;
                    }
                }
            }
            thread::sleep(Duration::from_millis(250));
        }
    });
}
