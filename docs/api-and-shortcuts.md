# API de Construcción, Atajos de Teclado e IPC (`php-desktop-rs`)

Guía para desarrolladores que construyen aplicaciones de escritorio con **PHP** usando `php-desktop-rs`.

## 1. Atajos de teclado (`window.shortcuts`)

Los atajos se configuran en `config.json` dentro de `window.shortcuts`. Puedes desactivar todos con `"shortcuts": false` o personalizar cada acción por separado.

### Acciones y atajos por defecto

| Acción (`execute_shortcut_action`) | Clave en `window.shortcuts.actions` | Atajo por defecto | Notas |
| --- | --- | --- | --- |
| `fullscreen` | `fullscreen` | `F11` | Alterna pantalla completa |
| `reload` | `reload` | `Ctrl+R` | Recarga la página (`allow_reload`) |
| `force_reload` | `force_reload` | `Ctrl+Shift+R` | Recarga ignorando caché |
| `print` | `print` | `Ctrl+P` | Abre diálogo de impresión |
| `zoom_in` | `zoom_in` | `Ctrl++` | Aumenta zoom (hasta `3.0`) |
| `zoom_out` | `zoom_out` | `Ctrl+-` | Reduce zoom (hasta `0.5`) |
| `zoom_reset` | `zoom_reset` | `Ctrl+0` | Restablece zoom a `1.0` |
| `inspect` / `devtools` | `inspect` | `Ctrl+Shift+I` | Inspector (solo `app.debug: true`) |
| `console` | `console` | `Ctrl+Shift+K` | Consola DevTools (solo `app.debug: true`) |
| `toolkit` | `toolkit` | `Ctrl+Shift+D` | Developer Toolkit nativo (solo `app.debug: true`) |
| `minimize_to_tray` | `minimize_to_tray` | *(vacío)* | Oculta en bandeja si `tray` está activo |
| `quit` | `quit` | `Ctrl+Q` | Cierra la aplicación limpiamente |
| `back` / `forward` | *(navegación)* | `Alt+←` / `Alt+→` | Historial (`allow_navigation`) |

### Ejemplo en `config.json`

```json
{
  "window": {
    "shortcuts": {
      "enabled": true,
      "global_toggle": "Ctrl+Alt+P",
      "actions": {
        "fullscreen": "F11",
        "reload": "F5",
        "inspect": "F12",
        "minimize_to_tray": "Ctrl+M"
      },
      "custom": [
        {
          "keys": "Ctrl+Shift+N",
          "event": "app:new-document",
          "route": "/documents/new"
        }
      ]
    }
  }
}
```

- `global_toggle`: atajo global del sistema operativo para mostrar/ocultar la ventana principal.
- `custom`: lista de atajos propios con combinación `keys`, nombre de evento (`event`) o ruta interna (`route`).

---

## 2. API de comandos nativos (IPC / Tauri v2)

Desde el frontend de tu aplicación PHP puedes invocar los comandos nativos registrados en `src-tauri/src/bridge/`:

| Comando | Parámetros | Retorno | Uso |
| --- | --- | --- | --- |
| `pick_file` | — | `string \| null` | Diálogo nativo para seleccionar archivo |
| `save_file` | `{ suggestedName?: string }` | `string \| null` | Diálogo nativo para guardar archivo |
| `get_app_paths` | — | `{ base_dir, server_dir, www_dir, app_data_dir }` | Rutas reales de la app portable |
| `get_services_status` | — | `{ server, services }` | Estado del servidor FrankenPHP y servicios auxiliares |
| `restart_server` | — | `ServerStatus` | Reinicia FrankenPHP conservando puerto/token |
| `get_initial_deep_link` | — | `string \| null` | Obtiene el `scheme://...` recibido al arrancar |
| `execute_shortcut_action` | `{ action: string }` | `void` | Ejecuta cualquier acción de la tabla de atajos |
| `exec_runtime_shell` | `{ command: string, cwdMode?: string }` | `ShellCommandResult` | Ejecuta un comando en el entorno del runtime |
| `get_runtime_logs` | — | `RuntimeLogEntry[]` | Snapshot del buffer circular de logs |
| `clear_runtime_logs` | — | `void` | Limpia el buffer de logs |
| `open_external_url` | `{ url: string }` | `void` | Abre `http://`, `https://` o `mailto:` en el navegador del SO |
| `open_subwindow` | `{ url, title?, width?, height? }` | `string` (label) | Abre una ventana popup nativa |

---

## 3. Variables de entorno disponibles en PHP

El host Rust inyecta automáticamente en el proceso FrankenPHP/PHP:

| Variable | Descripción |
| --- | --- |
| `PHPDESKTOP_VERSION` / `PHP_DESKTOP_VERSION` | Versión configurada en `app.version` (o versión del paquete) |
| `PHP_DESKTOP_DEBUG` | `"true"` o `"false"` según `app.debug` |
| `PHP_DESKTOP_TOKEN` | Token efímero de sesión local (vacío si `allow_external_browser: true`) |
| `PHP_DESKTOP_DEEP_LINK` | URI `scheme://...` inicial cuando la app arranca por *deep link* |
| `PHP_INI_SCAN_DIR` | Directorio temporal con `99-php-desktop.ini` y `runtime_guard.php` |
| `TMP` / `TEMP` / `TMPDIR` | Directorio temporal escribible (con fallback seguro a `BASE_DIR/.runtime-tmp`) |

Ejemplo en PHP:

```php
<?php
$isDesktop = getenv('PHPDESKTOP_VERSION') !== false;
$version = getenv('PHPDESKTOP_VERSION') ?: 'web';
$isDebug = getenv('PHP_DESKTOP_DEBUG') === 'true';
$tempDir = sys_get_temp_dir();
```

---

## 4. Configuración relacionada

- Referencia completa de `config.json`: [configuration.md](configuration.md)
- Arquitectura interna Rust/SOLID: [architecture.md](architecture.md)
- Ejemplo de servicios auxiliares: [services.example.json](services.example.json)
