/*
 * Constantes centralizadas de arquitectura y valores por defecto.
 * Evita valores mágicos dispersos en módulos de negocio e infraestructura.
 */

pub const CONFIG_FILE_NAME: &str = "config.json";
pub const BASE_DIR_MARKER: &str = "${BASE_DIR}";

pub const MAIN_WINDOW_LABEL: &str = "main";
pub const POPUP_WINDOW_PREFIX: &str = "popup-";
pub const MAIN_TRAY_ID: &str = "main-tray";
pub const DEEP_LINK_EVENT: &str = "deep-link-received";
pub const RUNTIME_LOG_EVENT: &str = "runtime-log";
pub const LOG_BUFFER_CAPACITY: usize = 300;

pub const LOG_PREFIX: &str = "[php-desktop-rs]";

pub const DEFAULT_APP_ID: &str = "com.phpdesktop.app";
pub const DEFAULT_APP_NAME: &str = "PHP Desktop RS";
pub const DEFAULT_APP_SHORT_NAME: &str = "PHPDesktop";
pub const DEFAULT_APP_VERSION: &str = "1.0.0";
pub const DEFAULT_APP_AUTHOR: &str = "Andexer Arvelo <arvelofalcon@gmail.com>";
pub const DEFAULT_APP_DESCRIPTION: &str = "Portable PHP desktop runtime powered by Rust, Tauri v2 and FrankenPHP";
pub const DEFAULT_APP_COPYRIGHT: &str = "Copyright (c) 2026 Andexer Arvelo <arvelofalcon@gmail.com>";
pub const DEFAULT_LOCALE: &str = "es";
pub const DEFAULT_AUTO_LOCALE_TOKEN: &str = "auto";
pub const DEFAULT_POSIX_LOCALE: &str = "es_ES.UTF-8";
pub const DEFAULT_POSIX_ENCODING: &str = "UTF-8";

pub const DEFAULT_APP_ICON_PATH: &str = "logo/logo.png";
pub const DEFAULT_TRAY_ICON_PATH: &str = "logo/logo.png";
pub const WINDOW_ICON_SIZE: u32 = 256;
pub const TRAY_ICON_SIZE: u32 = 32;
pub const DEFAULT_PROTOCOL_SCHEME: &str = "phpdesktop";

pub const DEFAULT_WINDOW_WIDTH: u32 = 1280;
pub const DEFAULT_WINDOW_HEIGHT: u32 = 800;
pub const DEFAULT_WINDOW_MIN_WIDTH: u32 = 800;
pub const DEFAULT_WINDOW_MIN_HEIGHT: u32 = 600;
pub const DEFAULT_POPUP_WIDTH: u32 = 1000;
pub const DEFAULT_POPUP_HEIGHT: u32 = 700;
pub const DEFAULT_TOOLKIT_WIDTH: u32 = 1120;
pub const DEFAULT_TOOLKIT_HEIGHT: u32 = 540;

pub const DEFAULT_SERVER_BINARY: &str = "server/frankenphp";
pub const DEFAULT_SERVER_HOST: &str = "127.0.0.1";
pub const DEFAULT_DOCUMENT_ROOT: &str = "www/public";
pub const DEFAULT_ENTRY_POINT: &str = "index.php";
pub const DEFAULT_WORKER_SCRIPT: &str = "www/public/index.php";
pub const DEFAULT_SERVER_STARTUP_TIMEOUT_MS: u64 = 8_000;
pub const DEFAULT_SERVICE_NAME: &str = "service";
pub const DEFAULT_SERVICE_STARTUP_TIMEOUT_MS: u64 = 10_000;

pub const DEFAULT_SHORTCUT_FULLSCREEN: &str = "F11";
pub const DEFAULT_SHORTCUT_RELOAD: &str = "Ctrl+R";
pub const DEFAULT_SHORTCUT_FORCE_RELOAD: &str = "Ctrl+Shift+R";
pub const DEFAULT_SHORTCUT_PRINT: &str = "Ctrl+P";
pub const DEFAULT_SHORTCUT_ZOOM_IN: &str = "Ctrl++";
pub const DEFAULT_SHORTCUT_ZOOM_OUT: &str = "Ctrl+-";
pub const DEFAULT_SHORTCUT_ZOOM_RESET: &str = "Ctrl+0";
pub const DEFAULT_SHORTCUT_INSPECT: &str = "Ctrl+Shift+I";
pub const DEFAULT_SHORTCUT_CONSOLE: &str = "Ctrl+Shift+K";
pub const DEFAULT_SHORTCUT_TOOLKIT: &str = "Ctrl+Shift+D";
pub const DEFAULT_SHORTCUT_QUIT: &str = "Ctrl+Q";

pub const ZOOM_DEFAULT: f64 = 1.0;
pub const ZOOM_STEP: f64 = 0.1;
pub const ZOOM_MIN: f64 = 0.5;
pub const ZOOM_MAX: f64 = 3.0;

pub const DEVTOOLS_WEBVIEW_POLL_MS: u64 = 16;
pub const DEVTOOLS_WEBVIEW_MAX_ATTEMPTS: u8 = 160;
pub const DEVTOOLS_WARM_SWITCH_DELAYS_MS: [u64; 2] = [0, 60];
pub const DEVTOOLS_COLD_BOOT_DELAYS_MS: [u64; 5] = [60, 220, 480, 850, 1350];

pub const TCP_CONNECT_TIMEOUT_MS: u64 = 250;
pub const TCP_POLL_INTERVAL_MS: u64 = 150;
pub const SERVER_SHUTDOWN_TIMEOUT_MS: u64 = 2_000;
pub const SERVER_SHUTDOWN_POLL_MS: u64 = 50;
pub const SERVICE_SHUTDOWN_TIMEOUT_MS: u64 = 5_000;
pub const SERVICE_SHUTDOWN_POLL_MS: u64 = 100;

pub const DEFAULT_FRAMEWORK: &str = "custom";
pub const DEFAULT_SERVICE_PRESET: &str = "custom";
pub const DEFAULT_HEALTH_CHECK_TYPE_TCP: &str = "tcp";
pub const DEFAULT_HEALTH_CHECK_TYPE_NONE: &str = "none";

pub const ENV_BASE_DIR: &str = "BASE_DIR";
pub const ENV_APP_LOCALE: &str = "APP_LOCALE";
pub const ENV_PHP_DESKTOP_DEBUG: &str = "PHP_DESKTOP_DEBUG";
pub const ENV_PHP_DESKTOP_TOKEN: &str = "PHP_DESKTOP_TOKEN";
pub const ENV_PHP_DESKTOP_DEEP_LINK: &str = "PHP_DESKTOP_DEEP_LINK";
pub const ENV_PHP_INI_SCAN_DIR: &str = "PHP_INI_SCAN_DIR";
#[cfg(target_os = "windows")]
pub const ENV_WEBVIEW2_ARGS: &str = "WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS";

pub const DESKTOP_TOKEN_QUERY_PARAM: &str = "__desktop_token";
pub const DESKTOP_SESSION_COOKIE_NAME: &str = "__desktop_session";
pub const PHP_INI_FILE_NAME: &str = "99-php-desktop.ini";
pub const PHP_GUARD_FILE_NAME: &str = "runtime_guard.php";
pub const CADDYFILE_NAME: &str = "Caddyfile";
pub const TEMP_RUNTIME_PREFIX: &str = "php-desktop-rs";

pub const DIR_SERVER: &str = "server";
pub const DIR_WWW: &str = "www";
pub const DIR_SRC_TAURI: &str = "src-tauri";

pub const TRAY_ITEM_SHOW: &str = "show";
pub const TRAY_ITEM_HIDE: &str = "hide";
pub const TRAY_ITEM_QUIT: &str = "quit";

#[cfg(windows)]
pub const WINDOWS_CREATE_NO_WINDOW: u32 = 0x08000000;
