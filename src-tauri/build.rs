fn main() {
    /*
     * Genera permisos ACL para los comandos personalizados del bridge
     * (Tauri v2 requiere permisos explícitos por comando).
     */
    tauri_build::try_build(
        tauri_build::Attributes::new().app_manifest(
            tauri_build::AppManifest::new().commands(&[
                "pick_file",
                "save_file",
                "get_app_paths",
                "get_services_status",
                "restart_server",
                "get_initial_deep_link",
                "execute_shortcut_action",
                "exec_runtime_shell",
                "get_runtime_logs",
                "clear_runtime_logs",
                "open_external_url",
                "open_subwindow",
            ]),
        ),
    )
    .expect("failed to run tauri build script");
}
