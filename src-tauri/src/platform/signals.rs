/*
 * Manejo de señales POSIX para asegurar apagado limpio de procesos hijos.
 */

#[cfg(unix)]
pub fn block_process_signals() {
    unsafe {
        let mut set: libc::sigset_t = std::mem::zeroed();
        libc::sigemptyset(&mut set);
        libc::sigaddset(&mut set, libc::SIGTERM);
        libc::sigaddset(&mut set, libc::SIGINT);
        libc::sigaddset(&mut set, libc::SIGHUP);
        let _ = libc::pthread_sigmask(libc::SIG_BLOCK, &set, std::ptr::null_mut());
    }
}

#[cfg(unix)]
pub fn install_unix_signal_handlers<F>(app: &tauri::AppHandle, on_shutdown: F)
where
    F: Fn(&tauri::AppHandle) + Send + 'static,
{
    let handle = app.clone();
    std::thread::spawn(move || unsafe {
        let mut set: libc::sigset_t = std::mem::zeroed();
        libc::sigemptyset(&mut set);
        libc::sigaddset(&mut set, libc::SIGTERM);
        libc::sigaddset(&mut set, libc::SIGINT);
        libc::sigaddset(&mut set, libc::SIGHUP);

        loop {
            let mut sig: libc::c_int = 0;
            if libc::sigwait(&set, &mut sig) == 0 {
                on_shutdown(&handle);
                handle.exit(0);
                break;
            }
        }
    });
}
