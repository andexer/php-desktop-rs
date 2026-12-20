#!/usr/bin/env bash
set -euo pipefail

# Script reproducible para compilar php-desktop-rs y ensamblar la release portable
# lista para distribución o publicación en GitHub Releases.

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
RELEASE_DIR="$ROOT_DIR/release-portable"
OUT_DIR="$ROOT_DIR/dist-packages"
RESET_WWW="false"

POS_ARGS=()
for arg in "$@"; do
  if [ "$arg" = "--reset-www" ]; then
    RESET_WWW="true"
  else
    POS_ARGS+=("$arg")
  fi
done
if [ "${#POS_ARGS[@]}" -ge 1 ]; then RELEASE_DIR="${POS_ARGS[0]}"; fi
if [ "${#POS_ARGS[@]}" -ge 2 ]; then OUT_DIR="${POS_ARGS[1]}"; fi
CONFIG_SRC="$ROOT_DIR/dist-template/config.json"

if [ ! -f "$CONFIG_SRC" ]; then
  CONFIG_SRC="$ROOT_DIR/config.json"
fi

if [ ! -f "$CONFIG_SRC" ]; then
  echo "Error: no se encontró config.json en $ROOT_DIR ni en dist-template/" >&2
  exit 1
fi

json_get() {
  local key="$1"
  grep -m1 "\"${key}\"" "$CONFIG_SRC" | sed -E 's/.*"'"${key}"'"[[:space:]]*:[[:space:]]*"([^"]*)".*/\1/' || true
}

APP_SHORT_NAME="$(json_get short_name)"
[ -n "$APP_SHORT_NAME" ] || APP_SHORT_NAME="$(json_get name)"
APP_VERSION="$(json_get version)"
SAFE_NAME="$(echo "${APP_SHORT_NAME:-php-desktop-rs}" | tr '[:upper:]' '[:lower:]' | sed 's/[^a-z0-9._-]/-/g')"
APP_VERSION="${APP_VERSION:-1.0.0}"
ARCH="$(uname -m)"

echo "==> [1/4] Verificando comentarios Rust y ejecutando cargo test"
if grep -rn '^\s*//' "$ROOT_DIR/src-tauri/src/"; then
  echo "Error: se encontraron comentarios '//' en src-tauri/src/. Usa solo /* ... */." >&2
  exit 1
fi
(cd "$ROOT_DIR/src-tauri" && cargo test)

echo "==> [2/4] Compilando binario único release en Rust puro (app)"
(cd "$ROOT_DIR/src-tauri" && cargo build --release)

echo "==> [3/4] Ensamblando directorio portable en $RELEASE_DIR"
mkdir -p "$RELEASE_DIR/server"

# Reemplazo atómico del binario único Rust (GUI + subcomandos embebidos como `./app services`)
cp "$ROOT_DIR/src-tauri/target/release/php-desktop-rs" "$RELEASE_DIR/app.new"
chmod +x "$RELEASE_DIR/app.new"
mv -f "$RELEASE_DIR/app.new" "$RELEASE_DIR/app"
rm -f "$RELEASE_DIR/services"

# Copiar config.json si no existe ya en release-portable (preserva overrides locales del usuario)
if [ ! -f "$RELEASE_DIR/config.json" ]; then
  cp "$CONFIG_SRC" "$RELEASE_DIR/config.json"
fi

# Sincronizar aplicación PHP SOLO si release-portable/www no existe aún
# (o si se pasa --reset-www), para NUNCA sobrescribir la app del usuario (Laravel, CI4, Symfony, etc.)
if [ ! -d "$RELEASE_DIR/www" ] || [ "$RESET_WWW" = "true" ]; then
  rm -rf "$RELEASE_DIR/www"
  cp -a "$ROOT_DIR/www" "$RELEASE_DIR/www"
  find "$RELEASE_DIR/www" -name '*.sqlite*' -delete
else
  echo "    INFO: Se preserva $RELEASE_DIR/www existente (usa --reset-www si deseas restaurar la app inicial)."
fi

# Sincronizar logos limpios
rm -rf "$RELEASE_DIR/logo"
cp -a "$ROOT_DIR/logo" "$RELEASE_DIR/logo"

# Copiar recetas declarativas server/.recipes
if [ -d "$ROOT_DIR/server/.recipes" ]; then
  rm -rf "$RELEASE_DIR/server/.recipes"
  cp -a "$ROOT_DIR/server/.recipes" "$RELEASE_DIR/server/.recipes"
fi

# Copiar binario de FrankenPHP si existe en server/
if [ -f "$ROOT_DIR/server/frankenphp" ]; then
  if [ ! -f "$RELEASE_DIR/server/frankenphp" ] || ! cmp -s "$ROOT_DIR/server/frankenphp" "$RELEASE_DIR/server/frankenphp"; then
    cp "$ROOT_DIR/server/frankenphp" "$RELEASE_DIR/server/frankenphp.new"
    chmod +x "$RELEASE_DIR/server/frankenphp.new"
    mv -f "$RELEASE_DIR/server/frankenphp.new" "$RELEASE_DIR/server/frankenphp"
  fi
else
  echo "ADVERTENCIA: no se encontró $ROOT_DIR/server/frankenphp. Colócalo antes de distribuir." >&2
fi

echo "==> [4/4] Generando paquete portable .tar.gz y SHA256SUMS en $OUT_DIR"
mkdir -p "$OUT_DIR"
ARCHIVE_STAGE="$OUT_DIR/.portable-stage"
rm -rf "$ARCHIVE_STAGE"
mkdir -p "$ARCHIVE_STAGE/${SAFE_NAME}-${APP_VERSION}"
cp -a "$RELEASE_DIR/." "$ARCHIVE_STAGE/${SAFE_NAME}-${APP_VERSION}/"
find "$ARCHIVE_STAGE" -name '*.sqlite*' -delete

ARCHIVE_NAME="${SAFE_NAME}-v${APP_VERSION}-linux-${ARCH}.tar.gz"
tar -C "$ARCHIVE_STAGE" -czf "$OUT_DIR/$ARCHIVE_NAME" "${SAFE_NAME}-${APP_VERSION}"
rm -rf "$ARCHIVE_STAGE"

(cd "$OUT_DIR" && sha256sum "$ARCHIVE_NAME" > SHA256SUMS)

echo "==> Release lista:"
echo "    Portable dir : $RELEASE_DIR"
echo "    Archive      : $OUT_DIR/$ARCHIVE_NAME"
echo "    Checksums    : $OUT_DIR/SHA256SUMS"
