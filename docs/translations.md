# Guía de Traducción y Claves i18n (`php-desktop-rs`)

Este documento lista las **305 claves de traducción** actuales del host nativo Rust/Tauri para facilitar contribuciones en nuevos idiomas.

**Idiomas incluidos actualmente:** `de`, `en`, `es`, `fr`, `ja`, `pt`  
**Idioma de respaldo (*fallback*):** `es`  
**Ubicación de los catálogos:** `src-tauri/src/i18n/locales/<locale>.json`

## Cómo contribuir con un nuevo idioma

1. Copia `src-tauri/src/i18n/locales/en.json` (o `es.json`) a `src-tauri/src/i18n/locales/<codigo>.json` (por ejemplo, `it.json`, `zh.json`, `ru.json`).
2. Traduce **solo los valores**, nunca las claves JSON.
3. Conserva exactamente los marcadores `{}` en el mismo orden lógico (ej. `'{}'`).
4. Registra el nuevo locale en `src-tauri/src/i18n/catalog.rs` (`include_str!`).
5. Ejecuta la verificación de integridad:
   ```bash
   cd src-tauri && cargo test i18n
   ```
6. Abre un *Pull Request* con el nuevo archivo JSON y el registro en `catalog.rs`.

---

## Referencia completa de claves

### `contextMenu` (19 claves)

| Clave | Español (`es`) | English (`en`) |
| --- | --- | --- |
| `contextMenu.copy` | Copiar | Copy |
| `contextMenu.paste` | Pegar | Paste |
| `contextMenu.cut` | Cortar | Cut |
| `contextMenu.selectAll` | Seleccionar todo | Select all |
| `contextMenu.undo` | Deshacer | Undo |
| `contextMenu.redo` | Rehacer | Redo |
| `contextMenu.copyLink` | Copiar enlace | Copy link address |
| `contextMenu.reload` | Recargar | Reload |
| `contextMenu.forceReload` | Recargar sin caché | Force reload |
| `contextMenu.print` | Imprimir | Print |
| `contextMenu.back` | Atrás | Back |
| `contextMenu.forward` | Adelante | Forward |
| `contextMenu.zoomIn` | Acercar | Zoom in |
| `contextMenu.zoomOut` | Alejar | Zoom out |
| `contextMenu.zoomReset` | Zoom 100% | Reset zoom |
| `contextMenu.fullscreen` | Pantalla completa | Fullscreen |
| `contextMenu.inspect` | Inspeccionar código | Inspect code |
| `contextMenu.console` | Consola del navegador | Browser console |
| `contextMenu.toolkit` | Herramientas para desarrolladores | Developer Toolkit |

### `tray` (3 claves)

| Clave | Español (`es`) | English (`en`) |
| --- | --- | --- |
| `tray.show` | Mostrar | Show |
| `tray.hide` | Ocultar | Hide |
| `tray.quit` | Salir | Exit |

### `toolkit` (126 claves)

| Clave | Español (`es`) | English (`en`) |
| --- | --- | --- |
| `toolkit.title` | Developer Toolkit | Developer Toolkit |
| `toolkit.tab_logs` | Logs & Peticiones | Logs & Requests |
| `toolkit.tab_terminal` | Terminal Runtime | Runtime Terminal |
| `toolkit.tab_env` | Entorno & Servicios | Environment & Services |
| `toolkit.pane_logs` | Logs & Peticiones HTTP (Tiempo Real) | HTTP Logs & Requests (Live) |
| `toolkit.pane_terminal` | Terminal Runtime | Runtime Terminal |
| `toolkit.btn_clear` | Limpiar | Clear |
| `toolkit.btn_restart` | Reiniciar Servidor | Restart Server |
| `toolkit.terminal_ready` | [INFO] Terminal Runtime lista. | [INFO] Runtime Terminal ready. |
| `toolkit.terminal_placeholder` | php -v \| ./services status \| ./services list | php -v \| ./services status \| ./services list |
| `toolkit.restarting_server` | [INFO] Reiniciando FrankenPHP... | [INFO] Restarting FrankenPHP... |
| `toolkit.server_restarted` | [OK] Servidor reiniciado en | [OK] Server restarted at |
| `toolkit.exit_code` | Código de salida | Exit code |
| `toolkit.loading` | Cargando estado... | Loading status... |
| `toolkit.status_running` | En ejecución | Running |
| `toolkit.status_stopped` | Detenido | Stopped |
| `toolkit.no_services` | No hay servicios auxiliares activos en config.json. | No auxiliary services configured in config.json. |
| `toolkit.card_runtime` | FrankenPHP Runtime | FrankenPHP Runtime |
| `toolkit.card_services` | Servicios (runtime.services) | Services (runtime.services) |
| `toolkit.card_paths` | Rutas del Sistema | System Paths |
| `toolkit.app_error` | Error iniciando Developer Toolkit nativo: {error} | Error starting native Developer Toolkit: {error} |
| `toolkit.config_read_error` | No se pudo leer config.json | Could not read config.json |
| `toolkit.detached` | Ejecución independiente: no hay instancia principal conectada. | Standalone mode: no main instance is connected. |
| `toolkit.ipc_unexpected` | Respuesta inesperada del servidor IPC | Unexpected IPC server response |
| `toolkit.installer_unexpected` | Respuesta inesperada del instalador | Unexpected installer response |
| `toolkit.action_completed` | Comando completado: {title} | Command completed: {title} |
| `toolkit.service_enabled` | Servicio {name} instalado y habilitado. | Service {name} installed and enabled. |
| `toolkit.service_pending` | Servicio {name} pendiente de descarga portable. | Service {name} is waiting for a portable download. |
| `toolkit.active_pid` | Activo · PID {pid} | Active · PID {pid} |
| `toolkit.server_inactive` | Servidor inactivo | Server inactive |
| `toolkit.nav_overview` | Resumen y Runtime | Overview and Runtime |
| `toolkit.nav_terminal` | Terminal del Sistema | System Terminal |
| `toolkit.nav_logs` | Registros HTTP | HTTP Logs |
| `toolkit.nav_services` | Servicios Portables | Portable Services |
| `toolkit.nav_navigation` | Navegación y Rutas | Navigation and Routes |
| `toolkit.nav_config` | Configuración | Settings |
| `toolkit.shortcut` | Atajo: {shortcut} | Shortcut: {shortcut} |
| `toolkit.theme_light` | Cambiar a tema claro | Switch to light theme |
| `toolkit.theme_dark` | Cambiar a tema oscuro | Switch to dark theme |
| `toolkit.overview_title` | Resumen y Runtime | Overview and Runtime |
| `toolkit.overview_desc` | Estado general del servidor embebido FrankenPHP, servicios activos y espacio de trabajo. | Status of the embedded FrankenPHP server, active services, and workspace. |
| `toolkit.restart_server` | Reiniciar servidor | Restart server |
| `toolkit.open_terminal` | Abrir terminal | Open terminal |
| `toolkit.running` | En ejecución | Running |
| `toolkit.stopped` | Detenido | Stopped |
| `toolkit.pid` | PID: {pid} | PID: {pid} |
| `toolkit.worker_active` | Modo Worker activo | Worker mode active |
| `toolkit.classic_mode` | Modo clásico | Classic mode |
| `toolkit.active_configured` | Activos / configurados | Active / configured |
| `toolkit.http_events` | EVENTOS HTTP | HTTP EVENTS |
| `toolkit.route` | Ruta: {route} | Route: {route} |
| `toolkit.server_details` | Detalles del servidor local | Local server details |
| `toolkit.local_url` | URL local | Local URL |
| `toolkit.root_dir` | Directorio raíz | Document root |
| `toolkit.debug_mode` | Modo debug | Debug mode |
| `toolkit.enabled` | Activado | Enabled |
| `toolkit.disabled` | Desactivado | Disabled |
| `toolkit.locale` | Idioma activo | Active locale |
| `toolkit.php_folder` | Carpeta de app PHP | PHP app folder |
| `toolkit.services_folder` | Carpeta de servicios | Services folder |
| `toolkit.services_configured` | Servicios configurados | Configured services |
| `toolkit.manage_services` | Administrar servicios | Manage services |
| `toolkit.system_terminal` | Terminal embebida del sistema operativo | Embedded operating system terminal |
| `toolkit.clear` | Limpiar | Clear |
| `toolkit.restart_session` | Reiniciar sesión | Restart session |
| `toolkit.pty_error` | No se pudo inicializar el PTY del sistema: {error} | Could not initialize system PTY: {error} |
| `toolkit.shell_ended` | La sesión del shell finalizó. | Shell session ended. |
| `toolkit.new_session` | Iniciar nueva sesión | Start a new session |
| `toolkit.logs_title` | Registros HTTP y Runtime | HTTP and Runtime Logs |
| `toolkit.logs_desc` | Tráfico local en tiempo real y diagnóstico de FrankenPHP. | Live local traffic and FrankenPHP diagnostics. |
| `toolkit.clear_logs` | Limpiar registros | Clear logs |
| `toolkit.filter` | Filtrar por ruta, estado o mensaje... | Filter by route, status, or message... |
| `toolkit.all` | Todos | All |
| `toolkit.warnings` | Avisos | Warnings |
| `toolkit.errors` | Errores | Errors |
| `toolkit.status` | Estado | Status |
| `toolkit.source` | Origen | Source |
| `toolkit.latency` | Latencia | Latency |
| `toolkit.route_message` | Ruta / Mensaje | Route / Message |
| `toolkit.log_detail` | Detalle del registro | Log details |
| `toolkit.select_row` | Selecciona una fila para inspeccionar el detalle completo. | Select a row to inspect its full details. |
| `toolkit.services_title` | Servicios Portables | Portable Services |
| `toolkit.services_desc` | Instala, verifica o elimina servicios declarativos desde server/.recipes. | Install, inspect, or remove services from server/.recipes. |
| `toolkit.check_status` | Verificar estado | Check status |
| `toolkit.list_recipes` | Listar recetas | List recipes |
| `toolkit.portable_service` | Servicio portable: {name} ({status}) | Portable service: {name} ({status}) |
| `toolkit.close` | Cerrar | Close |
| `toolkit.binary_detected` | Binario detectado en /{path}. Servicio inicializado y habilitado en config.json. | Binary found at /{path}. Service initialized and enabled in config.json. |
| `toolkit.download_steps` | 1. Descarga el archivo portable.\n2. Descomprime su contenido en /{path}/.\n3. Pulsa Reintentar para inicializar y habilitar en config.json. | 1. Download the portable archive.\n2. Extract it to /{path}/.\n3. Select Retry to initialize and enable it in config.json. |
| `toolkit.download_file` | Descargar archivo | Download archive |
| `toolkit.open_folder` | Abrir carpeta destino | Open destination folder |
| `toolkit.retry_install` | Reintentar instalación | Retry installation |
| `toolkit.catalog` | Catálogo de servicios portables | Portable service catalog |
| `toolkit.no_recipes` | No se encontraron recetas JSON en server/.recipes. | No JSON recipes found in server/.recipes. |
| `toolkit.active_at` | Activo ({host}:{port}) | Active ({host}:{port}) |
| `toolkit.not_enabled` | No habilitado | Not enabled |
| `toolkit.remove` | Eliminar | Remove |
| `toolkit.install_activate` | Instalar / Activar | Install / Enable |
| `toolkit.service_output` | Salida del gestor de servicios | Service manager output |
| `toolkit.navigation_title` | Navegación y Rutas | Navigation and Routes |
| `toolkit.navigation_desc` | Controla la vista principal de la aplicación e inspecciona el historial de rutas. | Control the application view and inspect route history. |
| `toolkit.back` | Atrás | Back |
| `toolkit.forward` | Adelante | Forward |
| `toolkit.reload` | Recargar | Reload |
| `toolkit.current_route` | Ruta actual | Current route |
| `toolkit.active_url` | URL activa | Active URL |
| `toolkit.recent_history` | Historial reciente de navegación | Recent navigation history |
| `toolkit.no_transitions` | Sin transiciones registradas todavía. | No navigation transitions recorded yet. |
| `toolkit.config_title` | Configuración (config.json) | Settings (config.json) |
| `toolkit.config_desc` | API unificada de configuración de la aplicación. | Unified application configuration API. |
| `toolkit.reload_view` | Recargar vista | Reload preview |
| `toolkit.open_editor` | Abrir en editor | Open in editor |
| `toolkit.frankenphp` | FRANKENPHP | FRANKENPHP |
| `toolkit.framework` | FRAMEWORK | FRAMEWORK |
| `toolkit.services` | SERVICIOS | SERVICES |
| `toolkit.inherited_shell` | Shell heredado del SO: {shell} · {size} · {path} | System shell: {shell} · {size} · {path} |
| `toolkit.ready` | listo | ready |
| `toolkit.pending` | pendiente | pending |
| `toolkit.route_hint` | /ruta | /path |
| `toolkit.navigate` | Ir | Go |
| `toolkit.nav_forward` | Adelante | Forward |
| `toolkit.nav_reload` | Recargando ventana | Reloading window |
| `toolkit.navigate_to` | Navegando a {} | Navigating to {} |
| `toolkit.server_restarted_at` | Servidor reiniciado en {} | Server restarted at {} |
| `toolkit.logs_cleared` | Registros limpiados | Logs cleared |
| `toolkit.status_ok` | Correcto | OK |

### `errorPage` (20 claves)

| Clave | Español (`es`) | English (`en`) |
| --- | --- | --- |
| `errorPage.server_title` | Error del Runtime | Runtime Error |
| `errorPage.server_heading` | Recurso no resuelto por el servidor | Resource not resolved by server |
| `errorPage.server_hint_prod` | El recurso solicitado no está disponible. Verifica la ruta o recarga la aplicación. | The requested resource is unavailable. Check the route or reload the application. |
| `errorPage.server_hint_dev` | Ningún archivo ni front controller del framework resolvió esta petición. Verifica document_root, entry_point y las rutas de tu proyecto. | No static file or framework front controller matched this request. Verify document_root, entry_point, and framework routes. |
| `errorPage.startup_title` | Error de Arranque | Startup Error |
| `errorPage.startup_heading` | No se pudo iniciar el runtime PHP local | The local PHP runtime could not start |
| `errorPage.startup_hint_prod` | La aplicación no pudo iniciarse correctamente. Activa app.debug: true en config.json para ver el diagnóstico técnico. | The application could not start properly. Enable app.debug in config.json for technical diagnostics. |
| `errorPage.reload_btn` | Recargar | Reload |
| `errorPage.home_btn` | Ir al inicio | Go to home |
| `errorPage.debug_badge` | MODO DEBUG | DEBUG MODE |
| `errorPage.prod_badge` | DESKTOP RUNTIME | DESKTOP RUNTIME |
| `errorPage.runtime_diag` | Diagnóstico del Runtime (app.debug = true) | Runtime Diagnostics (app.debug = true) |
| `errorPage.framework` | Framework: | Framework: |
| `errorPage.document_root` | Document Root: | Document Root: |
| `errorPage.entry_point` | Entry Point: | Entry Point: |
| `errorPage.requested_route` | Ruta solicitada: | Requested route: |
| `errorPage.http_status` | Estado HTTP: | HTTP status: |
| `errorPage.startup_detail` | Detalle de Arranque | Startup Details |
| `errorPage.base_dir` | BASE_DIR: | BASE_DIR: |
| `errorPage.binary` | Binary: | Binary: |

### `messages` (137 claves)

| Clave | Español (`es`) | English (`en`) |
| --- | --- | --- |
| `messages.cli.help_title` | PHP Desktop RS — Binario único (GUI + Developer Toolkit + CLI) | PHP Desktop RS — Single binary (GUI + Developer Toolkit + CLI) |
| `messages.cli.usage` | Uso: | Usage: |
| `messages.cli.launch_gui` |   ./app                                 Iniciar la aplicación de escritorio |   ./app                                 Start the desktop application |
| `messages.cli.open_toolkit` |   ./app toolkit                         Abrir el Developer Toolkit nativo |   ./app toolkit                         Open the native Developer Toolkit |
| `messages.cli.list_services` |   ./app services list                   Listar recetas y estado de servicios |   ./app services list                   List service recipes and status |
| `messages.cli.service_status` |   ./app services status                 Ver estado y puertos activos |   ./app services status                 Show active service status and ports |
| `messages.cli.install_service` |   ./app services install <nombre>       Instalar y registrar un servicio |   ./app services install <name>         Install and register a service |
| `messages.cli.remove_service` |   ./app services remove <nombre>        Eliminar un servicio de config.json |   ./app services remove <name>          Remove a service from config.json |
| `messages.startup.window_thread_failed` | No se pudo ejecutar la creación de ventana en el hilo principal: {} | Could not create the window on the main thread: {} |
| `messages.config.default_description` | Aplicación de escritorio PHP | PHP desktop application |
| `messages.service.install_started` | [INFO] Instalación portable de {} ({} / {}) | [INFO] Portable installation of {} ({} / {}) |
| `messages.service.init_failed` | [WARN] La inicialización devolvió el código {}: {} | [WARN] Initialization returned code {}: {} |
| `messages.service.waiting_binary` | [INFO] Inicialización en espera del binario portable. | [INFO] Initialization is waiting for the portable binary. |
| `messages.config.invalid` | [ERROR] config.json inválido | [ERROR] Invalid config.json |
| `messages.config.runtime_invalid` | [ERROR] runtime inválido en config.json | [ERROR] Invalid runtime section in config.json |
| `messages.config.runtime_services_invalid` | [ERROR] runtime.services inválido en config.json | [ERROR] Invalid runtime.services section in config.json |
| `messages.config.runtime_php_invalid` | [ERROR] runtime.php inválido | [ERROR] Invalid runtime.php section |
| `messages.config.runtime_php_env_invalid` | [ERROR] runtime.php.env inválido | [ERROR] Invalid runtime.php.env section |
| `messages.config.services_invalid` | [ERROR] services inválido en config.json | [ERROR] Invalid services section in config.json |
| `messages.config.php_invalid` | [ERROR] php inválido en config.json | [ERROR] Invalid php section in config.json |
| `messages.config.php_env_invalid` | [ERROR] php.env inválido en config.json | [ERROR] Invalid php.env section in config.json |
| `messages.network.health_check_address_invalid` | Dirección de health check inválida para {}: {} ({}) | Invalid health check address for {}: {} ({}) |
| `messages.service.binary_not_found` | No se encontró el binario del servicio {} en {} | Service binary {} was not found at {} |
| `messages.service.worker_running` | En ejecución (worker) | Running (worker) |
| `messages.service.running` | En ejecución | Running |
| `messages.server.binary_not_found` | No se encontró el binario de FrankenPHP en {} | FrankenPHP binary was not found at {} |
| `messages.server.document_root_not_found` | No se encontró document_root en {} | Document root was not found at {} |
| `messages.server.worker_script_not_found` | No se encontró worker_script en {} | Worker script was not found at {} |
| `messages.ipc.token_invalid` | Token IPC inválido | Invalid IPC token |
| `messages.app.state_unavailable` | Estado de aplicación no disponible | Application state is unavailable |
| `messages.navigation.back` | Atrás | Back |
| `messages.server.not_initialized` | FrankenPHP no está inicializado | FrankenPHP is not initialized |
| `messages.ipc.address_invalid` | Dirección IPC inválida: {} | Invalid IPC address: {} |
| `messages.ipc.connection_closed` | Conexión IPC cerrada: {} | IPC connection closed: {} |
| `messages.ipc.response_invalid` | Respuesta IPC inválida: {} | Invalid IPC response: {} |
| `messages.window.url_invalid` | URL inválida {}: {} | Invalid URL {}: {} |
| `messages.window.internal_url_invalid` | URL interna inválida: {} | Invalid internal URL: {} |
| `messages.window.popup_disabled` | Las subventanas están deshabilitadas en config.json. | Popup windows are disabled in config.json. |
| `messages.window.popup_url_invalid` | URL inválida para subventana {}: {} | Invalid popup window URL {}: {} |
| `messages.config.read_failed` | No se pudo leer el archivo de configuración {}: {} | Could not read configuration file {}: {} |
| `messages.config.parse_failed` | No se pudo analizar el archivo de configuración {}: {} | Could not parse configuration file {}: {} |
| `messages.service.element_invalid` | Elemento inválido en services[]: {} | Invalid item in services[]: {} |
| `messages.service.port_invalid` | Puerto inválido para el servicio {}. | Invalid service port {}. |
| `messages.config.json_invalid` | JSON inválido: {} | Invalid JSON: {} |
| `messages.config.root_not_object` | La raíz de config.json debe ser un objeto JSON. | config.json root must be a JSON object. |
| `messages.config.section_invalid` | Sección de configuración inválida: {} | Invalid configuration section: {} |
| `messages.tray.create_menu_failed` | No se pudo crear el menú de la bandeja: {} | Could not create tray menu: {} |
| `messages.bridge.file_selection_failed` | No se pudo recibir la selección de archivo: {} | Could not receive file selection: {} |
| `messages.shell.thread_failed` | Error en el hilo de ejecución de shell: {} | Shell execution thread failed: {} |
| `messages.runtime.guard_write_failed` | No se pudo escribir el guardián PHP temporal {}: {} | Could not write temporary PHP guard {}: {} |
| `messages.shortcut.print_failed` | No se pudo abrir el diálogo de impresión: {} | Could not open print dialog: {} |
| `messages.shortcut.window_action_unsupported` | Acción de ventana no compatible: {} | Unsupported window action: {} |
| `messages.shortcut.zoom_action_unsupported` | Acción de zoom no compatible: {} | Unsupported zoom action: {} |
| `messages.shortcut.devtools_action_unsupported` | Acción de herramientas de desarrollo no compatible: {} | Unsupported developer tools action: {} |
| `messages.window.main_not_found` | No se encontró la ventana principal. | Main window was not found. |
| `messages.shortcut.action_unsupported` | Acción de atajo no compatible: {} | Unsupported shortcut action: {} |
| `messages.protocol.scheme_empty` | protocol.scheme no puede estar vacío si protocol.enabled=true. | protocol.scheme cannot be empty when protocol.enabled=true. |
| `messages.protocol.destination_empty` | El destino está vacío. | Destination is empty. |
| `messages.protocol.registry_base_failed` | reg.exe no pudo registrar la clave base del protocolo. | reg.exe failed to register the protocol base key. |
| `messages.protocol.registry_command_failed` | reg.exe no pudo registrar el comando del protocolo. | reg.exe failed to register the protocol command. |
| `messages.config.window_context_invalid` | window.context_menu inválido: {} | Invalid window.context_menu: {} |
| `messages.config.window_tray_invalid` | window.tray inválido: {} | Invalid window.tray: {} |
| `messages.config.window_popup_invalid` | window.popup inválido: {} | Invalid window.popup: {} |
| `messages.config.window_shortcuts_invalid` | window.shortcuts inválido: {} | Invalid window.shortcuts: {} |
| `messages.log.status` | Estado | Status |
| `messages.log.action` | Acción | Action |
| `messages.log.route` | Ruta | Route |
| `messages.log.time` | Tiempo | Time |
| `messages.log.source` | Origen | Source |
| `messages.log.detail` | Detalle | Details |
| `messages.log.level` | Nivel | Level |
| `messages.log.runtime_action` | RUNTIME | RUNTIME |
| `messages.config.element_invalid` | Elemento inválido en services[]: {} | Invalid item in services[]: {} |
| `messages.config.executable_path_failed` | No se pudo resolver la ruta del ejecutable: {} | Could not resolve executable path: {} |
| `messages.config.executable_base_missing` | No se pudo determinar el directorio base del ejecutable. | Could not determine the executable base directory. |
| `messages.log.runtime_error` | Error del runtime | Runtime error |
| `messages.ipc.serialize_failed` | Error al serializar IPC: {} | Could not serialize IPC message: {} |
| `messages.ipc.send_failed` | Error al enviar IPC: {} | Could not send IPC message: {} |
| `messages.ipc.flush_failed` | Error al vaciar IPC: {} | Could not flush IPC stream: {} |
| `messages.ipc.read_failed` | Error al leer la respuesta IPC: {} | Could not read IPC response: {} |
| `messages.log.message` | Mensaje | Message |
| `messages.toolkit.ipc_socket_open_failed` | No se pudo abrir el socket IPC del Toolkit: {} | Could not open the Toolkit IPC socket: {} |
| `messages.toolkit.ipc_port_read_failed` | No se pudo leer el puerto IPC del Toolkit: {} | Could not read the Toolkit IPC port: {} |
| `messages.ipc.malformed_request` | Solicitud IPC malformada: {} | Malformed IPC request: {} |
| `messages.service.process_ended` | Proceso terminado ({}) | Process ended ({}) |
| `messages.service.status_check_failed` | No se pudo consultar el estado: {} | Could not check status: {} |
| `messages.toolkit.controller_unavailable` | No se pudo bloquear el controlador del Toolkit | Could not lock the Toolkit controller |
| `messages.toolkit.executable_path_failed` | No se pudo resolver la ruta del binario actual: {} | Could not resolve the current executable path: {} |
| `messages.toolkit.window_open_failed` | No se pudo abrir la ventana nativa del Developer Toolkit: {} | Could not open the native Developer Toolkit window: {} |
| `messages.service.start_failed` | No se pudo iniciar el servicio '{}' ({}): {} | Could not start service '{}' ({}): {} |
| `messages.log.error` | Error | Error |
| `messages.log.warning` | Advertencia | Warning |
| `messages.log.info` | Información | Info |
| `messages.services_cli.name_required_install` | [ERROR] Indica el nombre del servicio. Ej.: services install mariadb | [ERROR] Specify the service name. Example: services install mariadb |
| `messages.services_cli.name_required_remove` | [ERROR] Indica el nombre del servicio. Ej.: services remove mariadb | [ERROR] Specify the service name. Example: services remove mariadb |
| `messages.services_cli.unknown_command` | [ERROR] Subcomando desconocido: '{}'. Usa services --help. | [ERROR] Unknown subcommand '{}'. Use services --help. |
| `messages.services_cli.help_title` | PHP Desktop RS — Gestor portable de servicios | PHP Desktop RS — Portable service manager |
| `messages.services_cli.commands` | Comandos: | Commands: |
| `messages.services_cli.help_list` |   services list                     Lista recetas portables y estado actual |   services list                     List portable recipes and current status |
| `messages.services_cli.help_status` |   services status                   Muestra estado y puertos de servicios activos |   services status                   Show active service status and ports |
| `messages.services_cli.help_install` |   services install <nombre>         Prepara, inicializa y registra un servicio portable |   services install <name>           Prepare, initialize, and register a portable service |
| `messages.services_cli.help_remove` |   services remove <nombre> [--purge] Elimina un servicio de config.json y, opcionalmente, data/ |   services remove <name> [--purge]  Remove a service from config.json and optionally data/ |
| `messages.services_cli.available` | [INFO] Servicios portables disponibles ({} / {}): | [INFO] Available portable services ({} / {}): |
| `messages.services_cli.active` | ACTIVO | ACTIVE |
| `messages.services_cli.pending` | PENDIENTE | PENDING |
| `messages.services_cli.ready` | LISTO | READY |
| `messages.services_cli.available_badge` | DISPONIBLE | AVAILABLE |
| `messages.services_cli.port` | puerto | port |
| `messages.services_cli.none_configured` | [INFO] No hay servicios configurados en config.json. | [INFO] No services are configured in config.json. |
| `messages.services_cli.configured` | [INFO] Servicios configurados en config.json: | [INFO] Services configured in config.json: |
| `messages.services_cli.stopped` | DETENIDO | STOPPED |
| `messages.services_cli.no_port` | sin puerto | no port |
| `messages.services_cli.binary_ok` | binario: OK | binary: OK |
| `messages.services_cli.binary_missing` | binario: FALTA (/{}) | binary: MISSING (/{}) |
| `messages.services_cli.enabled` | habilitado | enabled |
| `messages.services_cli.removed` | [OK] Servicio '{}' eliminado de config.json. | [OK] Service '{}' removed from config.json. |
| `messages.services_cli.not_registered` | [WARN] El servicio '{}' no estaba registrado en config.json. | [WARN] Service '{}' was not registered in config.json. |
| `messages.services_cli.purge_failed` | [ERROR] No se pudieron eliminar los datos: {} | [ERROR] Could not remove service data: {} |
| `messages.services_cli.purged` | [OK] Datos eliminados de /server/{}/data. | [OK] Data removed from /server/{}/data. |
| `messages.services_cli.config_serialize_failed` | [ERROR] No se pudo serializar config.json: {} | [ERROR] Could not serialize config.json: {} |
| `messages.services_cli.config_save_failed` | [ERROR] No se pudo guardar config.json: {} | [ERROR] Could not save config.json: {} |
| `messages.services_cli.recipe_unknown` | [ERROR] Servicio '{}' desconocido. Usa services list. | [ERROR] Unknown service '{}'. Use services list. |
| `messages.services_cli.create_bin_failed` | [ERROR] No se pudo crear el directorio bin: {} | [ERROR] Could not create the bin directory: {} |
| `messages.services_cli.create_data_failed` | [ERROR] No se pudo crear el directorio data: {} | [ERROR] Could not create the data directory: {} |
| `messages.services_cli.create_extract_failed` | [ERROR] No se pudo crear la carpeta de destino: {} | [ERROR] Could not create the destination directory: {} |
| `messages.services_cli.archive_integrated` | [OK] La carpeta extraída '{}' se integró en /server/{}/. | [OK] Extracted folder '{}' was integrated into /server/{}/. |
| `messages.services_cli.binary_found` | [OK] Paso 1/3: Binario portable encontrado en /{} | [OK] Step 1/3: Portable binary found at /{} |
| `messages.services_cli.binary_missing_step` | [WARN] Paso 1/3: Falta el binario portable en /{} | [WARN] Step 1/3: Portable binary is missing at /{} |
| `messages.services_cli.direct_download` | [INFO] Descarga directa: {} | [INFO] Direct download: {} |
| `messages.services_cli.extract_and_retry` | [INFO] Extrae el archivo en /{} y pulsa Reintentar. | [INFO] Extract the archive to /{} and select Retry. |
| `messages.services_cli.data_initialized` | [OK] Paso 2/3: Datos inicializados en /server/{}/data. | [OK] Step 2/3: Data initialized in /server/{}/data. |
| `messages.services_cli.init_exec_failed` | [WARN] Paso 2/3: Error al ejecutar la inicialización: {} | [WARN] Step 2/3: Initialization failed: {} |
| `messages.services_cli.data_already_initialized` | [OK] Paso 2/3: Los datos de /server/{}/data ya están inicializados. | [OK] Step 2/3: Data in /server/{}/data is already initialized. |
| `messages.services_cli.data_ready` | [INFO] Paso 2/3: Datos listos en /server/{}/data. | [INFO] Step 2/3: Data is ready in /server/{}/data. |
| `messages.services_cli.service_enabled` | [OK] Paso 3/3: '{}' activado en config.json (puerto {}). | [OK] Step 3/3: '{}' enabled in config.json (port {}). |
| `messages.services_cli.service_pending` | [OK] Paso 3/3: '{}' registrado en config.json; falta el binario portable. | [OK] Step 3/3: '{}' registered in config.json; portable binary is pending. |
| `messages.log.ok` | Correcto | OK |
