#!/bin/sh
# Per-user Impresario installer for an extracted macOS/Linux release archive.
#
# Usage: ./install.sh [impresario install options...]
#
# Copies the archive's binaries into $IMPRESARIO_HOME/bin (default
# ~/.impresario/bin) and runs `impresario install`: PATH setup, stub tests,
# launchers, Apple/Android agent discovery and the persistent web console on
# port 55555 (falling back to the next free port if it is busy). Logon
# autostart is only enabled when explicitly requested (`--autostart`).
set -eu

here="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"
for name in impresario impresario-connector; do
  if [ ! -f "$here/$name" ]; then
    echo "install.sh: $here/$name is missing; extract the whole archive first" >&2
    exit 1
  fi
done

home_root="${IMPRESARIO_HOME:-$HOME/.impresario}"
home_bin="$home_root/bin"
mkdir -p "$home_bin"
cp "$here/impresario" "$here/impresario-connector" "$home_bin/"
chmod +x "$home_bin/impresario" "$home_bin/impresario-connector"
exec "$home_bin/impresario" install "$@"
