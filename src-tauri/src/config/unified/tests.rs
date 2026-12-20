use super::parse_unified_config;
use std::fs;

#[test]
fn parses_minimal_empty_config_with_sensible_defaults() {
    let cfg = parse_unified_config("{}", None).expect("empty config should parse");
    assert_eq!(cfg.app.name, "PHP Desktop RS");
    assert_eq!(cfg.ui.window.width, 1280);
    assert_eq!(cfg.ui.window.height, 800);
    assert_eq!(cfg.runtime.server.host, "127.0.0.1");
    assert_eq!(cfg.runtime.server.port, 0);
}

#[test]
fn parses_unified_friendly_schema_and_hydrates_service_recipes() {
    let tmp = std::env::temp_dir().join(format!("pdr-unified-cfg-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(tmp.join("server/.recipes")).unwrap();
    fs::write(
        tmp.join("server/.recipes/mariadb.json"),
        r#"{
          "name": "mariadb",
          "preset": "mariadb",
          "default_port": 3307,
          "binary": "server/mariadb/bin/mariadbd",
          "args": ["--port=3307", "--bind-address=127.0.0.1"],
          "shutdown_binary": "server/mariadb/bin/mysqladmin",
          "shutdown_args": ["--port=3307", "shutdown"],
          "health_check_type": "tcp",
          "health_check_host": "127.0.0.1",
          "startup_timeout_ms": 15000,
          "php_env": { "DB_CONNECTION": "mysql", "DB_PORT": "3307" }
        }"#,
    )
    .unwrap();

    let json = r#"{
      "app": {
        "name": "Mi Sistema ERP",
        "id": "com.empresa.erp",
        "icon": "logo/erp.png",
        "protocol": "erpapp",
        "debug": true
      },
      "window": {
        "size": [1024, 720],
        "min_size": [640, 480],
        "devtools": true,
        "tray": true
      },
      "server": {
        "framework": "codeigniter",
        "listen": ["127.0.0.1", 8088],
        "root": "www/public",
        "entry": "index.php"
      },
      "php": {
        "ini": { "memory_limit": "512M" },
        "env": { "APP_ENV": "production" }
      },
      "services": {
        "mariadb": { "enabled": true, "port": 3308 }
      }
    }"#;

    let cfg = parse_unified_config(json, Some(&tmp)).expect("unified config");
    assert_eq!(cfg.app.name, "Mi Sistema ERP");
    assert_eq!(cfg.app.icons.app, "logo/erp.png");
    assert_eq!(cfg.app.icons.tray, "logo/erp.png");
    assert!(cfg.app.protocol.enabled);
    assert_eq!(cfg.app.protocol.scheme, "erpapp");
    assert_eq!(cfg.ui.window.title, "Mi Sistema ERP");
    assert_eq!(cfg.ui.window.width, 1024);
    assert_eq!(cfg.ui.window.height, 720);
    assert_eq!(cfg.ui.window.min_width, Some(640));
    assert!(cfg.ui.webview.devtools);
    assert!(cfg.ui.tray.enabled);
    assert_eq!(cfg.runtime.framework, "codeigniter");
    assert_eq!(cfg.runtime.server.host, "127.0.0.1");
    assert_eq!(cfg.runtime.server.port, 8088);
    assert_eq!(
        cfg.runtime.php.ini.get("memory_limit").map(String::as_str),
        Some("512M")
    );
    assert!(cfg.runtime.php.env.get("DB_PORT").is_none());
    assert_eq!(cfg.runtime.services.len(), 1);
    assert_eq!(cfg.runtime.services[0].name, "mariadb");
    assert!(cfg.runtime.services[0].enabled);
    assert_eq!(cfg.runtime.services[0].health_check_port, 3308);
    assert!(cfg.runtime.services[0]
        .args
        .contains(&"--port=3308".to_string()));

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn remains_backwards_compatible_with_legacy_schema() {
    let legacy = r#"{
      "app": { "name": "Legacy App", "debug": false },
      "ui": { "window": { "title": "Win Legacy", "width": 900, "height": 600 } },
      "runtime": {
        "framework": "laravel",
        "server": { "host": "127.0.0.1", "port": 9090, "document_root": "www/public" }
      }
    }"#;

    let cfg = parse_unified_config(legacy, None).expect("legacy config");
    assert_eq!(cfg.app.name, "Legacy App");
    assert_eq!(cfg.ui.window.title, "Win Legacy");
    assert_eq!(cfg.ui.window.width, 900);
    assert_eq!(cfg.runtime.framework, "laravel");
    assert_eq!(cfg.runtime.server.port, 9090);
}

#[test]
fn parses_phpdesktop_chrome_settings_aliases_cleanly() {
    let json = r#"{
      "debugging": { "show_console": true },
      "main_window": {
        "title": "Mi App Indie",
        "default_size": [1024, 700],
        "minimum_size": [640, 480],
        "center_on_screen": true,
        "start_maximized": true
      },
      "web_server": {
        "listen_on": ["127.0.0.1", 8181],
        "www_directory": "www/webroot",
        "index_files": ["index.php"]
      }
    }"#;
    let cfg = parse_unified_config(json, None).expect("phpdesktop aliases");
    assert!(cfg.app.debug);
    assert_eq!(cfg.ui.window.title, "Mi App Indie");
    assert_eq!(cfg.ui.window.width, 1024);
    assert_eq!(cfg.ui.window.height, 700);
    assert_eq!(cfg.ui.window.min_width, Some(640));
    assert!(cfg.ui.window.maximized);
    assert_eq!(cfg.runtime.server.host, "127.0.0.1");
    assert_eq!(cfg.runtime.server.port, 8181);
    assert_eq!(cfg.runtime.server.document_root, "www/webroot");
    assert_eq!(cfg.runtime.server.entry_point, "index.php");
}

#[test]
fn parses_extended_phpdesktop_chrome_parity_options() {
    let json = r#"{
      "debugging": { "log_file": "logs/app.log", "log_level": "DEBUG4" },
      "main_window": { "maximum_size": [1400, 900] },
      "popup_window": { "fixed_title": "Popup Fijo", "icon": "logo/popup.png" },
      "web_server": {
        "index_files": ["index.html", "index.php"],
        "404_handler": "/pretty-urls.php",
        "hide_files": ["/.env", "*.sqlite"]
      },
      "chrome": {
        "cache_path": "webcache",
        "external_navigation": false,
        "external_drag": false,
        "enable_downloads": false,
        "context_menu": { "open_in_external_browser": false }
      }
    }"#;
    let cfg = parse_unified_config(json, None).expect("extended parity options");
    assert_eq!(cfg.app.log_file, "logs/app.log");
    assert_eq!(cfg.app.log_level, "debug4");
    assert_eq!(cfg.ui.window.max_width, Some(1400));
    assert_eq!(cfg.ui.window.max_height, Some(900));
    assert_eq!(cfg.ui.popup_window.fixed_title, "Popup Fijo");
    assert_eq!(cfg.ui.popup_window.icon, "logo/popup.png");
    assert_eq!(cfg.runtime.server.index_files, vec!["index.html", "index.php"]);
    assert_eq!(cfg.runtime.server.error_404_handler.as_deref(), Some("/pretty-urls.php"));
    assert_eq!(cfg.runtime.server.hide_files, vec!["/.env", "*.sqlite"]);
    assert_eq!(cfg.ui.webview.cache_path.as_deref(), Some("webcache"));
    assert!(!cfg.ui.webview.external_navigation);
    assert!(!cfg.ui.webview.external_drag);
    assert!(!cfg.ui.webview.enable_downloads);
    assert!(!cfg.ui.webview.context_menu.allow_open_external);
}
