# Guía de Compilación, Empaquetado y Publicación (GitHub Releases)

## 1. Subir el código fuente a GitHub

El archivo `.gitignore` excluye automáticamente:
- `src-tauri/target/` (artefactos de compilación)
- Binarios pesados de FrankenPHP (`server/frankenphp*`, >100 MB; deben descargarse por separado)
- `phpdesktop-chrome-*/` (referencia local del proyecto original, no forma parte de este repo)
- Salidas de compilación y empaquetado (`release-portable/`, `dist-packages/`, `*.tar.gz`, `*.deb`, `*.rpm`, `*.AppImage`)
- Bases de datos SQLite locales (`*.sqlite*`), logs y archivos temporales

Antes de publicar, revisa también que no existan secretos (`.env*`) ni datos locales en `www/storage/`.

Pasos recomendados para inicializar y subir el repositorio:

```bash
git init
git add .
git status
git commit -m "chore: initial public release"
git branch -M main
git remote add origin https://github.com/andexer/php-desktop-rs.git
git push -u origin main
```

## 2. Generar la Release Portable

Ejecuta el script reproducible desde la raíz del proyecto:

```bash
./scripts/build-release.sh
```

Este script realiza automáticamente:
1. Verificación de comentarios `/* ... */` en Rust y ejecución de `cargo test`.
2. Compilación optimizada `cargo build --release`.
3. Ensamblaje de `release-portable/` con el binario `app`, `config.json`, `www/`, `logo/` y `server/frankenphp`.
4. Generación del paquete comprimido limpio (sin bases SQLite locales) en `dist-packages/`:
   - `php-desktop-rs-v1.0.0-linux-x86_64.tar.gz`
   - `SHA256SUMS`

Si `release-portable/config.json` ya existe, el script lo conserva junto con la aplicación PHP portable existente. Por eso, cambiar el `config.json` de la raíz no modifica una release portable ya creada. Para mostrar el Developer Toolkit en la app portable, activa `app.debug: true` en `release-portable/config.json` y vuelve a ejecutar el script. Desactiva `app.debug` antes de distribuir la aplicación.

## 3. Generar instaladores de sistema (opcional)

```bash
./scripts/package-app.sh
```

Genera en `dist-packages/` (según las herramientas instaladas en el sistema):
- Paquete `.deb` (Debian/Ubuntu)
- Paquete `.rpm` (Fedora/RHEL)
- `.AppImage` (o `AppDir` listo)
- `arch/PKGBUILD` (Arch Linux)
- Plantillas para Windows (NSIS) y macOS (`Info.plist.template`)

## 4. Publicar en GitHub Releases

1. Crea una etiqueta de versión:
   ```bash
   git tag -a v1.0.0 -m "Release v1.0.0"
   git push origin v1.0.0
   ```
2. En GitHub → **Releases** → **Draft a new release**, selecciona `v1.0.0` y adjunta los archivos generados dentro de `dist-packages/` (`*.tar.gz`, `SHA256SUMS` y los instaladores `.deb`/`.rpm`/`.AppImage` si los generaste).
