#!/bin/sh
# Per-user Impresario installer for an extracted macOS/Linux release archive.
#
# Usage: ./install.sh [impresario install options...]
#
# The archive is a home-layout payload: bin/impresario and bin/impresario-connector
# for the host OS, Android agent APKs/hook, Apple tvOS/iOS agent products, TV
# stubs, fixtures and SDKs. This runs `impresario install --from` so the whole
# payload is copied under $IMPRESARIO_HOME (default ~/.impresario) with PATH
# setup, stubs, launchers and the persistent web console on port 55555
# (falling back to the next free port if it is busy). Logon autostart is only
# enabled when explicitly requested (`--autostart`).
set -eu

here="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"
for name in impresario impresario-connector; do
  if [ ! -f "$here/bin/$name" ]; then
    echo "install.sh: $here/bin/$name is missing; extract the whole archive first" >&2
    exit 1
  fi
done
chmod +x "$here/bin/impresario" "$here/bin/impresario-connector" 2>/dev/null || true
if [ ! -x "$here/bin/impresario" ]; then
  echo "install.sh: $here/bin/impresario is not executable; check the unzip tool preserved permissions" >&2
  exit 1
fi
exec "$here/bin/impresario" install --from "$here" "$@"
