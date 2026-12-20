use crate::constants::{
    DEFAULT_APP_NAME, DEFAULT_POPUP_HEIGHT, DEFAULT_POPUP_WIDTH, DEFAULT_SHORTCUT_CONSOLE,
    DEFAULT_SHORTCUT_FORCE_RELOAD, DEFAULT_SHORTCUT_FULLSCREEN, DEFAULT_SHORTCUT_INSPECT,
    DEFAULT_SHORTCUT_PRINT, DEFAULT_SHORTCUT_QUIT, DEFAULT_SHORTCUT_RELOAD,
    DEFAULT_SHORTCUT_TOOLKIT, DEFAULT_SHORTCUT_ZOOM_IN, DEFAULT_SHORTCUT_ZOOM_OUT,
    DEFAULT_SHORTCUT_ZOOM_RESET, DEFAULT_WINDOW_HEIGHT, DEFAULT_WINDOW_MIN_HEIGHT,
    DEFAULT_WINDOW_MIN_WIDTH, DEFAULT_WINDOW_WIDTH,
};
use serde::{Deserialize, Serialize};

/*
 * Configuración de ventanas, WebView, menú contextual, bandeja y atajos (SRP).
 */
#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct UiConfig {
    pub window: WindowConfig,
    pub popup_window: PopupWindowConfig,
    pub webview: WebviewConfig,
    pub tray: TrayConfig,
    pub shortcuts: ShortcutsConfig,
}

impl Default for UiConfig {
    fn default() -> Self {
        Self {
            window: WindowConfig::default(),
            popup_window: PopupWindowConfig::default(),
            webview: WebviewConfig::default(),
            tray: TrayConfig::default(),
            shortcuts: ShortcutsConfig::default(),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct PopupWindowConfig {
    pub enabled: bool,
    pub fixed_title: String,
    pub icon: String,
    pub width: u32,
    pub height: u32,
    pub center: bool,
    pub resizable: bool,
    pub decorations: bool,
    pub always_on_top: bool,
}

impl Default for PopupWindowConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            fixed_title: String::new(),
            icon: String::new(),
            width: DEFAULT_POPUP_WIDTH,
            height: DEFAULT_POPUP_HEIGHT,
            center: true,
            resizable: true,
            decorations: true,
            always_on_top: false,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct WindowConfig {
    pub title: String,
    pub width: u32,
    pub height: u32,
    pub min_width: Option<u32>,
    pub min_height: Option<u32>,
    pub max_width: Option<u32>,
    pub max_height: Option<u32>,
    pub center: bool,
    pub resizable: bool,
    pub minimizable: bool,
    pub maximizable: bool,
    pub closable: bool,
    pub maximized: bool,
    pub fullscreen: bool,
    pub decorations: bool,
    pub always_on_top: bool,
}

impl Default for WindowConfig {
    fn default() -> Self {
        Self {
            title: DEFAULT_APP_NAME.to_string(),
            width: DEFAULT_WINDOW_WIDTH,
            height: DEFAULT_WINDOW_HEIGHT,
            min_width: Some(DEFAULT_WINDOW_MIN_WIDTH),
            min_height: Some(DEFAULT_WINDOW_MIN_HEIGHT),
            max_width: None,
            max_height: None,
            center: true,
            resizable: true,
            minimizable: true,
            maximizable: true,
            closable: true,
            maximized: false,
            fullscreen: false,
            decorations: true,
            always_on_top: false,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct WebviewConfig {
    pub devtools: bool,
    pub block_inspect_shortcuts: bool,
    pub cache_path: Option<String>,
    pub external_navigation: bool,
    pub external_drag: bool,
    pub enable_downloads: bool,
    pub context_menu: ContextMenuConfig,
}

impl Default for WebviewConfig {
    fn default() -> Self {
        Self {
            devtools: false,
            block_inspect_shortcuts: true,
            cache_path: None,
            external_navigation: false,
            external_drag: true,
            enable_downloads: true,
            context_menu: ContextMenuConfig::default(),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct ContextMenuConfig {
    pub enabled: bool,
    pub allow_reload: bool,
    pub allow_inspect: bool,
    pub allow_console: bool,
    pub allow_navigation: bool,
    pub allow_print: bool,
    pub allow_open_external: bool,
}

impl Default for ContextMenuConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            allow_reload: true,
            allow_inspect: false,
            allow_console: false,
            allow_navigation: true,
            allow_print: true,
            allow_open_external: true,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct TrayConfig {
    pub enabled: bool,
    pub tooltip: String,
    pub minimize_to_tray: bool,
}

impl Default for TrayConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            tooltip: DEFAULT_APP_NAME.to_string(),
            minimize_to_tray: false,
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct ShortcutsConfig {
    pub enabled: bool,
    pub global_toggle: String,
    pub actions: ShortcutActionsConfig,
    pub custom: Vec<CustomShortcutConfig>,
}

impl Default for ShortcutsConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            global_toggle: String::new(),
            actions: ShortcutActionsConfig::default(),
            custom: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct ShortcutActionsConfig {
    pub fullscreen: String,
    pub reload: String,
    pub force_reload: String,
    pub print: String,
    pub zoom_in: String,
    pub zoom_out: String,
    pub zoom_reset: String,
    pub inspect: String,
    pub console: String,
    pub toolkit: String,
    pub minimize_to_tray: String,
    pub quit: String,
}

impl Default for ShortcutActionsConfig {
    fn default() -> Self {
        Self {
            fullscreen: DEFAULT_SHORTCUT_FULLSCREEN.to_string(),
            reload: DEFAULT_SHORTCUT_RELOAD.to_string(),
            force_reload: DEFAULT_SHORTCUT_FORCE_RELOAD.to_string(),
            print: DEFAULT_SHORTCUT_PRINT.to_string(),
            zoom_in: DEFAULT_SHORTCUT_ZOOM_IN.to_string(),
            zoom_out: DEFAULT_SHORTCUT_ZOOM_OUT.to_string(),
            zoom_reset: DEFAULT_SHORTCUT_ZOOM_RESET.to_string(),
            inspect: DEFAULT_SHORTCUT_INSPECT.to_string(),
            console: DEFAULT_SHORTCUT_CONSOLE.to_string(),
            toolkit: DEFAULT_SHORTCUT_TOOLKIT.to_string(),
            minimize_to_tray: String::new(),
            quit: DEFAULT_SHORTCUT_QUIT.to_string(),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct CustomShortcutConfig {
    pub keys: String,
    pub event: String,
    pub route: String,
}

impl Default for CustomShortcutConfig {
    fn default() -> Self {
        Self {
            keys: String::new(),
            event: String::new(),
            route: String::new(),
        }
    }
}
