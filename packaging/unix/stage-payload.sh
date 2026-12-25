#!/usr/bin/env bash
# Stage the home-layout payload used by the macOS and Linux installers.
#
# Usage:
#   packaging/unix/stage-payload.sh <platform> <impresario> <connector> \
#     <payload-dir> <android-dir> <android-hook-dir> <apple-dir>
#
# The output directory has the same layout as the Windows installer payload and
# `impresario install --from <dir>` expects:
#   bin/, agents/android/..., fixtures/tv-stub/build, fixtures/web,
#   sdk/{web,apple}, apple/products/{tvos,ios}
set -euo pipefail

if [ "$#" -ne 7 ]; then
  echo "usage: $0 <platform> <impresario> <connector> <payload-dir> <android-dir> <android-hook-dir> <apple-dir>" >&2
  exit 2
fi

platform="$1"
impresario_src="$2"
connector_src="$3"
payload="$4"
android_dir="$5"
android_hook_dir="$6"
apple_dir="$7"

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
repo_root="$(cd "$script_dir/../.." && pwd)"

for file in "$impresario_src" "$connector_src"; do
  if [ ! -f "$file" ]; then
    echo "stage-payload: missing binary $file" >&2
    exit 1
  fi
done

rm -rf "$payload"
mkdir -p \
  "$payload/bin" \
  "$payload/agents/android/agent/build/outputs/apk/debug" \
  "$payload/agents/android/agent-instrumentation/build/outputs/apk/debug" \
  "$payload/agents/android/agent-target-stub/build/outputs/apk/debug" \
  "$payload/agents/android/impresario-hook/build/outputs/aar" \
  "$payload/fixtures/tv-stub/build" \
  "$payload/fixtures/web" \
  "$payload/sdk/web" \
  "$payload/sdk/apple"

cp "$impresario_src" "$payload/bin/impresario"
cp "$connector_src" "$payload/bin/impresario-connector"
chmod +x "$payload/bin/impresario" "$payload/bin/impresario-connector"
payload_abs="$(cd "$payload" && pwd)"
impresario="$payload_abs/bin/impresario"

find_one() {
  local root="$1" name="$2" found
  if [ ! -d "$root" ]; then
    echo "stage-payload: missing directory $root" >&2
    exit 1
  fi
  found="$(find "$root" -type f -name "$name" 2>/dev/null | head -n 1 || true)"
  if [ -z "$found" ]; then
    echo "stage-payload: missing $name under $root" >&2
    exit 1
  fi
  printf '%s\n' "$found"
}

cp "$(find_one "$android_dir" agent-debug.apk)" \
  "$payload/agents/android/agent/build/outputs/apk/debug/agent-debug.apk"
cp "$(find_one "$android_dir" agent-instrumentation-debug.apk)" \
  "$payload/agents/android/agent-instrumentation/build/outputs/apk/debug/agent-instrumentation-debug.apk"
cp "$(find_one "$android_dir" agent-target-stub-debug.apk)" \
  "$payload/agents/android/agent-target-stub/build/outputs/apk/debug/agent-target-stub-debug.apk"
cp "$(find_one "$android_hook_dir" impresario-hook-debug.aar)" \
  "$payload/agents/android/impresario-hook/build/outputs/aar/impresario-hook-debug.aar"

stage_apple() {
  local name="$1" pattern="$2" host_app products source
  host_app="$(find "$apple_dir" -type d -name ImpresarioAgent.app 2>/dev/null | grep -Ei "$pattern" | head -n 1 || true)"
  if [ -z "$host_app" ]; then
    echo "stage-payload: missing $name ImpresarioAgent.app under $apple_dir" >&2
    exit 1
  fi
  products="$(dirname "$host_app")"
  source="$(cd "$products" && pwd)"
  IMPRESARIO_HOME="$payload_abs" "$impresario" apple products import "$source" --name "$name"
}
stage_apple tvos 'tvos|appletvos'
stage_apple ios 'iphoneos|build-ios'

# The TV stub packages are built with the packaged CLI itself so they match the
# `fixtures/tv-stub/build.ps1` output on Windows.
stub_work="$(mktemp -d "${TMPDIR:-/tmp}/impresario-stub.XXXXXX")"
cleanup() { rm -rf "$stub_work"; }
trap cleanup EXIT
for tv_platform in webos tizen; do
  stage="$stub_work/$tv_platform"
  mkdir -p "$stage"
  for shared in icon.png impresario-hook.js index.html media_sample.mp4 sample_image.png; do
    cp "$repo_root/fixtures/tv-stub/$shared" "$stage/$shared"
  done
  if [ "$tv_platform" = webos ]; then
    cp "$repo_root/fixtures/tv-stub/appinfo.json" "$stage/appinfo.json"
    output="$payload_abs/fixtures/tv-stub/build/stub.ipk"
  else
    cp "$repo_root/fixtures/tv-stub/config.xml" "$stage/config.xml"
    output="$payload_abs/fixtures/tv-stub/build/stub.wgt"
  fi
  (cd "$repo_root" && "$impresario" package "$tv_platform" "$stage" -o "$output" --plain --no-color)
done

cp -R "$repo_root/fixtures/web/." "$payload/fixtures/web/"
cp "$repo_root/sdk/web/impresario-hook.js" "$payload/sdk/web/impresario-hook.js"
cp "$repo_root/agents/apple/Sources/ImpresarioHook/ImpresarioHook.swift" \
  "$payload/sdk/apple/ImpresarioHook.swift"

required=(
  "$payload/bin/impresario"
  "$payload/bin/impresario-connector"
  "$payload/agents/android/agent/build/outputs/apk/debug/agent-debug.apk"
  "$payload/agents/android/agent-instrumentation/build/outputs/apk/debug/agent-instrumentation-debug.apk"
  "$payload/agents/android/agent-target-stub/build/outputs/apk/debug/agent-target-stub-debug.apk"
  "$payload/agents/android/impresario-hook/build/outputs/aar/impresario-hook-debug.aar"
  "$payload/fixtures/tv-stub/build/stub.ipk"
  "$payload/fixtures/tv-stub/build/stub.wgt"
  "$payload/fixtures/web/index.html"
  "$payload/sdk/web/impresario-hook.js"
  "$payload/sdk/apple/ImpresarioHook.swift"
  "$payload/apple/products/tvos/host.app/Info.plist"
  "$payload/apple/products/tvos/runner.app/Info.plist"
  "$payload/apple/products/tvos/stub.app/Info.plist"
  "$payload/apple/products/ios/host.app/Info.plist"
  "$payload/apple/products/ios/runner.app/Info.plist"
  "$payload/apple/products/ios/stub.app/Info.plist"
)
for file in "${required[@]}"; do
  if [ ! -f "$file" ]; then
    echo "stage-payload: payload is missing $file" >&2
    exit 1
  fi
done

echo "stage-payload: staged $platform payload in $payload_abs"
