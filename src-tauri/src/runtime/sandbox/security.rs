use std::path::{Component, Path, PathBuf};

/*
 * Validación estricta de rutas y prevención de escapes del sandbox (SRP).
 */
pub(super) fn resolve_within_sandbox(root: &Path, cwd: &Path, target: &str) -> Result<PathBuf, String> {
    let cleaned = target.trim_matches(|c| c == '\'' || c == '"');
    let candidate = if cleaned.is_empty() || cleaned == "." {
        cwd.to_path_buf()
    } else if cleaned == "~" || cleaned == "/" {
        root.to_path_buf()
    } else if let Some(stripped) = cleaned.strip_prefix('/') {
        root.join(stripped)
    } else if let Some(stripped) = cleaned.strip_prefix("~/") {
        root.join(stripped)
    } else {
        cwd.join(cleaned)
    };

    let normalized = normalize_lexical(&candidate);
    if !normalized.starts_with(root) {
        return Err("[WARN] Sandbox: acceso restringido al espacio de trabajo (/).".to_string());
    }

    let resolved = normalized
        .canonicalize()
        .map_err(|_| format!("[ERROR] Ruta no encontrada: {}", cleaned))?;

    if !resolved.starts_with(root) {
        return Err("[WARN] Sandbox: no se permite salir del espacio de trabajo.".to_string());
    }
    Ok(resolved)
}

pub(super) fn detect_escape_attempt(command: &str, root: &Path, cwd: &Path) -> Option<&'static str> {
    let lower = command.to_lowercase();
    if lower.contains("&& cd ") || lower.contains("; cd ") || lower.contains("$(cd ") {
        return Some("encadenamiento de `cd` bloqueado en modo sandbox.");
    }

    for token in command.split_whitespace() {
        let t = token.trim_matches(|c| c == '\'' || c == '"' || c == ';');
        if t.is_empty()
            || t.starts_with('-')
            || t.starts_with("http://")
            || t.starts_with("https://")
        {
            continue;
        }
        if t == "~" || t.starts_with("~/") {
            return Some("usa rutas relativas al espacio de trabajo en lugar de `~`.");
        }
        if t.contains("..") {
            let candidate = normalize_lexical(&cwd.join(t));
            if !candidate.starts_with(root) {
                return Some("ruta relativa fuera del espacio de trabajo bloqueada.");
            }
        }
        if t.starts_with('/') && !Path::new(t).starts_with(root) {
            return Some("acceso a rutas absolutas fuera del sandbox bloqueado.");
        }
    }
    None
}

fn normalize_lexical(path: &Path) -> PathBuf {
    let mut stack = PathBuf::new();
    for comp in path.components() {
        match comp {
            Component::CurDir => {}
            Component::ParentDir => {
                stack.pop();
            }
            other => stack.push(other.as_os_str()),
        }
    }
    stack
}
