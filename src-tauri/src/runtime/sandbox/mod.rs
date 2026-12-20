/*
 * API de sandbox preservada y cubierta por pruebas unitarias; en producción
 * actualmente se consume principalmente `WorkspaceSandbox::new` y `mask_host_paths`.
 */
#![allow(dead_code)]

mod completion;
mod security;

use crate::constants::DIR_WWW;
use crate::runtime::service_cli::ServiceCliEngine;
use security::{detect_escape_attempt, resolve_within_sandbox};
use std::fs;
use std::path::{Path, PathBuf};

/*
 * Resultado de evaluar un comando contra el sandbox del espacio de trabajo (SRP).
 */
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SandboxAction {
    ClearScreen,
    BuiltinOutput { text: String, is_error: bool },
    ExecuteInShell { cwd: PathBuf, command: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompletionResult {
    None,
    Completed(String),
    Multiple {
        updated_input: String,
        candidates: Vec<String>,
    },
}

/*
 * Navegación, builtins nativos y enmascarado de rutas dentro de BASE_DIR (SRP).
 */
#[derive(Debug, Clone)]
pub struct WorkspaceSandbox {
    pub(super) root: PathBuf,
    pub(super) cwd: PathBuf,
}

impl WorkspaceSandbox {
    pub fn new(base_dir: &Path) -> Self {
        let root = base_dir
            .canonicalize()
            .unwrap_or_else(|_| base_dir.to_path_buf());
        let www = root.join(DIR_WWW);
        let cwd = if www.is_dir() { www } else { root.clone() };
        Self { root, cwd }
    }

    pub fn virtual_cwd(&self) -> String {
        match self.cwd.strip_prefix(&self.root) {
            Ok(rel) if rel.as_os_str().is_empty() => "/".to_string(),
            Ok(rel) => format!("/{}", rel.to_string_lossy().replace('\\', "/")),
            Err(_) => "/".to_string(),
        }
    }

    pub fn prompt(&self, app_slug: &str) -> String {
        format!("{}:{} $ ", app_slug, self.virtual_cwd())
    }

    pub fn mask_host_paths(&self, text: &str) -> String {
        let root_str = self.root.to_string_lossy();
        let mut out = text.replace(&format!("{}/", root_str), "/");
        out = out.replace(root_str.as_ref(), "/");
        out
    }

    pub fn evaluate(&mut self, raw_command: &str) -> SandboxAction {
        let trimmed = raw_command.trim();
        if trimmed.is_empty() {
            return SandboxAction::BuiltinOutput {
                text: String::new(),
                is_error: false,
            };
        }
        if trimmed == "clear" || trimmed == "cls" {
            return SandboxAction::ClearScreen;
        }
        if trimmed == "help" {
            return SandboxAction::BuiltinOutput {
                text: "[INFO] Comandos sandbox: pwd | ls [ruta] | cd <dir> | .. | clear | ./services <list|status|install|remove> | php <args>".to_string(),
                is_error: false,
            };
        }
        if trimmed == "pwd" {
            return SandboxAction::BuiltinOutput {
                text: self.virtual_cwd(),
                is_error: false,
            };
        }
        if trimmed == ".." {
            return self.change_dir("..");
        }
        if trimmed == "cd" {
            self.cwd = self.root.clone();
            return SandboxAction::BuiltinOutput {
                text: String::new(),
                is_error: false,
            };
        }
        if let Some(rest) = trimmed.strip_prefix("cd ") {
            return self.change_dir(rest.trim());
        }
        if trimmed == "ls" || trimmed == "dir" || trimmed.starts_with("ls ") {
            let target = trimmed.strip_prefix("ls").unwrap_or("").trim();
            return self.list_dir(target);
        }
        if trimmed == "services"
            || trimmed.starts_with("services ")
            || trimmed == "./app services"
            || trimmed.starts_with("./app services ")
        {
            let skip_n = if trimmed.starts_with("./app ") { 2 } else { 1 };
            let args: Vec<String> = trimmed
                .split_whitespace()
                .skip(skip_n)
                .map(ToString::to_string)
                .collect();
            return match ServiceCliEngine::execute(&self.root, &args) {
                Ok(text) => SandboxAction::BuiltinOutput {
                    text: self.mask_host_paths(&text),
                    is_error: false,
                },
                Err(err) => SandboxAction::BuiltinOutput {
                    text: self.mask_host_paths(&err),
                    is_error: true,
                },
            };
        }
        if let Some(reason) = detect_escape_attempt(trimmed, &self.root, &self.cwd) {
            return SandboxAction::BuiltinOutput {
                text: format!("[WARN] Sandbox: {}", reason),
                is_error: true,
            };
        }
        SandboxAction::ExecuteInShell {
            cwd: self.cwd.clone(),
            command: trimmed.to_string(),
        }
    }

    pub fn complete(&self, current_input: &str) -> CompletionResult {
        completion::complete_in_sandbox(&self.root, &self.cwd, current_input)
    }

    fn change_dir(&mut self, target: &str) -> SandboxAction {
        match resolve_within_sandbox(&self.root, &self.cwd, target) {
            Ok(resolved) => {
                if !resolved.is_dir() {
                    return SandboxAction::BuiltinOutput {
                        text: format!("[ERROR] No es un directorio: {}", target),
                        is_error: true,
                    };
                }
                self.cwd = resolved;
                SandboxAction::BuiltinOutput {
                    text: String::new(),
                    is_error: false,
                }
            }
            Err(msg) => SandboxAction::BuiltinOutput {
                text: msg,
                is_error: true,
            },
        }
    }

    fn list_dir(&self, raw_args: &str) -> SandboxAction {
        let target = raw_args
            .split_whitespace()
            .find(|t| !t.starts_with('-'))
            .unwrap_or(".");
        let dir = match resolve_within_sandbox(&self.root, &self.cwd, target) {
            Ok(p) => p,
            Err(msg) => {
                return SandboxAction::BuiltinOutput {
                    text: msg,
                    is_error: true,
                };
            }
        };
        let Ok(entries) = fs::read_dir(&dir) else {
            return SandboxAction::BuiltinOutput {
                text: format!("[ERROR] No se pudo listar {}", self.virtual_cwd()),
                is_error: true,
            };
        };
        let mut names: Vec<String> = entries
            .flatten()
            .map(|e| {
                let mut name = e.file_name().to_string_lossy().to_string();
                if e.path().is_dir() {
                    name.push('/');
                }
                name
            })
            .collect();
        names.sort();
        SandboxAction::BuiltinOutput {
            text: names.join("  "),
            is_error: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{CompletionResult, SandboxAction, WorkspaceSandbox};
    use std::fs;

    #[test]
    fn sandbox_masks_paths_blocks_escapes_and_lists_virtual_dirs() {
        let tmp = std::env::temp_dir().join(format!("pdr-sandbox-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(tmp.join("www/app")).unwrap();

        let mut sb = WorkspaceSandbox::new(&tmp);
        assert_eq!(sb.virtual_cwd(), "/www");
        assert_eq!(
            sb.evaluate("pwd"),
            SandboxAction::BuiltinOutput {
                text: "/www".to_string(),
                is_error: false
            }
        );
        match sb.evaluate("ls") {
            SandboxAction::BuiltinOutput { text, is_error } => {
                assert!(!is_error && text.contains("app/"));
            }
            _ => panic!("expected builtin ls output"),
        }

        let _ = sb.evaluate("..");
        assert_eq!(sb.virtual_cwd(), "/");
        assert!(matches!(
            sb.evaluate("cd ../.."),
            SandboxAction::BuiltinOutput { is_error: true, .. }
        ));
        assert!(matches!(
            sb.evaluate("cat /etc/passwd"),
            SandboxAction::BuiltinOutput { is_error: true, .. }
        ));

        let masked = sb.mask_host_paths(&format!(
            "{}/www/index.php",
            tmp.canonicalize().unwrap().display()
        ));
        assert_eq!(masked, "/www/index.php");
        assert_eq!(
            sb.complete("cd w"),
            CompletionResult::Completed("cd www/".to_string())
        );

        let _ = fs::remove_dir_all(&tmp);
    }
}
