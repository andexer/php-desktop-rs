pub mod catalog;

use crate::config::AppConfig;
use crate::constants::{
    DEFAULT_AUTO_LOCALE_TOKEN, DEFAULT_LOCALE, DEFAULT_POSIX_ENCODING, DEFAULT_POSIX_LOCALE,
    ENV_APP_LOCALE,
};

pub use catalog::{LocaleCatalog, StaticLocaleCatalog};

pub fn text(key: &str) -> String {
    let locale = active_locale();
    catalog::translated(&locale, key)
}

pub fn textf(key: &str, values: &[String]) -> String {
    let locale = active_locale();
    catalog::translated_format(&locale, key, values)
}

pub fn active_locale() -> String {
    std::env::var(ENV_APP_LOCALE)
        .or_else(|_| std::env::var("LC_ALL"))
        .or_else(|_| std::env::var("LANG"))
        .unwrap_or_else(|_| DEFAULT_LOCALE.to_string())
}

/*
 * Resuelve y normaliza códigos de idioma desde config.json o variables del SO.
 */
pub struct LocaleResolver;

impl LocaleResolver {
    pub fn resolve_raw(raw: &str) -> String {
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.eq_ignore_ascii_case(DEFAULT_AUTO_LOCALE_TOKEN) {
            if let Ok(v) = std::env::var("LC_ALL") {
                if !v.trim().is_empty() {
                    return v.trim().to_string();
                }
            }
            if let Ok(v) = std::env::var("LANG") {
                if !v.trim().is_empty() {
                    return v.trim().to_string();
                }
            }
            return DEFAULT_LOCALE.to_string();
        }
        trimmed.to_string()
    }

    pub fn normalize_bcp47(raw: &str) -> String {
        let resolved = Self::resolve_raw(raw);
        resolved
            .split('.')
            .next()
            .unwrap_or(&resolved)
            .replace('_', "-")
    }

    pub fn language_prefix(raw: &str) -> String {
        Self::normalize_bcp47(raw)
            .split('-')
            .next()
            .unwrap_or(DEFAULT_LOCALE)
            .to_lowercase()
    }

    pub fn to_posix(locale: &str) -> String {
        /*
         * Convierte códigos como "es", "es-VE", "es_VE.UTF-8" a formato POSIX estándar.
         */
        let cleaned = locale.trim().replace('-', "_");
        if cleaned.is_empty() {
            return DEFAULT_POSIX_LOCALE.to_string();
        }

        let (left, encoding) = match cleaned.split_once('.') {
            Some((l, e)) => (l, e.to_string()),
            None => (cleaned.as_str(), DEFAULT_POSIX_ENCODING.to_string()),
        };

        let mut parts = left.split('_');
        let base = parts.next().unwrap_or(DEFAULT_LOCALE).to_lowercase();
        let region = parts
            .next()
            .map(|r| r.to_uppercase())
            .unwrap_or_else(|| default_region_for_language(&base));

        format!("{}_{}.{}", base, region, encoding)
    }

    pub fn configure_process_locale(config: &AppConfig) {
        let raw = config.app.locale.trim();
        let resolved = Self::resolve_raw(raw);
        unsafe {
            std::env::set_var(ENV_APP_LOCALE, &resolved);
        }
        if raw.is_empty() || raw.eq_ignore_ascii_case(DEFAULT_AUTO_LOCALE_TOKEN) {
            return;
        }

        let posix = Self::to_posix(&resolved);
        let lang_short = Self::normalize_bcp47(&resolved);
        let base = Self::language_prefix(&resolved);
        let posix_no_enc = posix.split('.').next().unwrap_or(&posix).to_string();

        /*
         * Se aplican variables de entorno antes de inicializar Tauri/WebView
         * para que controles nativos, diálogos y menús del motor adopten el idioma.
         */
        #[cfg(target_os = "linux")]
        {
            unsafe {
                std::env::set_var("LANG", &posix);
                std::env::set_var("LC_ALL", &posix);
                std::env::set_var("LANGUAGE", format!("{}:{}:{}", posix_no_enc, base, lang_short));
            }
        }

        #[cfg(target_os = "macos")]
        {
            unsafe {
                std::env::set_var("LANG", &posix);
                std::env::set_var("LC_ALL", &posix);
                std::env::set_var("APPLE_LOCALE", posix_no_enc.clone());
                std::env::set_var("AppleLanguages", format!("({})", lang_short));
            }
        }

        #[cfg(target_os = "windows")]
        {
            use crate::constants::ENV_WEBVIEW2_ARGS;
            let mut current = std::env::var(ENV_WEBVIEW2_ARGS).unwrap_or_default();
            let flag = format!("--lang={}", lang_short);
            if !current.to_lowercase().contains("--lang=") {
                if !current.trim().is_empty() {
                    current.push(' ');
                }
                current.push_str(&flag);
                unsafe {
                    std::env::set_var(ENV_WEBVIEW2_ARGS, current);
                }
            }
        }

        #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
        {
            let _ = (posix, lang_short, base, posix_no_enc);
        }
    }
}

fn default_region_for_language(base: &str) -> String {
    match base {
        "es" => "ES".to_string(),
        "en" => "US".to_string(),
        "ja" => "JP".to_string(),
        "de" => "DE".to_string(),
        "pt" => "BR".to_string(),
        "fr" => "FR".to_string(),
        "it" => "IT".to_string(),
        "zh" => "CN".to_string(),
        "ru" => "RU".to_string(),
        _ => base.to_uppercase(),
    }
}

#[cfg(test)]
mod tests {
    use super::LocaleResolver;

    #[test]
    fn converts_locale_codes_to_posix_and_bcp47() {
        assert_eq!(LocaleResolver::to_posix("es"), "es_ES.UTF-8");
        assert_eq!(LocaleResolver::to_posix("es-VE"), "es_VE.UTF-8");
        assert_eq!(LocaleResolver::to_posix("ja"), "ja_JP.UTF-8");
        assert_eq!(LocaleResolver::normalize_bcp47("es_VE.UTF-8"), "es-VE");
        assert_eq!(LocaleResolver::language_prefix("pt-BR"), "pt");
    }
}
