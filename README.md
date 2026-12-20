# PHP Desktop RS

Runtime portable de aplicaciones de escritorio PHP impulsado por **Rust**, **Tauri v2** y **FrankenPHP**. La arquitectura SOLID corresponde al host nativo Rust; el contenido PHP es una aplicación de ejemplo reemplazable por el proyecto del usuario.

> **Documentación rápida para desarrolladores:**
> [Configuración de `config.json`](docs/configuration.md) ·
> [API de construcción, atajos e IPC](docs/api-and-shortcuts.md) ·
> [Servicios auxiliares (`services.example.json`)](docs/services.example.json) ·
> [Traducciones (i18n)](docs/translations.md) ·
> [Arquitectura SOLID](docs/architecture.md) ·
> [Compilación y Releases](docs/releasing.md)

## Características principales

- **Servidor embebido FrankenPHP:** Arranque automático en puerto libre local (`127.0.0.1`), soporte para modo clásico o *worker*, token de sesión efímero y guardián PHP (`auto_prepend_file`) para impedir accesos externos no autorizados.
- **Aplicación PHP del usuario:** FrankenPHP sirve la aplicación configurada en `www/`. El host Rust no requiere Mini-MVC ni asume un framework PHP específico; la plantilla del repositorio es solo una app de ejemplo.
- **Internacionalización nativa (`app.locale`):** Configura el idioma en el motor nativo (GTK/WebKitGTK, WebView2, WKWebView), `APP_LOCALE` en PHP, `document.documentElement.lang`, menú contextual y bandeja del sistema (`es`, `en`, `ja`, `de`, `pt`, `fr` o `auto`).
- **Compatible con cualquier framework PHP (`runtime.framework`):** Adaptadores SOLID integrados para **Laravel**, **Symfony**, **CakePHP**, **CodeIgniter 4**, **Slim**, **WordPress** y proyectos **custom**, más modo `app.debug` centralizado.
- **API declarativa de atajos (`ui.shortcuts`):** Atajos locales de ventana (`F11`, `Ctrl+R`, `Ctrl+P`, Zoom `Ctrl++`/`Ctrl+-`/`Ctrl+0`, `Ctrl+Shift+I`, `Ctrl+Shift+K`, `Ctrl+Q`), atajo global del sistema operativo (`global_toggle`) y disparadores personalizados hacia rutas PHP o `CustomEvent` en JS.
- **Menú contextual enriquecido y DevTools opcionales:** Menú localizado con atajos visibles, *Deshacer/Rehacer*, *Copiar enlace*, *Zoom*, *Pantalla completa*, *Inspeccionar código* y *Consola del navegador*.
- **Servicios auxiliares y protocolos:** Soporte para levantar/apagar servicios secundarios (MariaDB, PostgreSQL, etc.), bandeja del sistema, instancia única y *deep links* (`scheme://`).
- **Empaquetado reproducible:** Scripts listos para generar release portable (`.tar.gz` + `SHA256SUMS`) e instaladores `.deb`, `.rpm`, `.AppImage`, `PKGBUILD` y plantillas Windows/macOS.

## Arquitectura general

```mermaid
flowchart LR
    User["Usuario / WebView (Tauri v2)"] <--> Bridge["IPC Bridge & Shortcuts (Rust)"]
    Bridge --> Runtime["Runtime Manager (FrankenPHP + Services)"]
    Runtime --> PHP["Aplicación PHP del usuario (www/)"]
    Config["config.json"] --> Bridge
    Config --> Runtime
```

Consulta la documentación detallada en:
- [docs/configuration.md](docs/configuration.md) — Referencia completa de `config.json` (app, ventana, servidor, PHP y servicios).
- [docs/api-and-shortcuts.md](docs/api-and-shortcuts.md) — API de construcción, atajos de teclado (`window.shortcuts`), comandos IPC/Tauri y variables de entorno PHP.
- [docs/translations.md](docs/translations.md) — Referencia completa de las 305 claves i18n y guía para contribuir con nuevos idiomas.
- [docs/architecture.md](docs/architecture.md) — Arquitectura SOLID y ciclo de vida de procesos en Rust.
- [docs/releasing.md](docs/releasing.md) — Guía de compilación portable, paquetes y GitHub Releases.
- [docs/services.example.json](docs/services.example.json) — Ejemplo de servicios auxiliares (MariaDB / PostgreSQL).

## Estructura del proyecto

```text
php-desktop-rs/
├── config.json                 # Configuración principal de desarrollo
├── dist-template/              # Plantilla limpia de distribución portable
├── docs/                       # Documentación técnica y ejemplos
├── logo/                       # Activos gráficos (color y mono)
├── scripts/
│   ├── build-release.sh        # Compila, prueba y genera release portable + .tar.gz
│   └── package-app.sh          # Genera .deb, .rpm, .AppImage, PKGBUILD y plantillas
├── server/                     # Binario local de FrankenPHP (ignorado en Git)
│   └── .recipes/               # Recetas declarativas de servicios auxiliares
├── src/                        # Fallback mínimo requerido por Tauri frontendDist
├── src-tauri/
│   ├── Cargo.toml
│   ├── capabilities/
│   └── src/
│       ├── cli.rs              # Despacho de acciones CLI antes de iniciar Tauri
│       ├── constants.rs        # Constantes centralizadas (cero valores mágicos)
│       ├── error.rs            # AppError tipado en Rust puro
│       ├── lifecycle.rs        # Arranque, apagado limpio y deep links
│       ├── state.rs            # AppState (DIP) y ZoomController
│       ├── config/             # Esquema, cargador y normalización por sección
│       ├── i18n/               # LocaleResolver y catálogos JSON de la UI
│       ├── infra/              # Red (HealthChecker), procesos y temp_dir
│       ├── runtime/            # FrankenPHP, php_guard/, services/, service_cli/, pty, sandbox
│       ├── platform/           # Integración OS (desktop/{mod,linux,windows}) y señales POSIX
│       ├── ui/                 # window/, tray, icons, shortcuts/, context_menu/, devtools/, toolkit/
│       ├── bridge/             # Adaptadores delgados de comandos Tauri
│       └── lib.rs              # Único composition root
└── www/                        # App PHP de ejemplo, reemplazable por la del usuario
    ├── app/                    # Core, Config, Database, Domain, Infrastructure, Application, Http, View
    ├── public/index.php        # Front controller
    ├── storage/                # Almacenamiento local (ignorado en Git; se conserva .gitkeep)
    └── views/home.php          # Vista principal
```

## Requisitos previos

- **Rust** (toolchain estable) y dependencias de **Tauri v2** (`webkit2gtk-4.1`, `gtk3`, etc. en Linux).
- **FrankenPHP** ubicado en `server/frankenphp` (descargable desde [frankenphp.dev](https://frankenphp.dev/)). El binario no se versiona en Git por su tamaño (>100 MB).

## Qué se sube a Git y qué no

| Ruta / archivo | ¿Se sube? | Motivo |
| --- | --- | --- |
| `src-tauri/src/`, `src/`, `www/`, `docs/`, `scripts/`, `logo/` | Sí | Código fuente y recursos del proyecto |
| `config.json`, `dist-template/` | Sí | Configuración base y plantilla limpia de distribución |
| `server/.recipes/`, `server/.gitkeep` | Sí | Recetas declarativas; el directorio se conserva vacío |
| `LICENSE`, `README.md`, `.gitignore`, `.gitattributes` | Sí | Metadatos del repositorio |
| `server/frankenphp*` | No | Binario pesado descargable por separado (>100 MB) |
| `src-tauri/target/` | No | Artefactos de compilación |
| `release-portable/`, `dist-packages/`, `*.tar.gz`, `*.deb`, `*.rpm`, `*.AppImage` | No | Salidas de build/empaquetado (se publican en GitHub Releases) |
| `*.sqlite*`, `*.db`, `www/storage/*` (datos locales) | No | Datos/runtime local; solo se conserva `.gitkeep` |
| `.env*`, `logs/`, `*.log` | No | Secretos y archivos locales/temporales |
| `phpdesktop-chrome-*/` | No | Copia local de referencia del proyecto original; solo para desarrollo |
| `.vscode/*` (excepto `extensions.json`) | No | Configuración personal del editor |

## Inicio rápido

1. Coloca el binario de FrankenPHP en `server/frankenphp` y dale permisos de ejecución:
   ```bash
   chmod +x server/frankenphp
   ```
2. Ejecuta pruebas unitarias de Rust y validación sintáctica de la aplicación PHP de ejemplo:
   ```bash
   cd src-tauri && cargo test
   cd .. && find www -name '*.php' -print0 | xargs -0 -n1 ./server/frankenphp php-cli -l
   ```
3. Genera la release portable completa:
   ```bash
   ./scripts/build-release.sh
   ```
4. Ejecuta la aplicación portable:
   ```bash
   ./release-portable/app
   ```

### Modo desarrollo y Developer Toolkit

Si `app.debug` está en `true`, al iniciar se abre el Developer Toolkit. Los atajos están definidos en `window.shortcuts.actions`: `Ctrl+Shift+I` abre el inspector, `Ctrl+Shift+K` abre las DevTools del WebView y `Ctrl+Shift+D` alterna el Toolkit. Antes de distribuir la app, mantén `app.debug: false` en el `config.json` que acompaña al ejecutable.

Para compilar y ensamblar la app portable desde la raíz del repositorio:

```bash
./scripts/build-release.sh
```

`cargo build --release` solo compila el binario Rust; no lo copia a `release-portable/` ni genera el archivo `.tar.gz`.

## Autor

- **Andexer Arvelo** — <arvelofalcon@gmail.com>

## Licencia

Distribuido bajo licencia **MIT**. Ver [LICENSE](LICENSE).
