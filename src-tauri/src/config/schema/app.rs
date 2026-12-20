use crate::constants::{
    DEFAULT_APP_AUTHOR, DEFAULT_APP_COPYRIGHT, DEFAULT_APP_DESCRIPTION, DEFAULT_APP_ICON_PATH,
    DEFAULT_APP_ID, DEFAULT_APP_NAME, DEFAULT_APP_SHORT_NAME, DEFAULT_APP_VERSION, DEFAULT_LOCALE,
    DEFAULT_PROTOCOL_SCHEME, DEFAULT_TRAY_ICON_PATH,
};
use serde::Deserialize;

/*
 * Metadatos de identidad, iconos, protocolo y firma de la aplicación (SRP).
 */
#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct AppMetaConfig {
    pub id: String,
    pub name: String,
    pub short_name: String,
    pub version: String,
    pub author: String,
    pub description: String,
    pub copyright: String,
    pub locale: String,
    pub debug: bool,
    pub log_file: String,
    pub log_level: String,
    pub single_instance: bool,
    pub icons: IconsConfig,
    pub protocol: ProtocolConfig,
}

impl Default for AppMetaConfig {
    fn default() -> Self {
        Self {
            id: DEFAULT_APP_ID.to_string(),
            name: DEFAULT_APP_NAME.to_string(),
            short_name: DEFAULT_APP_SHORT_NAME.to_string(),
            version: DEFAULT_APP_VERSION.to_string(),
            author: DEFAULT_APP_AUTHOR.to_string(),
            description: DEFAULT_APP_DESCRIPTION.to_string(),
            copyright: DEFAULT_APP_COPYRIGHT.to_string(),
            locale: DEFAULT_LOCALE.to_string(),
            debug: false,
            log_file: String::new(),
            log_level: "info".to_string(),
            single_instance: true,
            icons: IconsConfig::default(),
            protocol: ProtocolConfig::default(),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct IconsConfig {
    pub app: String,
    pub tray: String,
}

impl Default for IconsConfig {
    fn default() -> Self {
        Self {
            app: DEFAULT_APP_ICON_PATH.to_string(),
            tray: DEFAULT_TRAY_ICON_PATH.to_string(),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct ProtocolConfig {
    pub enabled: bool,
    pub scheme: String,
    pub register_on_startup: bool,
}

impl Default for ProtocolConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            scheme: DEFAULT_PROTOCOL_SCHEME.to_string(),
            register_on_startup: true,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct BuildConfig {
    pub signing: SigningConfig,
}

impl Default for BuildConfig {
    fn default() -> Self {
        Self {
            signing: SigningConfig::default(),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct SigningConfig {
    pub enabled: bool,
    pub publisher_id: String,
    pub windows_thumbprint: String,
    pub macos_identity: String,
}

impl Default for SigningConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            publisher_id: String::new(),
            windows_thumbprint: String::new(),
            macos_identity: String::new(),
        }
    }
}
