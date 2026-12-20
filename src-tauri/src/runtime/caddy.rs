use crate::config::AppConfig;
use crate::constants::DEFAULT_ENTRY_POINT;
use std::path::Path;

/*
 * Generador de Caddyfile temporal para FrankenPHP (SRP).
 * Proporciona soporte universal de frameworks PHP (front-controller index, worker mode)
 * y escudo handle_errors para evitar pantallas en blanco cuando el servidor no resuelve un recurso.
 */
pub struct CaddyfileGenerator;

impl CaddyfileGenerator {
    pub fn generate(
        config: &AppConfig,
        host: &str,
        port: u16,
        document_root: &Path,
        worker_script: Option<&Path>,
        runtime_dir: &Path,
    ) -> String {
        let index_directive = resolve_index_directive(
            &config.runtime.server.index_files,
            &config.runtime.server.entry_point,
        );
        let doc_root_escaped = escape_caddy_arg(&document_root.to_string_lossy());
        let _ = runtime_dir;

        let mut out = String::new();
        out.push_str("{\n");
        out.push_str("\tadmin off\n");
        out.push_str("\tauto_https off\n");
        if config.app.debug {
            out.push_str("\tdebug\n");
        }
        out.push_str("\tfrankenphp");
        if let Some(worker) = worker_script {
            out.push_str(" {\n");
            out.push_str(&format!(
                "\t\tworker {}\n",
                escape_caddy_arg(&worker.to_string_lossy())
            ));
            out.push_str("\t}\n");
        } else {
            out.push('\n');
        }
        out.push_str("}\n\n");

        out.push_str(&format!("http://{}:{} {{\n", host, port));
        out.push_str("\tlog {\n");
        out.push_str("\t\toutput stdout\n");
        out.push_str("\t\tformat json\n");
        out.push_str("\t}\n");
        out.push_str(&format!("\troot * {}\n", doc_root_escaped));
        if !config.runtime.server.hide_files.is_empty() {
            let patterns: Vec<String> = config
                .runtime
                .server
                .hide_files
                .iter()
                .map(|p| {
                    let trimmed = p.trim();
                    if trimmed.starts_with('/') || trimmed.starts_with('*') {
                        trimmed.to_string()
                    } else {
                        format!("*{}*", trimmed)
                    }
                })
                .collect();
            out.push_str("\t@hidden {\n");
            out.push_str(&format!("\t\tpath {}\n", patterns.join(" ")));
            out.push_str("\t}\n");
            out.push_str("\trespond @hidden 404\n");
        }
        out.push_str("\tphp_server {\n");
        out.push_str(&format!("\t\tindex {}\n", index_directive));
        out.push_str("\t}\n");
        out.push_str("\thandle_errors {\n");
        if let Some(handler) = config.runtime.server.error_404_handler.as_deref() {
            let clean_handler = if handler.starts_with('/') {
                handler.to_string()
            } else {
                format!("/{}", handler)
            };
            out.push_str("\t\t@not_found expression {err.status_code} == 404\n");
            out.push_str("\t\thandle @not_found {\n");
            out.push_str(&format!("\t\t\trewrite * {}\n", clean_handler));
            out.push_str("\t\t\tphp_server\n");
            out.push_str("\t\t}\n");
        }
        out.push_str("\t\theader Content-Type \"text/plain; charset=utf-8\"\n");
        out.push_str("\t\trespond \"HTTP {err.status_code} {err.status_text} — {method} {uri}\" {err.status_code}\n");
        out.push_str("\t}\n");
        out.push_str("}\n");

        out
    }
}

pub fn resolve_entry_point(raw: &str) -> String {
    let trimmed = raw.trim().trim_start_matches('/');
    if trimmed.is_empty() {
        DEFAULT_ENTRY_POINT.to_string()
    } else {
        trimmed.to_string()
    }
}

fn resolve_index_directive(index_files: &[String], fallback_entry: &str) -> String {
    let cleaned: Vec<String> = index_files
        .iter()
        .map(|s| s.trim().trim_start_matches('/').to_string())
        .filter(|s| !s.is_empty())
        .collect();
    if cleaned.is_empty() {
        resolve_entry_point(fallback_entry)
    } else {
        cleaned.join(" ")
    }
}

fn escape_caddy_arg(value: &str) -> String {
    format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
}

#[cfg(test)]
mod tests {
    use super::CaddyfileGenerator;
    use crate::config::AppConfig;
    use std::path::Path;

    #[test]
    fn generates_caddyfile_with_handle_errors_and_optional_worker() {
        let mut cfg = AppConfig::default();
        cfg.app.debug = true;
        cfg.runtime.server.entry_point = "index.php".to_string();

        let content = CaddyfileGenerator::generate(
            &cfg,
            "127.0.0.1",
            8123,
            Path::new("/tmp/app/public"),
            Some(Path::new("/tmp/app/public/index.php")),
            Path::new("/tmp/runtime"),
        );

        assert!(content.contains("admin off"));
        assert!(content.contains("auto_https off"));
        assert!(content.contains("debug"));
        assert!(content.contains("worker \"/tmp/app/public/index.php\""));
        assert!(content.contains("index index.php"));
        assert!(content.contains("handle_errors"));
        assert!(content.contains("text/plain; charset=utf-8"));
    }

    #[test]
    fn generates_hide_files_index_list_and_404_handler() {
        let mut cfg = AppConfig::default();
        cfg.runtime.server.index_files = vec!["index.html".to_string(), "index.php".to_string()];
        cfg.runtime.server.hide_files = vec!["/.env".to_string(), "*.sqlite".to_string()];
        cfg.runtime.server.error_404_handler = Some("/pretty-urls.php".to_string());

        let content = CaddyfileGenerator::generate(
            &cfg,
            "127.0.0.1",
            8123,
            Path::new("/tmp/app/public"),
            None,
            Path::new("/tmp/runtime"),
        );

        assert!(content.contains("index index.html index.php"));
        assert!(content.contains("@hidden"));
        assert!(content.contains("path /.env *.sqlite"));
        assert!(content.contains("respond @hidden 404"));
        assert!(content.contains("rewrite * /pretty-urls.php"));
    }
}
