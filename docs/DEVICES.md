# Devices: setup per platform

How to prepare each platform, and how to run the automated checks against it.
"Verified" means the commands ran successfully on the development host
(Windows, Android SDK 36, JDK 24) or on the stated CI runner. Toolchain
requirements live in `README.md` and the workspace `Cargo.toml`; CI is the
authoritative build/test gate. Sections that need hardware or host credentials
not available here say so explicitly; dated evidence and current gaps are in
`docs/STATUS.md`.

## The model (D-01, D-02)

The master is always the gRPC **client**. Every executor is a gRPC **server**:

- web/webOS/Tizen → the `impresario-connector` process (spawned or dialed by
  the master),
- Android -> an **instrumentation process** started over Impresario's native
  ADB transport (no `adb` binary at runtime; I-121),
- iOS/tvOS → Impresario Agent inside an XCUITest bundle, started by the
  pure-Rust RemotePairing/RSD transport.

`impresario device check` probes one device end to end: transport →
handshake → `Shutdown` (no `Session` stream). `devices check` remains an alias.

**Devices and apps are separate** (D-21, TASK-2 §5). A device owns how to reach
the hardware; an app owns what runs on it.

The public device schema has four fields per device: an optional `name`, the
exact product `type`, the device `ip`, and an optional Android ADB `port`.

```yaml
# impresario.devices.config (workspace) / ~/.impresario/devices.yaml (global)
devices:
  - name: living_room_tv   # optional; derived as <type-slug>-<ip> when omitted
    type: webOS            # web | webOS | tizenOS | android | androidtv | iOS | tvOS
    ip: 192.168.1.50
  - name: pocket_phone
    type: android
    ip: 192.168.1.61
  - name: flutter_phone
    type: android
    ip: 192.168.1.63
    port: 38103            # Android/Android TV wireless-debugging port
  - type: android
    ip: 192.168.1.62

# Optional top-level actor groups. Members are device names or nested
# `@group` references; the workspace group list replaces a global one by name.
groups:
  living_room: [living_room_tv]
  phones: [pocket_phone, @spare_phones]
  spare_phones: [android-192-168-1-62]
  all_screens: [@living_room, @phones]
```

Android wireless debugging may publish ADB on a per-boot dynamic port. Set
`port` to that port for `android` and `androidtv` devices; the value must be an
integer from 1 to 65535. Omitting it keeps the historical default `5555`. Other
device types reject `port` because their protocol ports are fixed.

`groups:` is separate from the device entries. Group names use the
same rule as device names (`[a-z0-9][a-z0-9_-]{0,62}`). Expansion is recursive
and de-duplicated; an unknown member is `IMP-CFG-007` and a membership cycle is
`IMP-CFG-008`. Global and workspace layers merge group-by-group (workspace
wins), and a group may reference devices or other groups from either layer
after the merge. Groups are accepted anywhere an actor list is accepted:
`Actors:`, `Perform For/Except`, `--device @group` and its visible alias
`--actor @group`. A run selection narrows a play's actor set; members of a
selected group that the play does not use simply do not run.

Groups can be edited without hand-editing the YAML:

```powershell
impresario group add phones pocket_phone @spare_phones
impresario group add screens @phones --workspace
impresario group set phones pocket_phone
impresario group list --json
impresario group remove screens --workspace
```

`group` writes the global layer unless `--workspace` is given. Each edit
preserves comments and ordering, then re-validates the merged layers, so a
cross-layer reference cannot be broken by removing or replacing a group. In the
web console (`#/groups`), the Groups screen lists the effective groups with
their winning layer and resolved devices and can set/remove groups through the
same validated CLI actions. Renaming is not supported because it would need to
rewrite references in both layers.

Transport, protocol ports, pairing, signing and credential references are
derived during planning; the optional Android `port` is the one file-level
override:

| Type | Derived transport | Default protocol port |
|---|---|---|
| `web` on `127.0.0.1` | launch headless Chromium (`launch:headless`) | — |
| `web` on another IP | CDP | `9222` |
| `webOS` | SSH | `9922` |
| `tizenOS` | SDB | `26101` |
| `android`, `androidtv` | native ADB over TCP | `5555` (override with `port`) |
| `iOS`, `tvOS` | RemotePairing/RSD | discovered |

Connector and native-agent gRPC listeners are allocated on fresh loopback
ports per run, so parallel jobs cannot collide. The test suite may inject
internal overrides through a debug-only sidecar; that file is never read by a
release build and is not part of the schema.

```yaml
# impresario.apps.config (workspace) / ~/.impresario/apps.yaml (global)
apps:
  - name: shop
    platforms:
      android: { id: com.example.shop, package: ./build/app.apk }
      webos:   { id: com.example.shop, package: ./build/shop.ipk }
      web:     { url: http://localhost:8080/index.html }
    options:
      clear_data: true
```

A play binds with `App: shop` (after `Play:`/`Description:`, before `Var:`);
`--app shop` overrides it. Global and workspace layers merge by name, and the
workspace wins. `impresario device add`/`app add` default to the global layer;
pass `--workspace` to edit the workspace file. Secrets stay in the OS
credential store; no passphrase or private key is written to a device file.

The web console's Setup screen (`impresario web`, `#/onboarding`, `/api/onboarding`)
is a read-only view of the effective device list and provides forms for the
curated POST actions `device_add`, `device_edit`, `device_remove`,
`device_discover` and `device_passphrase_clear` (the Devices screen covers
rename/remove). `device_add` and `device_edit` accept an optional ADB `port`
(1-65535) only for `android` and `androidtv`; all other types reject it.
Discovery probes the host and is never run on screen load. The screen reads
only the boolean saved/not-saved state of webOS passphrases; saving a
passphrase, pairing codes and the terminal `device wizard` remain terminal or
on-device steps.

### App install, uninstall and check shortcuts (T2-R3)

`impresario app install <app> --device <d>` and `app uninstall <app> --device
<d>` are scriptable shortcuts over the same transport install/remove paths a
run uses; `app check <app> --device <d>` adds the installed state and the
strongest signature evidence each platform can provide. `--device` accepts a
name, `@group` or `all` and is repeatable; the app's exact platform entry is
required (no family fallback), relative packages resolve against the workspace
file, and `web` devices are rejected. Definition problems fail before hardware
with exit 2; device failures exit 3.

| Platform | install | uninstall | check `--device` |
|---|---|---|---|
| Android / Android TV | `AdbClient::install_apk` over the native ADB transport, then `pm list packages` confirms the id | `uninstall_package`, idempotent | `pm list packages`; installed signature not checked (no native reader) |
| webOS | deterministic IPK packaging + `dev/install` + `listApps` verification, as a run | `dev/remove` + `listApps` verification, idempotent | `dev/listApps`; installed signature not checked (no native reader) |
| Tizen | same signing profile/DUID + `vd_appinstall` path as a run | `vd_appuninstall <app-id>` + `vd_applist` verification, idempotent | `vd_applist`; the configured `.wgt` is inspected, and the profile must be unexpired and cover the TV's DUID. An unsigned source `.wgt` is reported as re-signed by the runner, not failed |
| iOS / tvOS | pairing lookup + RSD tunnel + `InstallationProxy`; no DDI mount or signing | `InstallationProxy` uninstall, idempotent | `InstallationProxy` app lookup; installed signature not checked (no native reader) |

`app install` requires a configured `platforms.<platform>.package`
(`IMP-APP-006`); `app uninstall` does not need the artifact to still exist.
The Apple shortcut is a convenience over an already-signed package; a run still
mounts the DDI and signs when needed, so use the run path for unsigned builds.
Hardware acceptance passed on 2026-12-01: Android (`android-phone`) check
installed -> uninstall removed -> check not installed -> install -> check
installed; LG webOS (`lg_webos`) check not installed -> install -> check
installed -> uninstall removed -> check not installed (then reinstalled for
the inspector). Installed-signature verification was reported unsupported on
both, as designed (see `docs/STATUS.md`).

---

## 1. Web / Chromium — platforms `web`, `webos`, `tizen` (connector)

### Setup — verified on this host (headless Chrome)

- A Chromium-based browser is required. Lookup order is `$CHROME_BIN` (must
  name a file), then the managed Chrome for Testing install
  (`~/.impresario/tools/chromium/<version>/<platform>`), then `PATH`
  (`google-chrome`, `chrome`, `chromium`, ...), then OS-specific install
  locations (I-35/I-123). Nothing found -> `DEVICE_UNAVAILABLE` with an
  explanation.
- Optional managed browser: `impresario tools install chromium` downloads the
  pinned Chrome for Testing build after consent (or `--yes`), verifies its
  SHA-256 (the pinned size is shown for consent), and extracts it under the
  Impresario home. `doctor` only
  reports whether it is present; a run never downloads. On Windows the
  installer also grants the AppContainer RX ACEs the sandbox needs (I-123);
  on Unix the macOS app-bundle relative symlinks are accepted only after
  target validation and traversal checks (I-264). Windows x64 was live-verified
  here; the CI matrix validates all five pinned archives (Windows x64, Linux
  x64/arm64, macOS arm64/x64), runbook §4.2.
  `CHROME_BIN` and system Chrome remain supported.
- `impresario-connector` is resolved as `$IMPRESARIO_CONNECTOR_BIN`, else a
  sibling of the master binary, else `impresario-connector` on `PATH` (I-33).
  The master starts it on a fresh loopback port for every run.
- The device `ip` selects the mode:
  - `127.0.0.1` (or another loopback address) — the target endpoint is
    `launch:headless`; the connector launches Chromium headless with a private
    profile and owns the process;
  - any other IP — the connector attaches to Chrome already running with
    `--remote-debugging-port=9222` on that host.

Example device and app:

```yaml
devices:
  - name: desktop_chrome
    type: web
    ip: 127.0.0.1

apps:
  - name: desktop_page
    platforms:
      web:
        url: file:///D:/fixtures/web/index.html
```

Commands (verified):

```powershell
cargo build --workspace
cargo test -p impresario-connector     # headless-Chrome fixture suite (spec 10.3)
impresario device check desktop_chrome
impresario run --play plays/login.play --device desktop_chrome --app desktop_page
```

Phase 2 theatrical acceptance (2026-10-20): the web fixture workspace (table
scene, generated `theatres/web_smoke.theatre`, `Perform:` play) validated with
0 warnings and ran green — `run 20261020-133846-23c0: passed (1.87 s, exit 0)`,
9 steps, 0 failed, including click/type/select/scrollto. The run used a local
`web` device and `fixtures/web/index.html`.

### Media probe fixture

`fixtures/web/media.html` (with locally generated `sample.webm` VP8/Opus and
`sample.png`) contains a playing video, an audio-only element using the Opus
track, a decoded image, an image-like slot and an intentionally missing piece.
It is exercised by
`cargo test -p impresario-connector --test fixtures_suite
media_probes_collect_showing_player_and_drm_evidence`, which covers

- `Showing` coverage/decoded/source and the missing-piece FAIL;
- `Player` playing/position/duration/resolution/muted/error for video and
  audio-only playback;
- `DRM-disabled` (no EME), plus image decode/source.

`fixtures/web/hook.html` loads `sdk/web/impresario-hook.js` and reports the real
`HTMLMediaElement` state through `window.__impresarioHook`; use it to check the
optional hook path. The fixture suite skips when no Chromium is available, so
CI on a Chrome-less host is not evidence. For a real TV, the browser is
reached through the TV's own CDP forward and the same probes apply; real-TV CDP
is hardware-verified on LG/Tizen (HD-7 closed, 2026-10-29).

Notes:

- Connector listeners are allocated dynamically, so a local service already
  holding a fixed port (for example `multipassd` on `50051`) cannot collide
  with a run.
- `cdp_backend: chromiumoxide` remains an internal option (D-03); the typed
  backend needs the browser websocket from `/json/version` (I-39). It is not
  part of the public devices file.

### 1.3 webOS (TV) — native SSH transport (hardware-verified 2026-10-29)

The executor is still `impresario-connector` (D-03), but the host-side device
work is Impresario's own SSH/SFTP/luna client. No `ares-*`, `ssh`, `scp`,
`openssl` or `luna-send` process runs on the host (D-19/I-138).

**TV setup**

1. Install/enable the **Developer Mode** app, turn on Dev Mode Status and the
   Key Server, and note the six-character passphrase.
2. Add the device with `impresario device wizard`. After the IP step the wizard
   reports whether a passphrase is already saved (on a terminal) and always
   asks whether to save or replace one. A terminal reads the passphrase hidden
   and stores it in the OS credential store under the chosen device name;
   piped/scripted input reads a plain line with an explicit warning and does not
   query the store. The definition still contains only `name`, `type` and `ip`.
3. The web console Setup screen shows whether a passphrase is saved (never the
   value) and offers a confirm-gated Clear (`device_passphrase_clear`); saving
   and replacing the passphrase stay in the terminal or wizard flows.

**Device definition**

```yaml
devices:
  - name: living_room_tv
    type: webOS
    ip: 192.168.1.50
```

- SSH is derived for `webOS` and always uses port `9922`.
- The first connection fetches `http://<tv>:9991/webos_rsa` and stores the
  encrypted key at `~/.impresario/keys/webos/<host>.pem`.
- Save the six-character Developer Mode passphrase once in the OS credential
  store; the entry is keyed by the configured device name and is global across
  workspaces. It is never written to a device or workspace YAML file.
  `IMPRESARIO_WEBOS_PASSPHRASE` overrides the saved value for one process.
  The store is the native one: Windows Credential Manager, macOS Keychain, or
  Linux Secret Service (GNOME Keyring/KWallet). A headless Linux host with no
  Secret Service fails explicitly; use the environment override there.
- The first host key is remembered in `keys/webos_known_hosts`; a later change
  is rejected. Host-key pins and private-key overrides are internal
  test/wizard state, not public device fields.
- The connector listener is allocated on a fresh loopback port for every run;
  parallel TVs cannot collide.

**App definition**

```yaml
apps:
  - name: shop
    platforms:
      webos:
        id: com.example.shop
        package: ./build/web      # directory or an existing .ipk
```

A directory containing `appinfo.json` is packaged deterministically into the
cache. A `.ipk` is inspected before use. `impresario package webos ./build/web`
produces the same package explicitly.

**What a run does**

1. Connects SSH as `prisoner`, verifying the pinned/TOFU host key.
2. Starts the local connector on a fresh loopback port.
3. Uploads the `.ipk` to `/media/developer/temp` (SFTP, exec `cat` fallback).
4. Streams `com.webos.appInstallService/dev/install` until a terminal state and
   verifies the app through `dev/listApps`; presence of a pre-existing app is
   not accepted as proof of an update.
5. Launches through `com.webos.applicationManager/launch`, waits for the
   inspector port (default 9998; `IMPRESARIO_WEBOS_INSPECTOR_TIMEOUT_MS`,
   default 20 s), and forwards it over SSH.
6. Hands `ws://127.0.0.1:<local-port>` to the connector handshake. With no
   `package`, the transport attaches to an already-installed app.

```powershell
impresario device passphrase living_room_tv   # prompt once; saved in the OS keychain
impresario device passphrase living_room_tv --status
impresario device passphrase living_room_tv --clear
impresario device check living_room_tv
impresario run --play plays/smoke.play --device living_room_tv --app shop
```

`--stdin` reads the passphrase from standard input instead of prompting, for a
password manager; `IMPRESARIO_WEBOS_PASSPHRASE` takes precedence over the saved
entry for one process and is never persisted by a run.

`device check` is read-only: it connects, queries `deviceInfo`/`listApps`, and
tears down; it does not install or launch. It reports a warning if luna cannot
answer rather than inventing device details. This LG TV rejects SFTP writes, so
the transport's exec `cat > /media/developer/temp/...` fallback is the live
upload path. Install success is the luna terminal `installed` state plus a
`dev/listApps` version match. Some firmware only acknowledges the subscription;
the transport keeps reading for a 60 s grace, then gives `listApps` 90 s to
report the requested version. The subscription is not closed on the initial
ack, because that aborted first installs on this TV.

**Hardware verification (HD-3, HD-7 — passed 2026-10-29)**

The LG TV at `192.168.93.116` (SSH 9922, key server 9991) is hardware-verified
through the native transport:

- the Developer Mode passphrase is saved per device name in the OS credential
  store (`impresario device passphrase <name>`); the 2026-10-29 run used the
  session-only `IMPRESARIO_WEBOS_PASSPHRASE` override before that command
  existed. On 2026-11-02 the real passphrase was saved for `lg_webos` and
  resolved by the 1.0.0 CLI;
- SFTP writes are rejected by this TV, so the SSH `cat >
  /media/developer/temp/...` fallback carried the IPK;
- `com.impresario.stub` 1.0.1 -> 1.0.2 passed 105/105 steps
  (`20261029-065359-d11c`, 26.5 s), and 1.0.2 -> 1.0.3 passed 105/105
  (`20261029-082618-7cc3`, 27.1 s); both verified the installed version through
  `dev/listApps`, launched the app, forwarded the inspector over SSH and drove
  the `Player => Video Playing` probe;
- `device check` prints `deviceInfo query failed: ... Denied method call
  "query"` because this firmware denies the luna query, but the app list is
  returned and the check completes;
- the historical run pinned the connector at `127.0.0.1:50151` because
  `multipassd` owns 50051; current builds allocate an ephemeral port per run.

For re-verification: record model/firmware and `device check`; package the
fixture; run install and update; then exercise invalid-package and
wrong-passphrase failures. The 2026-10-29 runs cover install, update, launch and
CDP; the negative cases remain fixture-tested.

### 1.4 Tizen (TV) - native SDB transport (hardware-verified 2026-10-29)

The executor is still `impresario-connector`; the host-side SDB protocol,
package signing and forwarding are native Rust. No `sdb` or `tizen` process
runs on the host (D-19/I-140...I-142).

**TV setup**

1. On the TV enable **Developer mode** (Apps panel) and enter the host PC's IP.
2. Reboot the TV so the developer-mode daemon accepts connections on TCP
   `26101`.
3. Add the device with `impresario device wizard`. After the IP step the wizard
   lists the imported signing profiles, marks the machine-global selection
   (`IMPRESARIO_TIZEN_PROFILE`, default `samsung`), and offers `c` create,
   `i` import or `k` keep. Create uses the same native Samsung browser login as
   `sign tizen profile create`; import asks for the author/distributor PKCS#12
   paths and their passwords (hidden on a terminal). A failed create/import
   returns to this menu; `b` returns to the IP step and `q` cancels without
   writing. Selection stays machine-global, so the device file still contains
   only `name`, `type` and `ip`.

**Device definition**

```yaml
devices:
  - name: living_room_tv
    type: tizenOS
    ip: 192.168.1.51
```

SDB is derived for `tizenOS` and always uses port `26101`. It authenticates
with a locally generated RSA key at `~/.impresario/keys/tizen_adbkey`; the TV
may show a confirmation prompt on the first connection. The signing profile
defaults to `samsung` (required on Tizen 7.0+; see `docs/SIGNING.md`) and can
be changed with `IMPRESARIO_TIZEN_PROFILE`. There is no per-device profile
field. The connector listener is allocated dynamically per run.

**Signing profile (Tizen 7.0+)**

The guided route creates a Samsung-issued profile for the TV without Tizen
Studio. Run it from the machine with the browser and keep port `4794` free
(close Tizen Studio's Certificate Manager):

```powershell
impresario device check living_room_tv   # prints the TV DUID
impresario sign tizen profile create --name samsung --duid <DUID> `
  --email you@example.com
impresario sign tizen profile show samsung
```

The same create flow is available from `impresario device wizard` after the
IP step, together with a PKCS#12 import flow and a keep option. The wizard does
not write a profile name to the device file; the transport still selects the
machine-global `IMPRESARIO_TIZEN_PROFILE` (default `samsung`).

The browser opens Samsung's normal account login; complete the login and any
2FA there. Impresario does not read or store the Samsung password. The
distributor certificate is requested with one `URN:tizen:deviceid=<DUID>` SAN
per `--duid` (repeat the option or use a comma-separated list, up to 50).
Samsung's callback for the 2026-10-29 and 2026-12-27 test accounts omitted the
email address; pass `--email` for accounts whose callback has no `email` field.
The command still works without it when the callback supplies one.

To import an existing author/distributor pair instead:

```powershell
$env:IMPRESARIO_TIZEN_AUTHOR_PASSWORD = '...'
$env:IMPRESARIO_TIZEN_DISTRIBUTOR_PASSWORD = '...'
impresario sign tizen profile add samsung `
  --author .\keys\author.p12 --distributor .\keys\distributor.p12
impresario sign tizen profile show samsung
```

The distributor certificate must contain the TV's DUID
(`URN:tizen:deviceid=<DUID>`). `device check` prints the DUID and warns when
the profile does not cover it or is expired. On 2026-12-27 `profile create`
created `samsung` for DUID `P7CIFS3MU3C26` (valid through
`2027-12-27T11:15:27Z`), after which `app install stub --device samsung-tv` and
`app check stub --device samsung-tv` passed (`docs/STATUS.md`).

On 2026-10-25 a temporary **self-signed** profile passed the local profile and
DUID checks and the TV accepted the upload and `0 vd_appinstall` command, but
the installer rejected the package with
`[118, -12] Invalid certificate chain with certificate in signature`.
Self-signed certificates cannot install apps on a retail TV; use
`profile create` or a Samsung-issued author/distributor profile that covers the
DUID.

**App definition**

```yaml
apps:
  - name: shop
    platforms:
      tizen:
        id: shop.main
        package: ./build/shop.wgt   # .wgt; an app directory must be packaged first
```

**Package-ID limit.** The TV limits the `<tizen:application package=...>` id in
`config.xml` to **10 characters**, and the dotted app id must start with that
package id plus a dot. Longer package ids fail at install with
`[118, -4] Load archive info fail` (the self-signed/ID diagnostics that led to
this are recorded in I-157). The shared fixture therefore uses package
`impresario` and app id `impresario.stub`. A Tizen `.wgt` must not contain
`appinfo.json`; a webOS `.ipk` must not contain `config.xml`. The fixture
builder `fixtures/tv-stub/build.ps1` stages the shared HTML with only the
platform manifest. The shared fixture is a remote-key-only TV app: D-pad moves
focus, OK activates, Back returns home, and there are no click/mouse/touch
handlers. Every non-IR key updates `stub_key_log`, and the focused row uses a
high-contrast amber/white ring that is also driven by an explicit `.focused`
class. Tizen registers the remote keys through `tizen.tvinputdevice` with the
`tv.inputdevice` feature/privilege and handles the native Exit 10182,
MediaPlayPause 10252, Caption 10221, MTS 10195, Search 10225 and Menu 18 codes;
webOS uses `disableBackHistoryAPI` and distinguishes Back/Exit (both 461) by
`event.key`.

**What a run does**

1. Connects over SDB, authenticating with the local RSA key.
2. Reads capabilities, `platform_version`, staging (`sdk_toolpath`) and DUID.
3. On Tizen 7.0+: uses the selected signing profile (default `samsung`),
   signs the package for the DUID, validates it, and caches it by package
   hash/profile/DUID. On older versions: installs the original package.
4. Pushes to a unique, space-free `impresario-<pid>-<ms>.wgt` in the staging
   directory. Every SDB WRTE is acknowledged; unacknowledged or oversized sync
   frames make sdbd drop the connection. Runs
   `0 vd_appinstall <package-id> <remote>` using the
   `<tizen:application package=...>` id (not the dotted app id). Success is
   confirmed by `app_tizen_id`/`app_package_name` in `0 vd_applist`, not by
   trusting the install output.
5. Runs `0 debug <app-id>` for the inspector port and forwards it with a native
   SDB `tcp:` channel. The forward retries transient sdbd handshake drops
   (three attempts with backoff) before reporting the inspector endpoint dead.
6. Hands `ws://127.0.0.1:<local-port>` to the connector handshake. Teardown
   uses `0 was_kill`.

```powershell
impresario device check living_room_tv
impresario run --play plays/smoke.play --device living_room_tv --app shop
```

`device check` reads capabilities/DUID/app list and profile status only; it
does not install, launch or sign.

**Hardware verification (HD-4, HD-7 — passed 2026-10-29)**

The Samsung TV at `192.168.93.37:26101` (`UA55CU8500UXSA`, Tizen 9.0, DUID
`P7CIFS3MU3C26`) is hardware-verified through the native transport:

- `impresario sign tizen profile create` obtained a Samsung-issued,
  DUID-bound author/distributor profile through the browser login, with no Tizen
  Studio, Java, `openssl` or Samsung password stored by Impresario. The
  callback omitted the email for this account, so `--email` was supplied; the
  profile was created and `profile show` reports both certificates valid to
  2027-10-29.
- The TV installed package `impresario` / app `impresario.stub`, launched it
  with `0 debug`, served CDP through the SDB `tcp:` forward, and passed the
  shared 105-step stub play (`20261029-082529-96bd`, 30.8 s, 10 stages, 0
  failures), including the `Player => Video Playing` probe.
- The TV requires the package id to be at most 10 characters. Longer ids fail
  with `[118, -4] Load archive info fail`; the app id must start with
  `<package>.`.
- The SDB connection occasionally drops a handshake with `early eof` or
  `An existing connection was forcibly closed`; the transport retries the
  forward, and a retry succeeds.

For re-verification: record model/firmware, `device check`, DUID and profile
coverage; install an updated fixture and confirm the app-list version; test a
profile without the DUID, an expired certificate and a corrupted `.wgt` (these
negative cases remain fixture-tested). The Tizen < 7 unsigned branch still
needs older hardware.

**Hardware access log (2026-10-29)**

- **Tizen** — `192.168.93.37:26101`, `device check samsung_tizen` passed with
  the native SDB transport: `Tizen TV · Tizen 9.0 · 0x0 @1x · SDB (native)`;
  the banner is `device::UA55CU8500UXSA::0` (55" CU8500). The handshake
  completed **without an AUTH challenge**, so capability parsing, DUID and the
  app-list read are hardware-verified, but the RSA AUTH path is not. On
  2026-10-29 a native Samsung-issued profile installed and launched package
  `impresario` / app `impresario.stub`; the 105-step play passed
  (`20261029-082529-96bd`). Package signing, upload, `0 vd_appinstall`,
  `0 debug`, forwarding and the `Player` probe are now verified; the exact
  success text for `vd_appinstall` is still not treated as proof (the app list
  is authoritative).
- **webOS** — `192.168.93.116`. TCP 9922 and 9991 are reachable. The key server
  served `/webos_rsa`; the encrypted key is
  `~/.impresario/keys/webos/192.168.93.116.pem`. The Developer Mode passphrase
  is saved per device name in the OS credential store; the 2026-10-29 session
  used `IMPRESARIO_WEBOS_PASSPHRASE` before the save command existed. Native SSH install/update,
  launch, forwarding and the 105-step play passed (`20261029-082618-7cc3`);
  SFTP writes are rejected, so the exec `cat` fallback carried the IPK. The
  2026-10-21 four-device run used the web connector path, not `WebOsTransport`.
- **Apple TV** – now `192.168.93.19` (the 2026-10-27 P0 run; the
  2026-10-26 run used `10.102.93.222`).
  AirPlay `/info` reports `AppleTV5,3` (Apple TV HD), `RAMA (4)`, device ID
  `B6:FD:1D:0C:99:3C`, build `23J582`; the developer record reports UDID
  `a4d6ff71e98403878ba98fe85cb77e8d98d622e5`. Impresario Agent, the stub and
  the UI-test bundle are installed, the personalized DDI is mounted, and
  `testServe` passed with a real handshake/shutdown over the direct-RSD path
  (I-150). `AppleTransport` now uses the same pure-Rust path; `device check`
  passed on this Windows host with the pre-rename bundle ids. The renamed
  short-id bundles now have profiles (expiry 2026-11-04) and passed the ordinary
  host/no-stub run and the full 105-step stub play; see `docs/STATUS.md` HD-1.

**Hardware access log (2026-11-02, 1.0.0 pre-release)**

- **Tizen** — the 1.0.0 reset smoke passed 106/106 steps in 33.1 s
  (`20261102-084244-477b`) against the rebuilt `fixtures/tv-stub/build/stub.wgt`.
  It exercised the 700 ms long press (`status=long-pressed` with the counter
  unchanged), focus/visibility, native D-pad/back, numpad/media keys and the
  media screen. `device check` still reports Tizen 9.0, DUID
  `P7CIFS3MU3C26`, profile `samsung` valid to 2027-10-29.
- **Apple TV** — the rebuilt short-id products from `88dc852` (including the
  `chosen: Option B` status fix) were imported as `apple/products/current`.
  `apple doctor` reported `ready` with the DDI mounted, and the 1.0.0 smoke
  passed 104/104 steps in 3m22s (`20261102-084322-7f1a`), including the long
  press and native key log. The existing profiles expire `2026-11-04`.
- **webOS** — the real LG passphrase was saved under `impresario.webos` /
  `lg_webos` in Windows Credential Manager. After removing the previous app,
  the final CLI installed `com.impresario.stub` 1.0.0 from a clean state and
  passed 106/106 steps in 29.3 s (`20261102-102503-0dc9`), including the long
  press, native key log and media screen. The install path now waits for the
  terminal `installed` state and allows 90 s for `listApps` to refresh, fixing
  first-install aborts after the ack.
- **Android TV** — the final `e15b5d9` APKs (re-signed with the host debug key
  to match the installed agent) were installed over the native ADB transport on
  `G03_4K_GB` at `192.168.93.84`; `run 20261102-110017-7459` passed 118/118
  steps in 1m51s, including long press, D-pad focus, text entry, selection,
  flags, native key log, numpad/media keys and media. No `adb` binary was used.
  Both APKs expose version 1.0.0, the adaptive/legacy launcher icons and
  `ic_banner`. After the 2026-11-03 fresh install, `run 20261103-065133-f053`
  captured the TCL Google TV Apps row; both tiles render the reduced mark with
  a black surround. The banner content is 175x130 on opaque black. The .135
  unit's vendor Appwatch still removes the stub.

In both TV cases the D-pad verbs (`key`, `focus`, `scroll`) are supported
through the connector's JS key dispatch; key dispatch and the raw CDP backend
are internal defaults (I-46, D-03). A native run always hands the connector its
SSH/SDB-forwarded inspector endpoint. On Tizen, the inspector port from
`0 debug` is preferred; a TV that does not report an inspector port fails with
guidance because the public device schema has no endpoint override.

---

## 2. Android - platforms `android`, `androidtv` (native ADB + instrumentation agent)

The Android executor is an **instrumentation process launched from the agent's
own app** (I-62): the master installs three APKs - the agent app `:agent`
(`com.impresario.agent`), its `am instrument` test APK and, for the acceptance
fixture, the separate app-under-test stub (`com.impresario.stub`) - starts
`AgentRunner` through Impresario's native `libadb` transport, then **dials the
agent over the network** using the configured device IP and the dynamically
allocated agent port. A direct native `tcp:` forwarding channel remains the
fallback for loopback targets (emulators) and devices with no reachable network
address. The agent binds
`0.0.0.0`, so every command travels over TCP; the native transport is used only
for device checks, APK installs, `am instrument`, logcat and screenshots. No
`adb` process is spawned (I-121). The JVM-library parts (`agent-core`) are
plain Kotlin tests.

The installed-APK cache is keyed by content hash, but `install -r` still
refuses a package whose signing certificate differs from the installed build.
`impresario device check --refresh <name>` removes the three agent packages
through the same native ADB transport, so the next prepare installs the local
APKs from scratch; packages that are already absent are reported, not treated
as an error. The refresh applies only to `android`/`androidtv` devices.

### 2.1 Prerequisites

- For **using** an Android device with the product: nothing beyond the device
  and network access over TCP/wireless debugging (Android USB is not supported;
  I-265). The product creates its own ADB host key under
  `~/.impresario/keys/adbkey` and speaks the protocol itself (D-19/I-121).
- For **building or manually debugging** the agent: Android SDK with
  `platform-tools` (`adb`), `emulator`, `cmdline-tools` (`sdkmanager`,
  `avdmanager`) and `build-tools;36.1.0` (for `aapt`). On this host:
  `C:\Users\user\AppData\Local\Android\Sdk`. These tools are development-only
  and are not invoked by a run.
- JDK 17 or newer (this host: JDK 24).
- Environment: `ANDROID_HOME`/`ANDROID_SDK_ROOT` pointing at the SDK (the
  Gradle build reads it or a local `local.properties`); the optional manual
  commands below call `adb` by absolute path.

### 2.2 Build the agent (exact commands, verified)

```powershell
cd agents/android
.\gradlew.bat test              # agent-core JVM tests (dispatcher, focus, sessions)
.\gradlew.bat assembleDebug     # all three APKs
```

Outputs:

```
agents/android/agent/build/outputs/apk/debug/agent-debug.apk                            # agent app (instrumentation target)
agents/android/agent-instrumentation/build/outputs/apk/debug/agent-instrumentation-debug.apk
agents/android/agent-target-stub/build/outputs/apk/debug/agent-target-stub-debug.apk    # acceptance stub (the app under test)
```

Notes:

- This host's Gradle needs `-Djava.net.preferIPv6Addresses=true`
  (pre-recorded in `gradle.properties`): IPv4 egress to the plugin repositories
  times out here, IPv6 works.
- The Android modules request `agent-core`'s **jar** artifact explicitly: with
  AGP 9.4.1 a Kotlin/JVM project dependency is otherwise dexed from only
  `build/classes/java/main` of its `classes` variant, dropping the Kotlin
  classes from the APK (runtime `NoClassDefFoundError`; I-56).
- The first build downloads the wrapper distribution and the plugin set; a
  full `assembleDebug` takes minutes, later builds are incremental.

### 2.3 Create the emulator (exact commands, verified)

```powershell
$env:SKIP_JDK_VERSION_CHECK = "1"        # avdmanager check vs JDK 24
sdkmanager "platform-tools" "emulator" "build-tools;36.1.0" `
  "system-images;android-36.1;google_apis_playstore;x86_64"
avdmanager create avd -n impresario36 `
  -k "system-images;android-36.1;google_apis_playstore;x86_64" -d pixel_6
```

Then raise the AVD's memory — the stock 2 GB panics the guest during boot
(`Kernel panic - not syncing: System is deadlocked on memory`) — in
`%USERPROFILE%\.android\avd\impresario36.avd\config.ini`:

```ini
hw.ramSize = 4096
vm.heapSize = 512
```

Start it and wait for the framework (add `-no-window` to run headless):

```powershell
emulator -avd impresario36 -no-audio -no-boot-anim -no-snapshot `
  -gpu swiftshader_indirect -port 5554
adb wait-for-device
adb shell getprop sys.boot_completed       # "1" when the framework is up
```

- **Guest graphics bug of this image + emulator pair (I-57), independent of
  the GPU mode:** SystemUI registers a `SurfaceControl` sampling listener
  (`dumpsys SurfaceFlinger` shows the sampler busy while it runs) and the
  sampling thread trips

  `Assertion failed: !rcEnc->featureInfo()->hasReadColorBufferDma`
  (`GoldfishMapper::readFromHost` under `RegionSamplingThread`), aborting
  SurfaceFlinger every ~10 s and restart-looping the framework; `am
  instrument` then dies with `DeadObjectException`. `-gpu guest`, `-gpu host`
  and `-gpu swiftshader_indirect` all reproduce it; the emulator's `-feature`
  switches (`-GLDMA`, `-GLDMA2`) change nothing.
- **Workaround — disable the sampling client** (persists on the AVD; `pm
  enable` undoes it):

  ```powershell
  adb shell pm disable-user --user 0 com.android.systemui
  adb shell pidof surfaceflinger     # stable for minutes afterwards
  ```

  With SystemUI disabled the framework is stable in windowed and headless
  mode and the instrumented suite completes.
- First boot on a nested-virtualisation host is slow (several minutes); wait
  for `sys.boot_completed=1` before running anything.
- The AVD is **retired**: the current acceptance device for this repository is
  the real Android TV in section 2.5. Keep this emulator section for hosts
  without hardware.

### 2.4 Run the instrumented tests (exact commands, verified)

```powershell
$adb = "$env:ANDROID_HOME\platform-tools\adb.exe"
# Order matters: the agent app (the instrumentation target) is installed first.
& $adb install -r agents/android/agent/build/outputs/apk/debug/agent-debug.apk
& $adb install -r agents/android/agent-instrumentation/build/outputs/apk/debug/agent-instrumentation-debug.apk
& $adb install -r agents/android/agent-target-stub/build/outputs/apk/debug/agent-target-stub-debug.apk

# acceptance suite (driver + gRPC end-to-end); on the TV give each class its
# own invocation instead - one agent process must stay under ~223 s (I-68, 2.5)
& $adb shell am instrument -w -r `
  -e class com.impresario.agent.DriverInstrumentedTest,com.impresario.agent.AgentServerInstrumentedTest `
  com.impresario.agent.test/androidx.test.runner.AndroidJUnitRunner

# one class
& $adb shell am instrument -w -r -e class com.impresario.agent.DriverInstrumentedTest `
  com.impresario.agent.test/androidx.test.runner.AndroidJUnitRunner

# what the Rust transport starts (blocking server, no JUnit reporting).
# Replace <free-port> with a port that is free on the host and device; the
# product allocates one per run.
& $adb shell am instrument -w -r -e class com.impresario.agent.AgentRunner `
  -e port <free-port> com.impresario.agent.test/androidx.test.runner.AndroidJUnitRunner
```

`AgentRunner.serve` is an entry point, not a test: a package-wide run would
execute it and block forever (it serves until a `Shutdown` RPC arrives), so
select the test classes explicitly (or `-e notClass
com.impresario.agent.AgentRunner`).

Package layout (I-62), matching the Rust constants:

| APK | Package | Notes |
|---|---|---|
| agent app | `com.impresario.agent` | instrumentation target; the only APK with `INTERNET` |
| instrumentation | `com.impresario.agent.test` | `targetProjectPath = ":agent"` |
| stub (app under test) | `com.impresario.stub` | no permissions; view ids resolve as `com.impresario.stub:id/...` at runtime (I-58) |
| runner class | `com.impresario.agent.AgentRunner` | started with `-e class … -e port <n>` |
| JUnit runner | `androidx.test.runner.AndroidJUnitRunner` | |

You can confirm both packages with
`aapt dump badging <apk> | Select-String package`.

### 2.5 Real Android TV (verified on this host)

Device: **Smart TV Pro** (`G03_4K_GB` / `BeyondTV4`), Android 11 (SDK 30),
armeabi-v7a, `ro.build.characteristics=nosdcard,tv`. The 2026-11-02 1.0.0 run
reached it at `192.168.93.84:5555` through the product's pure-Rust ADB
transport, with no `adb` binary (see the hardware log above). The commands
below are the earlier 2026-10-18 setup notes that used external `adb`; they are
not the product path. There is no USB connection:

```powershell
$adb = "$env:ANDROID_HOME\platform-tools\adb.exe"
& $adb connect 192.168.93.84:5555
# install order: agent app (the instrumentation target) → instrumentation → stub
& $adb -s 192.168.93.84:5555 install -r agents/android/agent/build/outputs/apk/debug/agent-debug.apk
& $adb -s 192.168.93.84:5555 install -r agents/android/agent-instrumentation/build/outputs/apk/debug/agent-instrumentation-debug.apk
& $adb -s 192.168.93.84:5555 install -r agents/android/agent-target-stub/build/outputs/apk/debug/agent-target-stub-debug.apk

& $adb -s 192.168.93.84:5555 shell am instrument -w -r `
  -e class com.impresario.agent.DriverInstrumentedTest `
  com.impresario.agent.test/androidx.test.runner.AndroidJUnitRunner
& $adb -s 192.168.93.84:5555 shell am force-stop com.impresario.agent   # fresh process
& $adb -s 192.168.93.84:5555 shell am instrument -w -r `
  -e class com.impresario.agent.AgentServerInstrumentedTest `
  com.impresario.agent.test/androidx.test.runner.AndroidJUnitRunner
```

**Check the Android user profile after an install.** This TV has a secondary
user 10, and `adb install` once landed the agent only there while
`adb shell am instrument` ran as user 0, producing
`INSTRUMENTATION_FAILED: … Unable to find instrumentation target package:
com.impresario.agent` even though `pm list packages` showed the APK (observed
2026-10-20). Reinstall all three for the owner user:

```powershell
$tv = "10.102.93.233:5555"
& $adb -s $tv install --user 0 -r -t agents/android/agent/build/outputs/apk/debug/agent-debug.apk
& $adb -s $tv install --user 0 -r -t agents/android/agent-instrumentation/build/outputs/apk/debug/agent-instrumentation-debug.apk
& $adb -s $tv install --user 0 -r -t agents/android/agent-target-stub/build/outputs/apk/debug/agent-target-stub-debug.apk
& $adb -s $tv shell pm list users          # 0 = Owner
& $adb -s $tv shell pm list packages --user 0 | Select-String impresario
```

Give every test class its own `am instrument` invocation (one agent process
per class): the vendor freezer's first strike on the agent lands ~223 s after
the process starts, so a process that runs both classes always crosses that
line mid-wire-test and wedges (I-68).

**Keep the TV awake for the whole run, and keep every agent process short**
(`docs/DECISIONS.md` I-67, I-68, I-69: TCL's `FreezeManager`
cgroup-freezes background processes — while the TV dreams, and even with the
screen on, because the agent hosts no visible activity — and a frozen agent
shows no logs, no ANR and no progress until an input event wakes the panel;
freezes landing on in-flight calls wedged whole suite runs). The stay-awake
settings below remove the dream; `ProcessGuardService` (started automatically
by `AgentRunner.serve` and the suites, same process) defers the freezer's
first strike on the agent to ~223 s after the process starts, and the
per-class invocations above keep every process under that line:

```powershell
& $adb -s 192.168.93.84:5555 shell svc power stayon true
& $adb -s 192.168.93.84:5555 shell settings put global stay_on_while_plugged_in 7
& $adb -s 192.168.93.84:5555 shell settings put system screen_off_timeout 2147483647
& $adb -s 192.168.93.84:5555 shell settings put secure screensaver_enabled 0
& $adb -s 192.168.93.84:5555 shell dumpsys deviceidle whitelist +com.impresario.agent
& $adb -s 192.168.93.84:5555 shell cmd appops set com.impresario.agent RUN_ANY_IN_BACKGROUND allow
```

Revert them when the TV goes back to normal duty (restores the framework
defaults — `settings delete` where a stock default exists, `0`/`default`
otherwise):

```powershell
& $adb -s 192.168.93.84:5555 shell svc power stayon false
& $adb -s 192.168.93.84:5555 shell settings put global stay_on_while_plugged_in 0
& $adb -s 192.168.93.84:5555 shell settings delete system screen_off_timeout
& $adb -s 192.168.93.84:5555 shell settings put secure screensaver_enabled 1
& $adb -s 192.168.93.84:5555 shell dumpsys deviceidle whitelist -com.impresario.agent
& $adb -s 192.168.93.84:5555 shell cmd appops set com.impresario.agent RUN_ANY_IN_BACKGROUND default
```

Diagnose a suspected freeze with
`& $adb -s 192.168.93.84:5555 logcat -d -v time | Select-String 'FreezeManager'`:
`doFreeze <pid> pro com.impresario.agent res true` means the vendor power
manager froze the agent; any remote/key input wakes the panel and unfreezes it.
With the guard service live (I-69) such lines still come, but at most once per
process, ~223 s after it started — which is why the runner keeps processes
short instead of trusting the guard alone.

**Run the suites through the watchdog script** — it is the safety net for this
TV's vendor power management: it runs each class in its own fresh
`am instrument` process (freeze timer restart), and if a class ever stops
producing output (a freeze landing on an in-flight call looks exactly like
this — I-68), it force-stops the agent and retries instead of hanging the
cycle. It runs the whole cycle automatically (preflight with a11y probe,
force-stop before every set, per-set stall watchdog, retries):

```powershell
powershell -ExecutionPolicy Bypass -File agents/android/tools/run-tv-suite.ps1
```

Each set keeps `attempt-N-<set>-*.log` (instrumentation output) and
`attempt-N-<set>-*.log.device` (filtered logcat: a11y, FreezeManager, ANR)
under `%TEMP%\impresario-suite`; a stalled set is force-stopped, and the exit
code is 0 only when every set ran to completion with 0 failures (JUnit prints
`OK (N tests)` for that; `Tests run: N,  Failures: M` appears only on failure).

The suite is green end to end on this TV (acceptance run, attempt 1): each
class runs in its own fresh process (I-68) — the driver class **26 tests in
160 s** and the wire class **2 tests in 100 s**, both `OK`, with **zero**
`doFreeze` on any impresario package in either window while the freezer swept
other processes 16 times (before the guard the agent was frozen every ~20–40 s;
with it the first strike lands ~223 s after process start, which per-class
processes stay under).

What the suites prove on the TV (the class kdocs carry the full matrix):

- **Everything the phone run proved** (section 2.4's list) except the
  touch-only verbs, which are rejected instead of skipped: `swipe` is
  `UNSUPPORTED_ACTION` on `androidtv`.
- **D-pad semantics**: `click` = move focus onto the element + OK; `focus`
  check reads D-pad focus; `type` = focus + OK (opens the leanback IME) +
  `setText` with read-back; `scroll` = D-pad presses on the focused element;
  TV-only keys (`ok`, colours, media) work while phone-only negatives
  (`ok` on `android`) stay `UNSUPPORTED_ACTION`.
- **App lifecycle over the wire** (I-62): `launch`, `background` (pressHome;
  `launch` resumes the task), `restart`, `terminate` and clear-data all run
  inside the instrumented suites without touching the agent, plus the master
  E2E (section 2.6) drives the same lifecycle from the workspace config.
- **Cross-app control**: the agent app (`com.impresario.agent`) drives the
  stub (`com.impresario.stub`) through UiAutomator; runtime ids resolve to
  `com.impresario.stub:id/...` (I-58) and the agent declares
  `QUERY_ALL_PACKAGES` so it can see any app under test (I-62).
- The stub is focus-first on every screen (all rows/buttons focusable, no
  touch-only affordances), so one APK serves both phone and TV. Focus is drawn
  explicitly with a bright amber fill and white border instead of the platform
  theme's near-invisible grey-on-grey focus state.

`docs/DECISIONS.md` I-62 records the architecture change that made this
possible; the earlier in-process phone run is superseded (its host device
was removed).

### 2.6 Drive it from the master

```yaml
devices:
  - name: living_room_tv
    type: androidtv
    ip: 10.102.93.233

apps:
  - name: stub
    platforms:
      androidtv:
        id: com.impresario.stub
    options:
      clear_data: true                   # `pm clear` before each reset
```

- The master installs the three APKs, starts the instrumentation with a
  dynamically allocated `-e port`, then **dials the agent over the network**
  using the configured device IP and that port; a direct native `tcp:`
  forwarding channel is the fallback for loopback targets and devices with no
  reachable network address. All commands, checks,
  events and screenshots travel over that TCP connection; the native ADB
  transport is used only for device checks, installs, `am instrument`, logcat
  and screenshots (I-121).
- Every reset policy works against any target (I-62): the agent is its own
  process, so `terminate`/`restart`/clear-data/`background` of the app under
  test never kill the agent. The E2E workspace sets `app_reset: per_play`
  plus the app's `clear_data: true` and the smoke play asserts `taps=` counters
  reset across `app restart`.
- The master runs `pm clear` on the app under test before a reset and
  `am force-stop` on the agent package at teardown (spec 9).
- Verified end-to-end on 2026-10-18: `impresario run` drove the full smoke
  play over Wi-Fi — `run 20261018-094855-ddb9: passed (1m46s, exit 0)`,
  1 device, 1 play, 89 steps, 0 failed. Act 1 "Scenario tour" (1m02s) covers
  basic controls, flags, D-pad `scrollto` to row 29 and back, text entry,
  selection, key log and device info; Act 2 "App control lifecycle" (19.5s)
  covers `background`/`launch`, `restart` (counter reset) and
  `terminate`/relaunch. The agent process lived ≈ 100 s — inside the ~223 s
  freeze budget (I-68).
- Phase 2 theatrical re-run (2026-10-20): the TV workspace (table scene,
  generated `theatres/tv_smoke.theatre`, `Perform:` play) validated with 0
  warnings and ran green — `run 20261020-133548-61d9: passed (1m38s, exit 0)`,
  2 acts, 89 steps, 0 failed, including D-pad `scrollto`, text entry,
  selection, key log and the app-control lifecycle. The initial `device check`
  failed on the TV user-profile quirk above (agent installed only for user 10);
  after `install --user 0` for all three APKs it passed.
- `StreamLogs` opens with a marker entry (I-74): grpc-java sends response
  headers only with the first message, and the master awaits the log stream
  before its first command — an idle log bus would hang the run forever with
  no output (observed 2026-10-18). The agent emits "log stream opened at min
  level …" immediately, and the master gives up after `LOG_STREAM_OPEN_TIMEOUT`
  (5 s) and continues without agent logs.

### 2.7 Android phones (Samsung Galaxy A51 + Realme RMX3997, verified on this host)

The same three APKs serve phones; the platform comes from the handshake
(`android` selects the touch path: no D-pad, `swipe` allowed, `focus`
unsupported — D-13/I-57).

```yaml
devices:
  - name: pocket_phone
    type: android
    ip: 10.102.93.196

apps:
  - name: stub
    platforms:
      android:
        id: com.impresario.stub
    options:
      clear_data: true
```

- Add the device with `impresario device wizard` (type and IP only), or
  non-interactively with `impresario device add --type android --ip <ip>`;
  `adb connect` is only a development convenience and is not used by the
  product (I-121/I-124). The public file carries the IP; the derived ADB TCP
  port is `5555`. Verified devices:
  Realme RMX3997, Android 16 (SDK 36), 720x1604 @ 2.0, and SM-A515F,
  Android 13 (SDK 33), 1080x2400 @ 420 dpi.
- Touch semantics on this path: `click`/`longpress` tap the element,
  `scroll`/`swipe` are real gestures; `scroll` names the content direction
  and `swipe` the finger direction, including the no-container screen
  fallback (I-161). `scrollto` searches down and reverses as soon as the
  container stops moving (I-75: the driver reports movement from
  uiautomator's scroll-finished signal), `key backspace`/`back`/`home`
  dispatch KeyEvents, `app background` presses HOME.
- Keep the screen unlocked for a run (the app must be visible); the stock
  10-minute screen-off timeout is ample for a ≈2-minute play.
- Verified end-to-end on 2026-10-18: `impresario run` drove the full touch
  smoke play over Wi-Fi — `run 20261018-103702-ee29: passed (1m53s, exit 0)`,
  1 device, 1 play, 2 acts, 86 steps, 0 failed. Act 1 "Scenario tour"
  (1m19s) covers basic controls, flags, the touch scroller (`scroll down 2`,
  `swipe up`/`swipe down`, `scrollto` to row 29 and back to row 0), text
  entry (`type`/`append`/`clear`, `key backspace` with echo checks),
  selection, hardware keys (`key back`, `key home` + relaunch) and device
  info (`tv=false`); Act 2 "App control lifecycle" (16.3s) covers
  `background`/`launch`, `restart` (counter reset) and `terminate`/relaunch.
  The first phone attempts failed `scrollto` both ways and produced the I-75
  fix (the TV regression was re-run green afterwards: wire suite 26+2, TV
  E2E `run 20261018-104405-4f10`).
- Second verified phone (2026-10-19): **Realme RMX3997, Android 16 (SDK 36)**,
  720×1604 @ 2.0, wireless-debugging serial `10.102.93.196:40997` on
  2026-10-20 (the port rotates per session). Driven
  end-to-end **through the MCP server alone** (decision I-80): `devices_check`
  reported the device, then `run` of the bare play name `mobile_smoke.play`
  passed — `run 20261019-061207-92f9: passed (1m43s, exit 0)`, 2 acts,
  86 steps, 0 failed; the screenshot came back through
  `impresario_artifact_get` as an image and the report through
  `impresario_report_get`.
- **`pm clear` is denied on this ROM** (found on the Realme while re-running a
  smoke play): `pm clear com.impresario.stub` answers
  `SecurityException: PID … does not have permission
  android.permission.CLEAR_APP_USER_DATA to clear data of package …` for
  *every* package, debuggable included; `cmd package clear`, `pm clear
  --user 0` and clear-after-force-stop behave identically, so the device
  policy (not the package) is the cause. The agent treats a refused clear as
  a WARN on the log stream plus a force-stop cold start (I-82): the
  `clear_data: true` app option still relaunches the app but cannot guarantee
  empty data on this device. `run 20261019-064750-dca4` (the build with the
  I-82 fix) passed through MCP afterwards.
- Phase 2 theatrical re-run (2026-10-20) on the same Realme: the phone
  workspace (table scene, generated `theatres/mobile_smoke.theatre`,
  `Perform:` play) declared four TV-only pieces the touch play never used, so
  they were removed to clear `IMP-DSL-043`; it then validated with 0 warnings
  and ran green — `run 20261020-134217-2dfe: passed (1m35s,
  exit 0)`, 2 acts, 86 steps, 0 failed. The expected `pm clear` denial warning
  above appeared once and the I-82 cold-start fallback kept the run green.
- Phase 3 native-ADB re-run (2026-10-20) with `PATH` reduced to
  `C:\Windows\System32;C:\Windows` (`Get-Command adb` empty):
  `run 20261020-153947-986f` passed 2 acts/86 steps in 1m43s using the native
  transport, with the same expected `pm clear` WARN. A fresh Impresario key
  paired through the wireless-debugging pairing-code screen in the wizard and
  then passed `device check` (see 2.9).
- Launcher icon refresh (2026-11-03): the final 1.0.0 assets use a 73x191
  foreground bbox at `(179,120,252,311)` (44% of the 432x432 canvas; 66% of
  the visible 72dp tile), an opaque black adaptive background, opaque-black
  legacy icons with the mark at 55% of the tile, and 175x130 banner content on
  opaque black. After removing the old debug-signed packages and installing
  the new APKs with the regenerated debug keystore,
  `run 20261103-064807-e673` passed 9/9 steps in 26.7 s and
  `run 20261103-064847-4122` captured the clean app drawer
  (`screenshots/android_phone_76_remote/launcher-drawer.png`); both Agent and
  Stub show the smaller mark with black surround.

### 2.8 Platform notes

- Phone vs TV behaviour is chosen at runtime from the handshake platform
  (D-13): `androidtv` adds `DPAD_FOCUS` and routes `click`/`focus` through the
  focus navigator; `swipe` on TV is `UNSUPPORTED_ACTION`.
- `longpress` on `androidtv` is a real key hold: after D-pad focus the driver
  injects down → `FLAG_LONG_PRESS` repeat → up over ≥ 600 ms, so the focused
  view's own long-press timer fires and no trailing click is delivered
  (I-66); `input keyevent --longpress` cannot express a hold — all three
  events carry the same timestamp and the up degrades into a click.
- Screenshots use `UiDevice.takeScreenshot()`; windows with `FLAG_SECURE`
  render black (documented limitation).
- App logs are not part of the agent's `StreamLogs` (agent-internal logs only,
  D-11); the master collects device logcat natively for diagnostics.
- ADB-over-TCP devices are the normal path; `adb connect` is development-only
  and not needed by the product. The master dials the dynamically allocated
  agent port at the configured device IP.
- Android USB is not supported: the Android transport, discovery, wizard,
  doctor and web surfaces accept TCP/wireless debugging only (`HOST:PORT`
  optional `tcp://`; `usb://` and bare serials are rejected; I-265). Apple
  `impresario apple pair-usb` is unrelated and remains supported for initial
  iPhone/iPad pairing.
- Only the agent app needs `INTERNET` (I-62); the app under test is driven
  cross-app and needs no permissions (the stub declares none).
- `terminate`/`restart`/clear-data/`background` of the app under test never
  touch the agent (it is a separate process, I-62) — all reset policies work
  against any target, including the stub.

### 2.9 Native ADB transport, discovery, pairing and doctor (Phase 3)

- No `adb` executable is started. The master opens the ADB connection with
  `libadb` over TCP/wireless debugging (the vendored crate passes `NoUsb`;
  Android USB was removed, I-265), authenticates with the key at
  `~/.impresario/keys/adbkey` (created on first use), and uses shell v2, sync
  install and native `tcp:` forwarding. On Windows, a fresh key is created by
  Impresario because of the `libadb` key-store path bug recorded as I-122.
- `impresario device discover [--json] [--timeout SECS]` browses mDNS
  wireless-debugging connect/pairing services. Discovery is a separate
  diagnostic; the device file itself stays at type and IP.
- `impresario device pair HOST:PORT --code 123456 [--json]` performs the
  Android 11+ SPAKE2/TLS pairing as a separate setup step.
- `impresario device wizard [--edit NAME] [--workspace] [--no-check]` asks for
  the exact type, an optional name and the IP, then writes only after the
  final preview; Enter accepts every default, `b` goes back and `q` cancels
  without writing. On a phone it detects the real form factor and offers to
  switch `android`/`androidtv` if the declaration disagrees. For `iOS`/`tvOS`
  the UDID is learned from the RSD tunnel; the file still contains only type
  and IP. For `webOS` the wizard then offers to save the Developer Mode
  passphrase, and for `tizenOS` it shows the imported signing profiles and
  offers native create/import/keep (I-216); neither adds a YAML field.
  `--no-check` skips the connectivity check, not these TV setup steps.
- The device-side agent port is allocated dynamically; the host-side TCP
  forwarding fallback is used only when the device has no reachable network
  address.
- `impresario device check NAME` and `impresario doctor [--json]` are the
  non-interactive diagnostics. `doctor` reports each platform as
  `ready`/`degraded`/`unavailable`/`planned`, shows the chosen rung and fix,
  probes configured devices, and never downloads or installs. With `adb`
  absent from `PATH` on this host it reported Android, Android TV and web all
  `ready` (exit 0; `target/phase3-doctor.json`).
- Keys are per Impresario home, not the system `~/.android` store. A pairing
  code is shown on the phone under Developer options -> Wireless debugging ->
  Pair device with pairing code; it expires quickly. Do not store the phone
  PIN or the pairing code in configuration.
- In the web console, `device_discover` is a POST action (`timeout` 1-60 s, parsed
  JSON under `data.discovery`) so a screen load never scans the network; it renders
  mDNS wireless-debugging entries and errors. `device pair HOST:PORT --code <code>`
  stays a terminal handoff because pairing codes are secrets; the Setup screen's
  add/edit forms set the optional ADB port for `android`/`androidtv`.

### 2.10 Playback probe harness (hardware-verified 2026-11-16)

The media stub is `agent-target-stub`'s `MediaActivity`: a looping local
H.264/AAC MP4, a decoded PNG, an empty image slot and a real `MediaSession`
with play/pause/seek and D-pad focus. Build and install all three APKs as in
§2.2/§2.5; no extra permission is needed. The agent advertises
`PROBE_SHOWING`, `PROBE_PLAYER`, `PROBE_DRM` and its handshake lists
`a11y_tree`, `screenshot_region`, `media_session`, `audio_playback`, `media_codec`,
`surfaceflinger`, `media_drm` and `app_hook` (I-266). The hookless channels
(`dumpsys audio` players filtered to the target pid, `media.resource_manager`
codecs/DRM sessions for the target pid, and SurfaceFlinger package layers with
the video layer's changing buffer handle/slot) are SYSTEM evidence and can corroborate
state or protected playback; the app hook remains AUTHORITATIVE. A missing or inactive
system signal never proves DRM disabled. On 2026-12-30 production STC TV
`com.intigral.jawwytv` on `androidtv` validated `state=Playing` and
`drm.enabled=true` through these hookless channels (runs
`20261230-082425-aa87`/`20261230-082441-1a50`); the stub was not the target.

Enable the debug-only SDK by depending on `:impresario-hook`, calling
`ImpresarioHook.start(context)` once (the stub does it in `MediaActivity`) and
then `ImpresarioHook.player/drm/showing`; the stub reports every 250 ms. The
agent reads the latest `IMPRESARIO_HOOK <json>` line with shell identity and
ignores snapshots from another package or older than a minute. It does not
parse app private files and does not require root. Without the SDK,
decoded/source, license/key status and security level usually stay
UNVERIFIABLE; MediaSession and the hookless system channels can still establish
`Playing`/`Paused` and protected-resource signals.

Expected probe behaviour on this hardware class (verify on the device, do not
assume):

- `Showing => stub_media_video with coverage>=50%` passes only when the video
  below the controls paints a non-uniform region; a black/uniform region is
  not proof of decoding.
- `Player => stub_media_video Playing` uses the MediaSession state; pausing
  through the buttons must flip it to Paused.
- `DRM-disabled` needs the hook or a web `mediaKeys` observation; an empty
  `dumpsys media.drm` or absent resource signals are not proof (another app's
  session is never attributed). `DRM-enabled` on a third-party app needs
  independent hookless SYSTEM signals (`media.resource_manager` DRM session,
  secure codec, and/or a secure/protected SurfaceFlinger layer for the target
  package) or the hook; otherwise UNVERIFIABLE. `drm.provider` generally needs
  the hook on Android because `media.resource_manager` does not name it.
- A `Check: Showing => NoSuchPiece` is a FAIL (authoritative absence). A present
  but uniform/blank selected region is also authoritative not-showing evidence,
  so bare `Showing` FAILs; use `Check: not Showing` to assert it. A painted
  surface with missing media facts stays UNVERIFIABLE, not FAIL.

The Android TV reference run `20261027-040844-6a42` passed all 105 stub smoke
steps, including the Media stage (`Video`, `Poster`, `Missing` and
`Player => Video Playing`; `media-playing.png`). On 2026-11-16 the deeper probe
matrix ran on both Android targets through the run path. The Galaxy A51 phone
(`run 20261116-102116-0599`) measured video coverage 98.94% with hook
`decoded=true` and `Player` `Playing` at position 3.38 s, duration 4.021 s and
`muted=true`; poster coverage was 99.17%. The TCL TV
(`run 20261116-102211-2f1f`) measured video coverage 99.74%, position 1.637 s,
the same duration and muted flag, and poster coverage 99.40%; both runs passed
8/8 steps. The probe needed a 2 s settle after `MediaStatus` because the hook
reports an authoritative position below 1 s at playback start and an
authoritative contradiction ends the check. Paused playback then passed on
both targets through the media keys: `run 20261116-110113-0a92` on the phone
paused at 1.714 s and `run 20261116-110200-b506` on the TV at 3.709 s; each
reported `rate=0`, `duration=4.021`, `muted=true`, an identical position 2 s
later, and resumed at `rate=1` (14/14 steps). `DRM-disabled` remains
unverified without the hook (I-266); Android USB was removed completely
(I-265), so Android devices use TCP/wireless debugging only. The 2026-12-30
hookless validation on production STC TV is recorded in `docs/STATUS.md`
(mobile Android phone/iOS validation deferred by decision).

---

## 3. Apple — platforms `ios`, `tvos`

The web console's Apple screen (`#/apple`) summarises the machine-global Apple
setup: `/api/account` returns the local session status and `/api/apple` returns
pairing keys, signing sets (bundle/profile metadata), product sets and DDI
completeness. Both return copyable terminal handoffs and environment variable
names only; `account login`/2FA, pairing, PKCS#12 passwords, API keys and
`apple doctor` stay terminal flows, and only `account_logout` (`--yes`) is a
confirm-gated console action.

Three layers, with different reachability:

* the **SwiftPM package** (`agents/apple`) builds and unit-tests on any Swift
  host, including Linux — verified here (WSL Ubuntu 22.04, Swift 6.4.1, §3.1);
* the **Xcode targets** are compiled unsigned by the `Apple Xcode` GitHub
  Actions job. They are not executed in CI: the user rejected simulator tests
  on 2026-10-25 and the simulator workflow/scripts were removed (§3.2);
* a **physical Apple TV** has run the agent and the full 105-step stub smoke
  from Windows: RemotePairing/RSD install, DDI mount, direct-RSD XCUITest
  startup, then Home, Basic, Text, Scroll, Selection, Flags, Keys, Info,
  LongPress and Media (including `Player => Video Playing`) with back
  navigation (`run 20261027-063121-00d6`, §3.3, I-150). On 2026-10-28 the real
  agent host also ran without the fixture stub, first with the temporary
  long-id set (`run 20261028-060832-b7cc`, 2/2 steps, 59.6 s,
  `agent-host.png`) and then with the `master` short ids and fresh profiles
  (`run 20261028-100103-b9ab`, 2/2 steps, 35.4 s, `agent-host-shortid.png`).
  The full short-id 105-step stub play also passed
  (`20261028-110828-b477`: 105/105, 5m51s, 13 screenshots). On 2026-11-04 the
  deeper media probes ran on the same TV: `Showing` coverage+decoded and
  `Player` playing/position/duration/muted/resolution passed, while
  decoder/DRM stayed honestly unverifiable (`§3.3`). iOS on hardware is still
  unverified. GitHub-hosted runners cannot reach the LAN, so the device run is
  local.

### 3.1 Verified here: build and unit-test the agent package (Linux/macOS)

```bash
# Ubuntu 22.04 host prerequisites, if the toolchain is fresh:
#   apt-get install zlib1g-dev libstdc++-12-dev   # headers grpc-swift/NIOSSL compile against
cd agents/apple
swift build            # AgentCore + ImpresarioWire + AgentService
swift test             # executor/dispatcher/focus (fakes) + full wire protocol over loopback gRPC
```

Measured on this host (WSL Ubuntu, Swift 6.4.1): `swift build` ≈ 15 s
incremental / ~4 min cold, `swift test` right after it. On a host with no
network access to GitHub, unpack the pinned checkouts from a mirror into
`.build/checkouts` (the `swift-nio`/`grpc-swift`/`swift-protobuf` sources) or
copy `Package.resolved` and the checkouts from another machine.

Interpreter of the two halves: `swift test` speaks the real protocol (handshake,
ordered commands, heartbeats, logs, screenshots, shutdown) against an in-process
grpc-swift server, so a wire-level regression fails here before any Mac is
involved. `SWIFTNIO_STRICT=1 swift test` (the same run with SwiftNIO's strict
mode) turns every task scheduled on an already-stopped event loop into a crash
with a stack trace — the shutdown ordering of I-90 is verified that way.

### 3.2 Simulator execution is out of scope

The user rejected Apple simulator testing on 2026-10-25; simulator execution
stays out of scope and physical tvOS is the active P0 path. The `Apple
Simulator Tests` workflow, its helper scripts, the `ci` sample workspace and
`SimulatorSmokeTests` were removed. Do not reintroduce a simulator gate or cite
simulator execution as evidence.

The Xcode targets are still compiled unsigned by the `Apple Xcode` CI job. That
job cannot reach the LAN Apple TV, and compilation is not execution. The
product `AppleTransport` now **rejects simulator UDIDs** with an explicit
`DEVICE_UNAVAILABLE`; the pure-Rust path cannot drive a simulator and D-19
forbids the host tools that could.

### 3.3 Physical device (pure-Rust product path; tvOS hardware proven)

**Proven on 2026-10-26 (I-150; productized in I-152).** The Apple TV
`RAMA (4)` at `10.102.93.222` (`AppleTV5,3`, tvOS 26.1 build `23J582`, UDID
`a4d6ff71e98403878ba98fe85cb77e8d98d622e5`) ran the whole path without a Mac:
the unsigned GitHub artifact from `Apple Xcode` run `40286509471` at `89d35e3`
was signed locally with the user's free-team profiles and installed through the
pure-Rust RemotePairing -> RSD -> AFC -> InstallationProxy pipeline; the
personalized tvOS Developer Disk Image was mounted; the UI test started through
a direct outer-RSD `testmanagerd`/`dtservicehub` connection.
`AgentRunnerTests.testServe()` (the pre-rename name) passed, Impresario Agent
accepted a real gRPC `Handshake` on the then-default `50062` (session
`47123c1c-df6e-44b8-8efd-0043cdb3d001`, capabilities `2,3,5,7,8,9,10,11`) and
completed `Shutdown`. The same install/start/handshake path was then repeated
through the product `AppleTransport` with `impresario device check`.

**2026-10-27 — full stub smoke (P0).** The unsigned GitHub artifact from
`Apple Xcode` run `40460826743` at `d3b60c8` was imported into product set
`p0test-fix`; `impresario apple doctor` passed signing (team `GR2NDRW99B`,
profiles expire `2026-11-02`) and the device/DDI checks. The physical play
`20261027-063121-00d6` passed all **105 steps** in `6m37s` on `RAMA (4)`
(`AppleTV5,3`, tvOS 26.1 build `23J582`, UDID
`a4d6ff71e98403878ba98fe85cb77e8d98d622e5`), covering Home, Basic, Text
(replace/append/clear), Scroll (`scrollto` Row29 and Row0), Selection
(dialog/choice/back), Flags, Keys, Info, LongPress and Media. The media step
passed `Player => Video Playing`; `media-playing.png` shows the local
colour-bar video, poster and missing-piece slot. All 13 screenshots are in
`reports/20261027-063121-00d6/screenshots/rama/` in the run workspace. This
run used the temporary legacy tvOS ids (`com.impresario.agent.AgentHost-tvOS`,
`...AgentUITests-tvOS`, `...AgentUITests-tvOS.xctrunner`,
`...AgentTargetStub-tvOS`); it is the P0 behaviour/visual evidence. The
short-id signing/install path is proven separately below.

**2026-10-28 — actual agent, no stub.** A scratch workspace bound app `agent`
to the real host bundle `com.impresario.agent.AgentHost-tvOS` with no package
and pointed it at `RAMA (4)` on `192.168.93.19` (the historical run used port
`50062`; current builds allocate it dynamically). The long-id signing set
`p0test` and product set `p0test-fix` signed/installed the host and XCUITest
runner; no stub was selected or installed. The play checked
`agent_host_status` and took a screenshot. `run 20261028-060832-b7cc` passed
2/2 steps in 59.6 s on tvOS 26.1 `23J582` (1920x1080); `agent-host.png` shows
the Impresario Agent status screen, not the stub. A following
`impresario apple doctor` with the same home and signing set reported `ready`
with the DDI mounted. This is the ordinary actual-app/no-stub hardware path
with the long ids; the short-id equivalent is recorded below. The long-id
105-step P0 run remains the full-matrix evidence.

The `impresario-apple-device` crate now owns pairing verification, tunnels,
DDI, signing, product classification, AFC + InstallationProxy install and the
direct-RSD XCUITest start. Development provisioning (device registration,
App IDs, RSA CSR/certificate, PKCS#12, profiles) is also native; it authenticates
with the primary free-team `impresario account login`, or (for paid teams) an
App Store Connect Team API key, and never with Python, `openssl` or an
app-specific password (I-153/I-155). `AppleTransport`
spawns no host tool: `xcodebuild`,
`iproxy`, `simctl`, `devicectl` and `ideviceinstaller` are gone from the Apple
path (D-19). Unit tests cover the signing store, product import, IPA
inspection, DDI state, pairing normalization and the agent-port launch
environment; the physical `device check` above is the integration evidence.
On 2026-10-27 a long-id signing set with only host/runner/nested profiles
signed the product set without a stub (`signing verify` exit 0), while
`--with-stub` failed with the expected missing-profile error. The main
`doctor --plain` probe reported `RAMA (4)` `READY` and listed the missing
optional stub profile as a device detail. These checks used imported long-id
profiles. On 2026-10-28 the free-team live Apple ID login/2FA, live tvOS
provisioning and the `updateDevice` rename completed against Apple's services;
the optional paid-team API-key path remains unexercised. The App Store Connect
client and API-key provisioning path are covered by offline tests (ES256 JWT,
platform/profile-type mapping, certificate-limit detection).

On 2026-10-28 the current `master` short-id tvOS product set
(`com.impresario.agent`, `com.impresario.agent.tests.xctrunner`,
`com.impresario.agent.tests`, `com.impresario.stub`) was built by the Apple
Xcode workflow and imported as the machine-global `products/current`. The
free-team Apple ID session from `account login` then drove
`impresario apple signing provision --name default --platform tvos`: it
registered the device and App IDs, reused active certificate
`F71CFA59C1654F6F00B2AB7081FA8AA`, and installed host/runner/nested tvOS
profiles expiring `2026-11-04`. `--with-stub` added the optional
`com.impresario.stub` profile. The portal device record was renamed
`impresario`. A following `impresario apple doctor --host 192.168.93.19
--plain` reported `ready` with the DDI mounted and all four bundles covered.

The short-id ordinary no-stub path then ran on `RAMA (4)`: a scratch workspace
bound app `agent` to `com.impresario.agent` with no package, and the new
`default` set signed/installed the host and XCUITest runner. The play checked
`agent_host_status` and took a screenshot. `run 20261028-100103-b9ab` passed
2/2 steps in 35.4 s on tvOS 26.1 `23J582` (1920x1080); `agent-host-shortid.png`
shows the Impresario Agent status screen, not the stub. No stub was selected or
installed. This is the short-id actual-app/no-stub hardware path.

The full short-id 105-step stub play then passed
(`20261028-110828-b477`: all 10 stages / 105 steps in 5m51s, 13 screenshots,
0 failures). An earlier attempt hit a transient clear-readback
race at step 24; the immediate rerun passed. A following ordinary no-stub run
re-passed (`20261028-112028-80fd`, 2/2, 34.9 s), with app `agent` and no stub
selected. The long-id run `20261027-063121-00d6` remains the earlier 105-step
behaviour/visual evidence. If a killed run leaves a wedged
XCUITest/testmanagerd session,
`impresario apple restart --host <host>` reboots the TV through the pure-Rust
diagnostics relay; wait for it to return before the next run.

**Bundle ids.** iOS already uses the agreed short ids
(`com.impresario.agent`, `com.impresario.agent.tests`,
`com.impresario.stub`). The 2026-10-26/27 tvOS hardware evidence used temporary
legacy explicit-App-ID bundles because the existing free-team tvOS profiles
are tied to them; the P0 evidence build (tag `p0-tvos-evidence`) kept those
ids. The product line (now `master`) uses the short ids for tvOS as well.
Pure-Rust development provisioning now exists (I-153), and the fresh short-id
tvOS profiles were created and used on the physical Apple TV on 2026-10-28
(`default`, expiry `2026-11-04`). The ordinary host/no-stub run passed, and
the full short-id 105-step stub play passed (`20261028-110828-b477`,
105/105). The 2026-10-28 icon rebuild (`Apple Xcode` `40692354201` at
`e919f22`) kept those short ids and replaced only the app icon assets; that
build was imported into `products/current`. The old long-id profiles expire
`2026-11-02`. Use separate
signing-set names for iOS and tvOS if the profiles are platform-specific;
both can map the same bundle ids.

Machine-global setup (the project holds no pairing secrets or certificates):

```bash
# Primary free-team route: one global encrypted Apple ID session.
# Supports trusted-device, SMS, and legacy hsa 4-digit SMS 2FA.
# Default is SMS-first; add --two-factor device|sms|ask to override:
impresario account login
impresario account status --online

impresario apple status
impresario apple pair --host <apple-tv-host>
# iPhone/iPad over USB (iOS 18-26; writes the Wi-Fi RemotePairing record).
# --save <device-ip> keys it the way an IP-defined device looks it up:
impresario apple pair-usb --save <device-ip>
# iOS 27+ device-initiated alternative (Settings > Developer > Paired Macs):
impresario apple pair-host --save <device-ip>
# or: impresario apple import-pair <pair.plist> --save <device-ip>

# Pure-Rust development provisioning (host + runner + nested; no stub):
impresario apple signing provision --name default --platform tvos
# Add the fixture stub profile only when stub plays are wanted:
impresario apple signing provision --name default --platform tvos --with-stub

# Optional paid-team alternative: an App Store Connect Team API key.
# Free personal teams cannot create these keys; use `account login` above.
# Create the Team Key with the Admin role once in the browser, keep the .p8 out
# of the repository, and pass the issuer id, key id and your team id:
impresario apple signing provision --name default --platform tvos `
  --team GR2NDRW99B `
  --api-key "$env:USERPROFILE\.impresario\apple\AuthKey_<KEYID>.p8" `
  --issuer-id "<issuer-id>" --key-id "<key-id>"
# The same values can come from IMPRESARIO_APPLE_API_KEY,
# IMPRESARIO_APPLE_API_ISSUER_ID, IMPRESARIO_APPLE_API_KEY_ID and
# IMPRESARIO_APPLE_TEAM_ID. App-specific passwords do not authenticate the
# developer portal and are not supported.

impresario apple products import ./build-tvos/Build/Products/Debug-appletvos --name current
impresario apple ddi import ./ddi-source --build <build>
impresario apple doctor --host <apple-tv-host> --signing default --products current
```

Provisioning registers the device under the name **`impresario`** (not the
computer name, Apple TV name or `pyatv`) and renames an existing developer
portal record to match. `--device-name` overrides this deliberately.

Manual pairing follows the RPPairing protocol: the host performs the handshake
and a pair-verify attempt before pair-setup. tvOS closes the socket if
`setupManualPairing` is sent first. With `--code-stdin`, start the command, open
Settings > Remotes and Devices > Remote App and Devices on the TV, and enter the
code the TV shows after the host connects; the TV presents the host as
**`impresario`**. On 2026-10-28 this path re-paired `RAMA (4)` and saved the
record under UDID `a4d6ff71e98403878ba98fe85cb77e8d98d622e5`.

The 2026-10-28 tvOS profile notes above are historical: the profiles last
refreshed on 2026-12-19 expired `2026-12-20T10:12:56Z` and were renewed on
2026-12-21 through `2026-12-28T12:45:43Z`-`:45Z`; the stored Apple session was
renewed the same day (see the current-state note above).

The older import path is still supported: `identity.p12` at the root or beside
any profile, and one directory per bundle containing
`profile.mobileprovision` plus `entitlements.plist`, then
`impresario apple signing import ./signing-source --name default`. The PKCS#12
password is prompted for and stored in the OS credential store;
`IMPRESARIO_APPLE_P12_PASSWORD` is for headless runs only.
`impresario apple signing verify` signs a product set offline.
See `docs/SIGNING.md` and `agents/apple/README.md` for the full commands.

**Current Apple session state (updated 2026-12-22):** the stored Apple session
and profiles were renewed on 2026-12-21 with the PR #130 CI artifact: SMS was
refused by Apple, a trusted-device 2FA code completed `account login --force`
(exit 0), and `account status --online` verified the session (developer token
expires `2027-12-21T12:44:43Z`). The `default` tvOS profiles for the Apple TV
were renewed through `2026-12-28T12:45:43Z`-`:45Z` and the `ios-523d45d`
profiles for the iPhone through `2026-12-28T12:46:25Z`-`:28Z`, both identities
reused. Apple TV `appletv` then passed `device check`, device-first inspector
attach (29 nodes rev 1, layer `a`, 1920x1080 PNG 2,871,357 bytes) and the live
browser-shell pass 10/10, then detached. On 2026-12-22 the iPhone was
re-paired over USB at `192.168.93.21` (the old `.14` address stayed
unreachable) and passed `device check`/`apple doctor`; with master CI `521ac48`
Windows artifact (`impresario.exe` SHA256
`F907357279BFE464DFB8447F7BEE612DAACA5CD76FDAE540B2761A5FD5F97F9C`) and
Apple Xcode `aa5eb77` iOS products imported as `ios-aa5eb77`, production
`stc tv` (`net.gadm.tv`, not BETA, no stub) passed app-based and device-first
inspector validation (Home 245 nodes rev 1, Settings, notifications refusal
as designed, locators, live browser-shell 10/10 on STC TV, clean detach). The
phone was then updated to iOS 27.3.1 (`24C101`); the missing `24C101` DDI
assets were imported from the existing generic `27B52` assets
(`impresario apple ddi import 'C:\Users\user\.impresario\apple\ddi\27B52'
--build 24C101 --plain`; `24C101: complete`, `apple doctor` ready) and no new
DDI download was needed. With the same CI `521ac48` Windows artifact, signing
`ios-523d45d` and PR #134's `ios-060d1d9` products, `app check` reported both
production `stc tv` and newly installed Netflix (`com.netflix.Netflix`)
installed: device-first no-`--app` attach (Home, Settings, notifications
refusal as designed, production STC TV profile/Home/Search/type, Netflix real
welcome/Sign In screen, app ops, live browser-shell 10/10, clean detach),
`/api/attach` switching between `stc-tv` and `netflix` (each new session ID),
device-first reattach, and fresh `--app netflix`/`--app stc-tv` starts passed.
Netflix was not signed in (no credentials), so authenticated Netflix
browsing/streaming is not claimed; see
`target/device-setup/live-20261222/evidence/ios-521ac48/` and
`target/device-setup/live-20261222b/evidence/ios-osupdate/` (ignored,
`SUMMARY.md`). On 2026-12-24 the master CI `51412319009` artifact at
`af8f06f` verified `account status --online` and renewed both sets again:
`default` tvOS profiles through `2026-12-31T12:04:50Z`-`:51Z` and
`ios-523d45d` iOS profiles with stub through `2026-12-31T12:05:44Z`-`:47Z`.
The iPhone pairing was stored only under `192.168.93.21.plist`, so the UDID
alias `00008101-0016506A0CD0001E` was restored with `apple import-pair` from
that file (the original IP record was kept before provisioning; the iPhone
itself was unavailable on 2026-12-24, ping failed). Free-team profiles need
renewal again by `2026-12-31`. See `docs/STATUS.md` and
`agents/apple/README.md`.

Building the payload on a Mac (optional; CI produces the same unsigned apps):

```bash
brew install xcodegen
cd agents/apple
xcodegen generate                                  # ImpresarioAgent.xcodeproj

xcodebuild -project ImpresarioAgent.xcodeproj \
  -scheme ImpresarioAgentTests-tvOS -configuration Debug \
  -destination 'generic/platform=tvOS' -derivedDataPath build-tvos \
  CODE_SIGNING_ALLOWED=NO CODE_SIGNING_REQUIRED=NO \
  CODE_SIGN_IDENTITY= PROVISIONING_PROFILE_SPECIFIER= build-for-testing
xcodebuild -project ImpresarioAgent.xcodeproj \
  -scheme ImpresarioStub-tvOS -configuration Debug \
  -destination 'generic/platform=tvOS' -derivedDataPath build-tvos \
  CODE_SIGNING_ALLOWED=NO CODE_SIGNING_REQUIRED=NO \
  CODE_SIGN_IDENTITY= PROVISIONING_PROFILE_SPECIFIER= build
```

Use the `-iOS` schemes for iPhone/iPad. Physical builds need a development
team (set it in Xcode or a local xcconfig; the repo pins none). A free Apple ID
personal team works but its profile expires after seven days. Sign in
interactively, or use an App Store Connect Team API key for unattended
provisioning; app-specific passwords do not authenticate the developer portal.
Impresario never stores or passes a plaintext Apple ID password, and it never
writes the API private key into a signing set. The unsigned GitHub artifact
cannot be installed directly.

The attached Apple TV is `AppleTV5,3` (Apple TV HD), name `RAMA (4)`, AirPlay
device ID `B6:FD:1D:0C:99:3C`, build `23J582`; its LAN address is dynamic (the
2026-10-27 P0 run used `192.168.93.19`; an earlier run used
`10.102.93.222`). Identify it by UDID in committed setup; do not pin the
address. Developer Mode is enabled and the device trusted the host. On
2026-10-28 the pairing was recreated with the pure-Rust path and the TV
displayed `impresario`; the wide-icon product set was imported and installed.
The first start may ask for local-network access; tvOS has no XCTest `tap`, so
if the prompt appears, grant it with the remote. The permission is remembered
after that; whether and when the prompt actually appears is still unverified.

Master side:

```yaml
devices:
  - name: rama
    type: tvOS
    ip: <apple-tv-host>

apps:
  - name: stub
    platforms:
      tvos:
        id: com.impresario.stub
    options:
      clear_data: true

  - name: actual
    platforms:
      tvos:
        id: com.example.release
        package: /abs/path/Release-tvos/Example.app
    options:
      clear_data: true
```

```bash
impresario device check rama --plain
impresario doctor
impresario run --play plays/login.play --device rama --app stub
impresario run --play plays/login.play --device rama --app actual
```

The stub entry deliberately has **no `package`**: the transport signs and
installs the product stub only when the selected app id is the product stub and
no package is supplied. A normal/release app (`actual` above) installs its
package and never requires or installs the stub profile. Supplying a package
for the stub id also wins over the product stub, so an explicitly packaged
build is never silently replaced.

`impresario doctor` probes every configured `ios`/`tvos` device by its
configured name: pairing, RSD/UDID, DDI state/assets, signing identity and the
host/runner/nested profiles. It never mounts a DDI or installs anything. Use
`impresario apple doctor --host <host>` for the Apple-specific report.

Endpoint resolution: the device `ip` is the LAN host. Pairing is looked up by
UDID, then that host, then this host's own identifier; a single UDID-keyed
pairing is used as a fallback only when one record is stored. `impresario apple
pair-usb` and `pair-host` save under the device UDID by default, so for a device
defined by `ip` pass `--save <device-ip>` and the record is found without a
fallback; with several records, import or re-save the intended one under the
host (`impresario apple import-pair <plist> --save <host>`) or remove stale
records.
The UDID is learned from the RSD tunnel, and the agent port is allocated
dynamically and passed to the UI test as `IMPRESARIO_AGENT_PORT`, so both sides
always agree. The pure-Rust path reaches devices over the network
(RemotePairing on `_remotepairing._tcp:49152`). An iPhone/iPad is bootstrapped
over USB once: `impresario apple pair-usb --save <device-ip>` uses Apple's
usbmuxd (Apple Mobile
Device Support, installed with iTunes) and the lockdown service
`com.apple.dt.remotepairingdeviced.lockdown` to trust this computer and write
the RemotePairing record; no Python, `pymobiledevice3` or `ideviceinstaller` is
involved. Unplug the cable afterwards. iOS/tvOS **simulators are rejected**
because the Rust path cannot drive them and D-19 forbids the host tools that
could. Physical iOS over WLAN uses the same path as tvOS.

On first attach also enable Developer Mode on the device (Settings > Privacy &
Security > Developer Mode, then restart and confirm) and trust the development
certificate once in Settings > General > VPN & Device Management. `impresario
doctor` and the add-device wizard print these steps, including the available
pairing methods, when an iPhone/iPad probe fails.

Set a non-default signing/product/DDI with:

| Variable | Default |
| --- | --- |
| `IMPRESARIO_APPLE_SIGNING` | `default` |
| `IMPRESARIO_APPLE_PRODUCTS` | `current` |
| `IMPRESARIO_APPLE_DDI` | detected OS build |
| `IMPRESARIO_APPLE_START_TIMEOUT_SECS` | `120` |

Clean state per test is a pure-Rust uninstall + reinstall over the live
RemotePairing control tunnel (`clear_data` + the app platform's signed
`package`/`id`, I-84). It needs no `simctl`, `devicectl` or
`ideviceinstaller`. If the package is not configured, the agent cold-starts the
app and logs that the clean reinstall was unavailable.

Session cleanup uninstalls the XCUITest runner and, when it was installed, the
fixture stub; the agent host stays installed. The runner is visible in the
Apple TV drawer while a play runs. tvOS has no supported API for hiding an
installed app, so Impresario removes transient apps at teardown rather than
claiming a hidden runner. An actual app installed from its package is left in
place.

The 2026-10-28 wide-icon build was checked in the drawer: an ordinary no-stub
run (`20261028-134722-2be7`, 2/2 steps, 36.3 s) showed **2** Impresario apps
(host + runner), and a stub-selected run (`20261028-134812-0777`, 2/2 steps,
39.1 s) showed **3** (host + stub + runner). The host and stub icons show the
wide `impresario` logo on black without stretching; the runner keeps the
default white XCUITest icon.

First physical run after an install: iOS/tvOS may ask for local-network
permission. The host app and test bundle declare the usage description and
Bonjour service. On iOS the test bundle tries an interruption monitor +
SpringBoard poll; on tvOS those calls are compiled out and, if the prompt
appears, one human press on the remote grants it for good (I-88). Uninstall +
reinstall does **not** reset that permission. Whether the tvOS prompt appears
on a given install is still unverified.

Apple TV specifics: no USB path, so WLAN is the only way; Impresario Agent
presses remote buttons through `XCUIRemote` (D-pad/Select/Menu/PlayPause;
`home` = `XCUIDevice.press(.home)`), and the stub app's focused row is visible
in its `stub_key_log`/`stub_status` labels while a play runs. The tvOS/iOS
fixture uses the same explicit amber/white focus ring as Android, including on
the text field, scroller, and dialog rows.

### Playback probes and the Apple hook

The Xcode layer is **not compiled on this host** (no Xcode); the macOS GitHub
Actions job compiles both the tvOS and iOS targets unsigned. The physical
105-step run `20261027-063121-00d6` executed the full `XCUIDriver` action
matrix (focus, click/Select, key, scroll, text/keyboard, long-press, media
checks, back) and the UI `Player => Video Playing` probe on the Apple TV, but
not the loopback hook or the deeper assertions. In this host's WSL only
`swift test` runs; `XCUIDriver`/`HookReceiver` depend on XCTest and need a real
device to execute.

XCUITest cannot read another app's `AVPlayer`, decoder or FairPlay session.
The stub `MediaViewController` therefore opens a local H.264/AAC video, a
decoded PNG, an empty image slot and Apple's public BipBop HLS stream; the app
links `ImpresarioHook` and reports player/showing state every 250 ms to
`http://127.0.0.1:47831/hook`, where `HookReceiver` keeps the newest JSON
snapshot. Without that listener `start()` is a no-op and the probe correctly
stays UNVERIFIABLE.

**2026-11-04 - deeper media probes (master `640d645`).** A scratch workspace
(`%TEMP%\impresario-apple-media`) bound the stub `com.impresario.stub` on
`RAMA (4)` and drove the Media screen. The Windows CLI came from CI run
`41784834960`; the unsigned Apple products came from `Apple Xcode` run
`41794616426`, both at `640d645`.
`impresario apple doctor --host 192.168.93.19 --signing default --products current --plain`
reported `DDI: mounted` and `Apple doctor: ready.` At the time the DDI was
already mounted, and the local `~/.impresario/apple/ddi/23J582` asset check was
satisfied with zero-byte placeholder assets, so that run did **not** prove a
fresh DDI mount or a personalized DDI download. The placeholder set was replaced
on 2026-11-16 (see the closure note below).

- Core run `20261104-093515-ffdc` passed 10/10 steps in 1m58s; the extended
  run `20261104-093812-6688` passed 11/11 steps in 1m19s. The hook was active:
  `Showing => Video with coverage>=50%, decoded`,
  `Player => Video Playing` with `position>1s`, `duration>1s`, `muted`,
  `width>=320`, `height>=240`, `resolution>=240p`, and
  `Showing => Poster with coverage>=50%` all passed. The screenshot
  `media-core.png` is a valid 1920x1080 capture of the colour-bar video,
  poster and empty slot. These checks prove the hook contract and a painted
  video region; they are not a hardware decoder counter.
- Positive control `20261104-094544-4063` failed at `Showing => Broken` with
  `CHECK_FAILED: probe failed: showing=present=fail`. The deliberately empty
  slot is a uniform region, so screenshot coverage is authoritative evidence
  that it is not painted; this is a FAIL, not UNVERIFIABLE.
- Negative-control/unverifiable run `20261104-094934-4728` completed 9/9 steps
  in 1m33s with `--unverifiable warn` (exit 0; act status `unverifiable`).
  `not Showing => Broken` passed. `Player => Video Playing with
  decoder=hardware` returned `state=Playing=pass, property.decoder=unverifiable`
  because the Apple `ProbeCollector` has no decoder observation (`decoder`
  maps to nil); `Player => Video DRM-disabled` returned
  `drm.enabled=false=unverifiable` because the stub does not call
  `ImpresarioHook.drm`, so no DRM snapshot exists. `media-unverifiable.png`
  is a valid 1920x1080 capture of the same screen.
- Paused playback `20261116-115221-d1a6` passed 14/14 steps on 2026-11-16.
  The stub now has a `Pause` button (`stub_media_pause`) that toggles its
  `AVPlayer`: the check observed `Paused`, `rate=0`, `duration=4.0`,
  `muted=true` and position 1.663796917 s identical across two samples 2 s
  apart, then `Pause` again resumed at `rate=1`. The iPhone run
  `20261116-115340-3b80` repeated the probe at position 3.926657882 s with the
  same rate/duration/muted facts and also resumed at `rate=1`. The same
  `ee1aa83` products then passed the full 10-act suite on tvOS
  (`20261116-120735-0d83`, 111/111 steps, 3m36s) and iPhone
  (`20261116-121116-48f2`, 107/107 steps, 3m23s), so the new control did not
  displace any existing Media element.

The Apple TV therefore has hardware evidence for the hook/position/resolution
path, the `Showing` coverage path, the uniform empty-slot negative control,
paused playback and honest UNVERIFIABLE decoder/DRM results. The iPhone now has
hardware evidence for the Wi-Fi transport, inspector, the full 107-step stub
suite including `Player => Video Playing` (2026-11-15), paused playback
(2026-11-16), and on 2026-12-22 at `192.168.93.21` production `stc tv`
(`net.gadm.tv`, not BETA, no stub) inspector attach/Settings/notifications
refusal/app ops/locators/live browser-shell 10/10 plus the device-first
SpringBoard Home path (home screenshot/controls and the production `stc tv`
icon; detail in `docs/STATUS.md`); the one-time local-network prompt, a real
FairPlay/DRM sample and iOS hook/decoder evidence remain unverified (HD-1).

On 2026-11-15 the embedded 10-act suite was re-run on both Apple targets with
the `523d45d` Apple Xcode product set. The iPhone (`iPhone13,2`, iOS 18.7.8
build 22H352, Wi-Fi) passed `20261115-115058-403e`: 10/10 acts, 107/107 steps,
207,419 ms, using the new `ios-523d45d` signing set. `RAMA (4)` (`AppleTV5,3`,
tvOS 26.1) passed `20261115-114623-205f`: 10/10 acts, 111/111 steps,
218,469 ms. That run included the Text keyboard-back check and the Keys, Info
and Media acts that the earlier `20261115-105133-e0d2` baseline (6/10) failed
at the old 20 s click budget. At the time, the stored tvOS DDI under
`~/.impresario/apple/ddi/23J582` was a set of zero-byte placeholders, so that run
used the real personalized tvOS DDI (build 27A9269) through
`IMPRESARIO_APPLE_DDI`; `DdiAssets::from_dir` rejects empty files (I-202), so
`ddi status` reports such a directory as incomplete instead of complete.
Both `tvos-523d45d` and `ios-523d45d`
`runner.app` bundles contain `Assets.car` and `CFBundleIcons` with
`CFBundlePrimaryIcon` "App Icon" copied from the host before signing (I-200);
the device owner confirmed the top-hat icon on both Home screens on
2026-11-15.

**2026-11-16 - personalized DDI and refreshed profiles.** The working
personalized tvOS image from `target/device-setup/ddi-tvos-download`
(BuildManifest build `27A9269`, stored under the device's `23J582`) was imported
with `impresario apple ddi import --build 23J582`; `impresario apple ddi status`
then reported `23J582: complete` beside `22H352` and `27B52`. `apple doctor`
without `IMPRESARIO_APPLE_DDI` resolved `DDI assets:
...\ddi\23J582` and printed `Apple doctor: ready.` `impresario apple restart`
rebooted the TV, a post-reboot doctor reported `DDI: not mounted`, and the full
suite then mounted the imported image and passed `run 20261116-095124-369b`
(10/10 acts, 111/111 steps, 230,404 ms, 12 screenshots) with no DDI override.
The tvOS `default` and iOS `ios-523d45d` signing sets were refreshed with
`--with-stub`; all four profiles in each set expire 2026-11-23, and the reused
identities are `14737F87C0645B68831D9AA806AAAADF` (tvOS) and
`23F84E161C06E86D31F3FCD2935EE45` (iOS). The refreshed iPhone set passed a Home
rerun `run 20261116-095617-51bb` (11/11 steps, 36.1 s) after one transient
`phase=prepare` AFC error.

**2026-12-13 - new Apple TV (AppleTV6,2, tvOS 26.6.1 `23L781`).** The TV was
re-paired after the `192.168.93.19` host-keyed record still pointed at the old
unit; the pairing is stored under UDID
`1145997adadd761e5d0f48a33f8666e24c4d9491` and the host key was replaced.
`apple signing provision --udid ...` renewed the host, runner and nested
profiles (expire 2026-12-20). The existing personalized image (BuildManifest
`27A9269`) was imported under the new build
(`apple ddi import --build 23L781`) and mounted by the inspector's prepare, so
no new DDI download was needed. Installed app ids: STC TV `net.gadm.tv`,
Netflix `com.netflix.Netflix` (confirmed by `app check --device appletv`).
The tvOS products must come from a tvOS CI build (`49008279372` at `173d0de`
imported as `tvos-173d0de`); the old `current` set is an iOS build and the TV
rejects it with `DeviceFamilyNotSupported`. The device-first switch and
Settings run are recorded in `docs/STATUS.md` / `INSPECTOR.md`; evidence
is under `target/device-setup/appletv-inspector/evidence/`.

**2026-12-22 - iPhone iOS 27.3.1 (`24C101`) DDI.** The OS update introduced
build `24C101`, which had no DDI assets (`device check` warned
`Image.dmg`/`Image.dmg.trustcache`/`BuildManifest.plist` missing). The existing
generic `27B52` asset set was imported under the update's build
(`impresario apple ddi import 'C:\Users\user\.impresario\apple\ddi\27B52'
--build 24C101 --plain`; `ddi list` showed `24C101: complete`), and the
inspector's `prepare` personalized/mounted it; `apple doctor` reported
`ready`. No new DDI download was needed. STC TV production and Netflix
inspector validation is recorded in `docs/STATUS.md`; evidence is under
`target/device-setup/live-20261222b/evidence/ios-osupdate/` (ignored).

**Sleep/lock prevention.** The agent host (`ImpresarioAgentAppDelegate`) and
the UI-test runner (`ImpresarioAgentTests.testServe`) now set
`UIApplication.shared.isIdleTimerDisabled = true` while serving, and clear it on
termination/`Shutdown`, so a long play cannot let the device sleep or lock for
lack of input. This is best-effort: the app under test owns the foreground
window, and public iOS APIs do not let a background process keep another app's
screen on. The embedded suites still complete well inside the default sleep
window.

---

## 4. Hardware acceptance backlog scheduled with the Phase 6/7 window

Phase 6 closed on fixture/replay evidence in 2026-10-23; the TV runbooks in
§1.3/§1.4 above are now hardware-verified (2026-10-29). The remaining
device/release checks below stay in the deferred window (tracked as HD-8 in
`docs/STATUS.md`; HD-5 Android USB was removed in I-265; HD-6 was validated on 2026-12-29, see §4.2). None of
them is a prerequisite for the Phase 6 code gates.

### 4.1 Android USB (HD-5, removed 2026-12-30)

Android USB is no longer supported (I-265): `nusb` and the native ADB USB
backend were removed, `AdbTarget` is TCP-only, and the wizard/discovery/doctor
and web discovery surfaces are mDNS/TCP only. There is no Android USB runbook
to run; use wireless debugging (`HOST:PORT`) and the TCP runbooks 2.2/2.5 above.
Apple `impresario apple pair-usb` (3.3 above) is a separate Apple pairing flow
and remains supported. Hookless player/DRM probes (I-266) were validated on
production STC TV: `androidtv` corroborated `state=Playing` and
`drm.enabled=true` from hookless SYSTEM sources; `appletv` corroborated
clear-trailer `state=Playing` while DRM stayed unverifiable on the visible
picture, and protected-DRM positive inference awaits a logged-in STC TV
session. Android phone and iOS validation is deferred by decision until those
devices are available.

### 4.2 Managed Chromium validation matrix (HD-6, validated 2026-12-29)

All five pinned archives are validated with release binaries built in CI,
never a local build. Manual CI run `52589408844` at `7d2e71d` (2026-12-29)
passed all five jobs with 16/16 checks each; job IDs, pinned archive SHA-256s,
host setup and the `win64` `SUMMARY.md` caveat are recorded in `docs/STATUS.md`.
Dispatch `CI` manually with
`validate_managed_chromium=true`; the `managed-chromium` job is excluded from
the PR gate and runs this matrix:

| Runner | Platform key |
|---|---|
| `ubuntu-24.04` | `linux64` |
| `ubuntu-24.04-arm` | `linux-arm64` |
| `macos-15` | `mac-arm64` |
| `macos-15-intel` | `mac-x64` |
| `windows-latest` | `win64` |

Each job builds `impresario` and `impresario-connector` with
`cargo build --locked -p impresario-master -p impresario-connector --release`,
installs the Ubuntu headless Chromium runtime libraries (`--no-install-recommends`;
the arm64 image has no system Chrome), then runs:

```sh
IMPRESARIO_ALLOW_SYSTEM_SETUP=1 bash scripts/validate-managed-chromium.sh \
  <platform> target/release/impresario target/release/impresario-connector \
  target/managed-chromium-evidence/<platform>
```

It uploads `impresario-managed-chromium-<platform>` (SUMMARY.md,
environment.txt, checks.tsv, logs, JSON reports, installed path, generated
workspace). The script uses an isolated `IMPRESARIO_HOME`, sanitized `PATH`
and temporary workspace, and asserts:

1. `tools install chromium` without `--yes` on a non-TTY exits 2 with the
   consent message and creates no files or downloads.
2. `tools install chromium --yes` installs the pinned archive, prints
   `checksum ok` and the installed path; `tools list --json` reports the
   executable under `tools/chromium/<version>/<platform>`.
3. `doctor --json` reports the web platform `ready`, browser
   `managed (tools/chromium)`, the connector and device detail
   `launch · launch:headless`.
4. A headless smoke play passes; the media play passes `Showing` for the
   `.webm` video and `.png` poster with coverage/decoded/source, and `Player`
   `Playing`, DRM-disabled, position/duration/resolution/muted evidence; the
   hook fixture supplies `app_hook` evidence; the intentional missing piece
   exits 1 with `CHECK_FAILED` and a FAIL `state=Playing` verdict (never
   UNVERIFIABLE).
5. `tools remove chromium` removes the payload; a subsequent run with no
   managed install and no visible system browser exits 3 with
   `DEVICE_UNAVAILABLE: no Chromium found...`, reports `status: "error"` and
   downloads/installs nothing (the script hides well-known system Chrome
   paths only for this check).

`IMPRESARIO_ALLOW_SYSTEM_SETUP=1` is required for the documented temporary
host setup (not for a host with no system browser): on Linux the script may set
`kernel.apparmor_restrict_unprivileged_userns=0` through `sudo sysctl` and
temporarily rename well-known system Chrome binaries; on macOS it uses
`sandbox-exec` to hide `/Applications/Google Chrome.app`/`Chromium.app` (with a
runtime preflight and `sudo mv` fallback when the sandbox does not hide them);
on Windows Git Bash it temporarily renames the well-known Chrome/Edge
executables. Everything is restored on exit (and on failure) and recorded in
`environment.txt`/`SUMMARY.md`. Chrome is never started with `--no-sandbox`.

A local run on Linux, macOS or Windows Git Bash can use the same script
against release binaries from a CI artifact (Windows accepts the paths without
the `.exe` suffix):

```sh
bash scripts/validate-managed-chromium.sh <platform> <impresario> \
  <impresario-connector> <evidence-dir>
```

Record per-platform run IDs, SHA-256s, host setup and check results in
`docs/STATUS.md` (run `52589408844` is recorded there).

Note on run `52589408844`: the pre-fix `win64` job passed all 16 checks but
uploaded no `SUMMARY.md` because Windows Python encoded the middle dot in
`checks.tsv` as raw byte `0xB7`, causing the summary reader to raise
`UnicodeDecodeError`. PR #168 (`7f00cfd`) forces UTF-8 Python output and reads
`checks.tsv` with `errors="replace"`; a post-fix Windows matrix run to verify
`SUMMARY.md` has not been dispatched yet.

### 4.3 Post-Phase-7 device matrix regression (HD-8)

After the Apple/Phase 7 hardware work, repeat the detached four-device matrix
(web, Android phone, Android TV, TV connector) with the then-current binaries;
attach after detach, read `report.json`, and record the run id, duration and
step counts. Include one media act per platform (stub video/image or the web
fixture) covering `Showing`, `Player`, DRM-disabled and `--unverifiable warn`;
record the evidence sources and confirm no third-party player claims PASS
without an in-app hook. This is a regression check, not a replacement for the
recorded Phase 4 acceptance run `20261021-080459-ec51`.
