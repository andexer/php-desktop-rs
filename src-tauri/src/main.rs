/* Prevents additional console window on Windows in release, DO NOT REMOVE!! */
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    if let Some(exit_code) = php_desktop_rs_lib::try_run_embedded_cli() {
        std::process::exit(exit_code);
    }
    php_desktop_rs_lib::run()
}
