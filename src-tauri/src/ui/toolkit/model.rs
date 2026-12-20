use crate::runtime::log_stream::RuntimeLogEntry;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogTagKind {
    Ok,
    Warn,
    Error,
    Info,
}

/*
 * Fila estructurada para la tabla nativa de Registros HTTP & Runtime (SRP).
 */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogTableRow {
    pub kind: LogTagKind,
    pub status: String,
    pub action: String,
    pub target: String,
    pub duration: String,
    pub error_detail: String,
    pub full_detail: String,
}

pub fn build_log_table_row(entry: &RuntimeLogEntry, masked_message: &str) -> LogTableRow {
    if let Some(code) = entry.status {
        let kind = if code >= 500 {
            LogTagKind::Error
        } else if code >= 400 {
            LogTagKind::Warn
        } else if code >= 300 {
            LogTagKind::Info
        } else {
            LogTagKind::Ok
        };
        let method = entry.method.as_deref().unwrap_or("HTTP").to_string();
        let raw_uri = entry.uri.as_deref().unwrap_or("/");
        let clean_uri = mask_desktop_token(raw_uri);
        let duration = entry
            .duration_ms
            .map(|ms| format!("{:.1} ms", ms))
            .unwrap_or_else(|| "—".to_string());
        let err_detail = masked_message.trim().to_string();
        let ip = entry.remote_ip.as_deref().unwrap_or("127.0.0.1");

        let full_detail = format!(
            "{}: {}\n{}: {}\n{}: {}\n{}: {}\n{}: {}\n{}: {}",
            crate::i18n::text("log.status"),
            code,
            crate::i18n::text("log.action"),
            method,
            crate::i18n::text("log.route"),
            clean_uri,
            crate::i18n::text("log.time"),
            duration,
            crate::i18n::text("log.source"),
            ip,
            crate::i18n::text("log.detail"),
            if err_detail.is_empty() {
                crate::i18n::text("log.ok")
            } else {
                err_detail.clone()
            }
        );

        LogTableRow {
            kind,
            status: code.to_string(),
            action: method,
            target: clean_uri,
            duration,
            error_detail: err_detail,
            full_detail,
        }
    } else {
        let raw_level = entry.level.to_uppercase();
        let kind = match raw_level.as_str() {
            "ERROR" => LogTagKind::Error,
            "WARN" => LogTagKind::Warn,
            _ => LogTagKind::Info,
        };
        let lvl = match kind {
            LogTagKind::Error => crate::i18n::text("log.error"),
            LogTagKind::Warn => crate::i18n::text("log.warning"),
            LogTagKind::Info | LogTagKind::Ok => crate::i18n::text("log.info"),
        };
        let (summary, error_detail) = if let Some((left, right)) = masked_message.split_once(" — ") {
            (left.trim().to_string(), right.trim().to_string())
        } else if kind == LogTagKind::Error {
            (crate::i18n::text("log.runtime_error"), masked_message.trim().to_string())
        } else {
            (masked_message.trim().to_string(), String::new())
        };

        let full_detail = format!(
            "{}: {}\n{}: {}\n{}: {}\n{}: {}",
            crate::i18n::text("log.level"),
            lvl,
            crate::i18n::text("log.action"),
            crate::i18n::text("log.runtime_action"),
            crate::i18n::text("log.message"),
            summary,
            crate::i18n::text("log.detail"),
            if error_detail.is_empty() {
                "—"
            } else {
                &error_detail
            }
        );

        LogTableRow {
            kind,
            status: lvl,
            action: crate::i18n::text("log.runtime_action"),
            target: summary,
            duration: "—".to_string(),
            error_detail,
            full_detail,
        }
    }
}

fn mask_desktop_token(uri: &str) -> String {
    if let Some(pos) = uri.find("__desktop_token=") {
        let before = &uri[..pos + "__desktop_token=".len()];
        let after = &uri[pos + "__desktop_token=".len()..];
        let rest = after.find('&').map(|i| &after[i..]).unwrap_or("");
        format!("{}***{}", before, rest)
    } else {
        uri.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::{build_log_table_row, mask_desktop_token, LogTagKind};
    use crate::runtime::log_stream::RuntimeLogEntry;

    #[test]
    fn builds_structured_table_row_and_masks_session_token() {
        let entry = RuntimeLogEntry {
            timestamp_ms: 0,
            level: "warn".to_string(),
            status: Some(404),
            method: Some("GET".to_string()),
            uri: Some("/contacto".to_string()),
            duration_ms: Some(1.5),
            remote_ip: Some("127.0.0.1".to_string()),
            message: "Not Found".to_string(),
        };
        let row = build_log_table_row(&entry, "Not Found");
        assert_eq!(row.kind, LogTagKind::Warn);
        assert_eq!(row.status, "404");
        assert_eq!(row.action, "GET");
        assert_eq!(row.target, "/contacto");
        assert_eq!(row.duration, "1.5 ms");
        assert_eq!(row.error_detail, "Not Found");

        assert_eq!(
            mask_desktop_token("/?__desktop_token=abcdef123456&x=1"),
            "/?__desktop_token=***&x=1"
        );
    }
}
