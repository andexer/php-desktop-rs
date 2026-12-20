use std::fs::{self, OpenOptions};
use std::path::{Path, PathBuf};

/*
 * Resuelve un directorio temporal escribible para FrankenPHP/PHP (SRP).
 * Si el directorio temporal del SO no existe o no permite escritura,
 * hace fallback seguro a `base_dir/.runtime-tmp`.
 */
pub fn resolve_writable_temp_dir(base_dir: &Path) -> PathBuf {
    let os_tmp = std::env::temp_dir();
    if is_dir_writable(&os_tmp) {
        return os_tmp;
    }

    let fallback = base_dir.join(".runtime-tmp");
    let _ = fs::create_dir_all(&fallback);
    if is_dir_writable(&fallback) {
        return fallback;
    }

    os_tmp
}

fn is_dir_writable(dir: &Path) -> bool {
    if !dir.is_dir() {
        return false;
    }
    let probe = dir.join(format!(".pdr-write-probe-{}", std::process::id()));
    let created = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(&probe)
        .is_ok();
    if created {
        let _ = fs::remove_file(&probe);
    }
    created
}

#[cfg(test)]
mod tests {
    use super::resolve_writable_temp_dir;
    use std::path::Path;

    #[test]
    fn returns_an_existing_writable_temp_directory() {
        let dir = resolve_writable_temp_dir(Path::new("/tmp"));
        assert!(dir.is_dir());
    }
}
