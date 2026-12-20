use crate::config::AppConfig;
use crate::constants::LOG_PREFIX;
use std::collections::BTreeMap;

/*
 * Construcción y validación de directivas efectivas php.ini (SRP).
 */
pub(super) fn build_effective_php_ini(config: &AppConfig) -> BTreeMap<String, String> {
    let mut effective_ini = config.runtime.php.ini.clone();
    let debug_enabled = config.app.debug;
    effective_ini
        .entry("display_errors".to_string())
        .or_insert_with(|| if debug_enabled { "1" } else { "0" }.to_string());
    effective_ini
        .entry("display_startup_errors".to_string())
        .or_insert_with(|| if debug_enabled { "1" } else { "0" }.to_string());
    effective_ini
        .entry("error_reporting".to_string())
        .or_insert_with(|| if debug_enabled { "E_ALL" } else { "0" }.to_string());
    effective_ini
        .entry("default_charset".to_string())
        .or_insert_with(|| "UTF-8".to_string());

    if let Some(upload_raw) = effective_ini.get("upload_max_filesize").cloned() {
        let upload_bytes = parse_php_size_bytes(&upload_raw);
        let post_bytes = effective_ini
            .get("post_max_size")
            .and_then(|v| parse_php_size_bytes(v));
        if let Some(u) = upload_bytes {
            if post_bytes.is_some_and(|p| p < u) {
                eprintln!(
                    "{} WARN: post_max_size era menor que upload_max_filesize ({}); ajustando automáticamente.",
                    LOG_PREFIX, upload_raw
                );
                effective_ini.insert("post_max_size".to_string(), upload_raw);
            }
        }
    }

    effective_ini
}

pub(super) fn parse_php_size_bytes(raw: &str) -> Option<u64> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let last = trimmed.chars().last()?;
    let (num_str, multiplier) = match last.to_ascii_uppercase() {
        'K' => (&trimmed[..trimmed.len() - 1], 1024u64),
        'M' => (&trimmed[..trimmed.len() - 1], 1024u64 * 1024),
        'G' => (&trimmed[..trimmed.len() - 1], 1024u64 * 1024 * 1024),
        _ => (trimmed, 1u64),
    };
    num_str.trim().parse::<u64>().ok()?.checked_mul(multiplier)
}

#[cfg(test)]
mod tests {
    use super::{build_effective_php_ini, parse_php_size_bytes};
    use crate::config::AppConfig;

    #[test]
    fn parse_php_size_bytes_handles_units() {
        assert_eq!(parse_php_size_bytes("512"), Some(512));
        assert_eq!(parse_php_size_bytes("64K"), Some(64 * 1024));
        assert_eq!(parse_php_size_bytes("128m"), Some(128 * 1024 * 1024));
        assert_eq!(parse_php_size_bytes("2G"), Some(2 * 1024 * 1024 * 1024));
        assert_eq!(parse_php_size_bytes(""), None);
    }

    #[test]
    fn effective_php_ini_enforces_post_max_size_and_utf8_default() {
        let mut cfg = AppConfig::default();
        cfg.runtime
            .php
            .ini
            .insert("upload_max_filesize".to_string(), "128M".to_string());
        cfg.runtime
            .php
            .ini
            .insert("post_max_size".to_string(), "16M".to_string());
        let ini = build_effective_php_ini(&cfg);
        assert_eq!(ini.get("default_charset").map(String::as_str), Some("UTF-8"));
        assert_eq!(ini.get("post_max_size").map(String::as_str), Some("128M"));
    }
}
