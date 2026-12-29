#!/usr/bin/env bash
#
# T3-R9 / HD-6: validate managed Chromium on Linux, macOS and Windows using
# release binaries built in CI (never a local build).
#
# Usage:
#   scripts/validate-managed-chromium.sh <platform> <impresario> \
#     <impresario-connector> <evidence-dir>
#
# <platform> is the expected tools::current_platform() key: linux64,
# linux-arm64, mac-arm64, mac-x64 or win64. On Windows the script runs under
# Git Bash and accepts paths without the .exe suffix.
#
# The script:
#   * refuses a non-interactive managed download without --yes (exit 2, no
#     files created);
#   * installs the pinned Chrome for Testing build with --yes, checks
#     "checksum ok", and verifies tools list --json, doctor --json and a
#     headless web smoke play without system Chrome on PATH;
#   * runs the media fixture (Showing coverage/decoded/source + Player
#     Playing/DRM-disabled/position/duration/resolution/muted), the in-app
#     hook fixture (app_hook evidence) and an intentional missing-piece run
#     (CHECK_FAILED, verdict fail, not unverifiable);
#   * removes the managed payload and verifies a subsequent run fails with no
#     browser and without downloading anything.
#
# Only when IMPRESARIO_ALLOW_SYSTEM_SETUP=1 may the script make temporary
# host changes needed on CI runners:
#   * Linux: set kernel.apparmor_restrict_unprivileged_userns=0 via sudo
#     sysctl so Chrome's user-namespace sandbox works (never --no-sandbox),
#     and temporarily rename well-known system Chrome binaries while checking
#     the no-managed-install failure path;
#   * macOS: temporarily hide well-known /Applications Chrome/Chromium from
#     the no-managed-install check with sandbox-exec, or rename them via sudo
#     when sandbox-exec is unavailable;
#   * Windows: temporarily rename the well-known Chrome/Edge executables while
#     checking the no-managed-install failure path.
# All temporary changes are restored on exit and recorded in environment.txt
# and SUMMARY.md.
#
# Bash 3.2 compatible (macOS /bin/bash); JSON checks use Python 3.
set -euo pipefail
# Windows Python otherwise encodes stdout with the legacy code page (for
# example U+00B7 as the single byte 0xB7), which breaks UTF-8 evidence files.
export PYTHONUTF8=1
export PYTHONIOENCODING=utf-8

if [ "$#" -ne 4 ]; then
  echo "usage: $0 <linux64|linux-arm64|mac-arm64|mac-x64|win64> <impresario> <impresario-connector> <evidence-dir>" >&2
  exit 2
fi

EXPECTED_PLATFORM="$1"
IMPRESARIO_ARG="$2"
CONNECTOR_ARG="$3"
EVIDENCE_ARG="$4"

UNAME_S="$(uname -s)"
UNAME_M="$(uname -m)"
WINDOWS_HOST=0
case "$UNAME_S" in
  MINGW*|MSYS*|CYGWIN*) WINDOWS_HOST=1 ;;
esac

native_path() {
  if [ "$WINDOWS_HOST" = "1" ]; then
    cygpath -w "$1"
  else
    printf '%s\n' "$1"
  fi
}

if [ "$WINDOWS_HOST" = "1" ]; then
  if [ ! -f "$IMPRESARIO_ARG" ] && [ -f "$IMPRESARIO_ARG.exe" ]; then
    IMPRESARIO_ARG="$IMPRESARIO_ARG.exe"
  fi
  if [ ! -f "$CONNECTOR_ARG" ] && [ -f "$CONNECTOR_ARG.exe" ]; then
    CONNECTOR_ARG="$CONNECTOR_ARG.exe"
  fi
fi

for file in "$IMPRESARIO_ARG" "$CONNECTOR_ARG"; do
  if [ ! -f "$file" ]; then
    echo "validate-managed-chromium: missing binary $file" >&2
    exit 2
  fi
  if [ "$WINDOWS_HOST" != "1" ] && [ ! -x "$file" ]; then
    echo "validate-managed-chromium: binary is not executable: $file" >&2
    exit 2
  fi
done

abspath() {
  if [ "$WINDOWS_HOST" = "1" ]; then
    case "$1" in
      [A-Za-z]:*) set -- "$(cygpath -u "$1")" ;;
    esac
  fi
  case "$1" in
    /*) printf '%s\n' "$1" ;;
    *) printf '%s\n' "$(cd "$(dirname "$1")" && pwd)/$(basename "$1")" ;;
  esac
}

IMPRESARIO="$(abspath "$IMPRESARIO_ARG")"
CONNECTOR="$(abspath "$CONNECTOR_ARG")"

mkdir -p "$EVIDENCE_ARG"
EVIDENCE_DIR="$(cd "$EVIDENCE_ARG" && pwd)"
LOG_DIR="$EVIDENCE_DIR/logs"
mkdir -p "$LOG_DIR"
CHECKS_FILE="$EVIDENCE_DIR/checks.tsv"
: > "$CHECKS_FILE"

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
FIXTURES="$ROOT/fixtures/web"

WORK_ROOT="$(mktemp -d "${TMPDIR:-/tmp}/impresario-managed-chromium.XXXXXX")"
VALIDATION_HOME="$WORK_ROOT/impresario-home"
USER_HOME="$WORK_ROOT/user-home"
EMPTY_PATH="$WORK_ROOT/empty-path"
TMP_WORK="$WORK_ROOT/tmp"
WORKSPACE="$WORK_ROOT/workspace"
HIDDEN_CHROME_LIST="$WORK_ROOT/hidden-system-chrome.list"
mkdir -p "$VALIDATION_HOME" "$USER_HOME" "$EMPTY_PATH" "$TMP_WORK" "$WORKSPACE"
: > "$HIDDEN_CHROME_LIST"

SYSCTL_CHANGED=0
SANDBOX_SETUP="not determined"
SYSTEM_SETUP_ACTIONS="none"
SANDBOX_EXEC_PROFILE=""
PYTHON=""
RUNNER_USER="$(id -un)"
VALIDATION_HOME_NATIVE="$(native_path "$VALIDATION_HOME")"
USER_HOME_NATIVE="$(native_path "$USER_HOME")"
EMPTY_PATH_NATIVE="$(native_path "$EMPTY_PATH")"
TMP_WORK_NATIVE="$(native_path "$TMP_WORK")"
WORKSPACE_NATIVE="$(native_path "$WORKSPACE")"
FIXTURES_NATIVE="$(native_path "$FIXTURES")"
IMPRESARIO_NATIVE="$(native_path "$IMPRESARIO")"
CONNECTOR_NATIVE="$(native_path "$CONNECTOR")"

restore_hidden_chrome() {
  if [ -s "$HIDDEN_CHROME_LIST" ]; then
    while IFS='|' read -r original backup; do
      [ -n "$original" ] || continue
      if [ -e "$backup" ] || [ -L "$backup" ]; then
        if [ "$WINDOWS_HOST" = "1" ] || [ "$(id -u)" -eq 0 ]; then
          mv "$backup" "$original" || true
        else
          sudo -n mv "$backup" "$original" || true
        fi
      fi
    done < "$HIDDEN_CHROME_LIST"
    : > "$HIDDEN_CHROME_LIST"
  fi
}

restore_sysctl() {
  if [ "$SYSCTL_CHANGED" = "1" ]; then
    if [ "$(id -u)" -eq 0 ]; then
      sysctl -w kernel.apparmor_restrict_unprivileged_userns=1 >/dev/null 2>&1 || true
    else
      sudo -n sysctl -w kernel.apparmor_restrict_unprivileged_userns=1 >/dev/null 2>&1 || true
    fi
    SYSCTL_CHANGED=0
  fi
}

write_summary() {
  local status="$1"
  if [ -z "$PYTHON" ]; then
    {
      echo "# Managed Chromium validation - $EXPECTED_PLATFORM"
      echo
      echo "- Exit status: $status"
      echo "- Host: $UNAME_S $UNAME_M"
      echo "- Sandbox setup: $SANDBOX_SETUP"
      echo "- Temporary host actions: $SYSTEM_SETUP_ACTIONS"
      echo "- Python 3 was unavailable; see logs/ and checks.tsv."
    } > "$EVIDENCE_DIR/SUMMARY.md"
    return 0
  fi
  "$PYTHON" - "$status" "$EXPECTED_PLATFORM" "$UNAME_S" "$UNAME_M" \
    "$SANDBOX_SETUP" "$SYSTEM_SETUP_ACTIONS" "$(native_path "$EVIDENCE_DIR")" \
    "$(native_path "$CHECKS_FILE")" "$IMPRESARIO_NATIVE" "$CONNECTOR_NATIVE" <<'PY' || true
import sys
from pathlib import Path

(
    status,
    platform,
    uname_s,
    uname_m,
    sandbox_setup,
    system_actions,
    evidence_dir,
    checks_file,
    impresario,
    connector,
) = sys.argv[1:]

rows = []
check_path = Path(checks_file)
if check_path.is_file():
    for line in check_path.read_text(encoding="utf-8", errors="replace").splitlines():
        parts = line.split("\t", 2)
        if len(parts) == 3:
            rows.append(parts)
        elif len(parts) == 2:
            rows.append([parts[0], parts[1], ""])

def esc(text):
    return str(text).replace("|", "\\|").replace("\n", " ").replace("\t", " ")

lines = [
    f"# Managed Chromium validation — {platform}",
    "",
    f"- Exit status: {status}",
    f"- Host: {uname_s} {uname_m}",
    f"- Expected platform key: {platform}",
    f"- Sandbox setup: {sandbox_setup}",
    f"- Temporary host actions: {system_actions}",
    f"- Impresario binary: `{impresario}`",
    f"- Connector binary: `{connector}`",
    f"- Evidence directory: `{evidence_dir}`",
    "",
    "## Checks",
    "",
]
if rows:
    lines.append("| Check | Result | Detail |")
    lines.append("|---|---|---|")
    for name, result, detail in rows:
        lines.append(f"| {esc(name)} | {esc(result)} | {esc(detail)} |")
else:
    lines.append("No checks were recorded before the script stopped.")
if str(status) != "0":
    lines.append("")
    lines.append("The validation did not complete; inspect `logs/` and `environment.txt`.")
lines.append("")
Path(evidence_dir, "SUMMARY.md").write_text("\n".join(lines), encoding="utf-8")
PY
}

on_exit() {
  local status=$?
  trap - EXIT
  restore_hidden_chrome
  restore_sysctl
  write_summary "$status" || true
  if [ -n "$WORK_ROOT" ] && [ -d "$WORK_ROOT" ]; then
    rm -rf "$WORK_ROOT" || true
  fi
  exit "$status"
}
trap on_exit EXIT

record_check() {
  printf '%s\t%s\t%s\n' "$1" "$2" "$3" >> "$CHECKS_FILE"
}

fail_check() {
  record_check "$1" "fail" "$2"
  echo "validate-managed-chromium: $1: $2" >&2
  exit 1
}

for candidate in python3 python; do
  resolved="$(command -v "$candidate" 2>/dev/null || true)"
  if [ -n "$resolved" ] && "$resolved" -c 'import sys; raise SystemExit(0 if sys.version_info[0] == 3 else 1)' >/dev/null 2>&1; then
    PYTHON="$resolved"
    break
  fi
done
if [ -z "$PYTHON" ] && [ -x /usr/bin/python3 ]; then
  if /usr/bin/python3 -c 'import sys; raise SystemExit(0 if sys.version_info[0] == 3 else 1)' >/dev/null 2>&1; then
    PYTHON="/usr/bin/python3"
  fi
fi
if [ -z "$PYTHON" ]; then
  fail_check "environment" "Python 3 is required to validate JSON evidence"
fi

for file in \
  "$FIXTURES/index.html" \
  "$FIXTURES/media.html" \
  "$FIXTURES/hook.html" \
  "$FIXTURES/sample.webm" \
  "$FIXTURES/sample.png" \
  "$ROOT/sdk/web/impresario-hook.js"; do
  if [ ! -f "$file" ]; then
    fail_check "environment" "missing fixture file $file"
  fi
done

case "$UNAME_S-$UNAME_M" in
  Linux-x86_64) HOST_PLATFORM="linux64" ;;
  Linux-aarch64|Linux-arm64) HOST_PLATFORM="linux-arm64" ;;
  Darwin-arm64) HOST_PLATFORM="mac-arm64" ;;
  Darwin-x86_64) HOST_PLATFORM="mac-x64" ;;
  MINGW*-x86_64|MINGW*-amd64|MSYS*-x86_64|CYGWIN*-x86_64) HOST_PLATFORM="win64" ;;
  *) fail_check "environment" "unsupported host $UNAME_S $UNAME_M" ;;
esac
if [ "$HOST_PLATFORM" != "$EXPECTED_PLATFORM" ]; then
  fail_check "environment" "host maps to $HOST_PLATFORM, expected $EXPECTED_PLATFORM"
fi

if [ "$UNAME_S" = "Linux" ] && [ -r /proc/sys/kernel/apparmor_restrict_unprivileged_userns ]; then
  before="$(cat /proc/sys/kernel/apparmor_restrict_unprivileged_userns)"
  if [ "$before" = "1" ]; then
    if [ "${IMPRESARIO_ALLOW_SYSTEM_SETUP:-}" = "1" ]; then
      if [ "$(id -u)" -eq 0 ]; then
        sysctl -w kernel.apparmor_restrict_unprivileged_userns=0 >"$LOG_DIR/sandbox-setup.log" 2>&1 ||
          fail_check "sandbox-setup" "sudo sysctl syscall failed"
      else
        sudo -n sysctl -w kernel.apparmor_restrict_unprivileged_userns=0 >"$LOG_DIR/sandbox-setup.log" 2>&1 ||
          fail_check "sandbox-setup" "sudo -n sysctl -w kernel.apparmor_restrict_unprivileged_userns=0 failed"
      fi
      after="$(cat /proc/sys/kernel/apparmor_restrict_unprivileged_userns)"
      if [ "$after" != "0" ]; then
        fail_check "sandbox-setup" "kernel.apparmor_restrict_unprivileged_userns stayed $after"
      fi
      SYSCTL_CHANGED=1
      SANDBOX_SETUP="kernel.apparmor_restrict_unprivileged_userns 1 -> 0 via sysctl (explicit IMPRESARIO_ALLOW_SYSTEM_SETUP=1); Chrome runs with its sandbox, never --no-sandbox"
      SYSTEM_SETUP_ACTIONS="Linux: set kernel.apparmor_restrict_unprivileged_userns=0 (restored on exit)"
    else
      SANDBOX_SETUP="kernel.apparmor_restrict_unprivileged_userns=1 left unchanged; set IMPRESARIO_ALLOW_SYSTEM_SETUP=1 to allow the sysctl workaround (Chrome is never started with --no-sandbox)"
    fi
  else
    SANDBOX_SETUP="kernel.apparmor_restrict_unprivileged_userns=$before (no change needed; Chrome runs with its sandbox)"
  fi
elif [ "$UNAME_S" = "Linux" ]; then
  SANDBOX_SETUP="kernel.apparmor_restrict_unprivileged_userns not present (no change needed; Chrome runs with its sandbox)"
elif [ "$WINDOWS_HOST" = "1" ]; then
  SANDBOX_SETUP="Windows: no sysctl/sandbox-exec change needed; AppContainer ACLs are applied during extraction (Chrome runs with its sandbox, never --no-sandbox)"
elif [ "$UNAME_S" = "Darwin" ]; then
  SANDBOX_SETUP="macOS: no host sandbox setup needed (Chrome runs with its sandbox, never --no-sandbox)"
else
  SANDBOX_SETUP="no sandbox change on $UNAME_S $UNAME_M"
fi

{
  echo "date_utc: $(date -u '+%Y-%m-%dT%H:%M:%SZ')"
  echo "uname: $(uname -a)"
  echo "platform: $HOST_PLATFORM"
  echo "expected_platform: $EXPECTED_PLATFORM"
  echo "user: $RUNNER_USER"
  echo "sandbox_setup: $SANDBOX_SETUP"
  echo "allow_system_setup: ${IMPRESARIO_ALLOW_SYSTEM_SETUP:-0}"
  echo "impresario_home: $VALIDATION_HOME_NATIVE"
  echo "sanitized_path: $EMPTY_PATH_NATIVE"
  echo "workspace: $WORKSPACE_NATIVE"
  echo "impresario_binary: $IMPRESARIO_NATIVE"
  echo "connector_binary: $CONNECTOR_NATIVE"
  if [ "$UNAME_S" = "Darwin" ]; then
    echo "sw_vers:"
    sw_vers 2>&1 | sed 's/^/  /' || true
  fi
} > "$EVIDENCE_DIR/environment.txt"

"$IMPRESARIO" --version > "$LOG_DIR/impresario-version.txt" 2>&1 ||
  fail_check "environment" "impresario --version failed"
"$CONNECTOR" --version > "$LOG_DIR/connector-version.txt" 2>&1 ||
  fail_check "environment" "impresario-connector --version failed"

CLEAN_ENV=(
  env -i
  "HOME=$USER_HOME_NATIVE"
  "USERPROFILE=$USER_HOME_NATIVE"
  "IMPRESARIO_HOME=$VALIDATION_HOME_NATIVE"
  "PATH=$EMPTY_PATH_NATIVE"
  "TMPDIR=$TMP_WORK_NATIVE"
  "TMP=$TMP_WORK_NATIVE"
  "TEMP=$TMP_WORK_NATIVE"
  "LANG=C"
  "LC_ALL=C"
  "TZ=UTC"
  "USER=$RUNNER_USER"
  "LOGNAME=$RUNNER_USER"
  "IMPRESARIO_CONNECTOR_BIN=$CONNECTOR_NATIVE"
)
if [ "$WINDOWS_HOST" = "1" ]; then
  WINDOWS_SYSTEM_ROOT="${SYSTEMROOT:-${WINDIR:-C:\\Windows}}"
  case "$WINDOWS_SYSTEM_ROOT" in
    /*) WINDOWS_SYSTEM_ROOT="$(native_path "$WINDOWS_SYSTEM_ROOT")" ;;
  esac
  WINDOWS_COMSPEC="${COMSPEC:-$WINDOWS_SYSTEM_ROOT\\System32\\cmd.exe}"
  CLEAN_ENV+=(
    "SystemRoot=$WINDOWS_SYSTEM_ROOT"
    "WINDIR=$WINDOWS_SYSTEM_ROOT"
    "ComSpec=$WINDOWS_COMSPEC"
    "PATHEXT=${PATHEXT:-.COM;.EXE;.BAT;.CMD}"
    "LOCALAPPDATA=$USER_HOME_NATIVE"
    "APPDATA=$USER_HOME_NATIVE"
    "USERNAME=$RUNNER_USER"
  )
fi

run_imp() {
  if [ -n "$SANDBOX_EXEC_PROFILE" ]; then
    "${CLEAN_ENV[@]}" /usr/bin/sandbox-exec -f "$SANDBOX_EXEC_PROFILE" \
      "$IMPRESARIO" --workspace "$WORKSPACE_NATIVE" "$@"
  else
    "${CLEAN_ENV[@]}" "$IMPRESARIO" --workspace "$WORKSPACE_NATIVE" "$@"
  fi
}

ASSERT_HELPER="$WORK_ROOT/assert_checks.py"
cat > "$ASSERT_HELPER" <<'PY'
import json
import os
import sys
from pathlib import Path


def fail(message):
    raise AssertionError(message)


def load_json(path):
    try:
        return json.loads(Path(path).read_text(encoding="utf-8"))
    except Exception as error:
        fail(f"cannot read JSON {path}: {error}")


def require(condition, message):
    if not condition:
        fail(message)


def all_steps(report):
    for device in report.get("devices", []):
        for play in device.get("plays", []):
            for act in play.get("acts", []):
                for attempt in act.get("attempts", []):
                    for stage in attempt.get("stages", []):
                        for step in stage.get("steps", []):
                            yield step


def verdicts(probe):
    return {item["claim"]: item for item in probe.get("verdicts", [])}


def sources(probe):
    return {item.get("source") for item in probe.get("evidence", [])}


def require_probe_verdicts(probe, claims, expected="pass"):
    table = verdicts(probe)
    for claim in claims:
        require(claim in table, f"missing verdict {claim}: {sorted(table)}")
        got = table[claim].get("verdict")
        require(got == expected, f"{claim} verdict is {got}, expected {expected}")


def require_passed_report(report, label):
    require(report.get("schema_version") == 3, "report schema_version is not 3")
    require(report.get("status") == "passed", f"{label} status is {report.get('status')}")
    require(report.get("exit_code") == 0, f"{label} exit_code is {report.get('exit_code')}")
    steps = list(all_steps(report))
    require(steps, f"{label} report has no steps")
    for step in steps:
        require(
            step.get("status") == "passed",
            f"{label} has a {step.get('status')} step: {step.get('source')}",
        )
    return steps


def cmd_tools_before(path, platform):
    doc = load_json(path)
    chromium = doc.get("chromium")
    require(isinstance(chromium, dict), "tools list --json has no chromium object")
    require(chromium.get("platform") == platform, f"platform is {chromium.get('platform')}")
    require(chromium.get("installed") is None, "chromium is unexpectedly installed")
    require(str(chromium.get("url", "")).startswith("https://"), "url is not https")
    require(len(str(chromium.get("sha256", ""))) == 64, "sha256 is not 64 hex chars")
    print(
        "chromium %s (%s) pinned with sha256 %s; installed=null"
        % (chromium.get("version"), platform, chromium.get("sha256"))
    )


def cmd_tools_after(path, home, platform, out_path):
    doc = load_json(path)
    chromium = doc.get("chromium")
    require(isinstance(chromium, dict), "tools list --json has no chromium object")
    require(chromium.get("platform") == platform, f"platform is {chromium.get('platform')}")
    installed = chromium.get("installed")
    require(isinstance(installed, str) and installed, "installed is null after install")
    binary = Path(installed)
    require(binary.is_file(), f"installed binary is missing: {installed}")
    if os.name == "posix":
        require(os.access(installed, os.X_OK), f"installed binary is not executable: {installed}")
    expected_root = Path(home).resolve() / "tools" / "chromium" / str(chromium.get("version")) / platform
    require(
        binary.resolve().is_relative_to(expected_root),
        f"installed binary {installed} is outside {expected_root}",
    )
    Path(out_path).write_text(installed + "\n", encoding="utf-8")
    print(f"installed at {installed} (executable, under tools/chromium/{chromium.get('version')}/{platform})")


def cmd_doctor(path, platform, connector):
    doc = load_json(path)
    require(doc.get("ok") is True, f"doctor ok is {doc.get('ok')}: {doc.get('config_errors')} {doc.get('device_errors')}")
    web = next((p for p in doc.get("platforms", []) if p.get("platform") == "web"), None)
    require(web is not None, "doctor has no web platform entry")
    require(web.get("status") == "ready", f"web status is {web.get('status')}")
    found = [str(item) for item in web.get("found", [])]
    browser = [item for item in found if item.startswith("browser:")]
    require(len(browser) == 1, f"expected one browser finding, got {browser}")
    require(
        "managed (tools/chromium)" in browser[0],
        f"browser is not the managed build: {browser[0]}",
    )
    require("system browser" not in browser[0], f"system browser leaked in: {browser[0]}")
    require(
        any("impresario-connector" in item or connector in item for item in found),
        f"connector finding missing: {found}",
    )
    devices = web.get("devices", [])
    expected_detail = "launch \u00b7 launch:headless"
    require(
        any(
            device.get("name") == "web"
            and device.get("status") == "ready"
            and device.get("detail") == expected_detail
            for device in devices
        ),
        f"web device detail is not {expected_detail!r}: {devices}",
    )
    tool = next((t for t in doc.get("tools", []) if t.get("name") == "chromium"), None)
    require(tool is not None and tool.get("status") == "ready", f"tools chromium is not ready: {tool}")
    require("installed at" in str(tool.get("detail", "")), f"tools detail is {tool.get('detail')}")
    print(f"web ready; {browser[0]}; device detail {expected_detail!r}; platform={platform}")


def cmd_smoke_report(path):
    report = load_json(path)
    steps = require_passed_report(report, "smoke")
    require(len(steps) >= 3, f"smoke expected at least 3 steps, got {len(steps)}")
    print(f"status=passed schema=3 steps={len(steps)}")


def cmd_media_report(path):
    report = load_json(path)
    steps = require_passed_report(report, "media")
    probe_steps = [(step, step["probe"]) for step in steps if step.get("probe")]

    player = None
    showing_video = None
    showing_poster = None
    for step, probe in probe_steps:
        claims = set(verdicts(probe))
        if "state=Playing" in claims and "drm.enabled=false" in claims:
            player = probe
        if "showing.coverage>=5%" in claims and "showing.source~sample.webm" in claims:
            showing_video = probe
        if "showing.coverage>=5%" in claims and "showing.source~sample.png" in claims:
            showing_poster = probe

    require(player is not None, "media run has no Player probe")
    require_probe_verdicts(
        player,
        [
            "state=Playing",
            "drm.enabled=false",
            "property.position",
            "property.duration",
            "property.resolution",
            "property.muted",
        ],
    )
    require("html_media" in sources(player), f"Player sources missing html_media: {sources(player)}")

    require(showing_video is not None, "media run has no Showing probe for sample.webm")
    require_probe_verdicts(
        showing_video,
        [
            "showing=present",
            "showing.coverage>=5%",
            "showing.decoded=true",
            "showing.source~sample.webm",
        ],
    )
    video_sources = sources(showing_video)
    require(
        {"screenshot_region", "html_media", "dom"} <= video_sources,
        f"video Showing sources are {sorted(video_sources)}",
    )

    require(showing_poster is not None, "media run has no Showing probe for sample.png")
    require_probe_verdicts(
        showing_poster,
        [
            "showing=present",
            "showing.coverage>=5%",
            "showing.decoded=true",
            "showing.source~sample.png",
        ],
    )
    poster_sources = sources(showing_poster)
    require(
        {"screenshot_region", "dom"} <= poster_sources,
        f"poster Showing sources are {sorted(poster_sources)}",
    )

    all_sources = set()
    for _, probe in probe_steps:
        all_sources |= sources(probe)
    require(
        {"screenshot_region", "html_media", "dom"} <= all_sources,
        f"media evidence sources are {sorted(all_sources)}",
    )
    print(
        "status=passed schema=3 steps=%d probes=%d sources=%s"
        % (len(steps), len(probe_steps), ",".join(sorted(str(s) for s in all_sources)))
    )


def cmd_hook_report(path):
    report = load_json(path)
    steps = require_passed_report(report, "hook")
    probe_steps = [(step, step["probe"]) for step in steps if step.get("probe")]

    player = None
    showing = None
    for _, probe in probe_steps:
        claims = set(verdicts(probe))
        if "state=Playing" in claims and "drm.enabled=false" in claims:
            player = probe
        if "showing.decoded=true" in claims and "showing.source~sample.webm" in claims:
            showing = probe

    require(player is not None, "hook run has no Player probe")
    require_probe_verdicts(
        player,
        [
            "state=Playing",
            "drm.enabled=false",
            "property.position",
            "property.resolution",
            "property.muted",
        ],
    )
    require("app_hook" in sources(player), f"Player sources missing app_hook: {sources(player)}")

    require(showing is not None, "hook run has no Showing probe")
    require_probe_verdicts(
        showing,
        [
            "showing=present",
            "showing.coverage>=5%",
            "showing.decoded=true",
            "showing.source~sample.webm",
        ],
    )
    showing_sources = sources(showing)
    require(
        {"app_hook", "dom", "screenshot_region"} <= showing_sources,
        f"hook Showing sources are {sorted(showing_sources)}",
    )
    hook_sources = showing_sources | sources(player)
    require("app_hook" in hook_sources, f"hook sources missing app_hook: {sorted(hook_sources)}")
    all_sources = set()
    for _, probe in probe_steps:
        all_sources |= sources(probe)
    print(
        "status=passed schema=3 steps=%d probes=%d sources=%s"
        % (len(steps), len(probe_steps), ",".join(sorted(str(s) for s in all_sources)))
    )


def cmd_missing_report(path):
    report = load_json(path)
    require(report.get("schema_version") == 3, "missing report schema_version is not 3")
    require(report.get("status") == "failed", f"missing status is {report.get('status')}")
    require(report.get("exit_code") == 1, f"missing exit_code is {report.get('exit_code')}")
    devices = report.get("devices", [])
    require(devices, "missing report has no device")
    require(devices[0].get("error") is None, f"missing run had a device error: {devices[0].get('error')}")
    steps = list(all_steps(report))
    require(steps, "missing report has no steps")
    missing_steps = [step for step in steps if step.get("probe")]
    require(missing_steps, "missing report has no probe step")
    step = missing_steps[0]
    probe = step["probe"]
    require_probe_verdicts(probe, ["state=Playing"], expected="fail")
    failure_codes = []
    for device in devices:
        for play in device.get("plays", []):
            for act in play.get("acts", []):
                for attempt in act.get("attempts", []):
                    failure = attempt.get("failure")
                    if failure:
                        failure_codes.append(failure.get("code"))
    require(
        "CHECK_FAILED" in failure_codes,
        f"missing failure code not CHECK_FAILED: {failure_codes}",
    )
    print("status=failed exit_code=1 failure.code=CHECK_FAILED state=Playing=fail")


def cmd_tools_installed_null(path, platform):
    doc = load_json(path)
    chromium = doc.get("chromium")
    require(isinstance(chromium, dict), "tools list --json has no chromium object")
    require(chromium.get("platform") == platform, f"platform is {chromium.get('platform')}")
    require(chromium.get("installed") is None, f"chromium still installed: {chromium.get('installed')}")
    print(f"chromium {chromium.get('version')} ({platform}) installed=null")


def cmd_removed(installed_path, list_json, platform, home):
    binary = Path(installed_path.strip())
    require(not binary.exists(), f"removed binary still exists: {binary}")
    require(not Path(str(binary) + ".partial").exists(), "partial payload remains")
    cmd_tools_installed_null(list_json, platform)
    install_root = Path(home) / "tools" / "chromium"
    if install_root.exists():
        files = [p for p in install_root.rglob("*") if p.is_file() or p.is_symlink()]
        require(not files, f"managed payload files remain: {files[:5]}")
    print(f"removed {binary}; installed=null; no managed payload files remain")


def cmd_refusal(exit_code, stderr_path, stdout_path, home):
    require(int(exit_code) == 2, f"non-interactive tools install exit is {exit_code}, expected 2")
    stderr = Path(stderr_path).read_text(encoding="utf-8", errors="replace")
    phrase = "refusing a non-interactive managed download without --yes"
    require(phrase in stderr, f"refusal message missing from stderr: {stderr!r}")
    stdout = Path(stdout_path).read_text(encoding="utf-8", errors="replace")
    require("Download and install?" not in stdout, "interactive prompt was printed without a TTY")
    entries = []
    home_path = Path(home)
    if home_path.exists():
        entries = sorted(str(p.relative_to(home_path)) for p in home_path.rglob("*"))
    require(not entries, f"non-interactive refusal created files: {entries}")
    require(not (home_path / "tools").exists(), "non-interactive refusal created tools/")
    require(not (home_path / "cache").exists(), "non-interactive refusal created cache/")
    print("exit=2; exact refusal message; no prompt; home still empty; no tools/cache downloaded")


def cmd_post_remove_report(report_path, exit_code, list_json, platform, home):
    require(int(exit_code) == 3, f"post-remove run exit is {exit_code}, expected 3 (no browser)")
    report = load_json(report_path)
    require(report.get("schema_version") == 3, "post-remove schema_version is not 3")
    require(report.get("status") == "error", f"post-remove status is {report.get('status')}")
    require(report.get("exit_code") == 3, f"post-remove report exit_code is {report.get('exit_code')}")
    devices = report.get("devices", [])
    require(devices, "post-remove report has no device")
    error = devices[0].get("error")
    require(isinstance(error, dict), "post-remove device has no error")
    require(error.get("code") == "DEVICE_UNAVAILABLE", f"device error code is {error.get('code')}")
    require(
        "no Chromium found" in str(error.get("message", "")),
        f"unexpected device error message: {error.get('message')}",
    )
    cmd_tools_installed_null(list_json, platform)
    home_path = Path(home)
    downloads = home_path / "cache" / "downloads"
    archives = []
    if downloads.exists():
        archives = [p for p in downloads.rglob("*") if p.is_file()]
    require(not archives, f"post-remove run downloaded files: {archives}")
    tools = home_path / "tools" / "chromium"
    payload = []
    if tools.exists():
        payload = [p for p in tools.rglob("*") if p.is_file() or p.is_symlink()]
    require(not payload, f"post-remove run installed files: {payload}")
    print("exit=3; DEVICE_UNAVAILABLE 'no Chromium found'; no downloads and no installed payload")


commands = {
    "tools-before": cmd_tools_before,
    "tools-after": cmd_tools_after,
    "doctor": cmd_doctor,
    "smoke-report": cmd_smoke_report,
    "media-report": cmd_media_report,
    "hook-report": cmd_hook_report,
    "missing-report": cmd_missing_report,
    "tools-installed-null": cmd_tools_installed_null,
    "removed": cmd_removed,
    "refusal": cmd_refusal,
    "post-remove-report": cmd_post_remove_report,
}

if len(sys.argv) < 2 or sys.argv[1] not in commands:
    print(f"unknown assertion command: {sys.argv[1:]!r}", file=sys.stderr)
    raise SystemExit(2)
try:
    commands[sys.argv[1]](*sys.argv[2:])
except AssertionError as error:
    print(f"AssertionError: {error}", file=sys.stderr)
    raise SystemExit(1)
PY

run_assert() {
  local name="$1"
  shift
  local log="$LOG_DIR/$name.assert.log"
  if "$PYTHON" "$(native_path "$ASSERT_HELPER")" "$@" > "$log" 2>&1; then
    local detail
    detail="$(tail -n 1 "$log" | tr '\t\r\n' '   ')"
    record_check "$name" "pass" "$detail"
    echo "ok: $name — $detail"
  else
    local detail
    detail="$(tr '\t\r\n' '   ' < "$log")"
    fail_check "$name" "$detail"
  fi
}

# --- Managed workspace (fresh, isolated) ------------------------------------

"$PYTHON" - "$WORKSPACE_NATIVE" "$FIXTURES_NATIVE" <<'PY'
import sys
from pathlib import Path

workspace = Path(sys.argv[1])
fixtures = Path(sys.argv[2])
for name in ("scenes", "theatres", "plays"):
    (workspace / name).mkdir(parents=True, exist_ok=True)

urls = {
    "web-index": (fixtures / "index.html").resolve().as_uri(),
    "web-media": (fixtures / "media.html").resolve().as_uri(),
    "web-hook": (fixtures / "hook.html").resolve().as_uri(),
}

(workspace / "impresario.config").write_text(
    "project: managed_chromium_validation\n"
    "timeout_default_ms: 30000\n"
    "screenshot_on_failure: true\n"
    "report_output: ./reports\n"
    "reporters: [console, json]\n",
    encoding="utf-8",
)
(workspace / "impresario.devices.config").write_text(
    "devices:\n"
    "  - name: web\n"
    "    type: web\n"
    "    ip: 127.0.0.1\n",
    encoding="utf-8",
)
apps = ["apps:"]
for name, url in urls.items():
    apps.extend(
        [
            f"  - name: {name}",
            "    platforms:",
            "      web:",
            f"        url: {url}",
        ]
    )
(workspace / "impresario.apps.config").write_text("\n".join(apps) + "\n", encoding="utf-8")

(workspace / "scenes" / "Smoke.scene").write_text(
    "Scene: Smoke\n"
    "Platforms: web\n"
    "\n"
    "| Piece | web |\n"
    "|---|---|\n"
    "| Title | #fixture-title |\n"
    "| ClickButton | #click-button |\n"
    "| ClickResult | #click-result |\n",
    encoding="utf-8",
)
(workspace / "scenes" / "Media.scene").write_text(
    "Scene: Media\n"
    "Platforms: web\n"
    "\n"
    "| Piece | web |\n"
    "|---|---|\n"
    "| Video | #video |\n"
    "| Poster | #poster |\n",
    encoding="utf-8",
)
(workspace / "scenes" / "Missing.scene").write_text(
    "Scene: Missing\n"
    "Platforms: web\n"
    "\n"
    "| Piece | web |\n"
    "|---|---|\n"
    "| MissingVideo | #missing-video |\n",
    encoding="utf-8",
)
(workspace / "scenes" / "Hook.scene").write_text(
    "Scene: Hook\n"
    "Platforms: web\n"
    "\n"
    "| Piece | web |\n"
    "|---|---|\n"
    "| Video | #video |\n"
    "| StartVideo | #start-video |\n",
    encoding="utf-8",
)
(workspace / "theatres" / "managed-chromium.theatre").write_text(
    "Theatre: Managed Chromium\n"
    "\n"
    "Stage: Smoke\n"
    "    Scene: Smoke\n"
    "        Check: Title text 'Impresario web fixture'\n"
    "        Action: click => ClickButton\n"
    "        Check: ClickResult text 'clicked'\n"
    "\n"
    "Stage: Media Probes\n"
    "    Timeout: 20s\n"
    "    Scene: Media\n"
    "        Check: Showing => Video with coverage>=5%, decoded, source~\"sample.webm\"\n"
    "        Check: Showing => Poster with coverage>=5%, decoded, source~\"sample.png\"\n"
    "        Check: Player => Video Playing DRM-disabled with position>0, duration>1s, resolution>=240p, muted\n"
    "\n"
    "Stage: Missing Piece\n"
    "    Timeout: 10s\n"
    "    Scene: Missing\n"
    "        Check: Player => MissingVideo Playing\n"
    "\n"
    "Stage: Hook Probes\n"
    "    Timeout: 20s\n"
    "    Scene: Hook\n"
    "        Action: click => StartVideo\n"
    "        Action: wait 500ms\n"
    "        Check: Showing => Video with coverage>=5%, decoded, source~\"sample.webm\"\n"
    "        Check: Player => Video Playing DRM-disabled with position>=0, resolution>=240p, muted\n",
    encoding="utf-8",
)
plays = {
    "smoke.play": "Play: Smoke\nApp: web-index\n\nAct: Smoke\nPlatforms: web\n    Perform: Smoke\n",
    "media.play": "Play: Media\nApp: web-media\n\nAct: Media Probes\nPlatforms: web\n    Perform: Media Probes\n",
    "missing.play": "Play: Missing\nApp: web-media\n\nAct: Missing Piece\nPlatforms: web\n    Perform: Missing Piece\n",
    "hook.play": "Play: Hook\nApp: web-hook\n\nAct: Hook Probes\nPlatforms: web\n    Perform: Hook Probes\n",
}
for name, source in plays.items():
    (workspace / "plays" / name).write_text(source, encoding="utf-8")
PY

# Validate the generated workspace before any device work.
if run_imp validate > "$LOG_DIR/validate.log" 2>&1; then
  record_check "workspace-validate" "pass" "generated workspace validates"
else
  fail_check "workspace-validate" "$(tr '\n' ' ' < "$LOG_DIR/validate.log")"
fi

# --- 1. Non-interactive consent refusal -------------------------------------

set +e
run_imp tools install chromium </dev/null > "$LOG_DIR/consent-refusal.out" 2> "$LOG_DIR/consent-refusal.err"
CONSENT_EXIT=$?
set -e
run_assert "refusal" refusal "$CONSENT_EXIT" \
  "$(native_path "$LOG_DIR/consent-refusal.err")" \
  "$(native_path "$LOG_DIR/consent-refusal.out")" \
  "$VALIDATION_HOME_NATIVE"

# --- 2. tools list before install -------------------------------------------

if run_imp tools list --json > "$EVIDENCE_DIR/tools-list-before.json" 2> "$LOG_DIR/tools-list-before.err"; then
  run_assert "tools-list-before" tools-before \
    "$(native_path "$EVIDENCE_DIR/tools-list-before.json")" "$EXPECTED_PLATFORM"
else
  fail_check "tools-list-before" "$(tr '\n' ' ' < "$LOG_DIR/tools-list-before.err")"
fi

# --- 3. Install with explicit consent and verify the checksum --------------

set +e
run_imp tools install chromium --yes > "$EVIDENCE_DIR/tools-install.out" 2> "$EVIDENCE_DIR/tools-install.err"
INSTALL_EXIT=$?
set -e
if [ "$INSTALL_EXIT" -ne 0 ]; then
  fail_check "tools-install" "exit $INSTALL_EXIT: $(tr '\n' ' ' < "$EVIDENCE_DIR/tools-install.err")"
fi
if ! grep -qF "checksum ok" "$EVIDENCE_DIR/tools-install.out"; then
  fail_check "tools-install" "tools install output did not contain 'checksum ok'"
fi
if ! grep -qF "installed Chrome for Testing" "$EVIDENCE_DIR/tools-install.out"; then
  fail_check "tools-install" "tools install output did not confirm installation"
fi
record_check "tools-install" "pass" "tools install chromium --yes exit 0; checksum ok; installed"

# --- 4. tools list after install -------------------------------------------

if run_imp tools list --json > "$EVIDENCE_DIR/tools-list-after.json" 2> "$LOG_DIR/tools-list-after.err"; then
  run_assert "tools-list-after" tools-after \
    "$(native_path "$EVIDENCE_DIR/tools-list-after.json")" "$VALIDATION_HOME_NATIVE" \
    "$EXPECTED_PLATFORM" "$(native_path "$EVIDENCE_DIR/installed-chromium-path.txt")"
else
  fail_check "tools-list-after" "$(tr '\n' ' ' < "$LOG_DIR/tools-list-after.err")"
fi
INSTALLED_BIN="$(cat "$EVIDENCE_DIR/installed-chromium-path.txt")"

# --- 5. doctor --json with sanitized PATH (no system Chrome) ---------------

set +e
run_imp doctor --json > "$EVIDENCE_DIR/doctor.json" 2> "$LOG_DIR/doctor.err"
DOCTOR_EXIT=$?
set -e
if [ "$DOCTOR_EXIT" -eq 0 ]; then
  run_assert "doctor" doctor "$(native_path "$EVIDENCE_DIR/doctor.json")" \
    "$EXPECTED_PLATFORM" "$CONNECTOR_NATIVE"
else
  fail_check "doctor" "exit $DOCTOR_EXIT: $(tr '\n' ' ' < "$LOG_DIR/doctor.err")"
fi

# --- 6. Play runs ----------------------------------------------------------

run_play_case() {
  local name="$1"
  local play="$2"
  local log="$LOG_DIR/$name.log"
  local report_dir=""
  rm -rf "$WORKSPACE/reports"
  {
    echo "$ impresario --workspace <tmp>/workspace run --play $play --device web"
    echo "  sanitized env: PATH=<empty>, HOME=<tmp>, IMPRESARIO_HOME=<tmp>, CHROME_BIN unset, IMPRESARIO_TEST_DEVICE_OPTIONS unset"
    if [ -n "$SANDBOX_EXEC_PROFILE" ]; then
      echo "  sandbox-exec profile: $SANDBOX_EXEC_PROFILE"
    fi
  } > "$log"
  set +e
  run_imp run --play "$play" --device web >> "$log" 2>&1
  RUN_EXIT=$?
  set -e
  echo "exit=$RUN_EXIT" >> "$log"
  RUN_REPORT=""
  if [ -d "$WORKSPACE/reports" ]; then
    report_dir="$(find "$WORKSPACE/reports" -mindepth 1 -maxdepth 1 -type d | head -n 1)"
    if [ -n "$report_dir" ] && [ -f "$report_dir/report.json" ]; then
      RUN_REPORT="$report_dir/report.json"
      mkdir -p "$EVIDENCE_DIR/reports/$name"
      cp -R "$report_dir/." "$EVIDENCE_DIR/reports/$name/"
      REPORT_COPY="$EVIDENCE_DIR/reports/$name/report.json"
      cp "$REPORT_COPY" "$EVIDENCE_DIR/$name-report.json"
    fi
  fi
}

run_play_case "smoke" "plays/smoke.play"
if [ "$RUN_EXIT" -ne 0 ]; then
  fail_check "smoke-run" "exit $RUN_EXIT; see logs/smoke.log"
fi
record_check "smoke-run" "pass" "headless smoke play exit 0"
if [ -z "$RUN_REPORT" ]; then
  fail_check "smoke-report" "smoke run wrote no report.json"
fi
run_assert "smoke-report" smoke-report "$(native_path "$RUN_REPORT")"

run_play_case "media" "plays/media.play"
if [ "$RUN_EXIT" -ne 0 ]; then
  fail_check "media-run" "exit $RUN_EXIT; see logs/media.log"
fi
record_check "media-run" "pass" "media probe play exit 0"
if [ -z "$RUN_REPORT" ]; then
  fail_check "media-report" "media run wrote no report.json"
fi
run_assert "media-report" media-report "$(native_path "$RUN_REPORT")"

run_play_case "hook" "plays/hook.play"
if [ "$RUN_EXIT" -ne 0 ]; then
  fail_check "hook-run" "exit $RUN_EXIT; see logs/hook.log"
fi
record_check "hook-run" "pass" "in-app hook play exit 0"
if [ -z "$RUN_REPORT" ]; then
  fail_check "hook-report" "hook run wrote no report.json"
fi
run_assert "hook-report" hook-report "$(native_path "$RUN_REPORT")"

run_play_case "missing" "plays/missing.play"
if [ "$RUN_EXIT" -ne 1 ]; then
  fail_check "missing-run" "exit $RUN_EXIT, expected 1 (CHECK_FAILED); see logs/missing.log"
fi
record_check "missing-run" "pass" "missing-piece play exit 1"
if [ -z "$RUN_REPORT" ]; then
  fail_check "missing-report" "missing run wrote no report.json"
fi
run_assert "missing-report" missing-report "$(native_path "$RUN_REPORT")"

# --- 7. Remove the managed payload -----------------------------------------

if run_imp tools remove chromium > "$EVIDENCE_DIR/tools-remove.out" 2> "$EVIDENCE_DIR/tools-remove.err"; then
  if ! grep -qF "removed " "$EVIDENCE_DIR/tools-remove.out"; then
    fail_check "tools-remove" "tools remove output did not confirm removal: $(cat "$EVIDENCE_DIR/tools-remove.out")"
  fi
else
  fail_check "tools-remove" "$(tr '\n' ' ' < "$EVIDENCE_DIR/tools-remove.err")"
fi
if run_imp tools list --json > "$EVIDENCE_DIR/tools-list-after-remove.json" 2> "$LOG_DIR/tools-list-after-remove.err"; then
  run_assert "tools-remove" removed "$INSTALLED_BIN" \
    "$(native_path "$EVIDENCE_DIR/tools-list-after-remove.json")" \
    "$EXPECTED_PLATFORM" "$VALIDATION_HOME_NATIVE"
else
  fail_check "tools-remove" "$(tr '\n' ' ' < "$LOG_DIR/tools-list-after-remove.err")"
fi

# --- 8. A run after removal fails and downloads nothing --------------------

PREVIOUS_SYSTEM_ACTIONS="$SYSTEM_SETUP_ACTIONS"
SYSTEM_CHROME_PATHS=()
if [ "$UNAME_S" = "Linux" ]; then
  SYSTEM_CHROME_PATHS=(
    "/usr/bin/google-chrome"
    "/usr/bin/google-chrome-stable"
    "/usr/bin/chromium"
    "/usr/bin/chromium-browser"
    "/snap/bin/chromium"
  )
elif [ "$UNAME_S" = "Darwin" ]; then
  SYSTEM_CHROME_PATHS=(
    "/Applications/Google Chrome.app"
    "/Applications/Chromium.app"
  )
elif [ "$WINDOWS_HOST" = "1" ]; then
  SYSTEM_CHROME_PATHS=(
    "/c/Program Files/Google/Chrome/Application/chrome.exe"
    "/c/Program Files (x86)/Google/Chrome/Application/chrome.exe"
    "/c/Program Files/Microsoft/Edge/Application/msedge.exe"
    "/c/Program Files (x86)/Microsoft/Edge/Application/msedge.exe"
  )
fi

HIDE_PATHS=()
HIDE_COUNT=0
FOUND_SYSTEM_CHROME=""
for path in "${SYSTEM_CHROME_PATHS[@]}"; do
  if [ -e "$path" ] || [ -L "$path" ]; then
    HIDE_PATHS+=("$path")
    HIDE_COUNT=$((HIDE_COUNT + 1))
    if [ -z "$FOUND_SYSTEM_CHROME" ]; then
      FOUND_SYSTEM_CHROME="$path"
    else
      FOUND_SYSTEM_CHROME="$FOUND_SYSTEM_CHROME, $path"
    fi
  fi
done

if [ "$HIDE_COUNT" -gt 0 ] && [ "${IMPRESARIO_ALLOW_SYSTEM_SETUP:-}" != "1" ]; then
  fail_check "post-remove-no-download" "system browser exists at $FOUND_SYSTEM_CHROME; set IMPRESARIO_ALLOW_SYSTEM_SETUP=1 to allow hiding it temporarily for the no-browser check"
fi

if [ "$UNAME_S" = "Darwin" ] && [ "$HIDE_COUNT" -gt 0 ]; then
  SANDBOX_HIDES_ALL=0
  if [ -x /usr/bin/sandbox-exec ]; then
    SANDBOX_EXEC_PROFILE="$WORK_ROOT/no-system-chrome.sb"
    {
      echo "(version 1)"
      echo "(allow default)"
      for path in "${HIDE_PATHS[@]}"; do
        echo "(deny file-read* (subpath \"$path\"))"
      done
    } > "$SANDBOX_EXEC_PROFILE"
    SANDBOX_HIDES_ALL=1
    for path in "${HIDE_PATHS[@]}"; do
      if "${CLEAN_ENV[@]}" /usr/bin/sandbox-exec -f "$SANDBOX_EXEC_PROFILE" \
        /bin/sh -c 'test -e "$1" && exit 1; exit 0' sh "$path" >/dev/null 2>&1; then
        :
      else
        SANDBOX_HIDES_ALL=0
      fi
    done
  fi
  if [ "$SANDBOX_HIDES_ALL" = "1" ]; then
    SYSTEM_SETUP_ACTIONS="$PREVIOUS_SYSTEM_ACTIONS; macOS: used sandbox-exec to hide $FOUND_SYSTEM_CHROME for the post-remove run"
  else
    SANDBOX_EXEC_PROFILE=""
    if [ "$(id -u)" -eq 0 ]; then
      SUDO=""
    else
      SUDO="sudo -n"
    fi
    for path in "${HIDE_PATHS[@]}"; do
      backup="$path.impresario-validation-backup"
      if [ -e "$backup" ] || [ -L "$backup" ]; then
        fail_check "post-remove-no-download" "stale backup path exists: $backup"
      fi
      $SUDO mv "$path" "$backup" ||
        fail_check "post-remove-no-download" "cannot temporarily move $path"
      printf '%s|%s\n' "$path" "$backup" >> "$HIDDEN_CHROME_LIST"
    done
    SYSTEM_SETUP_ACTIONS="$PREVIOUS_SYSTEM_ACTIONS; macOS: temporarily renamed $FOUND_SYSTEM_CHROME via sudo for the post-remove run (sandbox-exec did not hide it)"
  fi
elif [ "$UNAME_S" = "Linux" ] && [ "$HIDE_COUNT" -gt 0 ]; then
  if [ "$(id -u)" -eq 0 ]; then
    SUDO=""
  else
    SUDO="sudo -n"
  fi
  for path in "${HIDE_PATHS[@]}"; do
    backup="$path.impresario-validation-backup"
    if [ -e "$backup" ] || [ -L "$backup" ]; then
      fail_check "post-remove-no-download" "stale backup path exists: $backup"
    fi
    $SUDO mv "$path" "$backup" ||
      fail_check "post-remove-no-download" "cannot temporarily move $path"
    printf '%s|%s\n' "$path" "$backup" >> "$HIDDEN_CHROME_LIST"
  done
  SYSTEM_SETUP_ACTIONS="$PREVIOUS_SYSTEM_ACTIONS; Linux: temporarily renamed $FOUND_SYSTEM_CHROME via sudo for the post-remove run (restored on exit)"
elif [ "$WINDOWS_HOST" = "1" ] && [ "$HIDE_COUNT" -gt 0 ]; then
  for path in "${HIDE_PATHS[@]}"; do
    backup="$path.impresario-validation-backup"
    if [ -e "$backup" ] || [ -L "$backup" ]; then
      fail_check "post-remove-no-download" "stale backup path exists: $backup"
    fi
    mv "$path" "$backup" ||
      fail_check "post-remove-no-download" "cannot temporarily move $path"
    printf '%s|%s\n' "$path" "$backup" >> "$HIDDEN_CHROME_LIST"
  done
  SYSTEM_SETUP_ACTIONS="$PREVIOUS_SYSTEM_ACTIONS; Windows: temporarily renamed $FOUND_SYSTEM_CHROME for the post-remove run (restored on exit)"
fi

run_play_case "post-remove" "plays/smoke.play"
POST_REMOVE_EXIT=$RUN_EXIT
POST_REMOVE_REPORT=$RUN_REPORT
restore_hidden_chrome
SANDBOX_EXEC_PROFILE=""
if [ "$HIDE_COUNT" -gt 0 ]; then
  SYSTEM_SETUP_ACTIONS="$SYSTEM_SETUP_ACTIONS (restored)"
fi

if run_imp tools list --json > "$EVIDENCE_DIR/tools-list-after-post-remove-run.json" 2> "$LOG_DIR/tools-list-after-post-remove-run.err"; then
  if [ -z "$POST_REMOVE_REPORT" ]; then
    fail_check "post-remove-report" "post-remove run wrote no report.json"
  fi
  run_assert "post-remove-no-download" post-remove-report \
    "$(native_path "$POST_REMOVE_REPORT")" "$POST_REMOVE_EXIT" \
    "$(native_path "$EVIDENCE_DIR/tools-list-after-post-remove-run.json")" \
    "$EXPECTED_PLATFORM" "$VALIDATION_HOME_NATIVE"
else
  fail_check "post-remove-no-download" "$(tr '\n' ' ' < "$LOG_DIR/tools-list-after-post-remove-run.err")"
fi

# --- 9. Preserve the generated workspace as evidence -----------------------

mkdir -p "$EVIDENCE_DIR/workspace"
cp "$WORKSPACE/impresario.config" "$EVIDENCE_DIR/workspace/"
cp "$WORKSPACE/impresario.devices.config" "$EVIDENCE_DIR/workspace/"
cp "$WORKSPACE/impresario.apps.config" "$EVIDENCE_DIR/workspace/"
cp -R "$WORKSPACE/scenes" "$EVIDENCE_DIR/workspace/"
cp -R "$WORKSPACE/theatres" "$EVIDENCE_DIR/workspace/"
cp -R "$WORKSPACE/plays" "$EVIDENCE_DIR/workspace/"
if [ -f "$LOG_DIR/sandbox-setup.log" ]; then
  cp "$LOG_DIR/sandbox-setup.log" "$EVIDENCE_DIR/"
fi

echo "validate-managed-chromium: all checks passed on $EXPECTED_PLATFORM"
