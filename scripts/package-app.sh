#!/usr/bin/env bash
set -euo pipefail

# Este archivo es un script shell (no Rust). Se incluyen comentarios descriptivos.
# El proyecto solicita comentarios de bloque solo para Rust; este script usa comentarios shell.

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
SOURCE_DIR="${1:-$ROOT_DIR/release-portable}"
OUT_DIR="${2:-$ROOT_DIR/dist-packages}"

if [ ! -d "$SOURCE_DIR" ]; then
  echo "No existe SOURCE_DIR: $SOURCE_DIR" >&2
  exit 1
fi

CONFIG_JSON="$SOURCE_DIR/config.json"
if [ ! -f "$CONFIG_JSON" ]; then
  echo "No se encontró config.json en $SOURCE_DIR" >&2
  exit 1
fi

need() {
  command -v "$1" >/dev/null 2>&1
}

json_get() {
  local expr="$1"
  python3 - "$CONFIG_JSON" "$expr" <<'PY'
import json,sys
path=sys.argv[2]
obj=json.load(open(sys.argv[1]))
cur=obj
for part in path.split('.'):
    if isinstance(cur, dict) and part in cur:
        cur=cur[part]
    else:
        cur=''
        break
if isinstance(cur, bool):
    print('true' if cur else 'false')
elif cur is None:
    print('')
else:
    print(cur)
PY
}

APP_ID="$(json_get app.id)"
APP_NAME="$(json_get app.name)"
APP_SHORT_NAME="$(json_get app.short_name)"
APP_VERSION="$(json_get app.version)"
APP_AUTHOR="$(json_get app.author)"
APP_DESCRIPTION="$(json_get app.description)"
APP_ICON="$(json_get app.icon)"
[ -n "$APP_ICON" ] || APP_ICON="$(json_get app.icons.app)"
APP_TRAY_ICON="$(json_get app.icons.tray)"
[ -n "$APP_TRAY_ICON" ] || APP_TRAY_ICON="$APP_ICON"
PROTOCOL_RAW="$(json_get app.protocol)"
PROTOCOL_ENABLED="$(json_get app.protocol.enabled)"
PROTOCOL_SCHEME="$(json_get app.protocol.scheme)"
if [ -z "$PROTOCOL_ENABLED" ] && [ -n "$PROTOCOL_RAW" ] && [ "$PROTOCOL_RAW" != "false" ] && [[ "$PROTOCOL_RAW" != \{* ]]; then
  PROTOCOL_ENABLED="true"
  PROTOCOL_SCHEME="$PROTOCOL_RAW"
fi
SIGNING_ENABLED="$(json_get build.signing.enabled)"
SIGNING_PUBLISHER_ID="$(json_get build.signing.publisher_id)"
SIGNING_WINDOWS_THUMBPRINT="$(json_get build.signing.windows_thumbprint)"
SIGNING_MACOS_IDENTITY="$(json_get build.signing.macos_identity)"

[ -n "$APP_ID" ] || APP_ID="com.phpdesktop.app"
[ -n "$APP_NAME" ] || APP_NAME="PHP Desktop RS"
[ -n "$APP_SHORT_NAME" ] || APP_SHORT_NAME="$APP_NAME"
[ -n "$APP_VERSION" ] || APP_VERSION="1.0.0"
[ -n "$APP_AUTHOR" ] || APP_AUTHOR="Andexer Arvelo <arvelofalcon@gmail.com>"
[ -n "$APP_DESCRIPTION" ] || APP_DESCRIPTION="Portable PHP desktop runtime"
[ -n "$APP_ICON" ] || APP_ICON="logo/logo.png"
[ -n "$APP_TRAY_ICON" ] || APP_TRAY_ICON="logo/logo.png"
[ -n "$PROTOCOL_SCHEME" ] || PROTOCOL_SCHEME="phpdesktop"

SAFE_NAME="$(echo "$APP_SHORT_NAME" | tr '[:upper:]' '[:lower:]' | sed 's/[^a-z0-9._-]/-/g')"
[ -n "$SAFE_NAME" ] || SAFE_NAME="php-desktop-rs"
ARCH_DEB="amd64"
ARCH_RPM="x86_64"

mkdir -p "$OUT_DIR"

echo "==> Empaquetando $APP_NAME ($APP_ID) v$APP_VERSION"
echo "    Source: $SOURCE_DIR"
echo "    Output: $OUT_DIR"

# Estructura común (payload instalado en /opt/<safe-name>)
STAGE_DIR="$OUT_DIR/.stage-${SAFE_NAME}"
PKGROOT="$STAGE_DIR/root"
rm -rf "$STAGE_DIR"
mkdir -p "$PKGROOT/opt/$SAFE_NAME" "$PKGROOT/usr/share/applications" "$PKGROOT/usr/share/icons/hicolor/512x512/apps"

cp -a "$SOURCE_DIR/." "$PKGROOT/opt/$SAFE_NAME/"
chmod +x "$PKGROOT/opt/$SAFE_NAME/app" || true
if [ -f "$PKGROOT/opt/$SAFE_NAME/server/frankenphp" ]; then
  chmod +x "$PKGROOT/opt/$SAFE_NAME/server/frankenphp" || true
fi

# Icono
ICON_SRC="$SOURCE_DIR/$APP_ICON"
if [ ! -f "$ICON_SRC" ] && [ -f "$ROOT_DIR/$APP_ICON" ]; then
  ICON_SRC="$ROOT_DIR/$APP_ICON"
fi
if [ -f "$ICON_SRC" ]; then
  cp "$ICON_SRC" "$PKGROOT/usr/share/icons/hicolor/512x512/apps/${SAFE_NAME}.png"
fi

# Desktop entry
DESKTOP_FILE="$PKGROOT/usr/share/applications/${APP_ID}.desktop"
{
  echo "[Desktop Entry]"
  echo "Type=Application"
  echo "Name=$APP_NAME"
  echo "Comment=$APP_DESCRIPTION"
  echo "Exec=/opt/$SAFE_NAME/app %u"
  echo "TryExec=/opt/$SAFE_NAME/app"
  echo "Icon=$SAFE_NAME"
  echo "Terminal=false"
  echo "Categories=Utility;Network;"
  echo "StartupWMClass=$APP_ID"
  if [ "$PROTOCOL_ENABLED" = "true" ] && [ -n "$PROTOCOL_SCHEME" ]; then
    echo "MimeType=x-scheme-handler/$PROTOCOL_SCHEME;"
  fi
} > "$DESKTOP_FILE"

# Wrapper en /usr/bin
mkdir -p "$PKGROOT/usr/bin"
cat > "$PKGROOT/usr/bin/$SAFE_NAME" <<WRAP
#!/usr/bin/env bash
exec "/opt/$SAFE_NAME/app" "$@"
WRAP
chmod +x "$PKGROOT/usr/bin/$SAFE_NAME"

# ---------------- DEB ----------------
if need dpkg-deb; then
  echo "==> Generando .deb"
  DEB_ROOT="$STAGE_DIR/deb"
  mkdir -p "$DEB_ROOT/DEBIAN"
  cp -a "$PKGROOT/." "$DEB_ROOT/"
  cat > "$DEB_ROOT/DEBIAN/control" <<CTRL
Package: $SAFE_NAME
Version: $APP_VERSION
Section: utils
Priority: optional
Architecture: $ARCH_DEB
Maintainer: $APP_AUTHOR
Description: $APP_DESCRIPTION
CTRL
  cat > "$DEB_ROOT/DEBIAN/postinst" <<'POST'
#!/usr/bin/env bash
set -e
if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database /usr/share/applications >/dev/null 2>&1 || true
fi
exit 0
POST
  chmod 755 "$DEB_ROOT/DEBIAN/postinst"
  dpkg-deb --build --root-owner-group "$DEB_ROOT" "$OUT_DIR/${SAFE_NAME}_${APP_VERSION}_${ARCH_DEB}.deb" >/dev/null
  echo "    OK: $OUT_DIR/${SAFE_NAME}_${APP_VERSION}_${ARCH_DEB}.deb"
else
  echo "==> Saltando .deb (dpkg-deb no instalado)"
fi

# ---------------- RPM ----------------
if need rpmbuild; then
  echo "==> Generando .rpm"
  RPMTOP="$STAGE_DIR/rpmbuild"
  mkdir -p "$RPMTOP"/{BUILD,RPMS,SOURCES,SPECS,SRPMS,BUILDROOT}
  TAR_NAME="${SAFE_NAME}-${APP_VERSION}.tar.gz"
  tar -C "$PKGROOT" -czf "$RPMTOP/SOURCES/$TAR_NAME" .
  cat > "$RPMTOP/SPECS/${SAFE_NAME}.spec" <<SPEC
Name:           $SAFE_NAME
Version:        $APP_VERSION
Release:        1%{?dist}
Summary:        $APP_DESCRIPTION
License:        MIT
BuildArch:      $ARCH_RPM
Source0:        $TAR_NAME

%description
$APP_DESCRIPTION

%prep
%setup -q -c -T

%build

%install
mkdir -p %{buildroot}
tar -xzf %{SOURCE0} -C %{buildroot}

%files
/opt/$SAFE_NAME
/usr/bin/$SAFE_NAME
/usr/share/applications/${APP_ID}.desktop
/usr/share/icons/hicolor/512x512/apps/${SAFE_NAME}.png

%post
if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database /usr/share/applications >/dev/null 2>&1 || true
fi

%changelog
* $(date '+%a %b %d %Y') $APP_AUTHOR - $APP_VERSION-1
- Automated package build
SPEC
  rpmbuild --define "_topdir $RPMTOP" -bb "$RPMTOP/SPECS/${SAFE_NAME}.spec" >/dev/null
  RPM_OUT="$(find "$RPMTOP/RPMS" -type f -name '*.rpm' | head -n 1 || true)"
  if [ -n "$RPM_OUT" ]; then
    cp "$RPM_OUT" "$OUT_DIR/"
    echo "    OK: $OUT_DIR/$(basename "$RPM_OUT")"
  else
    echo "    WARN: rpmbuild no produjo .rpm"
  fi
else
  echo "==> Saltando .rpm (rpmbuild no instalado)"
fi

# ---------------- AppImage ----------------
if need appimagetool; then
  echo "==> Generando .AppImage"
  APPDIR="$STAGE_DIR/${SAFE_NAME}.AppDir"
  mkdir -p "$APPDIR/usr/bin" "$APPDIR/usr/share/applications" "$APPDIR/usr/share/icons/hicolor/512x512/apps"
  cp -a "$PKGROOT/opt/$SAFE_NAME" "$APPDIR/opt-app"
  cat > "$APPDIR/AppRun" <<'APPRUN'
#!/usr/bin/env bash
HERE="$(dirname "$(readlink -f "${BASH_SOURCE[0]}")")"
exec "$HERE/opt-app/app" "$@"
APPRUN
  chmod +x "$APPDIR/AppRun"
  cp "$DESKTOP_FILE" "$APPDIR/${APP_ID}.desktop"
  cp "$DESKTOP_FILE" "$APPDIR/usr/share/applications/${APP_ID}.desktop"
  if [ -f "$ICON_SRC" ]; then
    cp "$ICON_SRC" "$APPDIR/${SAFE_NAME}.png"
    cp "$ICON_SRC" "$APPDIR/usr/share/icons/hicolor/512x512/apps/${SAFE_NAME}.png"
  fi
  (cd "$OUT_DIR" && ARCH=x86_64 appimagetool "$APPDIR" "${SAFE_NAME}-${APP_VERSION}-x86_64.AppImage" >/dev/null)
  echo "    OK: $OUT_DIR/${SAFE_NAME}-${APP_VERSION}-x86_64.AppImage"
else
  echo "==> Saltando .AppImage (appimagetool no instalado). Se dejó AppDir base en $STAGE_DIR si se requiere."
  APPDIR="$STAGE_DIR/${SAFE_NAME}.AppDir"
  mkdir -p "$APPDIR"
  cp -a "$PKGROOT/opt/$SAFE_NAME" "$APPDIR/opt-app"
  cat > "$APPDIR/AppRun" <<'APPRUN'
#!/usr/bin/env bash
HERE="$(dirname "$(readlink -f "${BASH_SOURCE[0]}")")"
exec "$HERE/opt-app/app" "$@"
APPRUN
  chmod +x "$APPDIR/AppRun"
  cp "$DESKTOP_FILE" "$APPDIR/${APP_ID}.desktop"
  if [ -f "$ICON_SRC" ]; then cp "$ICON_SRC" "$APPDIR/${SAFE_NAME}.png"; fi
  echo "    INFO: AppDir preparado en $APPDIR"
fi

# ---------------- PKGBUILD (Arch) ----------------
echo "==> Generando PKGBUILD (Arch Linux)"
ARCH_DIR="$OUT_DIR/arch"
mkdir -p "$ARCH_DIR"
tar -C "$PKGROOT" -czf "$ARCH_DIR/${SAFE_NAME}-${APP_VERSION}.tar.gz" .
cat > "$ARCH_DIR/PKGBUILD" <<PKG
# Maintainer: $APP_AUTHOR
pkgname=$SAFE_NAME
pkgver=$APP_VERSION
pkgrel=1
pkgdesc="$APP_DESCRIPTION"
arch=('x86_64')
url="https://github.com/andexer/php-desktop-rs"
license=('MIT')
depends=('webkit2gtk-4.1' 'gtk3')
source=("${SAFE_NAME}-${APP_VERSION}.tar.gz")
sha256sums=('SKIP')

package() {
  tar -xzf "\${srcdir}/${SAFE_NAME}-${APP_VERSION}.tar.gz" -C "\${pkgdir}"
}
PKG
echo "    OK: $ARCH_DIR/PKGBUILD"

# ---------------- Plantillas Windows/macOS ----------------
echo "==> Generando plantillas de empaquetado Windows/macOS"
TPL_DIR="$OUT_DIR/templates"
mkdir -p "$TPL_DIR/windows" "$TPL_DIR/macos"

cat > "$TPL_DIR/windows/installer.nsi" <<NSIS
; NSIS template (generado por scripts/package-app.sh)
!define APP_NAME "$APP_NAME"
!define APP_ID "$APP_ID"
!define APP_VERSION "$APP_VERSION"
!define APP_PUBLISHER "$APP_AUTHOR"
!define APP_EXE "app.exe"
!define PROTOCOL_SCHEME "$PROTOCOL_SCHEME"

OutFile "${SAFE_NAME}-${APP_VERSION}-setup.exe"
InstallDir "$PROGRAMFILES64\\${APP_NAME}"
RequestExecutionLevel admin

Section "Install"
  SetOutPath "$INSTDIR"
  File /r "${SOURCE_DIR}\\*.*"
  CreateShortCut "$DESKTOP\\${APP_NAME}.lnk" "$INSTDIR\\${APP_EXE}"
  WriteRegStr HKCU "Software\\Classes\\${PROTOCOL_SCHEME}" "" "URL:${APP_NAME} Protocol"
  WriteRegStr HKCU "Software\\Classes\\${PROTOCOL_SCHEME}" "URL Protocol" ""
  WriteRegStr HKCU "Software\\Classes\\${PROTOCOL_SCHEME}\\shell\\open\\command" "" '"$INSTDIR\\${APP_EXE}" "%1"'
SectionEnd
NSIS

cat > "$TPL_DIR/windows/README-signing.txt" <<SIGN
Signing metadata (from config.json):
- signing.enabled: $SIGNING_ENABLED
- signing.publisher_id: $SIGNING_PUBLISHER_ID
- signing.windows_thumbprint: $SIGNING_WINDOWS_THUMBPRINT

Example (Windows SDK signtool):
signtool sign /fd SHA256 /sha1 <THUMBPRINT> /tr http://timestamp.digicert.com /td SHA256 <installer-or-exe>
SIGN

cat > "$TPL_DIR/macos/Info.plist.template" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>$APP_NAME</string>
  <key>CFBundleDisplayName</key><string>$APP_NAME</string>
  <key>CFBundleIdentifier</key><string>$APP_ID</string>
  <key>CFBundleVersion</key><string>$APP_VERSION</string>
  <key>CFBundleShortVersionString</key><string>$APP_VERSION</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleExecutable</key><string>app</string>
  <key>CFBundleURLTypes</key>
  <array>
    <dict>
      <key>CFBundleURLName</key><string>$APP_ID</string>
      <key>CFBundleURLSchemes</key>
      <array><string>$PROTOCOL_SCHEME</string></array>
    </dict>
  </array>
</dict>
</plist>
PLIST

cat > "$TPL_DIR/macos/build-dmg-notes.txt" <<MAC
macOS packaging notes:
1. Build .app bundle with Contents/MacOS/app and Contents/Resources/.
2. Copy Info.plist.template to Contents/Info.plist and adjust icon keys.
3. Codesign:
   codesign --deep --force --options runtime --sign "$SIGNING_MACOS_IDENTITY" "MyApp.app"
4. Create DMG:
   hdiutil create -volname "$APP_NAME" -srcfolder "MyApp.app" -ov -format UDZO "${SAFE_NAME}-${APP_VERSION}.dmg"
5. Notarize/staple as required.

Signing metadata (from config.json):
- signing.enabled: $SIGNING_ENABLED
- signing.macos_identity: $SIGNING_MACOS_IDENTITY
- signing.publisher_id: $SIGNING_PUBLISHER_ID
MAC

echo "==> Plantillas listas en $TPL_DIR"
echo "==> Listo"
