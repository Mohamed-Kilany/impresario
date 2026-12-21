# CLI and TUI

`impresario` is one binary with two front ends:

- a scriptable, non-interactive CLI for CI and humans who want flags;
- a full-screen TUI that is a **client of that same CLI**. Every command it
  runs is a real `impresario` subprocess, so exit codes, diagnostics, redaction
  and reporters have exactly one implementation (I-125).

Run `impresario <command> --help` for the generated flag reference. This page
documents the workflows, the job model and the interactive keys.

## Starting

```text
impresario                 # TUI when stdin and stdout are terminals, else the plain dashboard
impresario --no-tui        # plain dashboard, never the TUI
impresario --plain         # scriptable output, never the TUI
impresario doctor          # non-interactive diagnosis
```

The TUI starts only when **all** of these are true: stdin and stdout are
terminals, `CI` is unset/empty/`0`/`false`, and neither `--no-tui` nor
`--plain` was passed. Otherwise `impresario` prints the workspace summary and
the next commands, then exits 0 without reading stdin. A missing required
value is a usage error (exit 2), never a prompt in a non-interactive session.

On a normal `impresario` start (no subcommand) the binary also makes the
`impresario` name convenient from a fresh shell: it copies the current
executable to `~/.impresario/bin` and adds that directory to the **user**
`PATH` (Windows `HKCU\Environment`, broadcast to open windows; Unix the first
existing/created profile file). Subcommands (`doctor`, `lsp`, `mcp`, tests,
scripts) never rewrite the environment. The operation is idempotent and prints
a restart notice only when it changes `PATH`. It is skipped when
`IMPRESARIO_NO_PATH_INSTALL` is set, and when `IMPRESARIO_HOME` is set (tests
and portable homes must not mutate the real user environment).
The current process `PATH` is updated too, so a same-session `impresario` can
resolve.

`--workspace <DIR>` is a top-level option and must appear **before** the
subcommand (`impresario --workspace . run`). After a `config` subcommand the
same flag selects the config *scope* instead (I-100).

## Exit codes

| Code | Meaning |
|---|---|
| 0 | passed / command succeeded / detached job submitted |
| 1 | test failure |
| 2 | usage, configuration or DSL error (nothing executed when the plan cannot be built) |
| 3 | infrastructure failure (daemon, reporter, missing state) |
| 130 | interrupted / stopped |

`wait <id>` and `attach <id>` mirror the job's code; `attach` on an already
finished job prints the tail and returns that code.

## The everyday loop

```powershell
impresario workspace new . --example     # split config, plays/, scenes/, theatres/
impresario validate
impresario fmt --check
impresario tests                         # tree of scenes, theatres, plays, acts, stages, tags
impresario tests --tag smoke --platform android
impresario run --dry-run                 # act x device matrix, skipped acts and reasons
impresario run --device web1 --app shop  # attached, runs in this process
impresario run --detach --tag smoke      # job id, returns immediately
impresario jobs                          # active jobs (add --all)
impresario attach <id>                   # follow; Ctrl-C detaches, --stop stops
impresario logs <id> -f                  # console log; --events for events.jsonl
impresario wait <id>                     # blocking; exit code mirrors the job
impresario report <id> --json            # report after the job is terminal
impresario stop <id>                     # asks the job to stop at a command boundary
impresario rm <id>                       # remove a finished job's state and logs
```

**Selectors** are repeatable and combine as documented in `docs/DSL.md` /
`docs/CONFIG.md`: `--play` (file, directory, glob or bare name), `--act`,
`--tag`, `--exclude-tag`, `--device` (visible alias `--actor`; repeatable,
`all`, a configured device name, or `@group`), `--platform`, `--app`,
`--var K=V`, `--arg ACT.PARAM=VALUE`, `--timeout`, `--retries`,
`--unverifiable fail|warn`, `--reporter`, `--fail-fast`, `--only-failed`.
`--exclude-tag` wins over `--tag`. Inline platform filtering treats an act
stage with no explicit platform restriction as applicable (I-129).

`@group` references expand recursively from the top-level `groups:` map in
`impresario.devices.config`; unknown groups and cycles fail before any device
is leased. The play-level/act-level `Actors:` list and `Perform For/Except`
use the same expansion. Selecting a group does not force every member to run:
each play still intersects the selected devices with its effective actors.

### Device and group definitions

```powershell
impresario device add --name phone --type android --ip 10.0.0.5
impresario device add --workspace --name phone2 --type android --ip 10.0.0.6 --port 38103
impresario device add --workspace --name web1 --type web --ip 127.0.0.1
impresario device list --json
impresario group add phones phone tv
impresario group add screens @phones web1 --workspace
impresario group set phones phone
impresario group list --json
impresario group remove screens --workspace
```

`device` and `group` write the global layer by default; `--workspace` targets
the workspace file. `--port` is the Android/Android TV wireless-debugging ADB
port: an integer in `1..=65535` (default `5555`), rejected for every other
device type. The implicit `5555` is never written to YAML; only a non-default
port is stored. `group add` refuses a name that already exists in the
target layer, `group set` creates or replaces it, and `group remove` deletes it.
Every edit preserves the existing file text so comments and ordering survive
(an existing `groups:` block is edited in place; a missing one is appended),
then validates the prospective merged file: invalid names or members, unknown
actors and cross-layer membership cycles are rejected before anything is
written.
`group list` shows the effective groups, their winning layer, members and the
expanded device/platform list; `--json` is the stable machine shape. There is
no group rename yet because it would have to rewrite references in both layers.

`impresario device wizard [--edit NAME] [--workspace] [--no-check]` is the
interactive form. After the IP step it runs the platform setup before the
connection check: for `webOS` it offers to save or replace the Developer Mode
passphrase in the OS credential store, and for `tizenOS` it lists the imported
signing profiles and offers native create, PKCS#12 import or keep. Neither adds
a secret or profile field to YAML. `--no-check` skips only the connectivity
check, not this setup.

`--unverifiable` overrides `unverifiable_policy` for one run. Probes (`Check:
Showing`, `Check: Player`) are tri-state: a claim that cannot reach the required
confidence is `unverifiable`. The default `fail` makes the step fail; `warn`
records the status and keeps the run green. Executor-supplied verdicts are
recomputed by the master. See `docs/PROBES.md` for the DSL, evidence sources,
fallback rungs and the in-app SDK contract.

`--dry-run` (also `/plan` in the TUI) resolves the plan without touching a
device and prints the act × device matrix, parameter bindings (secrets masked)
and every skipped act with its reason (platform filter, unsupported action,
selection).

### App definitions and device-aware shortcuts

`app add|edit|remove|list|show|export` edit the merged app layers exactly like
the device commands. `app check` without `--device` validates ids and package
paths and accepts optional positional app names; an unknown name is
`IMP-APP-001`.

```powershell
impresario app add --workspace --name shop --platform android=com.acme.shop `
  --package android=./build/app-release.apk
impresario app check
impresario app check shop
impresario app check shop --device phone
impresario app install shop --device phone
impresario app uninstall shop --device @phones
```

`--device` takes a configured name, `@group` or `all` and is repeatable; it is
required for `install`/`uninstall`. `app check --device` adds the installed
state and the strongest signature evidence the platform can provide. The
shortcut resolves the app's exact platform entry (an `androidtv` device needs an
`androidtv` entry, not `android`), resolves a relative package against the
workspace file's directory, and rejects a `web` device because it has a URL, not
a package (`IMP-APP-005`). `install` requires a configured package
(`IMP-APP-006`); `uninstall` does not need the artifact to still exist.
Definition problems exit 2 before any device is contacted; device-operation
failures exit 3.

Tizen uses the same signing profile/DUID check as a run and reports whether the
configured `.wgt` verifies. Android, Apple and webOS report installed-signature
verification as unsupported because no native installed-signature reader
exists. The Apple shortcut connects to the paired device and uses
InstallationProxy; it does not mount a DDI or sign the app, so a full run
remains the path for unsigned builds. See `docs/DEVICES.md` for the
per-platform details.

### Live probe inspection

`impresario probe` runs one probe family (`showing`, `player` or `drm`) against
exactly one device and prints the canonical evidence. With `--watch` it repeats
at the configured `poll_interval_ms` until Ctrl-C.

```powershell
impresario probe showing --device web1 --piece TestScreen.Video
impresario probe player --device tv1 --selector "#video" --claim "state=Playing"
impresario probe drm --device web1 --piece TestScreen.Video --claim "not drm.enabled"
impresario probe showing --device web1 --piece TestScreen.Video --watch
```

`--device` accepts a configured name or a group that resolves to exactly one
device (`--actor` is a visible alias). `--app NAME` launches that app before
probing; without it the probe does not require app control. Exactly one of
`--piece Scene.Piece` (resolved through the device platform's selector fallback
chain) or `--selector` (a raw selector for that platform) is required.
`showing` always asserts `showing=present`; each `--claim` adds a claim id and
a leading `not ` inverts it. `--confidence none|inferred|corroborated|authoritative`
sets the minimum confidence (default `corroborated`). `--json` prints the
structured result used by the web console and MCP (run id and directory,
status, exit code, kind, device, platform, selector, claims, verdict,
confidence, window, verdicts, evidence, observed values and artifact names);
it conflicts with `--watch`.

Each invocation writes `report_output/<run_id>/report.json` (schema 3, with the
canonical result under the step's `probe`) and, when evidence exists,
`evidence.json` (schema 1) containing the selector, claims, observed values and
the full evidence list. Exit codes: 0 when the overall verdict is `pass`, 1 for
`fail` or `unverifiable` (and command-level test failures), 3 for
infrastructure or probe configuration/selector errors, 130 when interrupted.
Command-line syntax errors use the usual exit 2. One invocation is one
observation: retries are deliberately not applied.

The same operation is the MCP tool `impresario_probe_inspect`; its
`evidence.json` bundle is readable through `impresario_artifact_get` as an
`evidence` artifact. Live command coverage is mock-driven; physical-device runs
of the new command are still pending (see `docs/PROBES.md`).

## Jobs and the background supervisor

A run is a job with an id shaped `YYYYMMDD-HHMMSS-xxxx`, whether it runs
attached or detached.

- **Attached** (`impresario run`): the job executes in the CLI process and
  writes the same record and logs as a detached one. Ctrl-C cancels the run
  (exit 130); a second Ctrl-C exits immediately. The job is never silently
  left in `running`.
- **Detached** (`run --detach`, and every `/run` in the TUI): the job is
  submitted to a small per-user daemon over a local socket (`interprocess`;
  named pipe on Windows, Unix socket elsewhere). The CLI prints the id,
  `attach:` and `logs:` lines and exits 0 immediately.
- **Daemon**: auto-started on demand by `run --detach`; `impresario daemon`
  runs it explicitly. It idles out after 30 s with no jobs or clients
  (`--idle-seconds`, `0` = never). It owns job execution, not devices, so
  closing the terminal cannot kill a detached job.
- **Recovery**: on the next `jobs`/daemon start, a job whose owner pid is gone
  is marked `interrupted`, never left `running`. Leases and wait entries owned
  by dead pids are cleaned up the same way.

State lives under the global home (`~/.impresario` or `IMPRESARIO_HOME`):

```text
jobs/<job-id>/job.json        status, devices, plays, pid, queue position, exit code
jobs/<job-id>/events.jsonl    machine events (the same model as the reporters)
jobs/<job-id>/console.log     human console output (attach/logs print this)
jobs/<job-id>/report.json     report copy for detached jobs
jobs/leases/<device>.json     one atomic lease per device (pid-owned)
jobs/leases/wait.<job>        queued waiter (pid + device list)
jobs/daemon.token             local-socket authentication token
```

The report itself is also written to the configured `report_output`
(`./reports/<id>/`) by the usual reporters, so `report.json`, JUnit, HTML and
screenshots are identical for attached and detached runs.

### Device leases and `--on-busy`

A device is leased by at most one job at a time (native agents are
single-session). The lease is a file, not daemon memory, so it also protects an
attached run against a detached one. `--on-busy` chooses the policy:

| Value | Behaviour |
|---|---|
| `wait` (default) | Block and show the queue position; proceeds when the lease is free. |
| `fail` | Refuse before touching a device. |
| `queue` | Detached: create a `queued` job and return immediately. Attached: wait, like `wait`. |

Any number of jobs can run concurrently on different devices. Within one job,
devices run in parallel up to `parallel_devices`; fail-fast, retries and
per-device reporters are unchanged.

## Schedules, watchers and the resident runner

The resident runner is a per-user background process, so closing the CLI or the
TUI never stops scheduled work. It is a client of the installed executable and
does not shell out to platform tools.

```powershell
impresario service install        # logon autostart for this user only
impresario service start          # detach the runner for this workspace
impresario service status --json
impresario service pause
impresario service resume
impresario service logs -f
impresario service stop
impresario service uninstall --purge   # --purge also deletes state/logs
```

`service run` is the foreground loop used by the hooks. State, events and the
log live under `~/.impresario/service/` (`state.json`, `events.jsonl`,
`service.log`, rotated to `service.log.1` at 10 MiB). `service install` writes a
Windows Startup `.cmd`, a macOS LaunchAgent plist or a Linux `systemd --user`
unit. On Linux it also creates the persistent
`systemd/user/default.target.wants/impresario.service` symlink, which is the
same file-system effect as `systemctl --user enable` and is read by the user
manager at the next logon; no external tool or D-Bus call is used. An
already-running user manager may need a manual
`systemctl --user daemon-reload` before it sees the new unit. When
`$XDG_RUNTIME_DIR/systemd` is absent, install writes an XDG autostart
`.desktop` entry instead. Switching backends removes the other hook, and
`uninstall` removes every installed hook unless `--purge` is given. `service
status` reports the pid, pause state and per-schedule/per-watcher counters even
when the runner is stopped. It also reports the runner version, whether a live
runner was written by a different client version (`restart_required`) and
whether its heartbeat is older than 30 s (`heartbeat_stale`); the runner
refreshes the heartbeat every 500 ms. `service start` performs the version
handshake: when a live runner reports a different version (including a
pre-handshake state file), it asks that runner to stop and starts the current
binary; `service restart` does the same explicitly. Restarting the runner in the
same workspace resumes those counters and the missed-fire baseline; a different
workspace starts clean. A recurring schedule is anchored when the runner first
observes it (or at the last persisted observation when it was configured while
the service was off), and editing its `when` block resets the anchor.

Schedules and watchers are optional `schedules:`/`watchers:` sections in the
workspace config. Global `config.yaml` sections with the same names are merged
by name and the workspace wins. Mutating commands target the workspace layer by
default; `--global` targets `~/.impresario/config.yaml`. The CLI edits YAML
losslessly (comments and untouched bytes survive) and re-parses the complete
prospective file before writing, so a bad edit cannot leave the workspace
unparsable.

```powershell
impresario schedule list [--json]
impresario schedule add nightly --when "kind: daily, at: '02:30'" --play smoke.play --tag smoke
impresario schedule next nightly --count 5
impresario schedule edit nightly --file nightly.yaml
impresario schedule disable nightly     # enable, rm, show, run-now
impresario watch add soak --play smoke.play --gap 30s
impresario watch add hold --play smoke.play --lease no-gap
impresario watch list|show|status [--json]|dumps
impresario watch start|stop|pause|resume soak
impresario watch run-now soak
impresario notify list [--json] [--limit 20]
impresario notify open <notification-id|job-id|report-path> [--print]
impresario notify secret set ops --stdin
impresario notify secret status ops
impresario notify secret clear ops
```

`add` and `edit` also accept full YAML with `--yaml` or `--file`; `--when` is
the short one-line `when` mapping. Names are 1..=64 ASCII letters, digits, `.`,
`-` or `_` and may not start with `.`.

Wall-clock schedules use host-local time. `once`, `daily`, `weekly`, cron and
`interval` are supported; cron accepts `*`, `n`, `a-b`, comma lists and `/step`
with month/weekday names. Fall-back times fire once at the first occurrence,
spring-forward times that do not exist are skipped, and a past `once` runs when
the service observed its time or `on_missed: run_once`, otherwise it is marked
missed and disabled. A schedule fire is a normal supervised job, so reports,
logs and device leases are unchanged; it is labelled `schedule <name>` and
appears in `impresario jobs`. `on_busy` is `queue` (retry while the previous
occurrence is still running), `skip` or `fail`.

By default (`lease: gap`) watchers take a per-iteration device lease and
release it between iterations; each iteration is a normal job labelled
`watcher <name>`. `--lease no-gap` (or `lease: no_gap` in YAML) holds the lease
for the watcher lifetime instead, releasing it on stop, pause, disable or a
switch back to `gap`; it cannot be combined with `priority: low`, and
`watch list`, `watch status`, `service status`, the MCP watcher list and the TUI
Resident screen show the mode. The layered config is re-read each active
iteration, so `pacing`, `run`, `device_health.backoff` and `on_failure.notify`
edits apply without a restart (a `lease` change applies on the next iteration).
A `priority: low` watcher waits between iterations while another live job is
queued for its devices.
`pacing.mode` is `back_to_back` or `min_gap` with `gap`. `on_failure` configures
the dump, throttle and notification channels. Notification events are routed
per watcher and schedule: identical watcher failures (same
device/play/act/stage/step/code signature, with example suffixes ignored)
inside `throttle.same_failure_window` produce one `watch_notify` event and
then `watch_notify_suppressed` events carrying an increasing count; a recovered
watcher emits one `watch_notify` recovery event, and schedules emit
`schedule_notify` only for the events listed in `notify.on`, including recovery
after consecutive failures.

Delivery is configured once in the optional `notifications:` section of the
workspace config or the global `config.yaml`; the two layers merge by webhook
name and channel key:

```yaml
notifications:
  quiet_hours: { start: "22:00", end: "07:00" }
  rate_limits:
    toast: { max: 5, window: 1h }
    "webhook:ops": { max: 20, window: 1h }
  webhooks:
    ops: { url: "https://example.invalid/impresario" }
```

Quiet hours use host-local time and may wrap midnight; the window is
half-open (`start <= now < end`). Rate limits are independent moving windows
per channel and persist across restarts in `service/state.json`. A suppressed
delivery still records a `notify_delivery` event with a reason of
`quiet_hours` or `rate_limit`; duplicate-failure `watch_notify_suppressed`
events are routing decisions and are not delivered at all. Toast delivery uses
the native Windows notification, macOS notification and Linux freedesktop
services; the toast's `Open report` action opens the run report when a report
path exists and the platform supports actions.

Webhook channels POST the JSON payload (`id`, `kind`, `source`, `event`,
`status`, `signature`, `count`, `job`, `report`, `dump`, `exit_code`, `at`,
`title`, `body`) with a ten-second timeout. A webhook bearer secret is read
from the OS credential store under service `impresario.notify`, account
`webhook:NAME`; `IMPRESARIO_WEBHOOK_<NAME>_SECRET` overrides it for headless
sessions. Secrets
are never written to YAML, events or logs. `notify list` shows recent
watch/schedule notification events, `notify open` resolves an event id or job
id through the event log and job record (`--print` only prints the path), and
the `notify secret` subcommands manage the stored bearer token; `set` reads
exactly one line from stdin and never accepts the value as an argument. Any
delivery error is recorded in `notify_delivery` and does not stop the watcher
or schedule.

Dumps are filtered by `on_failure.dump` under
`reports/watch/<name>/<timestamp>/`: `report` copies `report.json`, `junit.xml`
and `report.html`; `screenshot` copies `screenshots/`; `logs`, `device_state`
and `evidence` write `logs.json`, `device_state.json` and `evidence.json`.
`dump.json` records the request, and same-millisecond dumps get a numeric
suffix. Each watcher's `retention` limits also cover its normal run reports in
`report_output`, using the per-workspace index described in
`docs/SCHEDULING.md`. The resident MCP tools
(`service_status`, `schedules_list|add|remove|run_now`,
`watchers_list|start|stop|dumps`) expose the same state to agents, and the TUI
**Resident** screen shows the same joined view read-only (refresh every two
seconds; `j`/`k` scroll, `g`/`G` jump). No-gap lifetime leases (D-39) are shown
in every watcher view (see `docs/STATUS.md` gap 21 and `docs/SCHEDULING.md`).

## Packaging and signing

Packaging and signing are local, deterministic and pure Rust (D-19). They do
not call `ares-*`, `tizen`, `openssl`, `ar`, `tar` or `gzip`.

```powershell
# deterministic webOS IPK
impresario package webos .\build\web -o .\build\shop.ipk
impresario package inspect .\build\shop.ipk --json

# deterministic unsigned Tizen WGT
impresario package tizen .\build\web -o .\build\shop.wgt

# create a Samsung-issued TV profile without Tizen Studio; sign in through the
# browser when prompted. The DUID is printed by `impresario device check`.
impresario sign tizen profile create --name living-room --duid 1234567890

# import an existing author + distributor profile (passwords from env/keychain,
# never from the command line)
$env:IMPRESARIO_TIZEN_AUTHOR_PASSWORD = '...'
$env:IMPRESARIO_TIZEN_DISTRIBUTOR_PASSWORD = '...'
impresario sign tizen profile add living-room `
  --author .\keys\author.p12 --distributor .\keys\distributor.p12

impresario sign tizen profile list
impresario sign tizen profile show living-room --json
impresario sign tizen profile remove living-room

# re-sign for one TV and validate the result
impresario sign tizen package .\build\shop.wgt `
  --profile living-room --duid 1234567890 -o .\build\shop-signed.wgt
impresario sign tizen check .\build\shop-signed.wgt
```

`profile create` discovers Samsung's current certificate endpoints, opens the
normal Samsung account login, and generates the author/distributor profile
natively. It uses the browser callback on `localhost:4794`; close Tizen Studio's
Certificate Manager if that port is in use. `--no-browser`, `--refresh`,
`--extension-url` and `--timeout` control the flow; see `docs/SIGNING.md`.
`profile add` remains the route for an existing PKCS#12 pair. The same create
and import operations are available from `impresario device wizard` after the
IP step; selection still comes from `IMPRESARIO_TIZEN_PROFILE`.

`package inspect` accepts `.ipk` and `.wgt`; `--json` is the stable machine
shape. Errors are `IMP-SIGN-*` (see `docs/ERRORS.md`), and the full pipeline,
paths and RSA/ECDSA details are in `docs/SIGNING.md`.

During a run, a Tizen device resolves its own DUID and uses the signing profile
selected by `IMPRESARIO_TIZEN_PROFILE` (default `samsung`); Tizen 7.0+ signs
automatically, older Tizen installs the original package.
A webOS app directory or `.ipk` may be named in `platforms.webos.package`;
a directory is packaged into the cache, while an `.ipk` is validated first.

`impresario device check` and `impresario doctor` use the native TV probes:
webOS connects over SSH and queries deviceInfo/listApps; Tizen reads SDB
capabilities, DUID and app list. Both are read-only (no install, launch or
sign) and print warnings for luna/SDB/profile problems; see `docs/DEVICES.md`
§1.3/§1.4 for setup and the hardware runbooks.

### webOS passphrase (global)

The six-character LG Developer Mode passphrase is saved once per device name in
the OS credential store (`impresario.webos`), not in any workspace file:

```powershell
impresario device passphrase living_room_tv          # hidden prompt
impresario device passphrase living_room_tv --status # saved / not saved
impresario device passphrase living_room_tv --clear
Get-Content .\passphrase.txt | impresario device passphrase living_room_tv --stdin
```

`IMPRESARIO_WEBOS_PASSPHRASE` overrides the saved entry for one process. The
passphrase is never printed or written to YAML; only the OS credential store
holds it. The native stores are Windows Credential Manager, macOS Keychain and
Linux Secret Service (GNOME Keyring/KWallet); a headless Linux host without a
Secret Service fails explicitly, so use the environment override there.

## Apple ID account (global, sign in once)

The Apple ID used for free provisioning is machine-global, not per workspace.
The command is dispatched before workspace/config resolution, so it works from
an empty directory:

```powershell
impresario account login                 # alias: impresario account wizard
impresario account status                # offline view of the stored session
impresario account status --online       # validate/refresh the developer token
impresario account logout
```

`login` asks for the email and password interactively (`rpassword`; the
password is wiped with `zeroize` and never written or logged). It performs
GrandSlam authentication, then supports either a trusted-device code or an SMS
code sent to a trusted number; `s`, `r`, `b` and `q` switch to SMS, resend, go
back or cancel. If the account has several Apple developer teams, choose one
with `--team <id>` or at the prompt.

The session lives in `~/.impresario/apple/session.bin` and the anisette state
in `anisette.bin`, both AES-256-GCM encrypted with a random 96-bit nonce. The
32-byte key is in the OS credential store under service `impresario.apple`,
user `session-key`. Apple's short-lived developer token is refreshed from the
stored `spd` + anisette state with `status --online`; re-login is only needed if
Apple invalidates the underlying session. `logout` removes both encrypted
files and the key.

The flow and store are covered by offline unit tests, and a live free-team
Apple ID login with 2FA completed on 2026-10-28 (see `docs/STATUS.md`).
Paid-team App Store Connect API-key provisioning remains unexercised
(`T3-R10`). As of 2026-12-21 the stored session is rejected by Apple
(developer error 1100) and the tvOS/iOS signing profiles expired
(`2026-12-20T10:12:56Z`), so renew with an interactive
`impresario account login --force` and `impresario apple signing provision`
when GrandSlam is reachable. PR #130 normalized the macOS
`X-Mme-Client-Info` token to `<Mac OS X;...>` and its CI artifact verified the
header, but live login attempts on 2026-12-21 failed at the network layer
(`Failed to send initial login request` after GSA closed the TLS connection),
so renewal is not yet complete.

## Impresario Agent for Apple (global setup)

`impresario apple` is also dispatched before workspace resolution. Pairing
records, signing sets, unsigned product sets and personalized DDIs are
machine-global under `~/.impresario/apple/`; a workspace only names the Apple
TV and the app under test.

```powershell
impresario apple status

# once per device (or import an existing pair plist)
impresario apple pair --host <apple-tv-host>
impresario apple import-pair .\remote.plist --save <udid>

# iPhone/iPad once over USB (iOS 18-26), keyed by its configured IP:
impresario apple pair-usb --save <device-ip>
# iOS 27+ device-initiated alternative (Settings > Developer > Paired Macs):
impresario apple pair-host --save <device-ip>

# scripted pairing: start the command, then send the code shown by the TV
impresario apple pair --host <apple-tv-host> --code-stdin

# once per signing identity / Xcode build
impresario apple signing import .\signing-source --name default
impresario apple signing verify --name default --products current --output .\signed-check
impresario apple signing status --name default

impresario apple products import .\build-tvos\Build\Products\Debug-appletvos --name current
impresario apple products status --name current
impresario apple ddi import .\ddi-source --build <build>
impresario apple ddi status

# live check and a manual agent session
impresario apple doctor --host <apple-tv-host> --signing default --products current
impresario apple session --host <apple-tv-host> --udid <udid> --signing default --products current

# recover a wedged XCUITest/testmanagerd session (reboots the TV)
impresario apple restart --host <apple-tv-host> --udid <udid>
```

`--code-stdin` opens the host connection first and reads the code only when the
TV asks for it. Put the Apple TV on Settings > Remotes and Devices > Remote App
and Devices, start the command, then enter the code the TV shows after the host
connects. The TV presents the host as `impresario`. Manual pairing performs the
RPPairing handshake and a pair-verify attempt before pair-setup.

A signing source contains `identity.p12` and one directory per bundle with
`profile.mobileprovision` + `entitlements.plist`. The PKCS#12 password is read
interactively and stored in the OS credential store. For a headless import
only, `IMPRESARIO_APPLE_P12_PASSWORD` is read and not persisted;
`signing clear-password` removes a stored password. There is no plaintext
password file and no password flag.

The product set is imported from Xcode's `Debug-appletvos`/`Debug-iphoneos`
output; exactly one host app, one stub and one `-Runner.app` are required.
The imported host, stub and nested test bundle ids are used to sign and launch
the agent, so a renamed build needs no Rust changes. The DDI is personalized
externally for the OS build reported by RSD; Impresario does not download it.

At runtime `AppleTransport` reads these machine-global stores:

| Variable | Default | Meaning |
|---|---|---|
| `IMPRESARIO_APPLE_SIGNING` | `default` | signing set name |
| `IMPRESARIO_APPLE_PRODUCTS` | `current` | product set name |
| `IMPRESARIO_APPLE_DDI` | detected OS build | explicit DDI directory |
| `IMPRESARIO_APPLE_START_TIMEOUT_SECS` | `120` | wait for the agent port |
| `IMPRESARIO_APPLE_HOST_ID` | host-derived UUID | RemotePairing host id override |

A device needs only its `ip`. Pairing is looked up by UDID, then host, then this
host's identifier (key an IP-defined device directly with `impresario apple
pair-usb --save <device-ip>`), the UDID is learned from the RSD tunnel, and the
agent port is allocated dynamically. The same port
is passed to the UI test as `IMPRESARIO_AGENT_PORT`. The transport installs/signs
over AFC and
InstallationProxy and starts the XCUITest bundle over the direct outer-RSD
`testmanagerd`/`dtservicehub` path; it does not spawn `xcodebuild`, `iproxy`,
`simctl`, `devicectl` or `ideviceinstaller`. Simulator UDIDs are rejected, and
an iPhone/iPad is bootstrapped once over USB in pure Rust (`impresario apple
pair-usb`) before it is driven over Wi-Fi. See `docs/DEVICES.md` §3.3 and
`agents/apple/README.md`; the physical-tvOS path is proven (I-150/I-152), the
iPhone Wi-Fi inspector and full 107-step suite are proven (I-194..I-199), the
short-id host/no-stub path and the full short-id 105-step stub play are
proven (I-156).

## Profiles

Profiles are saved run selections under the top-level `profiles:` mapping of
the **global** `config.yaml` (`~/.impresario/config.yaml`), so they are
available in every workspace. They store the run flags, not secrets.

```powershell
impresario profile save smoke --tag smoke --device web1 --device pocket_phone
impresario profile list
impresario profile show smoke
impresario profile rm smoke                 # `delete` is the long spelling
impresario run --profile smoke              # explicit flags still win
```

Saving/replacing uses a targeted text splice of the `profiles:` block: the
candidate is parsed and the whole file is re-read after the edit, so unrelated
comments, ordering and CRLF endings survive. This path deliberately keeps the
splice (I-127) instead of relying on block-mapping insertion; all other settings
edits use `yaml-edit` 0.3.6 (I-243).

## Test explorer and file operations

`impresario tests` lists scenes, theatres, plays, acts, stages, tags,
platforms, parameters, files and references. It accepts the same `--play`,
`--act`, `--tag`, `--exclude-tag` and `--platform` filters; `--json` is the
stable machine shape consumed by the TUI. Stage rows report the effective
audience: the stage `Audience:` first, then the theatre default, and all seven
platforms when neither restricts the stage.

```powershell
impresario tests list
impresario tests new scene LoginScreen
impresario tests new theatre Auth
impresario tests new play Smoke
impresario tests show click
impresario tests where click
impresario tests grep "Check:"
impresario tests open Smoke
impresario tests rename act Pass Passes --dry-run
```

`new` writes the canonical template and refuses to overwrite without
`--force`; `rename` updates references at identifier boundaries, supports
`--dry-run`, and refuses collisions. `open` uses `$VISUAL`, then `$EDITOR`,
then `code` (the same helper as `config edit`).

## TUI

### Landing, menu and keys

With no arguments, `impresario` opens on a landing screen, not directly in a
workspace. The colorful five-row `IMPRESARIO` wordmark sits above the
remembered-workspace list. The current workspace is first and marked
`current`; a remembered path that no longer exists is marked `missing`.
The details panel shows the selected path, whether its config exists and
whether it is the active workspace. The workspace menu shows the test, device,
app and run counts. Below the workspace rows are `Add current workspace`,
`Doctor` and `Quit`.

| Key | Action |
|---|---|
| Up/Down, `j`/`k` | Move |
| `Enter` | Open the selected workspace or menu row |
| `Esc` | Back one level (overlay/completion/filter first) |
| `Tab` | Focus the prompt on a workspace screen |
| `?` or F1 | Help overlay (keys, slash commands, examples) |
| Ctrl-Q, or Ctrl-C twice within 1.2 s | Quit (terminal restored) |
| Ctrl-Z | Suspend (Unix); terminal is restored and re-entered |

On the landing screen: `a` adds the current workspace, `d` runs doctor and `q`
quits. `Enter` on a missing workspace reports it in the status line instead of
trying to enter it. Entering a workspace opens the workspace menu:
`Overview`, `Runs`, `Resident`, `Tests`, `Coverage`, `Probe`, `Groups`, `Devices`,
`Apps`, `Config`, `Doctor`, `Switch workspace` and `Quit`. `Esc` from menu content
returns to the landing screen; `Esc` from the menu prompt returns to menu
content. `/menu`, `/workspaces` and `/landing` jump directly.

The first-run welcome overlay appears after the first workspace is entered,
not on the landing screen. The Overview/Home screen shows the workspace,
config, devices and apps paths; device/app, scene/theatre/play and run counts;
and active/recent jobs. The global home appears in the first-run overlay. The TUI
deliberately does not probe device reachability or run `doctor` in the
background: use `/doctor` or `impresario device check` when live state
matters. In-app completion notices appear when a followed job reaches a
terminal state.

Prompt editing: history with Up/Down, Ctrl-R reverse search, Tab completion
(device/app/play/act/stage/tag names and slash-command flags), Shift-Tab for
the previous completion, Ctrl-A/E/U/K/W, Alt+Enter or Ctrl-J for a newline,
and bracketed paste. History is `~/.impresario/history` (permission 0600 on
Unix, capped by `ui.history_size`).

### Screens and the run view

**Run view** (from the menu, `/runs`, `/jobs`, `/run` or `/attach` which
submit/follow a job): left pane = jobs, right pane = the followed
job's device → play → act → stage → step tree, current command and rolling log.
The detail pane shows status, duration, devices, plays, message and the
failure screenshot path. Probe steps show the redacted `probe`, `reason` and
`observed.*` evidence as indented lines under the step; `unverifiable` has its
own `?` marker instead of looking like a running step.

| Key (content focus) | Action |
|---|---|
| `j`/`k`, Up/Down, `g`/`G` | Move / first / last |
| `Enter` | Follow the selected job (or open the selected test/file) |
| `b` or `d` | Send the followed job to the background (clears the follow view) |
| `x` or `s` | Stop the selected job at the next command boundary |
| `f` | Pause/resume the log tail |
| `t` | Cycle the device filter (`Tab` focuses the prompt) |
| `/` | Filter the run list (Enter applies, Esc cancels) |
| `r` / `F` | Rerun the selection / rerun failed acts from its report |
| `o` / `p` | Open the report / the failure screenshot |
| `X` or Delete | Remove a finished job's state and logs |
| `?` | Help overlay |

**Tests screen** (menu → Tests, or `/tests`): `j`/`k` move, `g`/`G` first/last, Space marks,
`Enter` opens the file in the editor, `r` runs the selected/marked play or act
(detached), `d` prints the dry-run matrix for the selection. `Tab` returns to
the prompt.

**Coverage screen** (menu → Coverage, or `/coverage`): a read-only matrix of
theatre stage implementations × platforms derived from `impresario tests
--json`, not a separate command. Each stage row unions the platforms of all
theatres implementing that stage and shows the implementation and theatre
counts; the seven columns are `andr` (android), `atv` (androidtv), `web`,
`wos` (webos), `tiz` (tizen), `ios` and `tvos`. Configured devices whose
platform has no implementation are listed under `missing for:`, using the
config spelling (`webOS`, `tizenOS`, `iOS`, `tvOS`). `j`/`k` scroll, `g`/`G`
jump to the top/bottom, and `r` reloads from disk; entering the screen also
refreshes. ASCII mode uses `*` for covered and `-` for missing columns.

**Probe screen** (menu → Probe, or `/probe`): the read-only plan-time probe
matrix for the configured devices, built from `impresario_core::probe::support`
(the same matrix the planner and `docs/PARITY.md` use). Each device row shows
whether `showing`, `player` and `drm` claims can be reached, the strongest
evidence class among reachable sources, the property and DRM-provider counts,
and one line per evidence source with its class and, when unavailable, the
reason. It does not start a live session or touch a device: use `impresario
run --dry-run` for the plan and `impresario probe` (hardware-gated) for live
signals. `j`/`k` scroll, `g`/`G` jump to the top/bottom, and `r` reloads the
device list and matrix; entering the screen also refreshes.

**Groups screen** (menu → Groups, or `/groups`): the effective actor groups
from both device layers, with the winning layer, members, expanded
devices/platforms and any unknown-actor or cycle error. `j`/`k` move, `a` adds
a workspace group, `Enter`/`e` edits the selected group's members, `x`/`Delete`
removes it after confirmation, and `r` reloads from disk; entering the screen
also refreshes. The add form uses `Tab` to switch between name and members.
Every mutation runs the matching `impresario group add|set|remove` child
process, so validation and comment-preserving YAML edits have one
implementation. Group names cannot be renamed in place (see above).

**Devices/Apps/Config screens** (menu → the section, or `/devices`, `/apps`,
`/config`): `j`/`k` move, `g`/`G` jump, `a` adds, `Enter`/`e` edits, `x` or
`Delete` removes after confirmation (`Enter`/`y`; `Esc`/`n` cancels), `o` opens
the owning file in `$VISUAL`/`$EDITOR`, and `r` reloads from disk. Add forms
target the workspace layer; edit and remove target the selected row's winning
layer. Every save runs the matching validated child command (`device
add|edit|remove`, `app add|edit|remove`, `config set|unset`) with the same
`--workspace`/`--global` scope, so validation and comment-preserving YAML edits
have one implementation; a rejected command leaves the form open and reports
the child's error in the status line.

The Devices form edits name (add only), type, IP and port, which is the whole
persisted device record; device `edit` rebuilds the definition exactly like the
CLI. The port is the Android/Android TV ADB port and stays blank when the
implicit `5555` applies. The Apps form edits name (add only), description, comma-separated
`platform=value` lists for platforms, packages and launch activities,
`key=value` launch params, and a Space-toggled clear-data flag. The Config
screen shows each effective setting, its value and winning layer: `Enter`/`e`
opens a value form for a schema setting, `x` confirms an unset, and `a` adds a
key. Add writes the workspace layer unless the key is global-only; edit and
unset target the winning layer (a built-in default is written to the
workspace), and global-only keys always use `--global`.
Derived `typed` rows (`project`, `plays_dir`, `config.path`) and keys unknown
to the settings schema are file-only: `Enter`/`o` opens the file and `x` says
to edit it there. Names and keys are locked while editing.

### Slash commands

| Command | Effect |
|---|---|
| `/run [flags]` | Submit a detached job; `/run --dry-run` prints the plan instead |
| `/jobs`, `/runs` | Open the runs screen (same store as `impresario jobs`) |
| `/menu` | Open the workspace menu |
| `/workspaces`, `/landing` | Return to the landing/workspace picker |
| `/devices`, `/apps`, `/config` | Open those screens |
| `/tests [args]` | Open the explorer; with args runs `impresario tests ...` |
| `/coverage` | Open the theatre stage × platform coverage matrix |
| `/probe` | Open the plan-time probe support matrix |
| `/groups` | Open the actor groups screen |
| `/open <path>` | Open a file/directory with the OS handler |
| `/doctor [--json]` | Run `impresario doctor` and print the result |
| `/fmt [args]`, `/validate [args]` | Run the matching CLI command |
| `/plan [flags]` | Run `impresario run --dry-run` |
| `/attach <id>` | Follow a job inside the TUI (does not spawn a terminal) |
| `/logs <id>`, `/report <id>`, `/stop <id>`, `/rm <id>` | Run the matching CLI command |
| `/profile [args]` | Run `impresario profile ...` |
| `/history`, `/clear` | Show prompt history, clear the activity panel |
| `/home` | Open the Overview screen |
| `/help`, `/?` | Help overlay |
| `/quit`, `/q` | Quit (same as Ctrl-Q) |

A plain line without `/` is run as a CLI command (`run --tag smoke` is the
same as `/run --tag smoke`). `wait`, `lsp`, `mcp`, `mock-agent` and `daemon`
are deliberately refused in the TUI with a pointer to a terminal; they block
or own stdio. An unknown slash command reports the error in the activity line
instead of doing nothing.

`/run` always adds `--detach` (unless `--dry-run`), so every TUI run survives
the TUI. The TUI spawns the CLI with `--workspace`, `--config`,
`--devices-config`, `--no-tui --plain --no-color` and captures its output into
the activity line; on Windows the child is created with `CREATE_NO_WINDOW`.

### First run

The landing screen always comes first. After a workspace without
`impresario.config` is entered (for example the current directory listed as
`current`), the TUI opens an overlay:

```text
Welcome to impresario
No workspace config was found yet. Create the workspace skeleton now?
  [y] create impresario.config, plays/, scenes/, theatres/ and an example play
  [n] or Esc skip; you can create it later with:
      impresario workspace new . --example
```

`y` runs `impresario workspace new <base> --example`; `n`/Esc only dismisses
the overlay. The generated example includes one playable act (`Check: Sample`),
so a fresh workspace immediately validates and can run against a mock. The
first-run overlay is not shown again while that workspace remains open.

### Persistence and crash safety

- `~/.impresario/state.json`: last screen, selected job id, selected test,
  last run tokens, log-follow flag, run filter and device filter.
- `~/.impresario/history`: prompt history (load/save on each accepted line).
- A panic hook and a `Drop` guard restore the alternate screen, bracketed
  paste and cursor; `Ctrl-Z` leaves and re-enters the terminal deliberately.
- The TUI never owns a job. Quitting, crashing or closing the terminal only
  ends the viewer; the daemon and the detached jobs keep running, and
  `/attach`, `impresario attach`, `jobs` and `report` still find them.

## Web console

`impresario web` serves the same workspace through an embedded browser console
on a dedicated port. The console is a CLI client like the TUI: reads use the
shared library functions or the CLI's JSON output, and mutations spawn the
current executable, so validation, exit codes, redaction, device leases and
resident locks are never reimplemented.

```powershell
impresario web                                  # http://127.0.0.1:7810/
impresario web --port 0                         # ephemeral port, URL printed
impresario web --open                           # also open the default browser
impresario web --bind 0.0.0.0 --allow-remote    # trusted networks only
```

The HTML, CSS, JavaScript and favicon are compiled into the binary; there is no
npm, CDN or external font. The console starts with a guided checklist
(workspace, validate, devices, preview, run, inspect), then exposes Runs,
Tests, Coverage, Probe, Groups, Devices, Apps, Config, Resident, Docs and API
screens. The API screen contains the live action schema, endpoint list and
copyable `curl` examples for agents.

Defaults and safety:

- `127.0.0.1:7810`; a non-loopback `--bind` requires `--allow-remote` and is
  trusted-network-only (no TLS, no authentication).
- Reads require a loopback `Host` unless remote mode is explicitly enabled;
  mutations require `Content-Type: application/json` and a matching
  `Origin`/`Host` pair. The action names and parameters are a fixed allowlist;
  values starting with `-` are rejected.
- The console can switch the active workspace after `workspace use` or
  `workspace new`; mutations serialize on one server-wide lock.

The complete user flow, API envelope, action catalogue and security model are
in `docs/WEB.md` (also served as `GET /api/docs/web` and
`impresario://docs/web`). Mutating actions return the child's `exit_code`,
`passed`, `stdout` and `stderr`; a run without `dry_run` is always detached and
reports a `job_id`.

## Element inspector

`impresario inspector` starts the live element inspector on its own port. It
holds the interactive device lease itself and talks to the executor's additive
unary `Inspector` RPCs (the connector for web/webOS/Tizen, the Android agent
and the Apple agent), so it never needs a second device connection:

```powershell
impresario inspector                       # http://127.0.0.1:7311/
impresario inspector --device "LG TV"      # attach one device at startup
impresario inspector --port 0 --open       # any free port, print the URL, open a browser
impresario inspector --listen 0.0.0.0 --token "$env:INSPECTOR_TOKEN"
impresario inspector status --json         # URL, device, revision of the running instance
impresario inspector bench --scenario modal --json
```

The embedded SPA is a three-region inspection workspace: a connection and
remote rail, the live device stage, and a tabbed inspector for Elements,
Locators, Scenes and Session. Edits are byte-preserving previews with a diff;
commit is revision-checked, verifies the written locator cell and undo restores
the previous source. See `INSPECTOR.md` for the design, feature status and
platform support. The same JSON API is used by the `inspector_*` MCP tools (see
`docs/MCP.md`), and the running instance is discovered through
`~/.impresario/inspector.json`.

Safety and limits:

- `127.0.0.1:7311` by default; a non-loopback `--listen` requires `--token`
  (or `inspector.token`). Loopback requests are trusted; remote requests need
  `Authorization: Bearer`/`x-impresario-token`/`?token=`, and mutations also
  require a matching `Origin`/`Host` and `Content-Type: application/json`.
- The inspector is viewport-only and prunes off-screen subtrees before the
  snapshot crosses the wire; the focused element and its ancestors are always
  kept. `inspector.min_visible_percent` (default `0` = any non-zero
  intersection) and `inspector.fps` (1-30, default 4) tune acquisition.
- Acquisition covers web, webOS and Tizen through the CDP connector, Android
  and Android TV through UiAutomator, iOS and tvOS through XCUITest, and
  Flutter through Layer A semantics or the opt-in Layer B bridge. Unsupported
  surfaces return a structured degradation; there is no jailbreak/root path.
  The per-platform matrix and limits are in `INSPECTOR.md` §5.
- `inspector.enabled` is reserved for resident auto-start; v1 starts the
  inspector explicitly. Live device acquisition and browser-shell evidence is
  recorded in `INSPECTOR.md` §11; `inspector bench` measures the hardware-free
  core pipeline (prune, diff, apply, compact, serialize) and records payload
  sizes.
- Scene authoring only accepts paths inside the workspace, refuses stale base
  revisions, and requires `confirm` for cell replacement.

## Acceptance tests

The interactive surface is covered automatically on Windows:

- `crates/impresario-master/tests/tui_pty.rs` drives the **real binary**
  through ConPTY: landing → workspace menu → first-run scaffold (`Enter`, `y`
  → files on disk → quit), landing → menu → slash completion + help overlay,
  and run view (`MockAgent`, `b` detach → quit → `attach` → `report --json`).
  The harness answers ConPTY's startup cursor query (`ESC[6n` with
  `ESC[1;1R`), keeps the PTY master alive, resolves ANSI cursor
  movement/erases in a small screen model and asserts visible text.
- `crates/impresario-master/src/tui/snapshots.rs` renders eleven frames
  through ratatui `TestBackend` + `insta`: landing wide/narrow, workspace
  menu, home wide/narrow, tests explorer wide/narrow, help/filter overlay,
  first-run overlay, followed run view and a small terminal (the "too small"
  path).
- `tests/jobs_cli.rs` covers the daemon and leases: detach returns before the
  daemon exits, a second caller on a live lease follows `--on-busy
  wait|fail|queue`, a stopped job exits 130, recovery marks orphaned jobs
  `interrupted`, and a detached submission releases the caller's stdout
  pipes (Windows regression test).
- Live acceptance: the detached four-device run
  `20261021-080459-ec51` passed 4 devices / 4 plays / 6 acts / 189 steps
  (local Chrome, Android phone, Android TV, LG webOS TV), was attached after
  detaching and produced `report.json` with status `passed`. The LG-only
  diagnosis run `20261021-080418-843e` passed 2/2; the connector fixture
  suite passed 2/2 after `elements()` was fixed to include the collection
  root. The earlier single-web run `20261021-073144-2763` (9/9) remains the
  focused managed-Chromium check.

## Manual checklist: the three Windows shells

Run this on a Windows machine with an interactive desktop. The TUI needs a
real terminal; the non-TUI rows can also be run in CI. Record the shell and
any visual difference (colours, box drawing, cursor) rather than assuming
they match.

Legend: `[x]` = performed on this host; `[ ]` = still to do manually.

### Common preparation (all shells)

```powershell
cargo build
$env:IMPRESARIO_HOME = "$env:TEMP\impresario-shell-check"   # PowerShell
# cmd: set IMPRESARIO_HOME=%TEMP%\impresario-shell-check
impresario workspace new "$env:TEMP\impresario-shell-ws" --example
impresario --workspace "$env:TEMP\impresario-shell-ws" validate
```

Expected: `workspace new` prints every created path; `validate` exits 0 with
0 errors. `impresario --version` and `impresario --help` must fit the window
and exit 0.

### 1. Windows Terminal + PowerShell 7

- [x] Start Windows Terminal, open a PowerShell tab, `cd` to the workspace.
- [x] `impresario` starts on the landing screen with the colorful `IMPRESARIO`
      wordmark and remembered workspaces; no shell prompt is left in the
      scrollback.
- [x] Enter opens the workspace menu; Esc returns to landing; `?`/F1 opens
      help and Esc closes it.
- [x] Type `/he`, see `/help` in the completion popup, press Tab, Enter; the
      help overlay says `Help · Esc closes`.
- [x] Ctrl-R, type `run`, Enter recalls the line; Up/Down walks history.
- [x] `/run --dry-run` shows the matrix overlay; a real `/run` shows
      `Run · running`, `b` detaches with `Detached ... continues in the
      background`, and `/attach <id>` follows it again after completion.
- [x] Resize the window while following a job: content reflows, no panic, no
      duplicated frame. Ctrl-Q restores the original screen and the shell
      prompt is usable.
- [x] `impresario --no-tui` and `impresario --plain` print the plain
      dashboard; `impresario --no-color` removes colour but keeps the layout.
- [x] `impresario completions powershell | Out-String | Invoke-Expression` and
      Tab-complete `impresario ru` → `run`.

Expected: the same layout at 120×30 and at 80×24; box drawing is unbroken;
the status area shows keys, the selected job and the last activity message.

### 2. Windows PowerShell 5.1

- [x] Start `powershell.exe` (not `pwsh`) from the Start menu or `Win+R`.
- [x] Landing, workspace menu, help, `/he` + Tab, Ctrl-R, `/run`, `b`,
      `/attach`, resize and quit were checked; the current landing/menu/no
      colour frames were rerun in Windows Terminal, while the earlier
      conhost pass verified the console host's cursor restoration.
- [x] `--no-color` shows the landing and workspace menu monochrome with the
      same box drawing, spacing and navigation. The session exited 0 and the
      prompt was usable.
- [x] `impresario --plain | more` and the JSON row below do not hang and exit
      0.
- [x] JSON caveat: on PowerShell 5.1 a parenthesised assignment is required
      because `ConvertFrom-Json` emits the array as one pipeline object:
      ```powershell
      $jobs = impresario jobs --all --json | ConvertFrom-Json
      $jobs | Select-Object -First 2 id,status
      # or:
      (impresario jobs --all --json | ConvertFrom-Json) |
        Select-Object -First 2 id,status
      ```
      Verified with seven jobs; the two-row table printed ids and statuses.
      The bare `... | ConvertFrom-Json | Select-Object id,status` form prints
      a blank row on 5.1, so the checklist no longer uses it.
- [x] Run `impresario` with stdin redirected (`echo. | impresario`): it
      prints the plain dashboard, not the TUI, and does not read the pipe.

Known conhost detail: if the window is narrower than 40 columns or shorter
than 12 rows, the TUI prints `terminal too small` and asks to resize or use
`--plain`. It must not draw a corrupted frame.

### 3. cmd.exe (conhost or Windows Terminal tab)

- [x] `cmd /k` (or a Command Prompt tab), `cd` to the workspace.
- [x] `impresario` starts the landing screen; Enter opens the menu; `?` help,
      `/he`+Tab completion, Ctrl-R, `/run --dry-run`, a real `/run`, `b`,
      `/attach <id>`, resize and Ctrl-Q all behave as above.
- [x] `set CI=1` then `impresario`: plain dashboard, exit 0, no TUI.
- [x] `set CI=` then `impresario --plain`: plain dashboard, exit 0.
- [x] `impresario run --dry-run` and `impresario jobs --json` work; JSON is
      parseable (for example `impresario jobs --json > jobs.json`; also parsed
      by PowerShell 5.1 above).
- [x] `impresario completions cmd` exits 2 with the
      PowerShell/bash/zsh/fish/elvish list, not a panic.

Expected: command history, pasted multi-line text and box-drawing characters
are intact; no “not a terminal” error when the TUI is expected.

Screenshots and logs from the 2026-10-22 pass are under
`%TEMP%\impresario-shell-run` on this host (`cmd-landing.png`, `cmd-menu.png`,
`cmd-help2.png`, `cmd-run.png`, `cmd-attach.png`, `cmd-resize.png`,
`ps51-new-landing.png`, `ps51-new-menu2.png`, `ps51-final.txt`,
`ps51-quit-code.txt`); they are evidence, not repository fixtures.

### Automated equivalents already green on this host

The PTY suite exercises the real binary through ConPTY (the same console API
behind Windows Terminal and conhost) for the landing → menu → first-run flow,
completion/help, the run view and detach/close/reattach/report. Ctrl-R and
Ctrl-Q are covered by unit tests and the manual rows; they are not sent through
ConPTY because its input decoder follows the host code page.
`cargo test --workspace` also covers the non-TUI paths, daemon leases and
recovery. The three manual rows above were executed in addition, because they
check the *shell host* (font, resize, scrollback, cursor restoration), not
just the application protocol.

## Troubleshooting

| Symptom | Cause / fix |
|---|---|
| `impresario` prints the plain dashboard instead of the TUI | stdin/stdout is redirected, `CI` is set, or `--no-tui`/`--plain` is active. Run it in a real terminal and unset `CI`. |
| TUI shows `terminal too small` | Resize to at least 40×12 (the TUI prints the requirement). |
| `run --detach` prints a job id but no job appears | Check `impresario jobs --all` and `~/.impresario/jobs/<id>/console.log`; the daemon may have failed to start (exit 3 with the reason). |
| `attach` says `unknown job` | The id belongs to another `IMPRESARIO_HOME`; jobs are per home. |
| A job stays `queued` | Another job owns one of its device leases; `jobs` prints the position, `--on-busy fail` refuses instead. |
| `job is running; wait for it before reading the report` | `impresario wait <id>` or `attach <id>` first. |
| ConPTY test hangs with a blank screen | The harness must answer `ESC[6n` with `ESC[1;1R` **and** keep the PTY master alive; dropping it closes the output pipe (see `tests/tui_pty.rs`). |
| A fixed local port is taken | Connector and agent listeners are allocated dynamically per run, so another service holding `50051` or `50062` does not collide with Impresario. |
