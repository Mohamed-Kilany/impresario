# CLI and web console

`impresario` is one binary with scriptable CLI commands and an embedded web
console. The interactive terminal UI was removed (I-255): interactive work
happens in the browser console (`impresario web` and the persistent
`impresario web-service`), whose mutations still spawn the same CLI
subprocesses. Exit codes, diagnostics, redaction and reporters therefore have
one implementation.

Run `impresario <command> --help` for the generated flag reference. This page
documents the workflows, the job model, the web console/service and the
installer.

## Starting

```text
impresario                    # plain, script-safe dashboard (never reads stdin)
impresario --no-tui           # accepted for compatibility; same plain dashboard
impresario --plain            # accepted for compatibility; same plain dashboard
impresario doctor             # non-interactive diagnosis
impresario web                # foreground web console (127.0.0.1:7810)
impresario web-service start  # persistent background console (port 55555)
impresario install --help     # integrate an unpacked payload into ~/.impresario
```

The bare command never starts an interactive terminal UI and never reads stdin.
It prints the workspace summary and next commands, then exits 0. `--no-tui`
and `--plain` remain accepted as compatibility no-ops so scripts and wrappers
keep working. A missing required value is a usage error (exit 2), never a
prompt in a non-interactive session.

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

`--dry-run` resolves the plan without touching a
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
`evidence` artifact. Live command coverage is mock-driven; on 2026-12-30 the
command was physically run on production STC TV on `androidtv` for `player`
(`state=Playing`) and `drm` (`drm.enabled=true`), while `appletv` used the same
probe through `run` inside one session (see `docs/PROBES.md` and
`docs/STATUS.md`).

## Jobs and the background supervisor

A run is a job with an id shaped `YYYYMMDD-HHMMSS-xxxx`, whether it runs
attached or detached.

- **Attached** (`impresario run`): the job executes in the CLI process and
  writes the same record and logs as a detached one. Ctrl-C cancels the run
  (exit 130); a second Ctrl-C exits immediately. The job is never silently
  left in `running`.
- **Detached** (`run --detach`, `impresario web` run actions and other clients): the job is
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
browser never stops scheduled work. It is a client of the installed executable
and does not shell out to platform tools.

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
`watch list`, `watch status`, `service status`, the MCP watcher list and the web
console Resident screen show the mode. The layered config is re-read each active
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
`watchers_list|start|stop|dumps`) expose the same state to agents, and the web
console **Resident** screen shows and edits the same joined view. No-gap
lifetime leases (D-39) are shown in every watcher view (see `docs/STATUS.md`
gap 21 and `docs/SCHEDULING.md`).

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
Apple ID login with 2FA completed on 2026-10-28 (see `docs/STATUS.md`); after
SMS was refused by Apple on 2026-12-21, a trusted-device 2FA code completed a
`--force` renewal and `account status --online` verified the session
(developer token expires `2027-12-21T12:44:43Z`). The `default` tvOS profiles
and `ios-523d45d` iOS profiles were last renewed on 2026-12-24 through
`2026-12-31T12:04Z`-`12:05Z` with the master CI `51412319009` artifact (the
iPhone UDID pairing alias was restored from the existing `.21` pairing file
with `apple import-pair`; the iPhone was unavailable). Free-team profiles need
periodic renewal; paid-team App Store Connect API-key provisioning remains
unexercised (`T3-R10`).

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
stable machine shape consumed by the web console. Stage rows report the effective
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

## Web console, persistent service and installer

`impresario web` serves the embedded browser console on a dedicated port. It is
the interactive companion to the CLI: reads use shared library functions or
the CLI's JSON output, and mutations spawn the current executable with the
resolved workspace/config/devices paths. The console starts on a guided
checklist and exposes Workspaces, Setup, Apple, Tizen, Doctor, Runs, Tests,
Coverage, Probe, Groups, Devices, Apps, Config, Resident, Docs and API screens.
Artifacts (logs, reports, screenshots and probe evidence) can be inspected in
the page or opened in a new tab. The complete screen/API/security reference is
`docs/WEB.md`.

```powershell
impresario web                                  # http://127.0.0.1:7810/
impresario web --port 0                         # ephemeral port, URL printed
impresario web --open                           # also open the default browser
impresario web --bind 0.0.0.0 --allow-remote    # trusted networks only
```

The HTML, CSS, JavaScript and favicon are compiled into the binary; there is no
npm, CDN or external font. The console defaults to loopback, requires
`--allow-remote` for a non-loopback bind, checks `Host`/`Origin` and
`Content-Type` on mutations, and accepts only the fixed action allowlist.

### Persistent background web console

`impresario web-service` manages one detached console on a stable port so a
desktop launcher or the installed service can open it without keeping a
terminal attached:

```text
impresario web-service start [--port 55555] [--bind 127.0.0.1] [--allow-remote] [--open]
impresario web-service stop
impresario web-service restart [--port 55555]
impresario web-service status [--json]
impresario web-service logs [--lines 40]
impresario web-service open
impresario web-service autostart enable [--port 55555]
impresario web-service autostart disable
impresario web-service autostart status [--json]
```

- The detached child runs the same embedded `impresario web` server with the
  resolved `--workspace`, `--config` and `--devices-config` flags. State lives
  in `$IMPRESARIO_HOME/service/web.json` and is written only after `/api/meta`
  answers as Impresario; the child's output goes to `service/web.log`.
- The preferred port is **55555**. When it is busy, `start` tries the next
  free port in `55555..=55575` and records the actual URL; `--port 0` asks the
  OS for any free port. An explicitly chosen non-default busy port fails with
  exit 3 instead of silently moving. `start` is idempotent when the recorded
  process is healthy, clears stale state, and `status` reports live health and
  the autostart hook state.
- `open` verifies the recorded service and opens its URL, or starts the service
  on the preferred port first when it is not running. Desktop launchers invoke
  `web-service open`.
- Logon autostart is **never installed implicitly**. `autostart enable` (or
  `install --autostart` / the installer's unchecked task) writes a separate
  per-user hook: a Windows Startup `.cmd`, a macOS LaunchAgent
  `com.impresario.web.plist`, or a Linux `systemd --user` unit with a
  `default.target.wants` symlink (an XDG autostart `.desktop` entry when no
  user systemd runtime is available). `autostart disable` removes them. These
  filenames are separate from the resident scheduler's `impresario service`
  hooks so enabling one does not clobber the other.

### Installer and payload layout

`impresario install` integrates an unpacked payload into the per-user
`$IMPRESARIO_HOME` (normally `%USERPROFILE%\.impresario` or
`~/.impresario`):

```text
impresario install [--from DIR] [--port 55555] [--autostart]
                   [--no-start] [--no-launchers] [--json]
```

With `--from DIR`, the installer copies the payload's `bin/`, `agents/`,
`fixtures/`, `sdk/`, `hooks/` and `apple/products/<name>/` trees into the
home. It then ensures the running binary is installed under `bin/`, seeds the
embedded `stub-tests/` suite without overwriting user files, updates the user
`PATH` through the same registry/profile logic as first-run setup, verifies the
installed inventory, starts the persistent web console unless `--no-start`,
creates launcher entries unless `--no-launchers`, and installs the logon hook
only when `--autostart` is passed. `--json` reports the home, workspace, copy
count, PATH result, service state/error, autostart path, launchers, warnings
and exit code. A missing or unusable payload component is reported as a warning
(including a non-usable Apple product set), not hidden. `install` exits 3 when
the requested web service cannot start.

The payload is laid out like the home so runs can reuse it from any directory:

```text
bin/impresario(.exe), impresario-connector(.exe)
agents/android/agent/build/outputs/apk/debug/agent-debug.apk
agents/android/agent-instrumentation/build/outputs/apk/debug/agent-instrumentation-debug.apk
agents/android/agent-target-stub/build/outputs/apk/debug/agent-target-stub-debug.apk
agents/android/impresario-hook/build/outputs/aar/impresario-hook-debug.aar
fixtures/tv-stub/build/stub.ipk, stub.wgt     # webOS and Tizen TV stubs
fixtures/web/...                              # web fixture pages
sdk/web/impresario-hook.js, sdk/apple/ImpresarioHook.swift
apple/products/tvos/{host,runner,stub}.app    # imported unsigned product sets
apple/products/ios/{host,runner,stub}.app
```

Runtime resolution is additive: the connector is found from
`IMPRESARIO_CONNECTOR_BIN`, the executable's directory, then
`$IMPRESARIO_HOME/bin`, then `PATH`; Android APKs come from the environment
overrides, the checkout `agents/android`, then `$IMPRESARIO_HOME/agents/android`;
Apple products use an explicit `IMPRESARIO_APPLE_PRODUCTS` name strictly, or
try `current` then the installed `tvos`/`ios` set for that platform.

### Native installers (Windows, macOS and Linux)

`.github/workflows/release.yml` builds one unsigned native installer per host
platform. The Windows, macOS and Linux host binaries are built in the same
release workflow run from the same commit; Android agent APKs/hook AAR come
from the same-SHA CI artifacts and the Apple products from the same-run
unsigned Apple Xcode call:

- **Windows `impresario-setup-windows-x64.exe`** (`windows-installer` job,
  Inno Setup 6, `packaging/windows/impresario.iss`): built from the same-run
  raw release Windows build (`windows` job on `windows-latest`, artifact
  `impresario-windows-x64`); the same installer job also builds the full
  `impresario-windows-x64.zip` archive. The installer extracts under
  `%USERPROFILE%\.impresario`, runs `impresario install --port 55555
  --no-launchers [--autostart]`, and creates Start Menu shortcuts plus an
  optional desktop shortcut that call `impresario web-service open`. The
  autostart task is **unchecked**; only an explicit check passes
  `--autostart`. Uninstall stops the web service and removes the web-service
  autostart hook.
- **macOS `impresario-setup-macos-universal.pkg`** (`macos-installer` job,
  `packaging/macos/build-pkg.sh`): the unsigned universal package installs the
  home-layout payload under `/usr/local/lib/impresario/payload`, CLI wrappers
  in `/usr/local/bin`, and `/Applications/Impresario Console.app`. On first
  launch (or after a version change) the app runs `impresario install --from
  /usr/local/lib/impresario/payload --no-launchers --no-start`, records its
  version stamp, then starts the service with `web-service restart --open`;
  later launches call `web-service open`. Logon autostart stays opt-in through
  `web-service autostart enable`.
- **Linux `impresario-setup-linux-x64.deb`** (`linux-installer` job,
  `packaging/linux/build-deb.sh`): the unsigned amd64 package (built on Ubuntu
  24.04, `libc6 >= 2.39`) installs the payload under
  `/usr/lib/impresario/payload`, wrappers `/usr/bin/impresario`,
  `/usr/bin/impresario-connector` and `/usr/bin/impresario-console`, and an
  application-menu entry `/usr/share/applications/impresario-console.desktop`.
  The console launcher performs the same per-user `impresario install --from
  /usr/lib/impresario/payload --no-launchers --no-start` first-run/upgrade
  integration and opens the persistent service; logon autostart stays opt-in
  through `web-service autostart enable`.

The payload for all three native packages is the same complete home-layout
tree: host CLI and connector in `bin/`, the three Android agent APKs and hook
AAR under `agents/android/`, unsigned tvOS/iOS Apple product sets under
`apple/products/`, webOS/Tizen TV stubs under `fixtures/tv-stub/build/`, web
fixtures and in-app SDK hooks. The `windows-installer` job stages it in
PowerShell and packages TV stubs with `fixtures/tv-stub/build.ps1`; the
macOS/Linux installers share `packaging/unix/stage-payload.sh`, which imports
Apple product sets through the product binary's `apple products import`
command and builds both TV stubs with `impresario package`. Each installer job
also builds the OS generic archive from the same staged payload:
`impresario-windows-x64.zip`, `impresario-macos-universal.zip` and
`impresario-linux-x64.zip` contain the complete payload plus `install.cmd`
(Windows, `packaging/windows/install-from-archive.cmd`) or `install.sh`
(macOS/Linux, `packaging/unix/install-from-archive.sh`); both run
`impresario install --from <archive-root>` so a non-root per-user install
copies the CLI, connector and all agents into `$IMPRESARIO_HOME`. Each job
uploads its native installer, generic archive and `.sha256` files; the release
bundle includes the `.exe`/`.pkg`/`.deb`, all three full-payload zips and
`SHA256SUMS.txt` checksums them all.

All three packages are unsigned (macOS is not notarized; the binaries are
ad-hoc signed) and the `.pkg`/`.deb` first-run launchers are the only place the
per-user `~/.impresario` integration happens; the OS may require "Open" or an
allow action for unsigned downloads. On Windows the Start Menu and optional
desktop shortcut are created and the user can pin the console from the taskbar
UI; macOS exposes `Impresario Console.app` in Applications/Launchpad and Linux
exposes it in the applications menu, with `install.sh` creating the per-user
`.desktop` and desktop launchers. A clean-VM execution of the installers is
still deferred (`T2-R4`); CI builds and checks the artifacts but does not claim
a clean-VM install, macOS Gatekeeper/Launchpad or Linux desktop-menu acceptance.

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

The CLI and web surface are covered by hardware-free automated tests:

- `crates/impresario-master/tests/web_cli.rs` runs the **real binary** on
  `--port 0` against a `MockAgent`: embedded assets, reads, curated mutations,
  dry-run, structured probe JSON, security checks, setup wizards and
  persistence of definition layers.
- `crates/impresario-master/tests/web_service_cli.rs` starts the persistent
  service on a temporary `IMPRESARIO_HOME` and ephemeral port, verifies
  `service/web.json`, `/healthz` and `/api/meta`, idempotent `start`, status
  JSON and clean `stop`; it also exercises `install --from` payload copy with
  `--no-start --no-launchers --json` (user config/keys preserved, placeholder
  Apple set warned honestly) and the compatibility no-op flags.
- `tests/jobs_cli.rs` covers the daemon and leases: detach returns before the
  daemon exits, a second caller on a live lease follows `--on-busy
  wait|fail|queue`, a stopped job exits 130, recovery marks orphaned jobs
  `interrupted`, and a detached submission releases the caller's stdout pipes
  (Windows regression test). `tests/tests_cli.rs` and `tests/profile_cli.rs`
  cover the test explorer and profiles.
- `tests/ci_workflow.rs` pins the Windows/macOS/Linux installer jobs, payload
  staging, uploads and release bundle checks. PR CI runs a `platform-check`
  matrix (`cargo check --locked -p impresario-master -p impresario-connector`
  on `windows-latest` and `macos-15`) instead of a Windows release artifact
  build; dispatching `CI` with `build_windows_artifact=true` runs the manual
  `windows-artifact` job to upload `impresario-windows-x64` for debugging or
  device validation.
- Historical live runs (pre-I-255 CLI/job evidence, hardware details in
  `docs/STATUS.md`): detached four-device run `20261021-080459-ec51` passed 4
  devices / 4 plays / 6 acts / 189 steps (local Chrome, Android phone, Android
  TV, LG webOS TV); the LG-only diagnosis run `20261021-080418-843e` passed
  2/2; the earlier single-web run `20261021-073144-2763` passed 9/9. These
  runs exercised the same job store and report pipeline that `impresario
  attach`/`report` and the web console read.

## Manual checklist: web console, service and installer

No clean-VM installer run was performed for this change; the installer
artifacts and `impresario install` payload path are covered by CI build and
automated tests only. Run this checklist on clean Windows, macOS and Linux
hosts before claiming one-click acceptance. Legend: `[x]` performed, `[ ]`
still to verify.

- [ ] Double-click `impresario-setup-windows-x64.exe`. It extracts under
      `%USERPROFILE%\.impresario`, updates the user PATH, creates the Start
      Menu shortcut and optional desktop shortcut, and leaves the autostart
      checkbox unchecked by default.
- [ ] After install, `impresario --version` resolves in a new shell, the web
      console answers on `http://127.0.0.1:55555/` (or the next free port),
      and the Start Menu shortcut opens it.
- [ ] Install `impresario-setup-macos-universal.pkg` on macOS, open
      `Impresario Console.app` from Applications, and verify the first launch
      integrates `~/.impresario` (payload, PATH line, launchers), starts the
      web console, and later launches reuse it. The package is unsigned, so
      verify the documented Gatekeeper allow step.
- [ ] Install `impresario-setup-linux-x64.deb` on Ubuntu 24.04 or newer, open
      Impresario Console from the applications menu, and verify the same
      first-run integration and service; verify `apt remove`/`dpkg -r` leaves
      `~/.impresario` user data intact. Also verify `./install.sh` from the
      macOS/Linux full-payload zip archives and `install.cmd` from the Windows
      zip (all agents must land under `~/.impresario`).
- [ ] Re-run the installer with the autostart task checked; verify a single
      web-service Startup `.cmd` exists and `impresario web-service autostart
      status --json` reports it. Uninstall removes the hook and stops the
      service while user workspaces/config/keys remain.
- [ ] Occupy 55555 with another process and run `impresario web-service start`;
      verify it selects the next free port and `web-service status --json`
      reports it; `web-service open` opens the recorded URL.
- [ ] In the console, switch/create workspaces in Workspaces, run Doctor, save a
      test edit, detach/preview a run, open a log/report/artifact, and use the
      Setup/Apple/Tizen read models without entering secrets in the browser.
- [ ] `impresario`, `impresario --no-tui` and `impresario --plain` print the
      plain dashboard, exit 0 and do not read stdin, including with redirected
      stdin and `CI=1`.
- [ ] `impresario --help` lists `web`, `web-service` and `install`; existing
      CLI commands and `--json` shapes remain unchanged.

## Troubleshooting

| Symptom | Cause / fix |
|---|---|
| `impresario` prints the plain dashboard | Expected: the bare command is always script-safe and never starts an interactive terminal UI. Use `impresario web` for the browser console. |
| `web-service start` says the preferred port is busy | An explicit non-default port fails with exit 3; omit `--port` to use 55555 with fallback through 55575, or pass `--port 0` for an ephemeral port. |
| The persistent console is not answering | Check `impresario web-service status --json` and `impresario web-service logs`; stale state is cleared by the next `start`. |
| `install` warns about a missing agent or Apple product set | The payload is incomplete or the Apple bundles are placeholders; run `impresario install --from <unpacked payload>` again or import the product set with `impresario apple products import`. |
| `run --detach` prints a job id but no job appears | Check `impresario jobs --all` and `~/.impresario/jobs/<id>/console.log`; the daemon may have failed to start (exit 3 with the reason). |
| `attach` says `unknown job` | The id belongs to another `IMPRESARIO_HOME`; jobs are per home. |
| A job stays `queued` | Another job owns one of its device leases; `jobs` prints the position, `--on-busy fail` refuses instead. |
| `job is running; wait for it before reading the report` | `impresario wait <id>` or `attach <id>` first. |
| A fixed local port is taken | Connector and agent listeners are allocated dynamically per run, so another service holding `50051` or `50062` does not collide with Impresario. |
