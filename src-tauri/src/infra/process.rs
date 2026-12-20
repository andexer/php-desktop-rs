use crate::config::replace_base_dir_marker;
use std::collections::BTreeMap;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

/*
 * Construye comandos en segundo plano sin ventana de consola en Windows
 * y con redirección estándar unificada.
 */
pub fn build_background_command(binary: &Path, base_dir: &Path) -> Command {
    let mut command = Command::new(binary);
    command.current_dir(base_dir);
    command.stdin(Stdio::null());
    command.stdout(Stdio::null());
    command.stderr(Stdio::null());

    #[cfg(windows)]
    {
        use crate::constants::WINDOWS_CREATE_NO_WINDOW;
        use std::os::windows::process::CommandExt;
        command.creation_flags(WINDOWS_CREATE_NO_WINDOW);
    }

    command
}

pub fn resolve_env_map(
    env: &BTreeMap<String, String>,
    base_dir: &Path,
) -> BTreeMap<String, String> {
    env.iter()
        .map(|(k, v)| (k.clone(), replace_base_dir_marker(v, base_dir)))
        .collect()
}

pub fn send_graceful_terminate(child: &mut Child) {
    #[cfg(unix)]
    unsafe {
        let _ = libc::kill(child.id() as i32, libc::SIGTERM);
    }
    #[cfg(not(unix))]
    {
        let _ = child.kill();
    }
}

pub fn wait_exit_or_kill(child: &mut Child, timeout: Duration, poll_interval: Duration) {
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) => {
                if start.elapsed() >= timeout {
                    let _ = child.kill();
                    let _ = child.wait();
                    break;
                }
                std::thread::sleep(poll_interval);
            }
            Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                break;
            }
        }
    }
}
