use crate::config::{resolve_base_dir, ConfigLoader};
use crate::runtime::service_cli::ServiceCliEngine;

/*
 * Despacha los subprocesos embebidos antes de construir la interfaz de Tauri.
 */
pub fn try_run_embedded_cli() -> Option<i32> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let command = args.first()?.trim().to_lowercase();

    match command.as_str() {
        "toolkit" => Some(crate::ui::toolkit::native_app::run_native_toolkit_process()),
        "services" => {
            let base_dir = match resolve_base_dir() {
                Ok(dir) => dir,
                Err(error) => {
                    eprintln!("[ERROR] {}", error);
                    return Some(1);
                }
            };
            if let Ok(config) = crate::config::JsonFileConfigLoader.load(&base_dir.join(crate::constants::CONFIG_FILE_NAME)) {
                crate::i18n::LocaleResolver::configure_process_locale(&config);
            }
            match ServiceCliEngine::execute(&base_dir, &args[1..]) {
                Ok(output) => {
                    if !output.is_empty() {
                        println!("{}", output);
                    }
                    Some(0)
                }
                Err(error) => {
                    eprintln!("{}", error);
                    Some(1)
                }
            }
        }
        "--help" | "-h" | "help" => {
            println!("{}", crate::i18n::text("cli.help_title"));
            println!("{}", crate::i18n::text("cli.usage"));
            for key in ["cli.launch_gui", "cli.open_toolkit", "cli.list_services", "cli.service_status", "cli.install_service", "cli.remove_service"] {
                println!("{}", crate::i18n::text(key));
            }
            Some(0)
        }
        _ => None,
    }
}
