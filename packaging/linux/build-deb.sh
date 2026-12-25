#!/usr/bin/env bash
# Build the unsigned x86_64 Debian/Ubuntu installer package.
#
# Usage: packaging/linux/build-deb.sh <payload-dir> <version> <output-dir>
#
# The package installs the home-layout payload under /usr/lib/impresario/payload,
# CLI wrappers in /usr/bin and an application-menu launcher. The launcher runs
# the per-user `impresario install --from` integration on first launch (or after
# an upgrade) and opens the persistent web console; logon autostart stays opt-in
# via `web-service autostart enable`.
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
    echo "build-deb: payload is missing $required" >&2
    exit 1
  fi
done

work="$(mktemp -d "${TMPDIR:-/tmp}/impresario-deb.XXXXXX")"
trap 'rm -rf "$work"' EXIT

pkg="$work/impresario"
mkdir -p \
  "$pkg/DEBIAN" \
  "$pkg/usr/lib/impresario" \
  "$pkg/usr/bin" \
  "$pkg/usr/share/applications"

cp -R "$payload_abs" "$pkg/usr/lib/impresario/payload"

cat > "$pkg/usr/bin/impresario" <<'WRAPPER'
#!/bin/sh
exec /usr/lib/impresario/payload/bin/impresario "$@"
WRAPPER
cat > "$pkg/usr/bin/impresario-connector" <<'WRAPPER'
#!/bin/sh
exec /usr/lib/impresario/payload/bin/impresario-connector "$@"
WRAPPER
cat > "$pkg/usr/bin/impresario-console" <<SCRIPT
#!/bin/sh
set -eu
payload="/usr/lib/impresario/payload"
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
chmod 755 \
  "$pkg/usr/bin/impresario" \
  "$pkg/usr/bin/impresario-connector" \
  "$pkg/usr/bin/impresario-console"

cat > "$pkg/usr/share/applications/impresario-console.desktop" <<'DESKTOP'
[Desktop Entry]
Type=Application
Name=Impresario Console
Comment=Open the Impresario web console
Exec=/usr/bin/impresario-console
Terminal=false
Categories=Development;
StartupNotify=true
DESKTOP
chmod 644 "$pkg/usr/share/applications/impresario-console.desktop"

installed_size="$(du -sk "$pkg/usr" | cut -f1)"
cat > "$pkg/DEBIAN/control" <<CONTROL
Package: impresario
Version: ${version}
Section: devel
Priority: optional
Architecture: amd64
Maintainer: Impresario
Depends: libc6 (>= 2.39), libgcc-s1, ca-certificates
Installed-Size: ${installed_size}
Description: Impresario web console and device automation CLI
 Impresario runs UI plays against devices, serves an embedded web console
 and ships the Android, Apple, webOS and Tizen agents in a home-layout
 payload that is integrated per user on first launch.
CONTROL
chmod 644 "$pkg/DEBIAN/control"

mkdir -p "$out"
package="$out/impresario-setup-linux-x64.deb"
rm -f "$package" "$package.sha256"
dpkg-deb --root-owner-group --build "$pkg" "$package"
(
  cd "$out"
  sha256sum impresario-setup-linux-x64.deb |
    tee impresario-setup-linux-x64.deb.sha256
)
