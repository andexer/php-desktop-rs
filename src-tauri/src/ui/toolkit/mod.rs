pub mod ipc;
pub mod model;
pub mod native_app;
mod terminal_widget;
mod theme;

use crate::config::AppConfig;
use crate::state::AppState;
use crate::ui::toolkit::ipc::{
    ToolkitIpcServer, ENV_TOOLKIT_BASE_DIR, ENV_TOOLKIT_IPC_PORT, ENV_TOOLKIT_IPC_TOKEN,
    ENV_TOOLKIT_PHP_INI_DIR,
};
use std::path::Path;
use std::process::{Child, Command};
use std::sync::{Mutex, OnceLock};
use tauri::{AppHandle, Manager};

struct ToolkitProcessHandle {
    ipc: ToolkitIpcServer,
    child: Option<Child>,
}

static TOOLKIT_HANDLE: OnceLock<Mutex<Option<ToolkitProcessHandle>>> = OnceLock::new();

fn handle_slot() -> &'static Mutex<Option<ToolkitProcessHandle>> {
    TOOLKIT_HANDLE.get_or_init(|| Mutex::new(None))
}

/*
 * Fachada nativa multiplataforma del Developer Toolkit 100% en Rust puro (eframe/egui + PTY).
 * Funciona de forma idéntica en Linux, Windows y macOS sin HTML, CSS ni JS.
 */
pub struct DevToolkitWindow;

impl DevToolkitWindow {
    pub fn open(app: &AppHandle, _config: &AppConfig, base_dir: &Path) -> Result<(), String> {
        let mut guard = handle_slot()
            .lock()
            .map_err(|_| crate::i18n::text("toolkit.controller_unavailable"))?;

        if let Some(ref mut handle) = *guard {
            if is_child_alive(&mut handle.child) {
                return Ok(());
            }
            let child = spawn_toolkit_child(app, base_dir, handle.ipc.port(), handle.ipc.token())?;
            handle.child = Some(child);
            return Ok(());
        }

        let ipc = ToolkitIpcServer::start(app.clone())?;
        let child = spawn_toolkit_child(app, base_dir, ipc.port(), ipc.token())?;
        *guard = Some(ToolkitProcessHandle {
            ipc,
            child: Some(child),
        });
        Ok(())
    }

    pub fn toggle(app: &AppHandle, config: &AppConfig, base_dir: &Path) -> Result<(), String> {
        let should_open = {
            let mut guard = handle_slot()
                .lock()
                .map_err(|_| crate::i18n::text("toolkit.controller_unavailable"))?;
            if let Some(ref mut handle) = *guard {
                if is_child_alive(&mut handle.child) {
                    if let Some(mut child) = handle.child.take() {
                        let _ = child.kill();
                        let _ = child.wait();
                    }
                    false
                } else {
                    true
                }
            } else {
                true
            }
        };

        if should_open {
            Self::open(app, config, base_dir)?;
        }
        Ok(())
    }

    pub fn close_if_open(_app: &AppHandle) {
        if let Ok(mut guard) = handle_slot().lock() {
            if let Some(mut handle) = guard.take() {
                if let Some(mut child) = handle.child.take() {
                    let _ = child.kill();
                    let _ = child.wait();
                }
                handle.ipc.shutdown();
            }
        }
    }
}

fn is_child_alive(child_opt: &mut Option<Child>) -> bool {
    let Some(child) = child_opt.as_mut() else {
        return false;
    };
    match child.try_wait() {
        Ok(None) => true,
        _ => {
            *child_opt = None;
            false
        }
    }
}

fn spawn_toolkit_child(
    app: &AppHandle,
    base_dir: &Path,
    ipc_port: u16,
    ipc_token: &str,
) -> Result<Child, String> {
    let exe = std::env::current_exe()
        .map_err(|e| crate::i18n::textf("toolkit.executable_path_failed", &[e.to_string()]))?;

    let php_ini_dir = app
        .try_state::<AppState>()
        .and_then(|st| {
            st.server
                .lock()
                .ok()
                .and_then(|g| g.as_ref().and_then(|s| s.runtime_dir()))
        })
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_default();

    let mut cmd = Command::new(exe);
    cmd.arg("toolkit")
        .env(ENV_TOOLKIT_IPC_PORT, ipc_port.to_string())
        .env(ENV_TOOLKIT_IPC_TOKEN, ipc_token)
        .env(ENV_TOOLKIT_BASE_DIR, base_dir.to_string_lossy().to_string())
        .env(ENV_TOOLKIT_PHP_INI_DIR, php_ini_dir);

    cmd.spawn()
        .map_err(|e| crate::i18n::textf("toolkit.window_open_failed", &[e.to_string()]))
}
