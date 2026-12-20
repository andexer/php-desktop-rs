use super::protocol::{
    IpcEnvelope, ServerRuntimeDto, ServiceRuntimeDto, ToolkitCommand, ToolkitResponse,
    ToolkitSnapshot,
};
use crate::constants::MAIN_WINDOW_LABEL;
use crate::runtime::php_guard::generate_session_token;
use crate::runtime::service_cli::{discover_recipe_names, ServiceCliEngine};
use crate::state::AppState;
use crate::ui::webview_nav::{PlatformWebviewNavigator, WebviewNavigator};
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;
use tauri::{AppHandle, Manager};

/*
 * Servidor IPC local (127.0.0.1:efímero) ejecutado en el proceso principal Tauri (SRP).
 */
pub struct ToolkitIpcServer {
    port: u16,
    token: String,
    stop: Arc<AtomicBool>,
}

impl ToolkitIpcServer {
    pub fn start(app: AppHandle) -> Result<Self, String> {
        let listener = TcpListener::bind("127.0.0.1:0")
            .map_err(|e| crate::i18n::textf("toolkit.ipc_socket_open_failed", &[e.to_string()]))?;
        let port = listener
            .local_addr()
            .map_err(|e| crate::i18n::textf("toolkit.ipc_port_read_failed", &[e.to_string()]))?
            .port();
        let _ = listener.set_nonblocking(true);

        let token = generate_session_token();
        let stop = Arc::new(AtomicBool::new(false));
        let stop_bg = Arc::clone(&stop);
        let token_bg = token.clone();

        thread::spawn(move || {
            while !stop_bg.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((stream, _)) => {
                        let app_c = app.clone();
                        let tok_c = token_bg.clone();
                        thread::spawn(move || handle_client(stream, &app_c, &tok_c));
                    }
                    Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(25));
                    }
                    Err(_) => thread::sleep(Duration::from_millis(50)),
                }
            }
        });

        Ok(Self { port, token, stop })
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    pub fn token(&self) -> &str {
        &self.token
    }

    pub fn shutdown(&self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

impl Drop for ToolkitIpcServer {
    fn drop(&mut self) {
        self.shutdown();
    }
}

fn handle_client(mut stream: TcpStream, app: &AppHandle, expected_token: &str) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(10)));

    let mut line = String::new();
    let mut reader = BufReader::new(match stream.try_clone() {
        Ok(s) => s,
        Err(_) => return,
    });
    if reader.read_line(&mut line).is_err() || line.trim().is_empty() {
        return;
    }

    let response = match serde_json::from_str::<IpcEnvelope>(&line) {
        Ok(env) if env.token == expected_token => dispatch_command(app, env.command),
        Ok(_) => ToolkitResponse::Error {
            message: crate::i18n::text("ipc.token_invalid"),
        },
        Err(e) => ToolkitResponse::Error {
            message: crate::i18n::textf("ipc.malformed_request", &[e.to_string()]),
        },
    };

    if let Ok(json) = serde_json::to_string(&response) {
        let _ = writeln!(stream, "{}", json);
        let _ = stream.flush();
    }
}

fn dispatch_command(app: &AppHandle, cmd: ToolkitCommand) -> ToolkitResponse {
    let Some(state) = app.try_state::<AppState>() else {
        return ToolkitResponse::Error {
            message: crate::i18n::text("app.state_unavailable"),
        };
    };

    let navigator: &dyn WebviewNavigator = &PlatformWebviewNavigator;
    match cmd {
        ToolkitCommand::Snapshot { since_log_id } => build_snapshot(app, &state, since_log_id),
        ToolkitCommand::Navigate { path } => {
            if let Some(win) = app.get_webview_window(MAIN_WINDOW_LABEL) {
                match navigator.navigate_path(&win, &path) {
                    Ok(normalized) => ToolkitResponse::ActionOk {
                        message: crate::i18n::textf("toolkit.navigate_to", &[normalized]),
                    },
                    Err(message) => ToolkitResponse::Error { message },
                }
            } else {
                ToolkitResponse::Error {
                    message: crate::i18n::text("window.main_not_found"),
                }
            }
        }
        ToolkitCommand::NavBack => {
            if let Some(win) = app.get_webview_window(MAIN_WINDOW_LABEL) {
                navigator.go_back(&win);
            }
            ToolkitResponse::ActionOk {
                message: crate::i18n::text("navigation.back"),
            }
        }
        ToolkitCommand::NavForward => {
            if let Some(win) = app.get_webview_window(MAIN_WINDOW_LABEL) {
                navigator.go_forward(&win);
            }
            ToolkitResponse::ActionOk {
                message: crate::i18n::text("toolkit.nav_forward"),
            }
        }
        ToolkitCommand::NavReload => {
            if let Some(win) = app.get_webview_window(MAIN_WINDOW_LABEL) {
                navigator.reload(&win);
            }
            ToolkitResponse::ActionOk {
                message: crate::i18n::text("toolkit.nav_reload"),
            }
        }
        ToolkitCommand::RestartServer => restart_server(&state),
        ToolkitCommand::ClearLogs => {
            state.logs.clear();
            ToolkitResponse::ActionOk {
                message: crate::i18n::text("toolkit.logs_cleared"),
            }
        }
        ToolkitCommand::ServiceCli { args } => match ServiceCliEngine::execute(&state.base_dir, &args) {
            Ok(out) => ToolkitResponse::ActionOk { message: out },
            Err(e) => ToolkitResponse::Error { message: e },
        },
        ToolkitCommand::ServiceInstall { name } => {
            match ServiceCliEngine::install_portable(&state.base_dir, &name) {
                Ok(outcome) => ToolkitResponse::InstallOutcome(outcome.into()),
                Err(e) => ToolkitResponse::Error { message: e },
            }
        }
    }
}

fn build_snapshot(app: &AppHandle, state: &AppState, since_log_id: u64) -> ToolkitResponse {
    let (current_route, current_url) = read_main_window_route(app);
    let server = state
        .server
        .lock()
        .ok()
        .and_then(|mut g| g.as_mut().map(|s| s.status()))
        .map(|st| ServerRuntimeDto {
            running: st.running,
            pid: st.pid,
            url: st.url,
            document_root: st.document_root,
            host: state.config.runtime.server.host.clone(),
            port: state.config.runtime.server.port,
            worker_mode: state.config.runtime.server.worker_mode,
        })
        .unwrap_or_default();

    let services = state
        .services
        .lock()
        .ok()
        .map(|mut g| {
            g.status()
                .into_iter()
                .map(|s| ServiceRuntimeDto {
                    name: s.name,
                    running: s.running,
                    pid: s.pid,
                    host: s.host,
                    port: s.port,
                    message: s.message,
                })
                .collect()
        })
        .unwrap_or_default();

    let (newest_log_id, new_logs) = state.logs.snapshot_since(since_log_id);
    ToolkitResponse::Snapshot(ToolkitSnapshot {
        app_name: state.config.app.name.clone(),
        app_version: state.config.app.version.clone(),
        framework: state.config.runtime.framework.clone(),
        locale: state.config.app.locale.clone(),
        debug: state.config.app.debug,
        current_route,
        current_url,
        server,
        services,
        recipe_names: discover_recipe_names(&state.base_dir),
        newest_log_id,
        new_logs,
    })
}

fn restart_server(state: &AppState) -> ToolkitResponse {
    let cfg = state.config.clone();
    match state.server.lock() {
        Ok(mut guard) => match guard.as_mut() {
            Some(srv) => match srv.restart(&cfg) {
                Ok(()) => ToolkitResponse::ActionOk {
                    message: crate::i18n::textf("toolkit.server_restarted_at", &[srv.url()]),
                },
                Err(e) => ToolkitResponse::Error { message: e },
            },
            None => ToolkitResponse::Error {
                message: crate::i18n::text("server.not_initialized"),
            },
        },
        Err(_) => ToolkitResponse::Error {
            message: crate::i18n::text("app.state_unavailable"),
        },
    }
}

fn read_main_window_route(app: &AppHandle) -> (String, String) {
    if let Some(win) = app.get_webview_window(MAIN_WINDOW_LABEL) {
        if let Ok(url) = win.url() {
            let mut route = url.path().to_string();
            if route.is_empty() {
                route = "/".to_string();
            }
            if let Some(q) = url.query() {
                if !q.is_empty() && !q.contains("__desktop_token=") {
                    route.push('?');
                    route.push_str(q);
                }
            }
            return (route, url.to_string());
        }
    }
    ("/".to_string(), String::new())
}
