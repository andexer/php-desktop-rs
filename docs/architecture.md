# Arquitectura SOLID de PHP Desktop RS

La arquitectura mantenida por este proyecto vive en el host nativo **Rust/Tauri** (`src-tauri/src/`). El directorio `www/` es una aplicación de ejemplo y se trata como contenido del usuario: el host no depende de su framework ni prescribe su estructura interna.

## 1. Mapa real de módulos (`src-tauri/src/`)

| Módulo | Responsabilidad única (SRP) | Contratos / Patrones (OCP, ISP, DIP) |
| --- | --- | --- |
| `constants.rs` | Fuente única de constantes, claves de entorno, timeouts y defaults | Cero valores mágicos dispersos |
| `error.rs` | `AppError` en Rust puro (`Display`, `std::error::Error`, `From`) | Errores de dominio tipados sin dependencias externas |
| `state.rs` | `AppState` y `ZoomController` (`0.5..=3.0`) | Inyección de `Arc<dyn LocaleCatalog>`, `Arc<dyn DesktopIntegrator>` y `Arc<ShortcutDispatcher>` |
| `config/` | Esquema tipado (`schema/{mod,app,runtime,ui}.rs`), carga (`loader.rs`) y parser unificado (`unified/{mod,tests,sections/*}.rs`) | Trait `ConfigLoader` |
| `i18n/` | Resolución de locale (`mod.rs`), catálogo (`catalog.rs`) y locales `locales/{de,en,es,fr,ja,pt}.json` | Trait `LocaleCatalog: Send + Sync`, fallback a español |
| `infra/` | Health checks TCP (`net.rs`) y utilidades de procesos (`process.rs`) | Trait `HealthChecker: Send + Sync` |
| `platform/` | Integración con el SO (`desktop/{mod,linux,windows}.rs`: validación/apertura de URLs, protocolos, `.desktop`, Registry) y señales POSIX (`signals.rs`) | Traits segregados `SchemeRegistrar`, `DesktopEntryManager`, `UrlLauncher` y supertrait `DesktopIntegrator` (ISP) |
| `runtime/` | `server/` (FrankenPHP), `services/{mod,managed}.rs` (orquestación + RAII), `service_presets.rs`, `service_cli/` (CLI + `recipe.rs` + `install.rs`), `php_guard/{mod,ini,token}.rs`, `caddy.rs`, `log_stream.rs`, `pty_terminal.rs`, `shell.rs`, `terminal.rs`, `sandbox/` | Trait `ServicePreset`, `Arc<dyn HealthChecker>` inyectado, limpieza RAII, `discover_recipe_names` único |
| `bridge/` | Adaptadores delgados `#[tauri::command]` con helper `lock_state` | Delega a `AppState`, `platform::desktop` y `runtime` sin lanzar comandos SO directamente |
| `cli.rs` | Despacha subcomandos embebidos (`toolkit`, `services`, `help`) antes de iniciar Tauri | Mantiene `lib.rs` limpio |
| `lifecycle.rs` | Arranque, apagado limpio, deep links y errores fatales | Recibe `RuntimeDependencies` inyectado desde `lib.rs` |
| `ui/` | `window/{mod,policy,linux}.rs`, `tray.rs`, `icons.rs`, `shortcuts/{mod,handlers,global}.rs`, `webview_nav.rs`, `context_menu/`, `devtools/`, `keybindings/`, `toolkit/` (`ipc/`, `native_app/`, `terminal_widget/`, `model.rs`, `theme.rs`) | Traits `ShortcutActionHandler`, `DevtoolsController`, `WebviewNavigator`; `ShortcutDispatcher::with_handlers` (OCP) |
| `lib.rs` | **Único composition root**: instancia adaptadores concretos y ensambla `RuntimeDependencies` | Inversión de dependencias (DIP) |

## 2. Flujo de dependencias

```mermaid
flowchart TD
    Root["lib.rs (Composition Root)"] --> Lifecycle["lifecycle.rs"]
    Root --> Bridge["bridge/"]
    Root --> Cli["cli.rs"]
    Bridge --> State["state.rs (AppState)"]
    Lifecycle --> State
    State --> Runtime["runtime/"]
    State --> Ui["ui/"]
    Runtime --> Infra["infra/ (HealthChecker, process)"]
    Runtime --> Config["config/"]
    Runtime --> I18n["i18n/"]
    Ui --> Platform["platform/"]
    Ui --> I18n
```

## 3. Convenciones de código Rust
- Comentarios en `src-tauri/src/` en formato de bloque `/* ... */`.
- **0 `.unwrap()`** en código de producción (solo en bloques `#[cfg(test)]`).
- Sin duplicación de `generate_session_token` (`runtime::php_guard`), `discover_recipe_names` (`runtime::service_cli::recipe`) ni `open_external_url` (`platform::desktop`).
- `FrankenPhpServer` y `ServiceManager` dependen de `Arc<dyn HealthChecker>`, permitiendo tests unitarios con implementaciones fake.
- `ServiceManager` y `EmbeddedPtyTerminal` limpian y recolectan sus procesos hijos al cerrarse (RAII).
- Las etiquetas de interfaz viven en `src-tauri/src/i18n/locales/*.json` (compiladas con `include_str!`).
