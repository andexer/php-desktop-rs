use crate::config::AppConfig;
use crate::constants::DIR_WWW;
use crate::runtime::terminal::{build_terminal_env, ensure_persistent_shim_dir};
use portable_pty::{native_pty_system, Child, CommandBuilder, MasterPty, PtySize};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;

const SCROLLBACK_LIMIT: usize = 2000;

/*
 * Motor de terminal PTY embebida 100% en Rust puro (portable-pty + vt100).
 * Hereda el shell nativo del sistema operativo:
 * - Windows: CMD (COMSPEC / cmd.exe) sobre ConPTY.
 * - Linux / macOS: shell por defecto del perfil de usuario ($SHELL) sobre PTY Unix.
 */
pub struct EmbeddedPtyTerminal {
    master: Box<dyn MasterPty + Send>,
    writer: Box<dyn Write + Send>,
    child: Box<dyn Child + Send + Sync>,
    parser: Arc<Mutex<vt100::Parser>>,
    exited: Arc<AtomicBool>,
    shell_label: String,
    work_dir: PathBuf,
    rows: u16,
    cols: u16,
}

impl EmbeddedPtyTerminal {
    pub fn spawn(
        base_dir: &Path,
        config: &AppConfig,
        php_ini_dir: Option<&Path>,
        rows: u16,
        cols: u16,
        on_output: Option<Arc<dyn Fn() + Send + Sync>>,
    ) -> Result<Self, String> {
        let safe_rows = rows.max(6);
        let safe_cols = cols.max(20);

        let canonical_base = base_dir
            .canonicalize()
            .unwrap_or_else(|_| base_dir.to_path_buf());
        let www_dir = canonical_base.join(DIR_WWW);
        let work_dir = if www_dir.is_dir() {
            www_dir
        } else {
            canonical_base.clone()
        };

        let shim_dir = ensure_persistent_shim_dir(&canonical_base, config)?;
        let env_map = build_terminal_env(&canonical_base, config, php_ini_dir, &shim_dir);

        let pty_system = native_pty_system();
        let pair = pty_system
            .openpty(PtySize {
                rows: safe_rows,
                cols: safe_cols,
                pixel_width: 0,
                pixel_height: 0,
            })
            .map_err(|e| format!("No se pudo inicializar el PTY nativo: {}", e))?;

        let (shell_cmd, shell_label) = resolve_os_default_shell();
        let mut cmd = CommandBuilder::new(&shell_cmd);
        cmd.cwd(&work_dir);

        #[cfg(not(windows))]
        {
            cmd.arg("-i");
            cmd.env("TERM", "xterm-256color");
            cmd.env("COLORTERM", "truecolor");
        }

        for (k, v) in env_map {
            cmd.env(k, v);
        }

        let child = pair
            .slave
            .spawn_command(cmd)
            .map_err(|e| format!("No se pudo iniciar el shell '{}': {}", shell_cmd, e))?;

        let mut reader = pair
            .master
            .try_clone_reader()
            .map_err(|e| format!("No se pudo clonar lector PTY: {}", e))?;
        let writer = pair
            .master
            .take_writer()
            .map_err(|e| format!("No se pudo obtener escritor PTY: {}", e))?;

        let parser = Arc::new(Mutex::new(vt100::Parser::new(
            safe_rows,
            safe_cols,
            SCROLLBACK_LIMIT,
        )));
        let exited = Arc::new(AtomicBool::new(false));

        let parser_bg = Arc::clone(&parser);
        let exited_bg = Arc::clone(&exited);
        thread::spawn(move || {
            let mut buf = [0u8; 8192];
            loop {
                match reader.read(&mut buf) {
                    Ok(0) => break,
                    Ok(n) => {
                        if let Ok(mut p) = parser_bg.lock() {
                            p.process(&buf[..n]);
                        }
                        if let Some(ref cb) = on_output {
                            cb();
                        }
                    }
                    Err(_) => break,
                }
            }
            exited_bg.store(true, Ordering::Relaxed);
            if let Some(ref cb) = on_output {
                cb();
            }
        });

        Ok(Self {
            master: pair.master,
            writer,
            child,
            parser,
            exited,
            shell_label,
            work_dir,
            rows: safe_rows,
            cols: safe_cols,
        })
    }

    pub fn write_bytes(&mut self, data: &[u8]) {
        if self.exited.load(Ordering::Relaxed) || data.is_empty() {
            return;
        }
        self.reset_scrollback();
        let _ = self.writer.write_all(data);
        let _ = self.writer.flush();
    }

    pub fn resize(&mut self, rows: u16, cols: u16) {
        let safe_rows = rows.max(6);
        let safe_cols = cols.max(20);
        if safe_rows == self.rows && safe_cols == self.cols {
            return;
        }
        self.rows = safe_rows;
        self.cols = safe_cols;
        let _ = self.master.resize(PtySize {
            rows: safe_rows,
            cols: safe_cols,
            pixel_width: 0,
            pixel_height: 0,
        });
        if let Ok(mut p) = self.parser.lock() {
            p.set_size(safe_rows, safe_cols);
        }
    }

    pub fn scroll_lines(&self, delta: isize) {
        if let Ok(mut p) = self.parser.lock() {
            let current = p.screen().scrollback() as isize;
            let next = (current + delta).clamp(0, SCROLLBACK_LIMIT as isize) as usize;
            p.set_scrollback(next);
        }
    }

    pub fn reset_scrollback(&self) {
        if let Ok(mut p) = self.parser.lock() {
            if p.screen().scrollback() != 0 {
                p.set_scrollback(0);
            }
        }
    }

    pub fn clear_screen(&mut self) {
        #[cfg(windows)]
        self.write_bytes(b"cls\r\n");
        #[cfg(not(windows))]
        self.write_bytes(b"\x0c");
    }

    pub fn parser(&self) -> Arc<Mutex<vt100::Parser>> {
        Arc::clone(&self.parser)
    }

    pub fn is_exited(&self) -> bool {
        self.exited.load(Ordering::Relaxed)
    }

    pub fn shell_label(&self) -> &str {
        &self.shell_label
    }

    pub fn work_dir(&self) -> &Path {
        &self.work_dir
    }

    pub fn dimensions(&self) -> (u16, u16) {
        (self.rows, self.cols)
    }
}

impl Drop for EmbeddedPtyTerminal {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/*
 * Resuelve el shell heredado del SO:
 * - Windows: COMSPEC o cmd.exe
 * - Linux/macOS: $SHELL del perfil del usuario o /bin/bash
 */
pub fn resolve_os_default_shell() -> (String, String) {
    #[cfg(windows)]
    {
        let comspec = std::env::var("COMSPEC")
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "cmd.exe".to_string());
        let label = Path::new(&comspec)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("cmd.exe")
            .to_string();
        (comspec, label)
    }

    #[cfg(not(windows))]
    {
        let shell = std::env::var("SHELL")
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty() && Path::new(s).exists())
            .unwrap_or_else(|| {
                if Path::new("/bin/bash").exists() {
                    "/bin/bash".to_string()
                } else {
                    "/bin/sh".to_string()
                }
            });
        let label = Path::new(&shell)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("sh")
            .to_string();
        (shell, label)
    }
}

#[cfg(test)]
mod tests {
    use super::{resolve_os_default_shell, EmbeddedPtyTerminal};
    use crate::config::AppConfig;
    use std::time::{Duration, Instant};

    #[test]
    fn resolves_non_empty_os_default_shell() {
        let (path, label) = resolve_os_default_shell();
        assert!(!path.trim().is_empty());
        assert!(!label.trim().is_empty());
    }

    #[test]
    fn spawns_embedded_os_pty_and_executes_command_inside_vt100_screen() {
        let tmp = std::env::temp_dir();
        let cfg = AppConfig::default();
        let mut term = EmbeddedPtyTerminal::spawn(&tmp, &cfg, None, 24, 80, None)
            .expect("embedded PTY should spawn");

        term.write_bytes(b"echo PDR_PTY_OK_12345\r\n");

        let deadline = Instant::now() + Duration::from_secs(4);
        let mut found = false;
        while Instant::now() < deadline {
            if let Ok(parser) = term.parser().lock() {
                if parser.screen().contents().contains("PDR_PTY_OK_12345") {
                    found = true;
                    break;
                }
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        assert!(found, "PTY output should appear in VT100 screen buffer");
    }
}
