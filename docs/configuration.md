# Referencia de `config.json` (API Unificada)

`config.json` vive junto al ejecutable y define toda la aplicación en 5 bloques simples y planos (`app`, `window`, `server`, `php`, `services`). Todas las claves son opcionales y tienen valores por defecto seguros (incluso `{}` es válido). Las rutas relativas se resuelven respecto al directorio base y se soporta `${BASE_DIR}`.

## Ejemplo completo mínimo

```json
{
  "app": {
    "name": "PHP Desktop RS",
    "id": "com.phpdesktop.app",
    "version": "1.0.0",
    "icon": "logo/logo.png",
    "locale": "es",
    "debug": false,
    "single_instance": true
  },
  "window": {
    "title": "PHP Desktop RS",
    "size": [1280, 800],
    "min_size": [800, 600],
    "center": true,
    "resizable": true,
    "devtools": false,
    "tray": false
  },
  "server": {
    "framework": "custom",
    "listen": ["127.0.0.1", 0],
    "root": "www/public",
    "entry": "index.php",
    "binary": "server/frankenphp",
    "worker_mode": false
  },
  "php": {
    "ini": {
      "memory_limit": "256M",
      "upload_max_filesize": "50M",
      "post_max_size": "50M"
    },
    "env": {
      "APP_ENV": "desktop",
      "DB_CONNECTION": "sqlite",
      "DB_DATABASE": "${BASE_DIR}/www/storage/database.sqlite"
    }
  },
  "services": {}
}
```

## Sección `app`

| Clave | Tipo | Descripción |
| --- | --- | --- |
| `name` | `string` | Nombre de la aplicación (también se usa como título por defecto de ventana y bandeja). |
| `id` | `string` | Identificador inverso (`com.empresa.app`), usado en `.desktop` y `StartupWMClass`. |
| `version` | `string` | Versión semántica (`1.0.0`). |
| `icon` | `string` | Ruta al icono PNG para ventana y bandeja (`icons: { app, tray }` si necesitas iconos distintos). |
| `locale` | `string` | Idioma (`"es"`, `"en"`, `"pt"`, `"ja"`, `"de"`, `"fr"`, `"auto"`). |
| `debug` | `bool` | Activa modo debug (`APP_DEBUG`, errores detallados, apertura automática del Dev Toolkit y atajos de desarrollo). Mantén `false` al distribuir una app de producción. |
| `log_file` | `string` | Ruta opcional para persistir logs del runtime en archivo (alias: `debugging.log_file`). |
| `log_level` | `string` | Nivel mínimo para escritura en archivo: `"debug"`, `"info"`, `"warn"`, `"error"` (alias: `debugging.log_level`). |
| `single_instance` | `bool` | Evita múltiples instancias simultáneas. |
| `protocol` | `string \| bool \| object` | Atajo: `"miapp"` registra el esquema `miapp://`; `false` lo desactiva. |

## Sección `window`

- `title`: Título de la ventana (por defecto hereda `app.name`).
- `size`: `[ancho, alto]` inicial (ej. `[1280, 800]`).
- `min_size`: `[min_ancho, min_alto]` (ej. `[800, 600]`).
- `max_size`: `[max_ancho, max_alto]` opcional (alias: `maximum_size`).
- `center`, `resizable`, `maximized`, `fullscreen`, `decorations`, `always_on_top`: banderas booleanas de ventana.
- `cache_path`: Directorio portable para caché, cookies y `localStorage` del WebView (alias: `chrome.cache_path`).
- `external_navigation`: `false` (por defecto) abre URLs cross-origin en el navegador del SO; `true` las permite dentro del WebView (alias: `chrome.external_navigation`).
- `external_drag`: Permite/bloquea *drag and drop* externo sobre la ventana (alias: `chrome.external_drag`).
- `enable_downloads`: Habilita/bloquea descargas en el WebView con registro de eventos en log (alias: `chrome.enable_downloads`).
- `devtools`: `true` habilita DevTools e inspección del navegador.
- `tray`: `true` habilita icono en la bandeja del sistema, o un objeto `{ "enabled": true, "minimize_to_tray": true, "tooltip": "..." }`.
- `context_menu`: `true`/`false` o un objeto con `allow_reload`, `allow_inspect`, `allow_console`, `allow_navigation`, `allow_print`, `allow_open_external`.
- `shortcuts`: `true`/`false` o un objeto para personalizar `global_toggle`, `actions` y `custom`.
- `popup`: `true`/`false` o un objeto con `fixed_title`, `icon`, `width`, `height`, `center`, `resizable`, `decorations`, `always_on_top`.

Con `app.debug: true`, los atajos predeterminados de desarrollo son `Ctrl+Shift+I` (inspector), `Ctrl+Shift+K` (DevTools del WebView) y `Ctrl+Shift+D` (Developer Toolkit). Se pueden cambiar en `window.shortcuts.actions`; `window.shortcuts.enabled: false` los desactiva.

## Sección `server`

- `framework`: `"custom"`, `"codeigniter"`, `"laravel"`, `"symfony"`, `"cakephp"`, `"slim"`, `"wordpress"`.
- `listen`: `["127.0.0.1", 0]` (`0` elige automáticamente un puerto libre).
- `root`: Directorio raíz HTTP (ej. `"www/public"`).
- `entry`: Archivo de entrada (ej. `"index.php"`).
- `index_files`: Lista ordenada de archivos índice para Caddy (ej. `["index.html", "index.php"]`).
- `404_handler`: Script PHP opcional para manejar errores 404 (ej. `"/pretty-urls.php"`).
- `hide_files`: Lista de patrones bloqueados con HTTP 404 (ej. `["/.env", "*.sqlite"]`).
- `binary`: Ruta al binario de FrankenPHP (ej. `"server/frankenphp"`).
- `worker_mode`: Activa modo worker persistente de FrankenPHP.
- `allow_external_browser`: Permite abrir la URL local fuera del WebView (desactivado por seguridad).

## Sección `php`

- `ini`: Directivas `php.ini` (`memory_limit`, `upload_max_filesize`, `post_max_size`, etc.).
- `env`: Variables de entorno pasadas a PHP y a la terminal embebida del Dev Toolkit.

## Sección `services`

Mapa declarativo respaldado automáticamente por las recetas en `server/.recipes/*.json`:

```json
"services": {
  "mariadb": true,
  "redis": { "enabled": true, "port": 6379 }
}
```

- `true` / `false`: activa o desactiva el servicio usando la receta de `server/.recipes/<nombre>.json`.
- Objeto `{ "enabled": true, "port": 3307 }`: sobrescribe solo lo que necesites (`port`, `binary`, `args`, `depends_on`, `env`, `required`).
- Compatibilidad retroactiva: las configuraciones heredadas con `ui.*` y `runtime.*` siguen cargándose automáticamente.
