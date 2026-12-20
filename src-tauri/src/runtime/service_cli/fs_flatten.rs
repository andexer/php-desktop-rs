use std::fs;
use std::path::Path;

/*
 * Normalización de árboles extraídos de archivos comprimidos portables (SRP).
 */
pub(super) fn auto_flatten_extracted_subdir(
    base_dir: &Path,
    svc_dir: &Path,
    expected_bin_rel: &str,
) -> Option<String> {
    let bin_file_name = Path::new(expected_bin_rel).file_name()?;
    let expected_dst = base_dir.join(expected_bin_rel);

    /* Caso 1: binario extraído directamente en server/<servicio>/<binario> */
    let root_bin = svc_dir.join(bin_file_name);
    if root_bin.is_file() {
        if let Some(parent) = expected_dst.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = fs::rename(&root_bin, &expected_dst);
        if expected_dst.exists() {
            return Some(bin_file_name.to_string_lossy().to_string());
        }
    }

    /* Caso 2: subcarpeta extraída dentro de server/<servicio>/<carpeta>/... */
    if let Ok(entries) = fs::read_dir(svc_dir) {
        for entry in entries.flatten() {
            let sub_path = entry.path();
            if !sub_path.is_dir() {
                continue;
            }
            let sub_name = entry.file_name().to_string_lossy().to_string();
            if matches!(sub_name.as_str(), "bin" | "data") {
                continue;
            }

            let nested_bin = sub_path.join("bin").join(bin_file_name);
            let direct_bin = sub_path.join(bin_file_name);
            if nested_bin.is_file() {
                if let Ok(children) = fs::read_dir(&sub_path) {
                    for child in children.flatten() {
                        let _ = merge_move_path(&child.path(), &svc_dir.join(child.file_name()));
                    }
                }
                let _ = fs::remove_dir_all(&sub_path);
                if expected_dst.exists() {
                    return Some(sub_name);
                }
            } else if direct_bin.is_file() {
                if let Some(parent) = expected_dst.parent() {
                    let _ = fs::create_dir_all(parent);
                }
                let _ = fs::rename(&direct_bin, &expected_dst);
                if expected_dst.exists() {
                    return Some(sub_name);
                }
            }
        }
    }

    /* Caso 3: subcarpeta extraída dentro de server/<servicio>/bin/<carpeta>/<binario> */
    let bin_dir = svc_dir.join("bin");
    if let Ok(entries) = fs::read_dir(&bin_dir) {
        for entry in entries.flatten() {
            let sub_path = entry.path();
            if !sub_path.is_dir() {
                continue;
            }
            let direct_bin = sub_path.join(bin_file_name);
            if direct_bin.is_file() {
                let _ = fs::rename(&direct_bin, &expected_dst);
                if expected_dst.exists() {
                    return Some(entry.file_name().to_string_lossy().to_string());
                }
            }
        }
    }

    None
}

fn merge_move_path(src: &Path, dst: &Path) -> std::io::Result<()> {
    if src.is_dir() && dst.is_dir() {
        for entry in fs::read_dir(src)? {
            let entry = entry?;
            merge_move_path(&entry.path(), &dst.join(entry.file_name()))?;
        }
        let _ = fs::remove_dir(src);
        Ok(())
    } else {
        if dst.exists() && dst.is_file() {
            let _ = fs::remove_file(dst);
        }
        fs::rename(src, dst)
    }
}
