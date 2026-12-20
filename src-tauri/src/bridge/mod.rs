use crate::constants::{DIR_SERVER, DIR_WWW};
use crate::error::AppError;
use crate::runtime::log_stream::RuntimeLogEntry;
use crate::runtime::server::ServerStatus;
use crate::runtime::services::ServiceStatus;
use crate::runtime::shell::{ShellCommandResult, ShellExecutor};
use crate::state::AppState;
use crate::ui::window::MainWindowFactory;
use serde::Serialize;
use std::sync::{Mutex, MutexGuard};
use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;

/*
 * Adaptadores delgados de comandos Tauri (SRP: solo traducen IPC <-> servicios de dominio).
 */

fn lock_state<'a, T>(mutex: &'a Mutex<T>, label: &str) -> Result<MutexGuard<'a, T>, String> {
    mutex
        .lock()
        .map_err(|_| AppError::LockPoisoned(label.to_string()).to_string())
}

#[derive(Debug, Serialize)]
pub struct AppPaths {
    pub base_dir: String,
    pub server_dir: String,
    pub www_dir: String,
    pub app_data_dir: String,
}

#[derive(Debug, Serialize)]
pub struct ServicesSnapshot {
    pub server: Option<ServerStatus>,
    pub services: Vec<ServiceStatus>,
}

#[tauri::command]
pub async fn pick_file(app: AppHandle) -> Result<Option<String>, String> {
    let (tx, rx) = std::sync::mpsc::channel();
    app.dialog().file().pick_file(move |file| {
        let _ = tx.send(file.map(|f| f.to_string()));
    });
    rx.recv()
        .map_err(|e| crate::i18n::textf("bridge.file_selection_failed", &[e.to_string()]))
}

#[tauri::command]
pub async fn save_file(
    app: AppHandle,
    suggested_name: Option<String>,
) -> Result<Option<String>, String> {
    let (tx, rx) = std::sync::mpsc::channel();
    let mut dialog = app.dialog().file();
    if let Some(name) = suggested_name {
        if !name.trim().is_empty() {
            dialog = dialog.set_file_name(name);
        }
    }
    dialog.save_file(move |file| {
        let _ = tx.send(file.map(|f| f.to_string()));
    });
    rx.recv()
        .map_err(|e| format!("No se pudo recibir la ruta de guardado: {}", e))
}

#[tauri::command]
pub async fn get_app_paths(app: AppHandle, state: State<'_, AppState>) -> Result<AppPaths, String> {
    let base_dir = state.base_dir.clone();
    let server_dir = base_dir.join(DIR_SERVER);
    let www_dir = base_dir.join(DIR_WWW);
    let app_data_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("No se pudo resolver app_data_dir: {}", e))?;

    Ok(AppPaths {
        base_dir: base_dir.to_string_lossy().to_string(),
        server_dir: server_dir.to_string_lossy().to_string(),
        www_dir: www_dir.to_string_lossy().to_string(),
        app_data_dir: app_data_dir.to_string_lossy().to_string(),
    })
}

#[tauri::command]
pub async fn get_initial_deep_link(state: State<'_, AppState>) -> Result<Option<String>, String> {
    let guard = lock_state(&state.initial_deep_link, "deep_link")?;
    Ok(guard.clone())
}

#[tauri::command]
pub async fn get_services_status(state: State<'_, AppState>) -> Result<ServicesSnapshot, String> {
    let server = {
        let mut guard = lock_state(&state.server, "server")?;
        guard.as_mut().map(|s| s.status())
    };

    let services = {
        let mut guard = lock_state(&state.services, "services")?;
        guard.status()
    };

    Ok(ServicesSnapshot { server, services })
}

#[tauri::command]
pub async fn restart_server(state: State<'_, AppState>) -> Result<ServerStatus, String> {
    let config = state.config.clone();
    let mut guard = lock_state(&state.server, "server")?;

    let server = guard
        .as_mut()
        .ok_or_else(|| crate::i18n::text("server.not_initialized"))?;
    server.restart(&config)?;
    Ok(server.status())
}

#[tauri::command]
pub async fn execute_shortcut_action(
    app: AppHandle,
    state: State<'_, AppState>,
    action: String,
) -> Result<(), String> {
    state.shortcut_dispatcher.dispatch(&action, &app, &state)
}

#[tauri::command]
pub async fn exec_runtime_shell(
    state: State<'_, AppState>,
    command: String,
    cwd_mode: Option<String>,
) -> Result<ShellCommandResult, String> {
    let base_dir = state.base_dir.clone();
    let config = state.config.clone();
    let php_ini_dir = state
        .server
        .lock()
        .ok()
        .and_then(|guard| guard.as_ref().and_then(|srv| srv.runtime_dir()));

    tokio::task::spawn_blocking(move || {
        ShellExecutor::execute(
            &base_dir,
            &config,
            php_ini_dir.as_deref(),
            &command,
            cwd_mode.as_deref(),
        )
    })
    .await
    .map_err(|e| crate::i18n::textf("shell.thread_failed", &[e.to_string()]))?
}

#[tauri::command]
pub async fn get_runtime_logs(state: State<'_, AppState>) -> Result<Vec<RuntimeLogEntry>, String> {
    Ok(state.logs.snapshot())
}

#[tauri::command]
pub async fn clear_runtime_logs(state: State<'_, AppState>) -> Result<(), String> {
    state.logs.clear();
    Ok(())
}

#[tauri::command]
pub async fn open_external_url(
    state: State<'_, AppState>,
    url: String,
) -> Result<(), String> {
    state.desktop.open_external_url(&url)
}

#[tauri::command]
pub async fn open_subwindow(
    app: AppHandle,
    state: State<'_, AppState>,
    url: String,
    title: Option<String>,
    width: Option<u32>,
    height: Option<u32>,
) -> Result<String, String> {
    MainWindowFactory::create_subwindow(
        &app,
        &state.config,
        &state.base_dir,
        &url,
        title.as_deref(),
        width,
        height,
        state.locale_catalog.as_ref(),
    )
}
