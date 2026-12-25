#!/usr/bin/env bash
# Build the unsigned universal macOS installer package.
#
# Usage: packaging/macos/build-pkg.sh <payload-dir> <version> <output-dir>
#
# The package installs the home-layout payload under
# /usr/local/lib/impresario/payload and an "Impresario Console.app" launcher in
# /Applications. The launcher performs the per-user `impresario install --from`
# integration on first launch (or after an upgrade) and opens the persistent web
# console; logon autostart stays opt-in via `web-service autostart enable`.
set -euo pipefail

if [ "$#" -ne 3 ]; then
  echo "usage: $0 <payload-dir> <version> <output-dir>" >&2
  exit 2
fi

payload="$1"
version="$2"
out="$3"
payload_abs="$(cd "$payload" && pwd)"

for required in README.md INSTALL.txt; do
  if [ ! -f "$payload_abs/$required" ]; then
    echo "build-pkg: payload is missing $required" >&2
    exit 1
  fi
done

work="$(mktemp -d "${TMPDIR:-/tmp}/impresario-pkg.XXXXXX")"
trap 'rm -rf "$work"' EXIT

pkgroot="$work/root"
app="$pkgroot/Applications/Impresario Console.app"
mkdir -p \
  "$pkgroot/usr/local/lib/impresario" \
  "$pkgroot/usr/local/bin" \
  "$app/Contents/MacOS"

ditto "$payload_abs" "$pkgroot/usr/local/lib/impresario/payload"

cat > "$pkgroot/usr/local/bin/impresario" <<'WRAPPER'
#!/bin/sh
exec /usr/local/lib/impresario/payload/bin/impresario "$@"
WRAPPER
cat > "$pkgroot/usr/local/bin/impresario-connector" <<'WRAPPER'
#!/bin/sh
exec /usr/local/lib/impresario/payload/bin/impresario-connector "$@"
WRAPPER
chmod 755 "$pkgroot/usr/local/bin/impresario" "$pkgroot/usr/local/bin/impresario-connector"

cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>Impresario Console</string>
  <key>CFBundleDisplayName</key><string>Impresario Console</string>
  <key>CFBundleIdentifier</key><string>com.impresario.console</string>
  <key>CFBundleExecutable</key><string>impresario-console</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleVersion</key><string>${version}</string>
  <key>CFBundleShortVersionString</key><string>${version}</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST

cat > "$app/Contents/MacOS/impresario-console" <<SCRIPT
#!/bin/sh
set -eu
payload="/usr/local/lib/impresario/payload"
version="${version}"
home="\${IMPRESARIO_HOME:-\$HOME/.impresario}"
stamp="\$home/.package-version"
if [ ! -x "\$home/bin/impresario" ] || [ "\$(cat "\$stamp" 2>/dev/null || true)" != "\$version" ]; then
  "\$payload/bin/impresario" install --from "\$payload" --no-launchers --no-start
  mkdir -p "\$home"
  printf '%s\n' "\$version" > "\$stamp"
  exec "\$home/bin/impresario" web-service restart --open
fi
exec "\$home/bin/impresario" web-service open
SCRIPT
chmod 755 "$app/Contents/MacOS/impresario-console"

mkdir -p "$out"
package="$out/impresario-setup-macos-universal.pkg"
rm -f "$package" "$package.sha256"
pkgbuild \
  --root "$pkgroot" \
  --identifier com.impresario.setup \
  --version "$version" \
  --install-location / \
  --ownership recommended \
  "$package"
(
  cd "$out"
  shasum -a 256 impresario-setup-macos-universal.pkg |
    tee impresario-setup-macos-universal.pkg.sha256
)
