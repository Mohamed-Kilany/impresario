# AGENTS.md

Orientation for OpenCode sessions in this repo. Read `IMPRESARIO.md` for the
short architecture tour, `README.md` for usage, `TASK.md` / `TASK-1..3.md` for
the normative specs, `INSPECTOR.md` for the Element Inspector (single source of
truth), and `docs/STATUS.md` for verified state. The task and inspector files
are large; search headings instead of reading them whole.

**Keep the "Current state" section at the end current. Rewrite stale bullets at
the end of every task; do not append indefinitely.**

## Ground rules

- **CI is the only Rust gate.** Full local cargo builds/tests were stopped after
  host instability; see `docs/STATUS.md` "Known gaps and risks" item 7. Do not
  call a local build or test an acceptance. Reproduce the CI commands only when
  useful and treat scoped local results as hints. PR CI runs a Windows+macOS
  `cargo check` matrix (`platform-check`), not release builds; Windows release
  binaries are built by `release.yml`, or on demand by dispatching `CI` with
  `build_windows_artifact=true` for temporary debugging/device-validation
  artifacts.
- **Device validation uses CI artifacts**, not a local build: manually dispatch
  `CI` with `build_windows_artifact=true` (or use a release workflow run) and
  `gh run download <run-id> -n impresario-windows-x64 -D target/device-setup/windows-<sha>`.
  Android agent validation must also use the run's `impresario-android-agent`
  APKs via `IMPRESARIO_ANDROID_AGENT_APK`,
  `IMPRESARIO_ANDROID_AGENT_TEST_APK` and `IMPRESARIO_ANDROID_STUB_APK`; the
  transport otherwise resolves local Gradle debug outputs if present.
- **Evidence honesty is a product rule.** Report only what actually ran, keep
  unverifiable results `unverifiable`, and record evidence paths. Never present
  a dry run, fixture, mock agent or `impresario mock-agent` as device acceptance.
- **Keep changes additive and lossless** unless the task explicitly says
  otherwise: protobuf field numbers, scene formatting/cells, existing locator
  syntax, and decision IDs. Supported canonical workspaces and untouched scene
  cells must keep parsing and formatting identically; a schema break is a
  deliberate `I-nn` decision, never incidental.
- **One locator implementation.** `impresario-locator` is the shared
  grammar/matcher/synthesis used by the inspector, connector run path, LSP and
  MCP. Do not add a second parser or matcher.
- **Inspector scene authoring is dialog-free.** No browser `prompt()` /
  `confirm()` in the scene path; replacement uses inline confirmation, then
  preview -> commit -> verify -> undo. The committed scene is the source of
  truth; pending previews live only in the table. Keep this path additive: no
  jailbreak/root or device-modification work.
- **Preserve** the untracked `logos/impresario-big.png`. Do not commit
  `target/`, `ai/`, `reports/` or `docs/status-logs/`.

## Commands

### Rust (the CI jobs, not a local gate)

- Format: `cargo fmt --all -- --check`
- Clippy: `cargo clippy --workspace --all-targets --locked -- -D warnings`
- Tests: `CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 cargo test --workspace --locked --jobs 1`
  - Keep `--jobs 1` and zero debug info when reproducing CI; parallel linking
    of the large test binaries has hit the toolchain linker SIGBUS.
- Windows CLI/connector: `cargo build --locked -p impresario-master -p impresario-connector --release`

### Inspector (TypeScript + Preact + Vite, embedded committed assets)

- Source: `crates/impresario-master/spa/` (`src/main.ts`,
  `src/components.tsx`, `src/types.ts`, `src/elements.ts`, `index.html`,
  `public/app.css`, `public/favicon.svg`, `vite.config.ts`). The Vite build
  writes the flat committed assets into
  `crates/impresario-master/src/inspector/assets/`; never hand-edit the
  generated `app.js`/`index.html` (edit `spa/` and rebuild).
- Build + typecheck: in `crates/impresario-master/spa`, run `npm ci`,
  `npm run check` (strict `tsc --noEmit`) and `npm run build` (Vite). Commit
  the regenerated `src/inspector/assets/`; the `inspector UI` CI job rebuilds
  and fails if the committed assets drift.
- Syntax: `node --check crates/impresario-master/src/inspector/assets/app.js`
- UI suite (Playwright + axe + visual, mock API): in
  `crates/impresario-master/tests/inspector-ui`, run `npm ci`,
  `npx playwright install chromium` (first run), `npm run check` and
  `npm test`. CI runs the same steps after the SPA build in the `inspector UI`
  job.
- `npm run check` also cross-checks ids (every `byId(...)` in the generated
  `app.js` must exist in `index.html`; no duplicate ids; both single- and
  double-quoted bundle literals are accepted) and pins the asset contract
  (D-pad, Flutter banner, widget metadata, visual fallback).
- Visual baselines under `tests/visual.spec.mjs-snapshots/` are Linux-only and
  CI-generated; non-Linux runs skip them unless `IMPRESARIO_VISUAL_LOCAL=1`
  (local captures are never committed). Regenerate with a manual CI run of
  `ci.yml` with `update_visual_baselines` enabled and commit its artifact.
- These are mock-UI checks, not device acceptance. The former
  `target/inspector-smoke/` harness is retired; the committed Linux baselines
  are the visual regression.

### Editor

```sh
cd editors/vscode
npm ci
npm run check        # TypeScript + ESLint
npm test             # unit + extension host; CI runs it under xvfb-run
npm run build:wasm   # requires the wasm32-unknown-unknown target
```

`@vscode/test-electron` 4 requires Node 24+ (CI uses Node 24 for the `editor`
job; the inspector SPA/UI job uses Node 22).

### Native agents and SDKs

- Android: `cd agents/android && gradle --no-daemon test`, then
  `gradle --no-daemon assembleDebug`. CI uses Gradle 9.6.0, JDK 17 and Android
  SDK 36; it avoids the Gradle wrapper download. Device suites are scripted in
  `agents/android/tools/run-tv-suite.ps1`.
- Apple Swift package: `cd agents/apple && swift build && swift test`
  (CI: Swift 6.2 on Ubuntu 24.04). Xcode-only targets are compiled unsigned by
  `.github/workflows/apple-xcode.yml` on macOS; they are not device runs.
- Flutter: in `sdk/flutter/impresario_flutter` (and its `example/`), run
  `flutter pub get`, `dart format --output=none --set-exit-if-changed lib test`,
  `flutter analyze`, `flutter test`. CI pins Flutter 3.47.5.
- Proto: `buf lint`; `buf breaking` needs a base revision and CI builds a
  patched worktree for it (see `.github/workflows/ci.yml`).

### CLI checks

In `examples/` (a real sample workspace, no device needed): `impresario
validate`, `impresario fmt --check`, and a dry-run such as
`impresario run --play plays/login.play --device living_room_tv --dry-run`
(set `TEST_PASSWORD`; PowerShell: `$env:TEST_PASSWORD = "..."`).

### CI

- Inspect: `gh run list --branch master --limit 3`
- Watch: `gh run watch <run-id> --exit-status --interval 30`
- `master` is protected and PR-first: create a branch, open a PR, wait for the
  required checks, then merge. Direct pushes (including admins) are blocked.
  CI runs on push and PR. `Apple Xcode` is path-filtered to `agents/apple/**`
  and its workflow file.

### Security and dependency automation

- CodeQL runs on GitHub Actions (Rust `security-extended`; JavaScript/TypeScript
  and Actions `security-and-quality`). There is no local CodeQL run because
  Docker is unavailable; GitHub is the only evidence. Findings are a
  Security-tab signal, not a merge gate.
- Pull requests get `Dependency review`, which fails newly introduced HIGH or
  CRITICAL advisories.
- Advisory audit: `gh workflow run dependency-audit.yml`; it also runs on PRs
  and weekly. `.cargo/audit.toml` has an empty allowlist (`ignore = []`) after
  SEC-R4/SEC-R5 closed (I-262), so any Rust advisory fails the job. The full
  editor npm audit (`npm audit --audit-level=high`, production and dev) blocks
  in the main editor job (I-235).
- Dependabot security updates are enabled and arrive as PRs through the same
  gate; grouped version updates remain weekly. Groups live in
  `.github/dependabot.yml`. Remaining ignores are the deliberate `ureq` major
  (I-248), TypeScript major in `editors/vscode` (I-247) and paired
  `@types/vscode`/`engines.vscode` updates (I-242); do not remove an ignore
  without doing the migration and letting CI verify it.
- Security policy: `.github/SECURITY.md`; GitHub private vulnerability
  reporting is enabled, so reports stay private until an advisory is published.

## Architecture map

The master plans a run and installs/starts one executor per device; after that,
every command/result travels over gRPC to the executor, which owns platform
semantics and returns `UNSUPPORTED_ACTION` rather than faking a step.

- `crates/impresario-core` — DSL scanner/parser/AST, config, validation, planner
  and the single source of truth for the platform support matrix. Update
  `docs/PARITY.md` when that matrix changes.
- `crates/impresario-master` — the `impresario` binary: CLI, planner,
  executor, reporters, LSP, MCP, embedded web console, persistent web
  service/installer (`src/web_service.rs`, `src/install.rs`), and the inspector
  server/API (`src/inspector/`; SPA source in `spa/`, Vite-generated embedded
  assets in `src/inspector/assets/`).
- `crates/impresario-locator`, `crates/impresario-inspector-core` — shared
  locator grammar/matcher/synthesis, snapshot conversion, pruning and scene
  resolution. `crates/impresario-core/src/scene_edit.rs` is the byte-preserving
  scene edit API.
- `crates/impresario-clients` — master-side transports and `MockAgent`;
  `crates/impresario-connector` — web/webOS/Tizen CDP executor.
- `crates/impresario-apple-device`, `crates/impresario-apple-auth` — pure-Rust
  Apple pairing/RSD/signing/install/XCUITest and account/signing flows.
- `agents/android`, `agents/apple` — executors; `sdk/flutter/impresario_flutter`
  and `sdk/web` — opt-in app-side SDKs; `editors/vscode` plus
  `crates/impresario-language` / `-wasm` — LSP/WASM client and shared service.
- `proto/impresario/v1/impresario.proto` — one wire contract for all platforms;
  `crates/impresario-proto` holds the generated Rust bindings (vendored protoc).
- `docs/` — specs/decisions/status; `examples/` — runnable sample workspace;
  `fixtures/` — CDP pages and test fixtures.

## Change-safety notes

- Protobuf is append-only: do not remove or renumber fields. CI runs `buf lint`
  and `buf breaking`. Regenerate committed Swift wire sources with
  `scripts/gen-swift.sh` (pinned plugins; see `docs/DECISIONS.md` I-83); never
  hand-edit `agents/apple/Sources/ImpresarioWire/*.swift`.
- Scene columns are platform keys, not actor names. Existing cells use the
  legacy `prefix:value` forms; canonical `role=...` locator cells are additive.
  Keep both parseable and byte-preserving when untouched.
- The scene HTTP API returns structured errors (`SCENE_CONFLICT`,
  `SCENE_CONFIRM_REQUIRED`, `SCENE_UNKNOWN_COLUMN`, `AMBIGUOUS_COLUMN`, etc.).
  Do not bypass `scene_edit` with direct file writes; conflict revisions and
  verification live there.
- `vendor/srp` and `vendor/idevice` are patched; read `docs/THIRD_PARTY.md` and
  `vendor/idevice/PATCHES.md` before touching them. Builds use the committed
  `Cargo.lock`.
- The inspector SPA source is under `crates/impresario-master/spa/`; the
  committed `src/inspector/assets/` files are generated by Vite from that
  source. Keep the embedded output CSP-safe (`script-src 'self'`), with no
  external assets, and keep the scene authoring path dialog-free.
- Record every deliberate deviation as a new `I-nn` row in `docs/DECISIONS.md`
  (current last id is I-266). Track open non-inspector work by ID in
  `REMAINING-TASKS.md`; record all inspector design, status, backlog and
  evidence in `INSPECTOR.md`; update `docs/STATUS.md` with what was verified
  and where the evidence lives.
- `docs/STATUS.md` keeps dated verification records; the top summary,
  `INSPECTOR.md` §11 and this file's "Current state" hold the current status.
  The older "Historical priority log" section is archived evidence.

## Environment and device rules

- Host is Windows; shell commands run in PowerShell (use `Select-String`, not
  `grep`). Hardware evidence and some scripts are PowerShell-based. Per-platform
  setup and exact hardware commands live in `docs/DEVICES.md`; use those instead
  of inventing ADB/Xcode/SDB steps.
- Validate only the platform(s) a pass claims, using the CI artifacts and
  runbooks in `docs/DEVICES.md`; record their run ID and SHA256 before the pass.
  Tizen key events are correlated and wait for the device reply under a 20 s
  budget — never fire-and-forget. Tizen prepare must stop the app
  (`0 was_kill`) before `0 debug`.
- Tizen signing profile `samsung` covers DUID `P7CIFS3MU3C26` through
  `2027-12-27T11:15:27Z`; `app install` and `app check` with it were validated
  on 2026-12-27. Do not claim Tizen uninstall, the unsigned STC TV `.wgt` or
  preinstalled YouTube/Browser/Netflix `0 debug` re-attach. Renew the profile
  before `2027-12-27T11:15Z` if needed.
- Tizen `/api/screenshot` returned `NO_SCREENSHOT` on 2026-12-17, a valid
  1920x568 PNG on 2026-12-20, and on 2026-12-27 a valid 1920x1080 PNG while the
  re-signed `stub` was attached (116,162 bytes) but `NO_SCREENSHOT` after CDP
  degraded on the STC TV Home (a 1920x1080 loading-screen PNG of 1,957,432 bytes
  was returned right after re-attach); record exactly what each run returns
  rather than assuming. Resume `play` can take ~21 s and wedge the app JS
  thread; formal acceptance ends paused. Cold-start focus uses
  `Action: wait 20s` then `click => WatchNow`.
- Apple tvOS execution needs valid provisioning profiles; after expiry, do not
  claim device results until renewed. Never record login credentials, tokens or
  TV app passwords in the repo or docs.

## Current state (last updated 2026-12-30)

- **Android USB removed and hookless probes device-validated on production
  STC TV (2026-12-30, branch `feat/android-usb-removal-hookless-probes`,
  PR #169, I-265/I-266):** `5e2aa45` removes Android USB completely (no
  `nusb`; TCP/wireless debugging only; `TransportKind::Usb` and
  `DeviceConnection.serial` removed as I-265 schema break; Apple `impresario
  apple pair-usb` unchanged), adds hookless player/DRM probes for `androidtv`
  and `appletv`, and `067b150` updates `Cargo.lock` (`zbus` 5.19.2/6.10.0,
  `zvariant` 5.15.2) for RUSTSEC-2026-0740/0741 so `Rust advisories (cargo
  audit)` passes. CI at `067b150`: PR CI run `52708528280` passed all jobs
  and `all checks`, Dependency review `52708528274` and Rust advisories
  `52708528254` passed; manual CI run `52708535496` built the Windows and
  Android artifacts; Apple Xcode run `52711494852` built unsigned products
  imported as `tvos-067b150` (signing verify exit 0). Device validation used
  only these CI artifacts, no local build: evidence
  `target/device-setup/hookless-20261230/evidence/` (`SUMMARY.md`,
  `00-sha256.txt`). On `androidtv` production STC TV
  `com.intigral.jawwytv/.feature.player.PlayerActivity` `probe player`
  `state=Playing` (run `20261230-082425-aa87`) and `probe drm`
  `drm.enabled=true` (run `20261230-082441-1a50`) both passed corroborated
  from hookless SYSTEM evidence (`audio_playback` + `surfaceflinger`;
  `media_drm` + `media_codec` + `surfaceflinger`), no hook; the stub was
  never targeted and the temporary agent/stub packages were uninstalled.
  On `appletv` production STC TV `net.gadm.tv` (`tvos-067b150`),
  `device check` exited 0, inspector attached 59 nodes rev 3, and guest
  clear trailer `Play trailer` showed visible video; controls auto-hide and
  `key down` wakes them. `run` run `20261230-085723-dfc1` passed
  `state=Playing` corroborated (`audio_session` SYSTEM Playing +
  `now_playing_ui` Playing heuristic + screenshot black fraction 0.5705) and
  returned `drm.enabled=true` `unverifiable` on the visible picture (gating
  negative; black fraction 0.2799, no evidence inferred). Apple TV STC TV is
  signed out at login; guest content only offers trailer and `Watch Now`
  prompts sign in/sign up, so the positive protected-DRM inference path
  (black >=0.85 + UI Playing + active audio) was not device-exercised on
  Apple TV (unit tests only; no credentials available; positive
  `drm.enabled=true` hardware evidence is Android TV only). Android phone and
  iOS hookless validation are deferred by decision as `T3-R11`. Docs updated
  in `docs/STATUS.md` (2026-12-30 section), `DEVICES.md`, `PROBES.md`,
  `SPIKES.md`, `CLI.md`, `REMAINING-TASKS.md` and this file. PR #169 merged
  as `5aacd23` on 2026-12-30 after PR CI `52767527489` at `43459d8` passed all
  jobs/`all checks`; master CodeQL `52769678701` and Apple Xcode `52769678778`
  passed at `5aacd23`. Dependabot alert #37 (`minimatch` 11.0.13 dev
  transitive, `GHSA-p9q2-3w37-w9wr`/`CVE-2026-162207`, patched 11.0.25) was
  fixed by PR #170 merging `minimatch` 11.0.31 as `a4024fb`; alert state is
  `fixed` (2026-12-30T14:56:25Z), zero open Dependabot alerts. Master CI
  `52774960447` at `a4024fb` passed all jobs and `all checks` (including
  `platform check (macos-15)` and the editor npm audit).
- **INS-R7 Android WebView bridge device-validated; Apple WKWebView
  detection/degradation only (2026-12-29, PR #166 merged as `be4f23a`, I-263):**
  PR #166 (code commit `89bfde3`, rebased on `master` `e87c7a0`) adds
  `WebViewBridge`/`AdbWebViewBridge` (native ADB discovery of
  `@webview_devtools_remote_<pid>` via `/proc/net/unix` + `localabstract:`
  loopback forward, per-package cache/release), the master WebView manager
  (CDP DOM snapshot via the shared connector inspector script, `context=WEBVIEW`
  nodes under the native WebView node with mapped ids/scaled geometry,
  tap/type/scroll/swipe routing and focused ref-less type, key/keyboard stay
  native, 2 s failure backoff), `WEBVIEW_NOT_DEBUGGABLE`/`WEBVIEW_UNAVAILABLE`
  degraded reasons, connector optional CDP domain (`Log`/`Page`) `-32601`
  tolerance and socket-pump Drop abort, and an Android stub `WebView` scenario
  (instrumented scenario count 9). Apple `webView` nodes are detected and
  degrade with `WEBVIEW_UNAVAILABLE` keeping the native subtree; no WebKit
  bridge is implemented (tvOS has no WebKit; no iOS device used per user
  instruction). Device validation with manual CI run `52565053010` artifacts
  on the Android phone (`android-phone`, `10.85.185.196:38721`, Realme RMX3997
  Android 16; artifact hashes in the ignored `SUMMARY.md`) passed: `device check
  --refresh` exit 0, inspector attach 19 nodes, WebView row -> 16 nodes with 6
  `context=WEBVIEW` DOM nodes and 0 degraded, locator verify (`testid` and
  `context=WEBVIEW`), tap-by-ref `webview-taps=1`, type-by-ref `ins-r7` and
  ref-less `-nr` (`webview-echo:ins-r7-nr`), native Back/re-entry re-bridged,
  and detach 200 with the WebView forward listener released and no
  `impresario*` processes. Degradation paths and Apple detection are
  unit-tested only; evidence `target/device-setup/ins-r7-20261229/evidence/`
  (ignored, `SUMMARY.md`). Local hints only: scoped `cargo check`, webview unit
  tests 8/8, connector optional-domain test 1/1, clippy; GitHub CI is the gate.
- **T3-R9/HD-6 managed Chromium five-platform validation complete
  (2026-12-29, PR #167 merged as `a4db739`, I-264):** manual CI run
  `52589408844` at `7d2e71d` passed all five `managed-chromium` jobs
  (`linux64`, `linux-arm64`, `mac-arm64`, `mac-x64`, `win64`) with 16/16
  checks each on the pinned Chrome for Testing 155.0.8059.84 archives
  (refusal, checksum/install, `tools list`, `doctor` with
  `launch · launch:headless`, smoke/media/hook/missing probes, removal and
  post-remove `DEVICE_UNAVAILABLE` exit 3). Local `web` devices handshake
  `launch:headless`; Unix extraction accepts only safe relative
  `Normal`-component symlinks for the macOS app bundle (5 in the `mac-arm64`
  archive, 0 entries under them); manual input `validate_managed_chromium`
  runs the five-platform matrix/script (`scripts/validate-managed-chromium.sh`,
  including Git Bash native-path handling and temporary Windows system-browser
  hiding) and uploads `impresario-managed-chromium-*` evidence. Evidence was
  downloaded to ignored `target/device-setup/t3-r9-20261229/evidence/`. The
  `win64` job passed all checks but uploaded no `SUMMARY.md`: Windows Python
  wrote the middle dot as raw byte `0xB7` in `checks.tsv`, causing the summary
  writer's UTF-8 decode to fail. PR #168 (`fix/t3-r9-windows-summary-utf8`, code
  commit `7f00cfd`) forces `PYTHONUTF8=1`/`PYTHONIOENCODING=utf-8` and reads
  `checks.tsv` with `errors="replace"`; it also carries this evidence update.
  No post-fix Windows matrix run has been dispatched, so fixed Windows
  `SUMMARY.md` output remains unverified. Local hints only for the fix:
  `bash -n`, embedded Python compile and `cargo fmt --all -- --check`; no
  local test or binary was run.
- **SEC-R4/SEC-R5 merged; Tizen, Apple tvOS, LG webOS and Android TV
  device-validated (2026-12-29, PR #162 `f2f9497`, #163 `3e3a9d1`, #164
  `9f5b611`, I-262):** `rsa` 0.10.0 / `curve25519-dalek` 5.1.1 and the vendored
  `apple-codesign`/`idevice`/`libadb` migrations are on `master`;
  `.cargo/audit.toml` has `ignore = []` and the `rsa` Dependabot ignore is
  removed. Manual CI run `52466999972` at `3e3a9d1` (`build_windows_artifact`)
  built `impresario.exe` (SHA256
  `A77B341488BBA286367137572E7350C08DE74C4DE7DDDA2B06C897B9A0EDF972`) and
  connector (`B4931982B089B630554B98B8FAE712EE7CDC86DBE341638C447930EA8395E6E8`);
  on attempt 2 the run passed all jobs and `all checks` (the first attempt's
  `platform check (macos-15)` job had been cancelled). On 2026-12-29 `samsung-tv`
  (Tizen 9.0, DUID `P7CIFS3MU3C26`) validated with that artifact: `samsung`
  profile loaded, WGT re-sign + `sign tizen check` passed (unsigned/tampered
  author/distributor/content rejected), `app install stub` re-signed/installed,
  `app check` passed, inspector `stub` attach 28 nodes rev 1 + 1920x1080
  116,162-byte PNG + locator unique/visible/stable `e5` + key `right` input
  rev 2 + detach 200, and a fresh `tizen_adbkey` was generated (PKCS#8,
  `getrandom::SysRng`) and the original restored. The TV issued no SDB AUTH
  challenge, so `sign_token`/`android_public_key` remain unverified on device;
  fresh `sign tizen profile create` was not run (interactive Samsung login),
  so keygen/CSR/PKCS#12 creation is device-unverified. On the same date
  `appletv` (AppleTV6,2, tvOS 26.6.1 `23L781`, UDID
  `1145997adadd761e5d0f48a33f8666e24c4d9491`) passed the tvOS-only Phase 2
  with that artifact and fresh same-commit unsigned products from Apple Xcode
  run `52480303912` imported as `tvos-3e3a9d1` (pre-existing `current` products
  also passed): `apple signing provision --name default --platform tvos
  --udid ... --with-stub` exit 0 (existing identity reused; all four profiles
  through `2027-01-05T08:19:09Z`-`:12Z`), `apple signing verify` with both
  product sets exit 0 (CMS-signed host/runner/nested/stub), the full embedded
  stub suite passed 10/10 acts, 111/111 steps (same-commit run
  `20261229-085731-6f3b` 3m24s; `current` run `20261229-085202-1c89` 3m22s)
  after an `apple restart` recovered a wedged testmanagerd handshake and the
  user selected the tvOS "Who's watching?" profile, and device-first inspector
  (`--device appletv` port 7338 with `tvos-3e3a9d1`) attached `app:null`
  42 nodes rev 1, snapshot 200, key `right` input 200, 1920x1080 PNG
  3,169,108 bytes, detach 200, port closed/no processes. Not run: `--new-identity`,
  fresh lockdown pairing CA, iOS/iPhone (per user instruction), DRM/authenticated
  app checks. On `lg-webos` with the same artifact: passphrase store status
  saved (credential-store lookup), `device check` exit 0 over `russh` 0.67.1
  NISTP KEX + legacy encrypted RSA PEM (`rsa` 0.10.0), `app install stub`
  exit 0, inspector `stub` 28 nodes rev 1, locator `e5` unique/visible/stable,
  key `right` 200, 1920x1080 115,569-byte PNG, detach 200; `rpassword`
  interactive prompt and fresh `/webos_rsa` key fetch not run. On `androidtv`
  with the same artifact and same-run APKs (`agent-debug.apk` SHA256
  `EDFC13D5...72DAF5` set): `device check --refresh` exit 0 (native ADB over
  TCP, `libadb` patched for `rsa` 0.10), `app check stub` exit 0, inspector
  `stub` 18 nodes rev 1 (`bridge_endpoint 127.0.0.1:55323`), `testid=stub_title`
  `e9`, key `right` 200, 1920x1080 55,534-byte PNG, detach 200, and the full
  stub suite passed 10/10 acts, 111/111 steps (run `20261229-090758-2198`,
  1m20s) with workspace `scroll_max_attempts: 30` per I-70 after the default-10
  run failed only `Scroll` (I-70 TV budget); Android phone offline and USB/nusb
  not exercised. Evidence:
  `target/device-setup/sec-r4-r5-20261229/evidence/{tizen,apple,webos,android}/`
  (`SUMMARY.md`, ignored). Details: `docs/STATUS.md` `## SEC-R4/SEC-R5 Tizen
  device verification (2026-12-29)`, `... Apple tvOS ...`, `... LG webOS ...`,
  `... Android TV ...` (all 2026-12-29).
- **iOS inspector P0 fixes and partial validation (2026-12-28, PR #158,
  I-261; device network lost mid-pass):** PR #158 merged as `462d593`
  (original branch commits `d7747e7`/`7403f4b`, rebased `2358be8`/`081408e`).
  It implements guarded coordinate-only iOS taps/swipes, history/live element
  fallbacks, remembered editable for no-ref `type`/`clear`, additive
  `{"kind":"clear"}` mapped to empty Type (Android and connector script v7
  clear support), runner-failure auto-detach with bound detach shutdown, and
  bounded RSD testmanagerd handshake retries; a keyboard-only app-target
  fallback for numeric PIN/OTP `type` was added after the device session and
  is CI-verified but pending device verification. PR #158 CI run `52349699005`
  (all jobs/`all checks`) and Apple Xcode `52349699027` passed at the merged
  commit; earlier CI `52243563065`/Apple Xcode `52243563066` passed at
  `d7747e7`. Manual CI `52243604274` built the Windows artifact
  (`impresario.exe` SHA256
  `6B59297A2D37FD9EBD0B2988623929AF6E6EA9677828B15C7982B31CF3540ECC`,
  connector `DFE5034E6327DFF108A117336C4096B28F5EBF19880D6F8FDAFFD9C332D13342`).
  With the iPhone13,2 iOS 27.3.1 at `192.168.93.21` (production `stc tv`,
  signing `ios-523d45d`, Apple Xcode products `ios-p0-20261228`), the inspector
  attached after the new-team developer app was trusted and verified landline
  login, direct-ref/no-ref `type`, `clear`, keyboard Delete tap, numeric PIN
  keypad taps -> profile picker, default profile-cell tap (no hittability
  abort), promo Close -> Home (213 nodes rev 30, `testid=jawwy.homeheader.logo`
  unique/visible/stable `e19`, 2,203,200-byte PNG), Search with `test` results
  (135 nodes rev 34), clear, and keyboard hide (rev 40); after the device lost
  network, `/api/status` reported `attached=false` with the clear dead-runner
  auto-detach error. Issues #150/#153/#154 were closed by the PR merge, but
  full device verification is still incomplete: full non-DRM production flow
  (Live TV/EPG/player, content detail, Downloads, More/account/settings,
  notifications designed 503, app switching/system ops, device-first attach,
  detach/final device check), input-timeout auto-detach and post-timeout
  reattach (#153), fresh reattach after handshake timeouts (#154) and numeric
  keypad `type` were not completed because the device stayed offline.
  `RUSTSEC-2026-0724` (zbus 5.19.0/6.6.0) was fixed by PR #159 merged as
  `045c349`; Dependabot #155 merged as `934cfd5`, #156 as `d7bb443`, and #157
  was closed and superseded by #160 merged as `116e187` (nusb 0.2.10 plus
  `nusb::MaybeFuture::wait` in `adb.rs`). Evidence:
  `target/device-setup/ios-p0-20261228/evidence/` (ignored, `SUMMARY.md`).
- **LG webOS second-app and Tizen signing/cross-app validation (2026-12-27,
  installed 1.0.0 binaries from `master-20261225`, no local build, evidence
  `target/device-setup/live-20261227/evidence/`, ignored):** `impresario.exe`
  SHA256 `1786FBC80A1E45D972F5F5E6D2653A16FCF2287B2F93608CCDF45A236E33D561`,
  connector `AF2A43947AC8FD9BE94AA0AFFED87CAEEC822F1D759132F9503F1F3E0D67C6BE`.
  `device check` passed for `appletv` (`default` tvOS profiles renewed through
  `2027-01-03T09:05:40Z`-`:42Z`, identity reused), `samsung-tv` (Tizen 9.0,
  DUID `P7CIFS3MU3C26`; initially `IMP-SIGN-002`, then passed after creating
  profile `samsung`) and `lg-webos` (expected `/deviceInfo` denial); iPhone
  `192.168.93.21` did not ping. LG webOS `192.168.93.35`: built-in `browser`
  still had 0 CDP page targets, and `dev/listApps` exposed only two inspectable
  developer apps, `com.impresario.stub` and `com.intigral.webtv` ("stc tv").
  Using the real installed developer app `com.intigral.webtv` (`stc-tv` with
  temp `webos.id`), `/api/app stc-tv` returned 409 designed, `/api/attach`
  returned 200 settling 64 nodes rev 14 with the real `STC stg` page target and
  a 1920x1080 STC TV login-screen PNG (1,731,099 bytes),
  `role=button[name="Explore"]` was unique/visible/stable `e31`, live
  Playwright browser-shell passed 11/11 checks, `/api/attach stub` returned 200
  at 28 nodes rev 15 (`role=heading[name="Impresario remote stub"]` `e5`) and
  detach returned 200; inspector stopped and port 7334 closed. This closed the
  LG webOS real second-app gap in `INS-R15`. Tizen `192.168.93.17`: the guided
  `sign tizen profile create --name samsung --duid P7CIFS3MU3C26 --refresh`
  flow completed the Samsung browser login and created profile `samsung`
  (author/distributor valid through `2027-12-27T11:15:26Z`/`:27Z`);
  `device check samsung-tv` passed with the profile covering the DUID;
  `app install stub --device samsung-tv` re-signed and installed
  `impresario.stub` (exit 0) and `app check stub --device samsung-tv` passed
  (exit 0). Inspector `--device samsung-tv --app stc-tv --port 7335` attached
  STC TV (66 nodes rev 5 login screen; `/api/screenshot` `NO_SCREENSHOT`), then
  `/api/attach stub` returned 200 at 28 nodes rev 7 (1920x1080 PNG 116,162
  bytes). `/api/attach stc-tv` from `stub` recovered from two transient 503 SDB
  auth `os error 10054` failures and returned 200, settling at 99 nodes rev 16
  real STC TV Home (`PG Entertainment My profile R18`), with
  `role=heading[name="My profile"]` resolve unique `e96` rev 17 (subsequent
  verify/screenshot hit Tizen CDP degradation / `NO_SCREENSHOT`); re-attaching
  `stub` returned 200 at 28 nodes rev 22 with
  `role=heading[name="Impresario remote stub"]` unique/visible/stable `e5` and
  a 1920x1080 PNG (116,162 bytes), then `/api/detach` returned 200. This closed
  the remaining Tizen real cross-app gap in `INS-R15`; preinstalled
  YouTube/Browser/Netflix still reject `0 debug` and are not claimed, Tizen
  uninstall is not claimed, and no authenticated STC TV login or iPhone
  validation is claimed. Cleanup: inspector stopped, port 7335 closed, no
  `impresario`/`impresario-connector` processes.
- **TUI removal, persistent web console, native installers, PR CI gate cleanup,
  warning/doc-staging fixes and release `master-20261225` (2026-12-25,
  PR #142/#143/#144, I-255/I-256/I-257/I-258/I-259/I-260, master CI green run
  `51805133624` at `d9d7bc9`, PR #144 merged as `37fb439`, release run
  `51822994587` attempt 2 at `37fb439`):**
  removed the TUI sources,
  snapshots, PTY test and `ratatui`/`crossterm`/`portable-pty` dependencies;
  bare `impresario` now always prints the script-safe plain dashboard and
  `--no-tui`/`--plain` remain compatibility no-ops. Existing CLI commands,
  flags, JSON shapes, HTTP endpoints and action allowlist are unchanged. The
  embedded console gained `#/workspaces` (list/add/use/remove/create skeleton),
  `#/doctor` (existing `/api/doctor`), an empty-workspace skeleton form on
  `#/start` and artifact "Open in new tab" support. Added `impresario
  web-service start|stop|restart|status [--json]|logs|open|autostart
  enable|disable|status`: detached existing `impresario web` server (Win32
  handle-list-restricted spawn so piped callers are not held open on Windows),
  state `$IMPRESARIO_HOME/service/web.json` after `/api/meta` health, log
  `service/web.log`, preferred port 55555 with fallback 55556-55575,
  idempotent when healthy, `open` starts if needed, and explicit-consent-only
  per-user autostart hooks separate from the resident runner. Added `impresario
  install --from DIR --port 55555 --autostart --no-start --no-launchers
  --json` (home-layout payload copy preserving user config/keys, PATH,
  stub-tests seeding, inventory warnings, launchers, service start) and
  installed-home fallbacks for connector/Android APKs/Apple product sets
  (`current` then `tvos`/`ios`; explicit `IMPRESARIO_APPLE_PRODUCTS` strict).
  `packaging/windows/impresario.iss` plus release `windows-installer` job
  builds `impresario-setup-windows-x64.exe`; the installer jobs
  (`windows-installer`, `macos-installer`, `linux-installer`) declare `needs`
  on their host build, `apple` and `android` (PR #143) and consume completed
  host binaries, `impresario-android-agent-zip`/`impresario-android-hook-zip`
  and Apple product artifacts, so agents are never built concurrently with the
  installers. Autostart task is unchecked, shortcuts run `web-service open`,
  uninstall stops the service and removes the web autostart hook. Release
  `macos-installer` and `linux-installer` jobs stage the same payload through
  `packaging/unix/stage-payload.sh` and build unsigned
  `impresario-setup-macos-universal.pkg` (`packaging/macos/build-pkg.sh`:
  payload under `/usr/local/lib/impresario/payload`, `/usr/local/bin` wrappers,
  `/Applications/Impresario Console.app`) and
  `impresario-setup-linux-x64.deb` (`packaging/linux/build-deb.sh`: payload
  under `/usr/lib/impresario/payload`, `/usr/bin` wrappers and
  `impresario-console`, application-menu `.desktop`); each console launcher
  runs the per-user `impresario install --from ... --no-launchers --no-start`
  on first launch/version change (stamp `$IMPRESARIO_HOME/.package-version`),
  then `web-service restart --open`, and later `web-service open`; autostart
  stays opt-in. Every installer job stages one complete payload and builds both
  its native installer and a full-payload generic zip (I-258): Windows
  `impresario-windows-x64.zip` + `install.cmd`
  (`packaging/windows/install-from-archive.cmd`), macOS/Linux zips +
  `install.sh` (`packaging/unix/install-from-archive.sh`), all carrying the OS
  CLI + connector, three Android APKs + hook AAR, tvOS/iOS Apple products,
  webOS/Tizen stubs, fixtures and SDKs and running `impresario install --from
  <archive-root>`. Host build jobs upload raw binaries (`impresario-windows-x64`,
  `impresario-macos-universal-bin`, `impresario-linux-x64-bin`); the release
  bundle and `SHA256SUMS.txt` include `.exe`/`.pkg`/`.deb` and all three
  full-payload zips. PR CI no longer runs the Windows release-build artifact
  job: a `platform-check` matrix on `windows-latest` and `macos-15` runs
  `cargo check --locked -p impresario-master -p impresario-connector` for
  platform-cfg compile coverage, and `workflow_dispatch` with
  `build_windows_artifact=true` runs a manual `windows-artifact` job for
  temporary debugging/device-validation artifacts (`impresario-windows-x64`).
  PR CI run `51791867325` at `9d49cf2` passed all jobs and `all checks`
  (platform check Windows 2m50s, macOS 2m59s; manual Windows artifact skipped),
  and `6be357e` passed run `51790465502` (all jobs, including the prior 10m22s
  Windows release build). PR #142 merged into `master` as `af09d93` on
  2026-12-25 after PR CI run `51798079195` at `7475e7f` passed all jobs and
  `all checks`; master CI `51798773710` at `af09d93` and Android/source artifacts
  passed. PR #143 (`3356119`, merged as `d9d7bc9`) added the installer
  `needs`/artifact dependency flow and fixed CodeQL alerts #43-#46; PR CI run
  `51801598258` passed all checks, master CI run `51805133624` at `d9d7bc9`
  passed all jobs and `all checks` on attempt 9 after macOS runner-capacity
  retries, and master CodeQL run `51805133581` passed all three languages with
  alerts #42-#46 `fixed` (zero open CodeQL alerts). Local hints only (Windows)
  and CI is the gate; `tests/web_cli.rs` and `tests/web_service_cli.rs` use
  constant panic/assertion messages with no response-body/status interpolation
  (CodeQL #42-#46; local `web_cli` 3/3, `web_service_cli` 3/3, `ci_workflow`
  2/2). PR #144 (`fix/build-warnings`, merged as `37fb439`) cleared the
  Cargo/vendor/Kotlin/Swift/Xcode build warnings, fixed installer docs staging
  (`README.md`/`INSTALL.txt` before `.exe`/`.pkg`/`.deb` plus script/test
  guards), closed SEC-R3, and added the temporary manual
  `publish-release.yml` publisher (removed in the docs follow-up; I-259/I-260).
  PR #144 CI run `51820023993` at `f3ff069` passed all checks, Dependency
  review `51820023976`/audit `51820024030` passed, and Apple Xcode
  `51820023984` passed both jobs; master CI `51821821279` at `37fb439` passed
  all jobs and `all checks` on attempt 3 (the `macos-15` platform check was
  canceled on attempts 1 and 2), master CodeQL `51821821244` passed all three
  languages and master Apple Xcode `51821821236` passed both jobs. An earlier
  release run `51806997205`
  at `d9d7bc9` was valid except `.pkg`/`.deb` payloads lacked docs, so its draft
  was deleted. Release run `51822994587` (attempt 2) at `37fb439` passed all
  jobs; `target/release-validation/51822994587-release.zip` (733,090,926
  bytes) passed `validate_release.py` with all checks green (14 files, 13
  checksums, 20-entry full-payload zips, `.deb` 23 / `.pkg` 22 entries
  including `README.md`/`INSTALL.txt`, Windows CLI/connector `--version` as a
  local hint) and the prerelease `master-20261225` was published
  from that bundle via publisher run `51826833034` (all 14 assets, 13
  GitHub asset SHA-256 digests matched `SHA256SUMS.txt`), with the previous
  `master-20261221` kept published.
  No clean-VM installer execution, Gatekeeper/desktop-menu, taskbar pinning or
  logon-autostart live validation is claimed (`T2-R4` deferred). Docs updated
  across `docs/CLI.md`, `docs/WEB.md`, `README.md`, `IMPRESARIO.md`,
  `docs/CONFIG.md`, `docs/THIRD_PARTY.md`, `docs/DEVICES.md`,
  `docs/SCHEDULING.md`, `docs/PROBES.md`, `docs/MCP.md`, `docs/STATUS.md` and
  `docs/DECISIONS.md` (I-255/I-256/I-257/I-258).
- **Live device revalidation and Apple profile renewal (2026-12-24, master CI
  `51412319009` at `af8f06f`, no local build):** devices network returned;
  iPhone `192.168.93.21` is unavailable (ping failed), while Apple TV, Tizen,
  LG webOS, Android TV and Android phone answered ping. With the downloaded CI
  Windows artifact (`impresario.exe` SHA256
  `3DF292F1BC3894873642AE322BCF14591541E8E17C3C4F580875BA029BFAAC39`,
  connector `0462C15669CAC1281EE4A47CEB1A02D469280F339AB0EB19A1C8E5F7C54A9DC4`)
  `account status --online` verified the session; `apple signing provision`
  reused both identities and renewed `default` tvOS profiles through
  `2026-12-31T12:04:50Z`-`:51Z` and `ios-523d45d` iOS profiles (with stub)
  through `2026-12-31T12:05:44Z`-`:47Z`; the iOS run needed
  `apple import-pair <pairing>/192.168.93.21.plist --save
  00008101-0016506A0CD0001E` first because the iPhone pairing was stored only
  under the IP key (the original IP record was kept). `device check` passed for
  `appletv`, `samsung-tv` (expected `IMP-SIGN-002`) and `lg-webos` (expected
  denied `/deviceInfo` warning). INS-R15 retries with this artifact reproduced
  Tizen `youtube` attach 503 SDB auth `10054` and webOS `browser` attach 503
  `expected exactly one page target, found 0`; recovery attaches and detaches
  returned 200. Evidence: `target/device-setup/live-20261224/evidence/`
  (ignored, `SUMMARY.md`). No iPhone validation was attempted or claimed.
- **Web console setup wizards (2026-12-24, PR #141, I-254):** added guided
  `#/onboarding`, `#/apple` and `#/tizen` screens plus additive GET read
  models `/api/account`, `/api/apple`, `/api/tizen` and `/api/onboarding`,
  exposing status and copyable terminal/environment-name handoffs without
  accepting or returning Apple/Tizen/webOS secrets. Curated actions added:
  `device_discover` (POST-only, timeout 1-60 s, parsed JSON under
  `data.discovery`), `device_passphrase_clear`, `account_logout`,
  `tizen_profile_add` (name + two PKCS#12 paths only; passwords from the
  console process env or terminal keychain flow) and `tizen_profile_remove`;
  `device_add`/`device_edit` take an optional `port` only for
  `android`/`androidtv`. Real-console validation with the PR #141 CI Windows
  artifacts against the real workspace/home caught and fixed the lowercase
  `webos` platform mismatch (`c919a61`); the follow-up artifact at `c919a61`
  (CI run `51582217431` attempt 4 passed all jobs; `impresario.exe` SHA256
  `1DA59764F3252CFC911C82A2DE436852BCFF2B8B099497025FB25870F03039C3`,
  connector `C909CEC2F82C0D688FF3A1B3473FC6EA35AE0B93BA0B8E6D9953A629E504F5CE`)
  verified `/api/account` (logged in), `/api/apple` (renewed
  `default`/`ios-523d45d` sets valid to `2026-12-31`), `/api/tizen` (0
  profiles, default `samsung`), `/api/onboarding` (`lg-webos`
  `webos_passphrase: {"saved":true}`, value absent), POST `device_discover`
  (3 USB/0 mDNS/0 errors) and `device_check` (`appletv`, `samsung-tv`,
  `lg-webos`, exit 0), and the real Setup/Apple/Tizen screens in Playwright
  (5/5 checks, zero dialogs/prompts/confirms/errors). Evidence:
  `target/device-setup/live-20261224/evidence/` (ignored). Docs updated in
  `docs/WEB.md`, `docs/SIGNING.md`, `docs/DEVICES.md`, `docs/DECISIONS.md`
  (I-254) and `docs/STATUS.md`. No iPhone or INS-R15 cross-app acceptance
  claimed.
- **Inspector workspace refresh (2026-12-23, PR #140, I-253, mock UI only):**
  refreshed the embedded SPA visual system (wider responsive rail/inspector
  columns, tightened dark/light tokens, cards/typography/spacing) and added a
  four-step scene composer progress list (`Element`, `Row`, `Column`,
  `Review`, `#composer-progress` with `aria-current="step"` and complete
  states from `renderComposerProgress()`), a grouped review section and a
  default-open scene table; all shell IDs, ARIA contracts, dialog-free
  preview -> commit -> verify -> undo flow and TypeScript/Preact/Vite stack
  are preserved. Local Windows mock-API hints: SPA `npm run check`/`build`,
  `node --check`, inspector-ui `npm run check` (111 refs / 124 ids, asset
  contract PASS), `npm test` 18 passed / 2 Linux-only visual skipped. All 14
  Linux visual baselines regenerated by manual CI run `51409097069` at
  `a8d102e` (`inspector UI` job success) and committed from the artifact.
  No device acceptance claimed; PR #140 CI is the remaining gate.
- **iOS Flutter Layer B acceptance closes `INS-R1` (2026-12-23, temporary CI
  QA harness, no product-code change, I-252):** iPhone `192.168.93.21` (UDID
  `00008101-0016506A0CD0001E`, iOS 27.3.1 `24C101`), CI `591b500` Windows
  artifact (`impresario.exe` SHA256 `7D125E33...EA2`, connector `2D87A01D...9BC8`),
  signing `ios-523d45d`, `ios-858c86e` products; disposable Flutter 3.47.5
  QA harness built by temporary CI run `51325249088` on
  `wip/flutter-ios-layerb-handoff` (loopback bridge `127.0.0.1:7312` + LAN
  relay `7313`, later removed). One-pass signing of nested Flutter frameworks
  had an invalid outer seal (`0xe8008017`); the existing two-pass signing path
  produced an installable bundle. Inspector HTTP (port 7333,
  `IMPRESARIO_FLUTTER_BRIDGE=192.168.93.21:7313`): Layer B attached
  (`bridge_endpoint` set, 11 nodes rev 1, session `babc756a...`),
  `testid=counter.increment`/`counter.value` unique/visible/stable, tap-by-ref
  `e6` `Count: 0` -> `Count: 1`, `visual.open` reached the `ExcludeSemantics`
  page, `/api/visual/region` returned `region=0.2436,0.4028,0.5128,0.2607`
  (`fragile: true`, `tree_available: true`, 4 overlaps), `/api/screenshot`
  1170x2532 PNG (388,766 bytes), detach 200; fresh Layer B attach (session
  `8277b989...`), app terminate -> Layer A, same-process Layer B reattach
  (session `e0e91d6c...`), final detach 200. Recorded limitations: reattach or
  fresh attach over the still-running packaged QA app stalled package
  installation (first `/api/attach` aborted at 120 s, status stayed detached);
  recovered with `app uninstall` + fresh `app install` and terminating the app
  first. `T3-R3`/`T3-R5`/`T3-R6` remain deferred (no permission reset/on-phone
  tap, no FairPlay material, no streaming credentials); no local-network prompt
  appeared because `com.impresario.stub` permission was already granted.
  Harness uninstalled, inspector stopped, port 7333 closed, `device check`
  passed. Evidence: `target/device-setup/live-20261223/evidence/ios-layerb/`
  (ignored, `SUMMARY.md`).
- **iOS inspector keyboard fix validated (2026-12-23, iOS 27.3.1, production
  STC TV, no stub, PR #138 `858c86e`):** iPhone `192.168.93.21` (UDID
  `00008101-0016506A0CD0001E`); CI run `51282696528` at `858c86e` Windows
  artifact (`impresario.exe` SHA256
  `7D125E33D7B5ECF446123C54850A589274B6075D20720EECFCF99DBF32BC3EA2`,
  connector `2D87A01DF2EA7C815E280B47CADEFBCB0BEC2442AAF7C688F91BBBDCAE109BC8`),
  signing `ios-523d45d` and Apple Xcode `51282696588` products imported as
  `ios-858c86e`; no local build. `device check iphone --plain` passed.
  Device-first inspector (`--device iphone`, no `--app`, port 7333) attached on
  attempt 2 (attempt 1 transient snapshot timeout/gRPC unavailable) to session
  `bddbe4bc-b76f-4987-87dc-20e9bb6c9f3a` on the production STC TV login screen;
  driven only through inspector HTTP API with synthetic `x`/`y`/`z` markers.
  A-I probes passed: unfocused no-ref and wrapper-ref `type` returned honest
  422 `NOT_INTERACTABLE` (1.58 s/0.67 s); field-ref tap 200 (keyboard visible);
  focused field-ref `type` 200 (2.47 s, `x`) and no-ref `type` 200 (1.60 s,
  `xy`); `keyboard` hide 200 in 10.84 s (keyboard hidden, value preserved,
  43 nodes, stayed hidden); idempotent hide 200 in 0.76 s; unfocused field-ref
  `type` 200 in 3.85 s (synthetic marker length 3, inserted at midpoint-tap
  caret); wrapper ref while focused 422 in 0.65 s preserving value. Snapshots
  transiently omitted the keyboard ~1.1 s after `type` before it settled
  visible (probe uses polling; no hang; fixed-sleep partial runs kept under
  ignored attempt subdirs). Field cleared, keyboard hidden, detach HTTP 200
  (`attached:false`), inspector stopped, port 7333 closed, no `impresario`
  processes. No credentials in env, so production login restoration was not
  attempted/claimed; device left on empty production STC TV login. Closes
  `INS-R16`/`INS-R17` (I-251). Evidence:
  `target/device-setup/live-20261223/evidence/ios-keyboard-fix-final/`
  (ignored, `SUMMARY.md`).
- **STC TV login input + keyboard dismissal check (2026-12-22/23, iOS
  27.3.1, production, no stub):** driven only through the inspector HTTP API
  on the iPhone (`192.168.93.21`), with CI `521ac48` Windows artifact (SHA256
  `F907357279BFE464DFB8447F7BEE612DAACA5CD76FDAE540B2761A5FD5F97F9C`),
  signing `ios-523d45d` and products `ios-060d1d9`. `type` on the login
  `text_box` `e31` (empty identifier/label/title; parent
  `jawwy.loginSignUp.usernameTextField`) returned 422 `ELEMENT_NOT_FOUND`;
  no-ref `type` returned 422 `NOT_INTERACTABLE` (`no inspector node is
  focused`); wrapper ref `e29` returned 503 `input action timed out` once;
  value unchanged (`INS-R16`). Inspector coordinate taps on the visible
  on-screen keyboard entered Landline/Baity 5G `114449876` and Mobile/Email
  `qa.test@example.com`; snapshots matched both values exactly.
  `POST /api/input {"kind":"keyboard"}` returned 422 `NOT_INTERACTABLE` in both
  modes (keyboard stayed; `INS-R17`), while tapping the keyboard `Done` key
  centre `(339.7,756.0)` returned 200, dismissed the keyboard (nodes 105 ->
  43) and preserved the value. Field cleared, keyboard dismissed, final screen
  empty Mobile/Email login, Login never tapped, clean detach, inspector
  stopped, port 7333 closed, no `impresario` processes. The idle phone went
  offline mid-run and was woken by the user; after detach, `/api/attach`
  created a new session (`89446afb...`) and the email test was repeated
  cleanly. An early AutoFill bar mis-tap was cleared; its stored suggestion
  was not used or recorded and affected intermediate captures were removed.
  Fixed and closed by the 2026-12-23 keyboard fix bullet above. Evidence:
  `target/device-setup/live-20261222b/evidence/ios-login/`
  (`SUMMARY.md`).
- **iPhone iOS 27.3.1 update and Netflix re-attach validation (2026-12-22):**
  the iPhone (UDID `00008101-0016506A0CD0001E`, iPhone13,2) was updated to iOS
  27.3.1 (`24C101`). The missing `24C101` DDI assets were imported from the
  existing generic `27B52` assets (`impresario apple ddi import ... --build
  24C101 --plain`; `apple ddi list` showed `24C101: complete`, `apple doctor`
  ready) and `device check` passed. No local build: master CI `51012453681` at
  `521ac48` Windows artifact (same SHA256 as the iOS 18.7.8 bullet below),
  signing `ios-523d45d` (profiles through `2026-12-28T12:46:25Z`-`:28Z`) and
  PR #134's `ios-060d1d9` products.
  `app check` reported production `stc tv` (`net.gadm.tv`) and newly installed
  `netflix` (`com.netflix.Netflix`). Device-first (`inspector --device iphone`,
  no `--app`; two transient prepare failures `XCUITest run: unexpected response
  from device` retried ok): initial foreground Settings 164 nodes rev 1,
  notifications designed HTTP 503 `UNSUPPORTED_ACTION`; Home key -> SpringBoard
  Home 323 nodes rev 3 (`testid=stc tv` unique/visible/stable `e220`; Home also
  shows `STC TV BETA`), tapped production `stc tv` -> profile picker -> `Test`
  -> production Home 108 nodes rev 58 (`testid=jawwy.homeheader.logo`
  unique/visible/stable `e26`); `/api/app launch netflix` -> real Netflix
  welcome/Sign In screen 43 nodes rev 62 (`testid=signInButtonLabelText`
  unique/visible/stable `e40`; no sign-in attempted); in-session
  activate/background/terminate/launch across production `stc tv`, Netflix and
  Home all HTTP 200; later Settings 155 nodes rev 228, notifications 503, Home
  key, STC TV profile picker/kids-exit/Search+type `test` returning real
  results (148 nodes rev 272), Home 245 nodes rev 281, live Playwright
  browser-shell 10/10 (24 rows, `testid=jawwy.homeheader.logo`, zero
  dialogs/page/console/HTTP errors), clean detach. Reattach via `/api/attach`
  while attached: `{"device":"iphone","app":"stc-tv"}` -> new session
  `0f186353...` (app `stc-tv`, production profile picker 39 nodes rev 203, PNG
  5,806,500 bytes); `{"device":"iphone","app":"netflix"}` -> new session
  `466ab92d...` (app `netflix`, 43 nodes rev 208, real welcome screen,
  `testid=signInButtonLabelText` unique/visible/stable `e40`, PNG 3,736,385
  bytes); back to `stc-tv` -> new session `1eb9b5ab...` (25 nodes rev 215, PNG
  5,798,310 bytes); detach + `{"device":"iphone"}` -> new device-first session
  `df4620ac...` (`app=null`, 25 nodes rev 217); post-reattach launch netflix ->
  43 nodes rev 222, activate `stc-tv` -> 27 nodes rev 226, background -> Home
  323 nodes rev 227 (`testid=stc tv` unique/visible/stable), all 200. Fresh
  app-based CLI starts (same artifact/workspace/signing/products): `--app
  netflix` attached first attempt (session `b2fa5c38...`, 43 nodes rev 842,
  verify `testid=signInButtonLabelText`, PNG 3,738,611 bytes) and `--app stc-tv`
  attached first attempt (session `a7ffed87...`, 49 nodes rev 9, production
  profile picker, verify
  `testid=jawwy.ProfileSelectionViewController.collectionViewProfile`, PNG
  2,979,160 bytes), both detached cleanly; inspector processes stopped, port
  7333 closed, no `impresario` processes. Limitations: Netflix is installed and
  shows its real welcome/Sign In screen, but no credentials were available, so
  authenticated Netflix browsing/streaming is not claimed; notifications remain
  the designed 503. iOS 27.3.1 input observations: profile cell-ref tap timed
  out while text/coordinate tap worked; no-ref `type` returned 422
  `NOT_INTERACTABLE` while `type` with the textbox ref worked; a coordinate
  Home-tab tap with the keyboard up opened the iOS "Improve Siri & Dictation"
  sheet, dismissed via `Not Now`, then `Close` hid the keyboard and Home
  returned. Evidence: `target/device-setup/live-20261222b/evidence/ios-osupdate/`
  (ignored, `SUMMARY.md`).
- **iPhone 192.168.93.21 validation and snapshot-failure resilience
  (2026-12-22, iOS 18.7.8):** the iPhone (UDID `00008101-0016506A0CD0001E`,
  iPhone13,2, iOS 18.7.8 `22H352`) was re-paired over USB at `192.168.93.21`
  (the old `.14` address stayed unreachable) and validated with master CI
  `51012453681` at `521ac48` Windows artifact (`impresario.exe` SHA256
  `F907357279BFE464DFB8447F7BEE612DAACA5CD76FDAE540B2761A5FD5F97F9C`,
  connector `2FB861DCBD07E8C59819BBF7A769121FD7FFE6831BDAD55B0D63046ED3B019B1`),
  signing `ios-523d45d` (profiles valid through `2026-12-28T12:46:25Z`-`:28Z`)
  and Apple Xcode `aa5eb77` products imported as `ios-aa5eb77`; no local
  build. Production `stc tv` (`net.gadm.tv`, not `STC TV BETA`, no stub) was
  used for every acceptance path; at that time `netflix` (`com.netflix.Netflix`)
  was not installed (`app check` failed; no Home icon), so Netflix testing was
  blocked/not claimed (later the same day the phone was updated to iOS 27.3.1
  and Netflix installed; see the top bullet). App-based (`--app stc-tv`): attach/profile `Test` ->
  Home 174 nodes with `testid=jawwy.homeheader.logo` unique/visible/stable,
  Search tab + typed `test` returned real STC TV results (123 nodes),
  keyboard hide returned honest 422 `NOT_INTERACTABLE` on the search screen,
  Settings opened (160 nodes rev 14), notifications returned the designed 503
  `UNSUPPORTED_ACTION`, content detail opened (trailer + rent button, no
  purchase), Live TV EPG/player overlay showed `jawwy.PlayPauseButton.pauseButton`
  / `jawwy.LiveTvView.liveButton | White` / `jawwy.PlayerOverlay.timeSlider`
  (protected surface black in screenshots; no decoded/pause claim), live
  Playwright browser-shell 10/10 (24 rows, zero errors), clean detach.
  Device-first (`--device iphone`, no `--app`): attached STC TV foreground
  (49 nodes rev 1), background -> SpringBoard Home (245 nodes rev 7,
  screenshot 2,585,404 bytes; `testid=Weather`/`testid=stc tv`
  unique/visible/stable), tapped production `stc tv` icon to follow foreground
  (52 nodes rev 12), live browser-shell 10/10 on STC TV (Home 9/10 only due
  to the helper selecting a filtered row with no locator suggestions; zero
  errors), Settings 160 nodes rev 8, notifications designed 503, app ops
  background/activate/terminate/activate all 200, fresh device-first attach
  while already at Home landed at Home 245 nodes rev 1 and detached cleanly.
  Transient first device-first prepare `unexpected response from device` /
  `_XCT_initializationForUITestingDidFailWithError:` passed on retry; an
  earlier app-based probe session (before switching to production apps, not
  an acceptance claim) killed `testServe` with `Current context must not be
  nil` from `XCUIDriver.capture` -> `app.snapshot()` -> `resolveOrRaiseTestFailure`
  -> `+[XCTContext currentContext]`. PR #134 (`fix/apple-snapshot-exception`,
  PR CI `51037576175` and Apple Xcode `51037576168` passed, merged `c402dae`)
  wraps the bulk snapshot in `IMPXCUShim.snapshot(_:error:)` (`@try/@catch`
  around `snapshotWithError:`) and uses it from `XCUIDriver.capture` so a
  transient snapshot failure raises a normal `AgentError` instead of killing
  the agent; the iPhone regression check with the PR's `ios-060d1d9` products
  attached device-first to STC TV (212 nodes rev 1), `background` left live
  video in PiP over Home (217 nodes rev 2), `terminate` revealed Home
  (245 nodes rev 3, `testid=stc tv` unique/visible/stable `e194`) and detached
  cleanly (no snapshot failure forced). This closes the iOS/SpringBoard part
  of `RD-7`/`INS-R15` (`RD-7` done; at that point `INS-R15` remained partial
  only for Tizen real cross-app re-attach and webOS real second-app content
  switch; both gaps later closed 2026-12-27).
  Evidence: `target/device-setup/live-20261222/evidence/ios-521ac48/`
  (ignored, `SUMMARY.md`).
- **CI test-order fix and device retry (2026-12-22, PR #132 merged `75d450a`):**
  PR #131 merged as `aa5eb77` (PR CI `50805921567` and Apple Xcode
  `50805921618` passed), but master CI `50809330519` failed in `cargo test`:
  `anisette::remote_v3::tests::stored_identity_is_required_and_round_trips`
  built a `reqwest` client before any test installed the rustls provider
  (`rustls-no-provider`, I-246). PR #132 calls `crate::init_tls()` in
  `RemoteV3AnisetteProvider::build_reqwest_client`; PR CI `51006245199` and
  master CI `51007481047` passed (CodeQL `51007481126` passed). With that
  master CI Windows artifact (`target/device-setup/windows-75d450a`,
  `impresario.exe` SHA256
  `E0C1DC89C8BCEDE93A3691439010C3681A301347C97BBC77C8E2D27FD31390CF`,
  connector `056352E3E6CE2899E606CCC003230467D88D7193F81B337589C29003004284A4`)
  the 2026-12-22 retries reproduced the remaining gaps: Tizen
  `device check` passed but `youtube` re-attach failed (SDB `early eof`/10054
  and `device closed 'shell:0 debug 9Ur5IzDKqV.TizenYouTube' before OKAY`;
  `stc-tv` retry also 503 `os error 10054`); LG webOS `device check` passed,
  `stub` attached 28 nodes rev 1, `/api/app browser` 409
  `APP_SWITCH_REQUIRES_ATTACH`, `/api/attach browser` 503 `expected exactly
  one page target, found 0`, `stub-alt`/`stub` re-attach 200 (rev 2/3), detach
  200; iPhone `192.168.93.14` was still unreachable (ICMP and TCP 49152).
  (Later the same day the iPhone was re-paired at `192.168.93.21` and
  validated; see the bullet above.) Evidence:
  `target/device-setup/live-20261222/evidence/SUMMARY.md` (ignored).
- **Apple session/profile renewal and Apple TV browser-shell (2026-12-21):**
  with the PR #130 CI Windows artifact (`target/device-setup/windows-pr130/impresario.exe`
  SHA256 `D690CB441698C9D12C5E22C654274DCEFC5DB73DFBE14B16270155BF3A6F1583`)
  and GSA reachable, `account login --force` succeeded (SMS refused, trusted-device
  2FA accepted; exit 0) and `account status --online` verified the session
  (developer token expires `2027-12-21T12:44:43Z`). Profile renewal exited 0
  reusing both identities: `default` tvOS profiles for Apple TV UDID
  `1145997adadd761e5d0f48a33f8666e24c4d9491` expire
  `2026-12-28T12:45:43Z`-`:45Z`; `ios-523d45d` iOS profiles (with stub) for
  iPhone UDID `00008101-0016506A0CD0001E` expire
  `2026-12-28T12:46:25Z`-`:28Z`. Apple TV `appletv` (`192.168.93.19`,
  AppleTV6,2, tvOS 26.6.1 `23L781`) passed `device check`; a fresh inspector
  attached device-first (29 nodes rev 1, layer `a`, 1920x1080 PNG 2,871,357
  bytes) and the live Playwright browser-shell pass went 10/10 (24 rows,
  `testid=ic_logo` unique/visible/stable, no dialogs/errors), then detached
  cleanly. iPhone `192.168.93.14` remained unreachable on 2026-12-21 and
  initially on 2026-12-22 (ICMP host unreachable, TCP 49152 closed) at that
  address, but was later re-paired at `192.168.93.21` and validated on
  2026-12-22 (see the bullet above). Evidence:
  `target/device-setup/live-20261221b/evidence/apple-renewal-20261221/`
  (ignored, `SUMMARY.md`). Free-team profiles were renewed again on 2026-12-24
  through `2026-12-31T12:04Z`-`12:05Z` (see top).
- **Apple GrandSlam client-info fix and docs refresh (2026-12-21, PR #130
  merged `bb3ad63`):** `normalize_apple_client_info` rewrites Apple's
  `<macOS;...>` token to `<Mac OS X;...>` in `X-Mme-Client-Info` (remote v3
  anisette client info and `GrandSlam::base_headers`; `URL_BAG_CLIENT_INFO`
  updated). PR CI run `50795379823` passed all jobs. The downloaded CI Windows
  artifact (`target/device-setup/windows-pr130/impresario.exe`, SHA256 above)
  contains `<Mac OS X;27.0;26A5378j>` (3 occurrences, 0 old constant). Its
  first live login attempt failed after ~24 s at `grandslam.rs:163` (`Failed to
  send initial login request`; reqwest/hyper `UnexpectedEof`: peer closed
  connection without sending TLS `close_notify`); scoped probes failed the same
  way while Python probes saw intermittent HTTP 200/`RemoteDisconnected`,
  indicating intermittent GSA edge connectivity from this host rather than
  header spelling. A later interactive login with the same artifact succeeded
  (see the renewal bullet above). Evidence of the earlier failed attempt:
  `target/device-setup/live-20261221b/evidence/apple-login-pr130/` (ignored).
  Documentation refresh: rewrote `README.md`; updated `IMPRESARIO.md`,
  `REMAINING-TASKS.md`, `docs/STATUS.md` (top summary and archived historical
  labels), `docs/CLI.md`, `docs/DEVICES.md`, `docs/THIRD_PARTY.md`,
  `INSPECTOR.md` current state, `.github/SECURITY.md`,
  `.github/pull_request_template.md`, `editors/vscode/README.md` (Node 24+) and
  the `UPSTREAM-README.md` link/note; completed rows and stale logs were moved
  to compact records/pointers without dropping referenced IDs. Verified with a
  relative-link check and `git diff --check`; CI is the gate.
- **Apple session identity fix (2026-12-21, PR #128 merged `42cf08e`,
  I-250):** `TokenRecord::expires_at_unix` decodes Apple's millisecond
  `expiry` values (the stored `1828692517768` now reports
  `2027-12-13T10:08:37Z` instead of year 59918), and stored Apple sessions
  are pinned to a SHA-256 fingerprint of the anisette device identity.
  Reopening a session (`load_session`/`verify`) now loads and validates the
  stored identity instead of provisioning a replacement: a server `-45061`
  response or missing/unprovisioned state returns a clear error, mismatch is
  rejected, legacy sessions bind once, and only explicit `account login`
  may provision a new identity. PR CI `50790332810` passed all jobs plus the
  aggregate, Dependency review and Rust advisories. Validation with that
  run's CI Windows artifact (`impresario.exe` SHA256 `06425482...AB9F5A`):
  offline `account status --json` reported `expires_at_unix: 1828692517`;
  `account status --online` returned Apple developer error 1100 without
  resetting anisette or logging "Resetting anisette state", `anisette.bin`
  stayed unchanged, and a second online run left both files unchanged.
  That 1100 session was later renewed by the successful interactive login
  above. Evidence:
  `target/device-setup/live-20261221b/evidence/apple-fix-pr128/` (ignored).
- **Live device validation (2026-12-21):** CI artifacts only, no local build.
  Master CI run `50778653823` at `ba4f5c7` supplied the Windows pair
  (`impresario.exe` SHA256 `5A60D4E5...8510EB1`, `impresario-connector.exe`
  SHA256 `D5BFEF2E...05A9A9`) and the same-run Android APKs (supplied
  explicitly); earlier same-day CI `50659615895` at `d46b3c0` supplied the
  TV browser-shell pass. Android phone `android-phone` (`192.168.93.76`,
  SM-A515F/a51nsxx, Android 13, wireless-debugging endpoint
  `192.168.93.76:34453`, pairing code not stored): `device check --refresh`
  with the CI APKs, device-first attach (64 nodes, `bridge_endpoint:
  127.0.0.1:61939`), Home launcher (29 nodes rev 4),
  `role=button[name="Gallery"]` unique/visible/stable, `stub` launch (18 nodes
  rev 5) with `testid=stub_title` verified and 96,570-byte PNG, live Playwright
  browser-shell 10/10 (18 rows), notifications (158-node view), Settings
  directly after fresh re-attach (22 nodes), `stub` launch/activate and clean
  detach. Android TV `androidtv` (`192.168.93.22`, STC TV
  `com.intigral.jawwytv`): 41 nodes rev 2, `bridge_endpoint:127.0.0.1:57106`,
  868,462-byte PNG, `testid=jb_explore` unique/visible/stable, input,
  notifications (53 nodes), Settings (50 nodes), `activate` both ways and
  10/10 live browser-shell. Tizen `samsung-tv` (`192.168.93.17`, STC TV
  `aMu5lvXNXE.JawwyTV`): 99 nodes rev 5, 1920x1080 PNG 1,978,680 bytes,
  `role=heading[name="My profile"]` unique/visible/stable, 10/10 live
  browser-shell (intermittent CDP degradation recovered by restart); real
  cross-app YouTube re-attach still fails at `device closed 'shell:0 debug
  9Ur5IzDKqV.TizenYouTube' before OKAY` (503 SDB), while alias `stub-alt`
  bound to the same TV id re-attached 200 after a 503 SDB `early eof` retry
  (15 nodes rev 25). LG webOS `lg-webos` (`192.168.93.35`, OpenSSH 6.1): with
  PR #126 CI artifact `device check` passed over SSH (host key TOFU;
  `deviceInfo` luna query still warns denied), `stub` installed, inspector
  attached 28 nodes rev 1 settled/layer `a`/1920x1080/114,827-byte PNG,
  `role=heading[name="Impresario remote stub"]` unique/visible/stable, live
  Playwright browser-shell 10/10 (24 rows), `/api/app stub-alt` 409 then
  `/api/attach stub-alt` and back to `stub` both 200 (rev 2/3); real second
  app `browser` returned 503 `expected exactly one page target, found 0`,
  `stub` recovered rev 4 and detached. Apple TV `appletv` (`192.168.93.19`)
  was blocked by expired profiles/session during that pass; the renewal later
  the same day renewed the session and profiles, then passed `device check`,
  device-first inspector attach and a 10/10 live browser-shell pass (see the
  renewal bullet above). iPhone `192.168.93.14` was unreachable at that
  point; the iPhone was later re-paired at `192.168.93.21` and validated on
  2026-12-22 (see the top bullet). Evidence:
  `target/device-setup/live-20261221b/evidence/`
  and `target/device-setup/live-20261221/evidence/` (ignored), including
  `SUMMARY.md`; details in `INSPECTOR.md` §8.1 and `docs/STATUS.md`. RD-7 is
  done and at that point INS-R15 remained partial only for Tizen real cross-app
  re-attach and webOS real second-app content switch (both later closed
  2026-12-27).
- **Legacy LG webOS SSH fallback (2026-12-21, PR #126 merged `0047253`,
  I-249):** the LG TV's OpenSSH 6.1 server offers only NISTP ECDH
  (`ecdh-sha2-nistp256/384/521`) and AES-CTR besides weak SHA-1 DH groups;
  `russh` advertised only curve25519, so the first `device check` failed `No
  common Kex algorithm`. `Cargo.toml` enables russh `kex-ecdh` and
  `cipher-aes-ctr`; `crates/impresario-clients/src/webos.rs` sets an explicit
  KEX list (curve25519 first, NISTP256/384/521 fallbacks; no SHA-1 DH or CBC
  added), pinned by a unit test; `Cargo.lock` adds `p521 0.14.1`. PR CI
  `50784330237` passed all jobs plus the aggregate, Dependency review
  `50784329457` and Rust advisories `50784329713`; merged as `0047253`. No
  local build was used; validation used that run's CI Windows artifact and is
  recorded above and in the ignored evidence.
- **p256 0.14 migration (2026-12-20, PR #103):** `p256` moved from 0.13.2 to
  0.14.0, which uses the signature 3 / pkcs8 0.11 / spki 0.8 traits while
  `rsa` 0.9 and `p384` 0.13 still used the 2.x / 0.10 / 0.7 family (p384
  followed to 0.14 in #108 below).
  `crates/impresario-clients/src/tizen_sign.rs` now imports the p256
  pkcs8/spki and signature hazmat traits under aliases (`P256DecodePrivateKey`,
  `P256DecodePublicKey`, `P256EncodePublicKey`, `P256PrehashSigner`,
  `P256PrehashVerifier`) and calls them explicitly for P-256 key parsing, SPKI
  encoding, `sign_prehash` and verification; the output stays raw `r||s`.
  `crates/impresario-apple-auth/src/dev/app_store_connect.rs` test key
  generation uses a fixed `SecretKey::from_slice(&[7u8; 32])` instead of
  `rand::rngs::OsRng` because the rand_core versions differ. The `Cargo.toml`
  comment now explains both trait families. PR CI `50612742942` passed all
  jobs plus the aggregate, dependency review `50612742902` and Rust advisories
  `50612742971` passed; merged as `9ee0bd6`. Local scoped
  `cargo check -p impresario-clients -p impresario-apple-auth --tests --jobs 1`
  was a hint only; no device was involved.
- **SEC-R4 p256/p384 0.14 migration (2026-12-20, PR #108, merged `ecaf1fa`):**
  workspace `p384` moved 0.13.1 -> 0.14.0 and vendored `apple-codesign` `p256`
  0.13.2 -> 0.14.0 (I-245), replacing the generic elliptic-curve 0.13
  `InMemoryEcdsaKey` wrapper with a concrete `p256::SecretKey` adapter that
  keeps PKCS#8 round-trips through `x509-certificate` 0.24. `tizen_sign.rs`
  imports p384's signature 3 / pkcs8 0.11 traits under aliases like p256 while
  RSA stays on rsa 0.9. `Cargo.lock` drops 11 packages including crypto-bigint
  0.5.5, elliptic-curve 0.13.8, ecdsa 0.16.9, p256 0.13.2, p384 0.13.1 and
  sec1 0.7.3; `.cargo/audit.toml` removes RUSTSEC-2026-0387 (3 -> 2 accepted
  advisories). The new `apple_codesign_ecdsa_p256_key_roundtrip` test in
  `crates/impresario-apple-device/src/sign.rs` pins the PKCS#8, public-key and
  `InMemorySigningKeyPair` roundtrip in CI. PR CI `50655284023` passed all
  jobs plus the aggregate, Dependency review `50655283994` and Rust advisories
  `50655284178`; merged as `ecaf1fa`, with master CI `50656698644` and CodeQL
  `50656698672` passing. No device was involved; SEC-R4 now only
  tracks rsa 0.9.10.
- **Connector scroll auto-wait and fixture race fix (2026-12-21, PR #116):**
  web `scroll` with a container selector now polls for the element up to the
  command timeout instead of failing on the first probe, and connector fixture
  tests wait for real fixture elements instead of `body` so a freshly launched
  Chromium `about:blank` document cannot satisfy the wait. A delayed
  `#late-scroller` fixture case pins the wait. PR #116 CI run `50745273941`
  attempt 2 passed all jobs plus the aggregate (attempt 1's Android job failed
  only on transient Kotlin plugin resolution); no local cargo build/test and
  no device were involved. This addresses the connector fixture failures seen
  on master runs `50740012114` and `50743688190`.
- **Dependency updates (2026-12-21):**
  - **russh 0.66.2 (PR #111, merged `d46b3c0`):** workspace `russh` moved
    0.65.4 -> 0.66.2 keeping `default-features = false` with
    `features = ["ring", "rsa", "flate2"]`; no source changes were required.
    Includes the upstream certificate/agent lock security fixes. PR CI
    `50658210071`, Dependency review `50658210093` and Rust advisories
    `50658210113` passed; master CI `50659615895` and CodeQL `50659615877`
    passed. No device involved.
  - **test-electron 4.0.0 on Node 24 (PR #115, merged `59aa819`):**
    `@vscode/test-electron` moved 3.1.0 -> 4.0.0 in `editors/vscode` (declares
    `node >=24.5`) and the `editor` CI job moved `actions/setup-node` from 22
    to 24; supersedes #110, which passed on Node 22 with an `EBADENGINE`
    warning. PR CI `50659665244`, Dependency review `50659665236` and Rust
    advisories `50659665196` passed; master CI `50738434486` and CodeQL
    `50738434428` passed. No device involved.
  - **notify 9.0.1 / notify-debouncer-full 0.8.0 (PR #113, merged `ec6d393`):**
    the workspace `notify` dependency moved 8.2.0 -> 9.0.1 together with
    `notify-debouncer-full` 0.7.0 -> 0.8.0, superseding #112 whose 0.8.0 bump
    failed because direct `notify` 8.2 and debouncer's `notify` 9 exposed
    incompatible `Watcher` traits. `Cargo.lock` drops old `notify` 8.2.0 and
    `fsevent-sys` 4.1.0; no source changes were required. Local scoped
    `cargo check -p impresario-master --lib --tests --locked --jobs 1` passed;
    PR CI `50738476243`, Dependency review `50738476290` and Rust advisories
    `50738476312` passed; merged as `ec6d393`. Master CI `50740012114`
    attempt 1 failed only in `flutter_web_semantics_suite_raw_backend`
    (`missing tappable child under wrapper`, an existing connector fixture
    test outside the dependency-only change); attempt 2 passed, and CodeQL
    `50740012203` passed. No device involved.
  - **zip 9.10.0 (PR #118, merged `da28125`):** workspace `zip` moved
    9.9.0 -> 9.10.0 with the same `default-features = false` and
    `deflate-flate2` feature; `Cargo.lock` also moves `termina` and `zip` to
    `windows-sys` 0.101.0 (the direct `impresario-master` pin stays 0.61.2).
    PR CI `50752013094` passed all jobs plus the aggregate after updating the
    branch; Dependency review `50752013112` and Rust advisories
    `50752013079` passed; master CI `50753111549` and CodeQL `50753111465`
    passed. No device involved.
  - **quick-junit 0.9.0 (PR #119, merged `1f5b270`):** reporting moves
    `quick-junit` 0.8.0 -> 0.9.0, replacing chrono timestamps with jiff
    1.1.1 / rfc3339-jiff; `Cargo.lock` keeps jiff 0.2.38 for notify-rust and
    adds jiff 1.1.1. PR CI `50753454661` passed all jobs plus the aggregate
    after Dependabot rebased onto `da28125`; Dependency review
    `50753454632` and Rust advisories `50753454634` passed; master CI
    `50755150070` and CodeQL `50755150041` passed. No device involved.
  - **TypeScript 7.1.2 (PR #117, closed):** the bump cannot install:
    `typescript-eslint` 8.76.0 (latest; canary 8.76.1-alpha.23 is the same)
    peers `typescript >=4.8.4 <6.1.0`, so `npm ci` fails with ERESOLVE and
    the `editor` job fails. `.github/dependabot.yml` now ignores
    `typescript` semver-major updates for `editors/vscode` (I-247); the
    extension stays on 5.9.3 until a deliberate TypeScript 7 migration.
  - **mdns-sd 0.23.1 (PR #121, merged `0c16e61`):** workspace `mdns-sd`
    moved 0.21.6 -> 0.23.1; the 0.23.0 subtype-browsing change does not
    affect Impresario's primary-service `browse()` calls and no source
    changes were needed. PR CI `50759015548`, Dependency review
    `50759015329` and Rust advisories `50759015328` passed; master CI
    `50760807220` and CodeQL `50760807141` passed. No device involved.
  - **ureq 3.6.0 (PR #122, closed):** `ureq` 3 removes the 2.x
    `AgentBuilder`/`set`/`into_reader` API used by `impresario-clients` and
    `impresario-master` (CI `50759028491` failed `clippy`, `cargo test` and
    `windows (release build)`), and defaults rustls to `aws-lc-rs`, adding
    `aws-lc-sys`/`cmake` contrary to I-246. `.github/dependabot.yml` now
    ignores semver-major `ureq` updates (I-248); stay on `=2.12.1` until a
    deliberate migration.
- **rustls 0.23.49 stays on ring (2026-12-20, PR #109, merged `b6c7a25`,
  I-246, SEC-R3):** `rustls` moved
  0.23.46 -> 0.23.49 (only the `Cargo.lock` version/checksum), picking up the
  0.23.47 security fixes. `impresario-apple-auth::init_tls()` keeps installing
  the *ring* provider under `#[allow(deprecated)]` because rustls 0.23.48
  deprecates ring for aws-lc-rs and enabling aws-lc-rs would add a CMake/C
  native build to every Rust target; the crate's `Cargo.toml` records the same
  reason and the rustls ignore was removed from `.github/dependabot.yml`. No
  advisory count changes (`.cargo/audit.toml` stays at 2 entries). Local scoped
  `cargo check -p impresario-apple-auth` and `cargo clippy -p
  impresario-apple-auth --all-targets -- -D warnings` passed. PR CI
  `50656883946` passed all jobs plus the aggregate, Dependency review
  `50656883859` and Rust advisories `50656883888`; merged as `b6c7a25`, with
  master CI `50658011487` and CodeQL `50658011380` passing. No device
  involved; SEC-R3 now only tracks setup-swift v3.
- **SEC-R4 apple-codesign ruzstd removal (2026-12-20, PR #107, merged
  `708a7eb`):** vendored `apple-codesign` now builds `object` 0.36.7 with
  `default-features = false` and only `features = ["write"]`, dropping `ruzstd`
  0.7.3 and `twox-hash` from `Cargo.lock`; `.cargo/audit.toml` removes
  RUSTSEC-2026-0344 (4 -> 3 accepted advisories). Recorded as I-244 in
  `vendor/apple-codesign/PATCHES.md` and `docs/DECISIONS.md`. PR CI
  `50652821592` passed all jobs plus the aggregate, Dependency review
  `50652821661` and Rust advisories `50652821573`; master CI `50654169314` and
  CodeQL `50654169292` passed at `708a7eb`. No device was involved; SEC-R4
  remained open for rsa 0.9.10 and crypto-bigint 0.5.5 (crypto-bigint was
  removed later the same day in I-245).
- **Flutter bridge host UI hint (2026-12-19, PR #104):** `/api/status`
  (`status.bridge_endpoint`) and `/healthz` expose the resolved Flutter Layer B
  bridge endpoint (`host:port`) for an attachment when a bridge was configured
  or forwarded; absent means Layer A only. `FlutterLayerB::endpoint()` has a
  unit test, and the SPA shows the active layer and resolved endpoint in the
  device card and Session tab. The mock inspector has a `flutter` scenario and
  `tests/flutter-bridge.spec.mjs` covers Layer B and default Layer A rendering.
  Host/mock evidence only: SPA `npm run check`/`build`, inspector-ui
  `npm run check` (110 refs / 123 ids, asset contract PASS), `npm test`
  20 tests (18 passed locally on Windows, 2 Linux-only visual skipped) and
  `cargo fmt --all -- --check`; PR CI `50496181508` passed all jobs plus the
  aggregate and merged as `72ade0d` (master CI `50498073262` / CodeQL
  `50498073263` passed). No device was involved and no physical-device
  acceptance is claimed.
- **yaml-edit 0.3.6 CST migration (2026-12-19, SEC-R3):** `yaml-edit` is
  pinned to `=0.3.6` (I-243) and the deprecated `YamlValue` API is gone from
  the workspace. `settings::edit_set` builds list values with
  `SequenceBuilder`/`build_document` and passes the CST sequence to
  `try_set_path`; `resident::config::set_enabled` passes a `bool` scalar
  through `AsYaml`. The other lossless edit paths already used CST nodes and
  builders. The yaml-edit ignore was removed from `.github/dependabot.yml`;
  setup-swift remains open in SEC-R3 (rustls closed by I-246). Local scoped hint:
  `cargo test -p impresario-core --locked --jobs 1 --lib settings::` passed
  12/12. PR #97 merged as `129433c`: PR CI `50495031038` and master CI
  `50496159099` passed all jobs, and CodeQL `50496159048` passed. No device was
  involved.
- **VS Code minimum moved to 1.150 (2026-12-19, SEC-R3):** `engines.vscode`
  is now `^1.150.0` and `@types/vscode` is `1.150.0` (I-242), moving the API
  types and minimum together as SEC-R3 required; the dependabot ignore stays
  because they must keep moving together. `npm run check` and `npm audit`
  passed locally in `editors/vscode`; the editor CI job (WASM build, corpus,
  extension host, VSIX package) is the gate. setup-swift remains open in
  SEC-R3; rustls closed by I-246 and yaml-edit moved to 0.3.6 (I-243).
- **MCP keyboard-hide tool (2026-12-19):** added `inspector_hide_keyboard`
  (no arguments), which posts `POST /api/input {"kind":"keyboard"}` through an
  attached inspector; the MCP catalog is now 43 tools (21 workspace/run/resident
  + 22 `inspector_*`) and the gitignored local AI inspector-act toolset has 7
  tools. The MCP definitions count test pins 43 tools, and a new
  `tests/mcp_stdio.rs` fake-inspector test spawns the real binary to assert the
  tool is listed and sends exactly `{"kind":"keyboard"}`. Offline/API wiring
  only; no device was contacted and physical keyboard-hide acceptance stays
  deferred (AI-D5). CI is the compile/test gate.
- **Flutter web Layer A host-browser acceptance + wrapper tap fix
  (2026-12-18/19, PR #93):** Flutter web puts `Semantics(identifier:)` on a
  `pointer-events:none` `flt-semantics` wrapper around the tappable child, so
  tapping `testid=counter.increment` by node ref clicked the wrapper and did
  nothing. `clickElement` now hit-tests a pointer-events:none node's centre and
  clicks the descendant hit target when the point lands inside it;
  `fixtures/web/flutter-semantics.html` and
  `flutter_web_semantics_suite_raw_backend` pin it (CI cargo test log `ok`).
  PR CI `50350883068` at `c5646a4` passed all jobs plus the aggregate,
  dependency review `50350883178` and Rust advisories `50350883081`; merged as
  `ec332ae`. Host-browser acceptance with that run's CI Windows artifact
  against the real Flutter 3.47.5 example release web build served on loopback
  and host Chromium passed: attach on Layer A, `/api/app` live URL switch
  (`impresario_example`), home snapshot rev 3 / 15 nodes / `degraded: []`,
  unique+visible+stable `testid=counter.increment` and `testid=counter.value`,
  wrapper tap ref `e22` `Count: 0` -> `Count: 1` (rev 4), `visual.open` to the
  visual-fallback page (rev 5, 10 nodes, `ExcludeSemantics` text absent),
  `region=0.1445,0.2259,0.4817,0.4518` (fragile, tree available, 6 overlaps),
  1298x830 PNG screenshot (23,029 bytes), Back (rev 6) and detach. Evidence in
  the ignored `target/device-setup/flutter-web/evidence/pr93-50350883068-c5646a4/`.
  Host-browser evidence only, not physical-device acceptance; web Layer B does
  not apply (`dart:io` is unavailable). PR #93 merged as `ec332ae`; master CI
  `50490377599` and CodeQL `50490377565` passed.
- **Mock-UI Playwright specs merged (2026-12-18, PR #92):**
  `device-switching.spec.mjs` (platform-filtered apps, attach/detach, SDB
  attach `503` + retry, Tizen `APP_SWITCH_REQUIRES_ATTACH` re-attach with
  recovery, Android in-session app/system actions, Home), `input.spec.mjs`
  (D-pad/keyboard/remote/type/tap/scroll, freeze and read-only lease gating)
  and `locators.spec.mjs` (resolve/verify/clear, match highlights, invalid
  grammar, tree filter) were added with `mock-server.mjs`
  `switching`/`readonly` scenarios, POST handlers and expected-error counters.
  Local Windows evidence: `node --check`, `npm run check` (110 refs / 123 ids,
  asset contract PASS) and `npm test` 16 passed / 2 visual skipped. PR #92
  merged as `07a9174`: PR CI `50346299990` passed all jobs plus the aggregate
  (`inspector UI` 18 passed including Linux visual baselines), dependency
  review `50346300129`, Rust advisories `50346300255`; master CI `50348546280`
  and CodeQL `50348546030` passed. Mock-UI coverage only; no device acceptance,
  RD-7/INS-R15 device gaps stay open.
- **Inspector SPA stack migration (RD-6, 2026-12-17, PR #89):** the
  hand-written vanilla SPA moved to TypeScript + Preact + Vite (I-240,
  superseding I-223's no-build stack choice) under
  `crates/impresario-master/spa/`, with the static accessible shell in
  `index.html`, typed state/API logic in `src/main.ts`, shared types and the
  typed `byId` map in `src/types.ts`/`src/elements.ts`, and Preact components
  in `src/components.tsx` for the tree, palette, locator result/matches,
  details/composer suggestions, composer rows/columns and scene table. Vite
  writes flat committed assets (`app.js`, `app.css`, `favicon.svg`,
  `index.html`) to `src/inspector/assets/`; the bundle stays embedded,
  CSP-safe and free of external assets, with the fixed `/assets/app.js` /
  `/assets/app.css` URLs and unchanged dialog-free scene flow. The
  `inspector UI` CI job now runs `npm ci`, `npm run check` (strict `tsc
  --noEmit`), `npm run build` and rejects committed-asset drift before the
  static checks and Playwright suite; CodeQL ignores the generated bundle and
  `spa/node_modules/**` and analyzes the TS/TSX sources. Static checks accept
  esbuild's double-quoted literals and still report 110 `byId` refs / 123 ids
  with the asset-contract semantics intact. Local evidence (Windows, mock API
  only): `npm ci`, `npm run check`, `npm run build`, `node --check`,
  inspector-ui `npm run check` and `npm test` 7 passed / 2 visual skipped.
  PR #89 merged as `e15fbbb`: PR CI `50012264851` passed all jobs plus the
  aggregate (`inspector UI` 1m0s, running the SPA checks and all 9 Playwright
  tests including the Linux visual baselines), dependency review
  `50012264327`, Rust advisories `50012264523`; master CI `50013723380` and
  CodeQL `50013723456` passed. No device acceptance and no screen-reader pass.
- **Inspector Playwright suite (2026-12-16, PR #81 `c4e7cd1`):** the browser
  regression moved from the ignored `target/inspector-smoke/` harness into
  `crates/impresario-master/tests/inspector-ui` and runs in the new
  `inspector UI` CI job, which is part of the aggregate gate. Four base specs
  cover shell boot/tabs/session/scene-panel layout, `Ctrl+K` palette,
  `?`/`Escape` shortcuts, `/` search with `Shift+Esc` clear, and the full
  dialog-free scene flow (preview -> commit -> verify,
  fill/replace/rename/remove/undo, new scene, missing/ambiguous columns, zero
  `prompt()`/`confirm()`, one deliberate 409); the accessibility spec followed
  in #83. `npm run check` keeps `node --check`, the id cross-check (110/123
  now, 115 at that merge) and the asset-contract pins. The suite found and
  fixed two inert keyboard paths:
  `Escape` now closes the shortcuts dialog (restoring focus) and `Shift+Esc`
  clears the element search from the focused filter. PR CI `49735553750`
  passed all jobs plus the aggregate (new job 1m0s); dependency review
  `49735553748` and Rust advisories `49735553776` passed; master CI
  `49737172076` and CodeQL `49737172014` passed at `c4e7cd1`. Local evidence:
  clean `npm ci`, `npm run check`, `npm test` 4/4 at that merge (~4.4 s). No
  device run.
- **Inspector accessibility (RD-8, 2026-12-16, PR #83 `5f17a29`):**
  `tests/accessibility.spec.mjs` adds axe scans (WCAG 2.1 A/AA plus
  best-practice) in both themes for the four panels, the open scene table, the
  command palette and the shortcuts dialog, plus keyboard/focus/RTL checks that
  axe cannot observe. The audit fixed contrast failures in both themes (24
  nodes in the initial light scan, 15 in the initial dark scan; raised
  `--text-3`/`--accent-strong`, dark text on the primary
  hover), added a `sr-only` `h1`, tab/panel ids with
  `aria-controls`/`aria-labelledby`, labelled search inputs and a focusable
  raw-JSON region, a labelled row-actions header, a focusable tree with
  per-row `aria-selected`/`aria-level`/`aria-expanded` and Home/End, palette
  focus restore with `stopPropagation` (Escape no longer reaches Back), Tab
  traps in both overlays, and `unicode-bidi: plaintext` values. PR CI
  `49741469156` passed all jobs plus the aggregate (`inspector UI` 45 s),
  dependency review `49741469160` and Rust advisories `49741469103` passed;
  master CI `49743140340` and CodeQL `49743139785` passed at `5f17a29`. Local:
  `npm run check` (110 refs / 123 ids) and `npm test` 7/7 in ~13 s. Automated
  only: no NVDA/VoiceOver pass and no device acceptance.
- **Inspector visual baselines (RD-9, 2026-12-16, PR #85 `d0c9f92`):**
  `tests/visual.spec.mjs` adds 14 committed `-linux.png` baselines (Elements,
  Locators, Scenes and Session in light/dark, palette and shortcuts, and the
  narrow stacked layout with a separate inspector element capture). Baselines
  are generated on the CI `ubuntu-latest` runner with pinned Chromium because
  fonts/rasterization differ by platform; non-Linux runs skip unless
  `IMPRESARIO_VISUAL_LOCAL=1`. Captures disable animations/reduced motion,
  park the pointer, clear focus and compare with `maxDiffPixelRatio: 0.002`.
  Regeneration is the `workflow_dispatch` `update_visual_baselines` input; the
  artifact is committed and re-verified by a normal CI run. The captures found
  and fixed two narrow-layout defects: the sidebar shrank to 1px against the
  70vh stage/inspector siblings, and the appbar kept its 54px flex basis while
  wrapping over the workspace. The mock now reports `settled: true`. PR CI
  `49759247736` passed all jobs plus the aggregate (`inspector UI` 42 s),
  dependency review `49759247784` and Rust advisories `49759000795` passed;
  master CI `49761383335` and CodeQL `49761383261` passed at `d0c9f92`. No
  device acceptance.
- **Verified:** the inspector P0 merged through the protected gate: #44
  (`173d0de`, final head `fd33712`) and the Dependabot Gradle group #46
  (`f79844a`). #44 passed CI `49006848299` (all jobs plus the aggregate),
  Apple Xcode `49006848255` (Swift wire generation and unsigned tvOS/iOS
  builds), audit `49006848237`, dependency review `49006848216` and CodeQL
  `49006848207`. #46 passed CI `49008370505`; its first editor job failed only
  while downloading VS Code and passed on rerun. The device-first switching
  path then passed on hardware 2026-12-13 on the Android TV (`G03_4K_GB`,
  Android 11, `192.168.93.22`) with the CI artifact and agent APKs from run
  `49016306338` at `eefb004`: attach with no app, STC TV -> Home -> Netflix ->
  Home, plus in-session `activate`; evidence in
  `target/device-setup/androidtv-inspector/evidence/`. The same day the Apple TV
  (`AppleTV6,2`, tvOS 26.6.1 `23L781`, `192.168.93.19`, UDID
  `1145997adadd761e5d0f48a33f8666e24c4d9491`) passed the device-first path with
  the same `eefb004` binary and the tvOS products from Apple Xcode
  `49008279372` at `173d0de`: attach with no app to PineBoard (42 nodes,
  346 ms), STC TV (`net.gadm.tv`) -> Home -> Netflix (`com.netflix.Netflix`)
  -> Home -> in-session `activate` -> Home, plus `system settings` (TV
  Settings, 98 nodes) and the designed `UNSUPPORTED_ACTION` for
  notifications; evidence in `target/device-setup/appletv-inspector/evidence/`.
- **tvOS inspector typing (#66, 2026-12-14):** the no-node `type` path in the
  Apple runner now resolves the keyboard-focused editable (`hasKeyboardFocus`)
  instead of the tvOS `Keyboard` overlay and returns `NOT_INTERACTABLE` before
  `typeText` when none exists, so a failed type no longer kills `testServe`.
  Verified on the Apple TV (`AppleTV6,2`, tvOS 26.6.1 `23L781`,
  `192.168.93.19`) with the tvOS products from Apple Xcode `49273104785` at
  `65ae424` (imported as `tvos-65ae424`, signed with the `default` set): the
  Add-profile keyboard type returned OK in 0.95 s and read back `test66`;
  pressing the keyboard `done` button closed the keyboard and retained the
  name; a profile-chooser type returned `NOT_INTERACTABLE` in 1.28 s and
  screenshots/keys kept working. The same check passed device-first
  (`app:null`) after opening STC TV from PineBoard with the remote: no-focus
  type `NOT_INTERACTABLE` in 1.32 s, keyboard type OK in 0.92 s
  (`test66abc`), done closed the keyboard with the name retained, and
  `/api/status` stayed `app:null`. Code: `XCUIDriver.swift` only, behind
  `#if os(tvOS)`; iOS/iPadOS unchanged. Evidence:
  `target/device-setup/appletv-issue66/` (`fixed/`, `done-test/`,
  `fixed-device-first/`). PR #67 merged as `1c0d0ab`; its first Android CI
  attempt failed only on a transient Kotlin plugin download and passed on
  rerun, then master CI `49282745197`, Apple Xcode `49282744971` and CodeQL
  `49282745093` all passed.
- **tvOS login history chooser typing (#66 follow-up, 2026-12-15, merged as
  #78 `afef856`):** the no-ref `type` on STC TV's login field opened the tvOS
  history chooser and killed `testServe`; the fix is tvOS-only in `XCUIDriver.swift` plus the pure
  `TvTextEntryStep` helper (I-237). Verified on the Arabic Apple TV
  (`AppleTV6,2`, tvOS 26.6.1 `23L781`, `192.168.93.19`) with CI Apple Xcode
  `49530038950` at `8ef4b84` (imported as `tvos-8ef4b84`; CI `49530038946`
  passed): no-ref login `type "zz"` OK in 11.13 s with value `zz`, same
  session and runner healthy; keyboard-open type OK in 1.32 s; chooser-open
  type `NOT_INTERACTABLE` in 2.98 s; PineBoard no-focus type `NOT_INTERACTABLE`
  in 0.57 s; TV left on the login form. Intermediate builds: `00139f7` timed
  out at 20.16 s due to a per-cell snapshot fallback, `f5fd027` returned clean
  `NOT_INTERACTABLE` in 16.98 s with focus short of the last cell. The #66
  Add-profile checks were not rerun (TV signed out, no credentials). Evidence:
  `target/device-setup/appletv-login-history/` (`fixed-8ef4b84/`,
  `guards-8ef4b84/`); PR #78 merged as `afef856` on 2026-12-15. PR CI
  `49536255230` and Apple Xcode `49536255321` passed at `3eb46d4`; master CI
  `49541061424` and CodeQL `49541061506` passed at `afef856`. The post-fatal
  session hang remains a separate residual defect.
- **Release:** prerelease `master-20261225` ("Master build 2026-12-25
  (37fb439)") was published from release run `51822994587` (attempt 2) at
  `37fb439` (PR #144 merge commit); the previous prerelease `master-20261221`
  ("Master build 2026-12-21 (e2fdac6)", tag `e2fdac6`) remains published and
  was not removed or modified. It carries `impresario-windows-x64.zip`,
  `impresario-setup-windows-x64.exe`, `impresario-macos-universal.zip`,
  `impresario-setup-macos-universal.pkg`, `impresario-linux-x64.zip`,
  `impresario-setup-linux-x64.deb`, `impresario-android-agent.zip`,
  `impresario-android-hook.zip`, `impresario-apple-unsigned.zip`,
  `impresario-1.0.0.vsix`, `impresario-flutter-sdk.zip`,
  `impresario-web-hook.zip`, `impresario-apple-hook.zip` and
  `SHA256SUMS.txt` (13 checksum entries). The Windows/Android/VSIX assets are
  the same-SHA CI artifacts from master run `51821821279` at `37fb439`; the
  macOS/Linux binaries, native installers and Apple products were built by the
  release run, and the source SDK archives came from the same checkout. The
  bundle was downloaded to `target/release-validation/51822994587-release.zip`
  and extracted to `target/release-validation/51822994587/`;
  `validate_release.py` result: all checks passed (14 files, all 13 SHA-256
  checksums matched, all three 20-entry full-payload zips, Android APKs/AAR,
  122-file Apple archive, hook archives, VSIX 1.0.0, Linux `.deb` 23 entries
  and macOS `.pkg` 22 entries including `README.md`/`INSTALL.txt`; Windows
  `.exe` checked as PE/size only). The extracted Windows CLI/connector ran
  `--version` (`impresario 1.0.0`, `impresario-connector 1.0.0`). Release logs
  show only the recorded upstream warnings (Node `DEP0005` inside
  `actions/download-artifact` and Xcode `appintentsmetadataprocessor`
  metadata-skip notes); no project compiler warnings remain. The published
  assets were uploaded from the same validated `impresario-release` bundle via
  the temporary manual `publish-release.yml` workflow (run `51826833034`;
  all 14 assets, all 13 GitHub asset SHA-256 digests matched `SHA256SUMS.txt`,
  removed in the docs follow-up). An earlier run `51806997205` at `d9d7bc9` was valid except the
  `.pkg`/`.deb` payload docs omission; its draft was discarded (I-260).
  Nothing was rebuilt outside CI. No new physical-device acceptance is claimed
  for this build; earlier 2026-12-21 validation passes used the CI `ba4f5c7`
  Windows/Android artifacts and the PR #126 CI Windows artifact (`0047253`),
  plus the earlier `d46b3c0` TV pass.
- **Release artifacts (2026-12-21):** `.github/workflows/release.yml` now
  also builds an Ubuntu 24.04 Linux x86_64 host zip, downloads the same-SHA
  CI VS Code VSIX and Android hook AAR, packages `impresario-android-hook.zip`
  and the web, Flutter and Apple in-app SDK archives
  (`impresario-web-hook.zip`, `impresario-flutter-sdk.zip`,
  `impresario-apple-hook.zip`), and bundles every zip plus the VSIX with
  `SHA256SUMS.txt`; CI `editor` uploads `impresario-vscode-vsix` and CI
  `android` uploads `impresario-android-hook`. `tests/ci_workflow.rs` pins the
  new release jobs, CI uploads and bundled assets. The change merged in PR
  #123 as `73950a3` (PR CI `50764733850`, master CI `50767104349`, CodeQL
  `50767104471`); release run `50772728970` exercised the new artifacts on
  2026-12-21 and published `master-20261221`.
- **Dependabot remediation (#70, 2026-12-14):** #57 (`f567653`, @types/node),
  #58 (`2a85eea`, Gradle wrapper 9.9.4), #60 (`55b0170`,
  cryptographic-message-syntax 0.28.0) and #62 (`f4fb080`, chrono 0.4.46 and
  sha2 0.11.3) merged earlier with green CI. PR #70 (`92ed35d`) then cleared 8
  of the 9 open alerts: zip #20-#22 via the vendored zip-optional
  apple-codesign (I-233, user-approved MPL-2.0 exception), rsa #32 (unused
  direct dependency removed) and glob/minimatch #5/#7/#9/#12 via npm overrides
  (I-234). The full editor npm audit now blocks in `ci.yml` and the separate
  advisory editor job is gone (I-235, SEC-R2 closed). PR #70 passed CI
  `49358369647` (Android rerun after a plugin-resolution outage), audit
  `49358369175` and dependency review `49358369171`; master CI `49360877523`
  and CodeQL `49360877471` passed. Follow-up version PRs #71 (`48a1b62`,
  setup-android v4.0.4), #72 (`982a65d`, roxmltree 0.21.3) and #73 (`cbb74bb`,
  `md-5` 0.10.6 -> 0.11.0) then merged green; master CI `49370754505` and
  CodeQL `49370754677` passed at `982a65d`. Open alerts are rsa #31
  (`Cargo.lock`, medium, GHSA-c38w-74pg-36hr/CVE-2023-49092, SEC-R4): patched
  only in rsa 0.10.0, while apple-codesign 0.29.0, idevice 0.1.68, libadb
  (even 0.9.0) and our direct signing code still use 0.9. The 2026-12-16
  semver #36 alert (medium ReDoS in the editor lockfile) was cleared by PR #87
  (`70aa19c`) with the 7.8.6 override; open Dependabot alerts: 1 (rsa #31).
- **Security checks:** `master` is protected and PR-first (I-226); required
  statuses are `all checks`, `Dependency review` and
  `Rust advisories (cargo audit)`. CodeQL, dependency review, Dependabot and
  the advisory audit are in `.github/workflows/`; I-224/I-225/I-231 and
  `docs/STATUS.md` hold the evidence. CodeQL is master/weekly only from
  2026-12-14 (I-231), so pull requests have no CodeQL results check. The
  2026-12-14 audit fixed 19 CodeQL alerts in PR #64 (`3845d8b`) and dismissed
  16 with per-alert rationales; the CodeQL backlog is clear (open 0). PR #87
  (`70aa19c`) cleared editor semver #36 and the inspector CodeQL warnings, but
  the post-merge master CodeQL run `49998694241` opened alert #41
  (`js/unvalidated-dynamic-method-call` in `mock-server.mjs`); PR #88
  (`5a263cf`) replaced the map dispatch with literal scenario branches, master
  CI `50003548743` and CodeQL `50003548554` passed, and alert #41 is `fixed`.
  On 2026-12-25 PR #142 (`af09d93`) cleared alert #42; the post-merge CodeQL
  analysis then opened #43-#46 in test panic/assertion diagnostics
  (`tests/web_cli.rs`, `tests/web_service_cli.rs`), PR #143 (`d9d7bc9`) fixed
  them with constant messages, and master CodeQL run `51805133581` passed all
  three languages with #42-#46 `fixed` (open CodeQL alerts: 0). Dependabot's
  only open alert was rsa #31; it was resolved by the SEC-R4 migration (I-262,
  PR #162 merged as `f2f9497`). The
  production npm audit is clean and the full editor `--audit-level=high` gate
  passes; SEC-R1/SEC-R2/SEC-R3 are closed and SEC-R4/SEC-R5 are closed by
  I-262, leaving `.cargo/audit.toml` with an empty allowlist.
- **CI hygiene:** `buf` 1.47.2 and Swift 6.2.1 are installed directly with
  pinned checksums/signature checks (I-259), so the old Node-20
  `buf-setup-action` and `setup-swift` token/deprecation workarounds are gone.
  CodeQL runs on master pushes and the weekly
  schedule with `cancel-in-progress: false`, so default-branch analyses always
  finish; the cancelled Rust analyses that previously surfaced as a
  code-scanning configuration error report clean, and PR runs were removed
  (I-231) because their results check warned `1 configuration not found` for
  the still-running Rust configuration.
- **Dependabot:** security updates were enabled 2026-12-11 and arrive as PRs.
  Alerts fell from 31 to 9 with #24-#29, and PR #70 then closed 8 of the last
  9. Follow-up version PRs #71 (setup-android v4.0.4), #72 (roxmltree 0.21.3)
  and #73 (`md-5` 0.10.6 -> 0.11.0) merged on 2026-12-14. On 2026-12-20 the
  open dependency PRs merged after updating each branch onto current `master`
  in order: #98 typescript-eslint 8.76.0 (`8368855`), #99 eslint 10.17.0 in
  `editors/vscode` (`41e49f8`), #100 taiki-e/install-action 2.91.3 (`8610593`),
  #101 actions/upload-artifact 4 -> 7 (`70dcedf`), #102 cargo minor-patch group
  (tokio 1.54.2, tonic/tonic-prost/tonic-prost-build 0.14.11, tracing 0.1.45,
  tracing-subscriber 0.3.24, tar 0.4.47, p12-keystore 0.4.3; `7faf9e1`) and
  #103 p256 0.14.0 with the Tizen/App Store Connect API migration (`9ee0bd6`;
  see the p256 bullet above), followed by #107 (apple-codesign object features,
  `708a7eb`) and #108 (p384/p256 0.14, `ecaf1fa`); rustls 0.23.49 and its
  ignore removal are I-246 (#109 `b6c7a25`). On 2026-12-21 the open PRs merged
  as #111 (`russh` 0.66.2, `d46b3c0`), #115 (`@vscode/test-electron` 4.0 on
  Node 24, `59aa819`) and #113 (`notify` 9.0.1 / debouncer 0.8.0, `ec6d393`);
  #110 and #112 were closed as superseded by #115 and #113. Later on
  2026-12-21, #118 (`zip` 9.10.0, `da28125`) and #119 (`quick-junit` 0.9.0,
  `1f5b270`) merged with green PR/master CI, while #117 (TypeScript 7.1.2)
  was closed because typescript-eslint peers `<6.1.0` and TypeScript major
  updates are now ignored (I-247). Later, #121 (`mdns-sd` 0.23.1, `0c16e61`)
  merged and #122 (`ureq` 3.6.0) was closed on the breaking compile/ring
  conflict with major `ureq` updates ignored (I-248). On 2026-12-25 after
  PR #144, the four open PRs were reviewed, rebased where needed and
  squash-merged in order: #145 typescript-eslint 8.77.0 (`d7a9ac7`), #146
  taiki-e/install-action 2.91.6 (`228df9f`), #147 Android protobuf 4.37.1
  (`2c7140d`) and #148 cargo minor-patch group (tokio 1.55.0, libc 0.2.192,
  zip 9.10.1, notify-rust 4.19.1, plist 1.11.0, plus transitive cc 1.16.0 /
  shlex 2.0.1; `2a6734b`), all with green PR CI and required checks. The last
  open Dependabot alert was rsa #31 (`Cargo.lock`, RUSTSEC-2023-0071 via
  apple-codesign, idevice, libadb and our direct 0.9 pin; alert re-checked
  2026-12-14, medium, patched in 0.10.0); it was resolved by the SEC-R4
  migration (I-262, PR #162 merged as `f2f9497`);
  semver #36 in the editor lockfile was cleared by PR #87 on 2026-12-17. #45
  (`15a99a0`) keeps the normal Monday 06:00 UTC weekly schedule and 2-PR
  limit; #46 (`f79844a`) and #47 (`9acf60a`, serde) cleared the burst backlog.
  #48 (`sha2` 0.10→0.11) moved the Tizen signing module to `rsa` 0.9's
  re-exported digest-0.10 SHA-2 and hand-formatted the inspector SHA-256
  revision; #62 moved the direct pin to 0.11.3. The lock still carries `sha2`
  0.10.9 transitively; `rsa` 0.9.10 was removed by the SEC-R4 migration
  (I-262).
  setup-swift v3 is no longer used in CI and its ignore was removed (I-259);
  rustls moved to 0.23.49 on ring and its ignore was removed (I-246);
  `yaml-edit` moved to `=0.3.6` with its ignore removed (I-243),
  `@types/vscode` moved together with `engines.vscode` to 1.150.0 (I-242,
  2026-12-19) and its ignore remains so the two keep moving together, and
  the `rsa` ignore (#56 `bef1fdb`) was removed by SEC-R4 (I-262).
- **Inspector redesign (2026-12-14, merged 2026-12-15 as #76 `9d5a288`):** the
  embedded SPA was rebuilt as an enterprise workspace: app bar, connection/remote
  rail, live stage, tabbed inspector (Elements, Locators, Scenes, Session),
  details tabs, command palette, shortcuts dialog, dark/light themes, responsive
  drawer and a status bar. Server internals (workspace, URL, session id, rev,
  acquisition timing, raw JSON) moved out of primary surfaces into the Session
  tab. The scene authoring flow and its safety rules are unchanged.
  `INSPECTOR.md` is now the single inspector source of truth;
  `TASK-INSPECTOR.md` and `INSPECTOR-NOTES.md` are retired and the inspector
  section of `REMAINING-TASKS.md` was migrated there. Verified locally:
  `node --check`, the ID cross-check (110 refs / 115 ids, no missing/duplicates),
  an asset-contract pin check, a 16-check headless-Chrome smoke against the mock
  API, plus dark/light captures in the ignored `target/inspector-smoke/`. CI run
  `49482297437` at `d39f001` passed all jobs and the aggregate gate; dependency
  review `49482297489` and Rust advisories `49482297737` passed. The SPA stack
  migration later completed as RD-6 (I-240, PR #89), and the Tizen partial
  CI-artifact device pass is recorded above; the rest of RD-7 remains open. The
  Playwright suite landed in #81, the accessibility scan in #83, and the visual
  baselines in #85.
- **Working tree:** `master` at `a4024fb` (PR #170 minimatch bump) with
  PR #169 merged as `5aacd23` and PR #170 merged as `a4024fb`; ignored
  evidence under `target/device-setup/`; the only intentionally untracked
  file remains `logos/impresario-big.png`. `master` also includes PR #167
  (T3-R9/HD-6 managed Chromium validation), PR #166 (INS-R7 Android WebView
  bridge, `be4f23a`), PR #168 (Windows UTF-8 summary fix, `a586884`) and the
  earlier SEC-R4/R5 device evidence. PR #168
  (`fix/t3-r9-windows-summary-utf8`, code commit `7f00cfd`) carries the Windows
  UTF-8 summary fix and the five-platform evidence docs; the closed
  docs catch-up records #158/#159/#155/#156/#160 and closed #150/#153/#154.
  Earlier merges: the Playwright suite (#81 `c4e7cd1`), accessibility audit
  (#83 `5f17a29`), visual baselines (#85 `d0c9f92`), the inspector redesign
  (`9d5a288`), the tvOS history typing fix (`afef856`), the RD-6 SPA stack
  migration (#89 `e15fbbb`), security #87 (`70aa19c`)/#88 (`5a263cf`), the
  mock-UI switching/input/locator specs (#92 `07a9174`), the Flutter web
  wrapper tap fix (#93 `ec332ae`), the MCP keyboard-hide tool (#95 `4c7fc32`),
  the VS Code 1.150 minimum (#96 `d435ee4`), the yaml-edit 0.3.6 migration
  (#97 `129433c`), the Flutter bridge host UI hint (#104 `72ade0d`), the
  Dependabot PRs #98–#103, the apple-codesign object-features PR (#107
  `708a7eb`), the p384/p256 0.14 migration (#108 `ecaf1fa`), the rustls
  0.23.49 ring decision (#109 `b6c7a25`, I-246), russh 0.66.2 (#111
  `d46b3c0`), test-electron 4.0/Node 24 (#115 `59aa819`), notify 9 (#113
  `ec6d393`), the connector scroll/fixture wait fix (#116 `4d69c31`), zip
  9.10.0 (#118 `da28125`), quick-junit 0.9.0 (#119 `1f5b270`), mdns-sd
  0.23.1 (#121 `0c16e61`), the legacy webOS SSH fallback (#126 `0047253`,
  I-249), the Apple session expiry/anisette identity fix (#128 `42cf08e`,
  I-250), the Apple GrandSlam client-info normalization (#130 `bb3ad63`), the
  documentation refresh plus Apple renewal/browser-shell evidence (#131
  `aa5eb77`) and the apple-auth TLS provider fix (#132 `75d450a`) are merged on
  `master`. The
  TypeScript 7.1.2 PR
  #117 and ureq 3.6.0 PR #122 were closed with TypeScript major and major
  `ureq` updates ignored (I-247/I-248), and the release workflow now covers
  Linux, the VS Code VSIX, the Android hook AAR and the web/Flutter/Apple SDK
  zips (PR #123 `73950a3`). PR #144 (`fix/build-warnings`, merged as
  `37fb439`) cleared the release/CI build warnings, fixed installer docs
  staging and is included in release `master-20261225` built at `37fb439`;
  `master-20261221` (`e2fdac6`) remains published alongside it. The four
  2026-12-25 Dependabot PRs #145-#148 are also merged on master (`d7a9ac7`,
  `228df9f`, `2c7140d`, `2a6734b`) after review/rebase. The current
  docs record the live 2026-12-21
  Android phone/Tizen/Android TV/LG webOS validation, the legacy webOS SSH
  fallback (#126 `0047253`, I-249), the Apple session fix (#128 `42cf08e`,
  I-250), the successful Apple session/profile renewal and Apple TV
  browser-shell pass, the 2026-12-22 CI fix and Tizen/webOS retry results, the
  2026-12-22 iPhone `.21` production-STC-TV validation (iOS/SpringBoard,
  `RD-7` done), the PR #134 snapshot-failure wrapper (`c402dae`, Apple Xcode
  `51037576168`), the 2026-12-22 iPhone iOS 27.3.1 update + Netflix
  re-attach/switch validation (device-first, `/api/attach` app switching with
  new sessions, fresh `--app netflix`/`--app stc-tv` CLI starts, live
  browser-shell 10/10, DDI `24C101` imported from `27B52` assets), the
  2026-12-23 iOS keyboard focus/dismiss fix and validation (PR #138
  `6f5e7df`+`858c86e`, I-251; closes `INS-R16`/`INS-R17`), the 2026-12-23 iOS
  Flutter Layer B acceptance (I-252; closes `INS-R1`), the 2026-12-27 LG webOS
  real second-app validation (real `com.intigral.webtv`/`stc-tv`, closing the
  webOS `INS-R15` gap) and the 2026-12-27 Tizen signing-profile creation plus
  signed `stub`/real `stc-tv` cross-app validation (closing the Tizen `INS-R15`
  gap), the 2026-12-28 iOS P0 merge/partial validation and dependency PRs
  (#158/#159/#155/#156/#160), and dependency merge evidence. The only
  intentionally untracked file remains `logos/impresario-big.png`.
- **Open:** PR #169 merged as `5aacd23` and dependency PR #170 merged as
  `a4024fb` (Dependabot alert #37 fixed; zero open Dependabot alerts);
  `HD-5`/`T3-R8` are closed by Android USB
  removal (I-265), production STC TV hookless player/DRM was validated on
  `androidtv` (positive state and DRM) and `appletv` (clear-trailer state
  positive; protected-DRM positive inference blocked by the signed-out STC TV
  login and no credentials), and mobile Android phone/iOS hookless validation
  is deferred as `T3-R11`. SEC-R4/SEC-R5 are merged (#162 `f2f9497`) and
  Tizen, Apple tvOS, LG webOS and Android TV are device-validated
  (2026-12-29); residual unverified sub-paths are Tizen SDB AUTH/fresh
  profile creation, Apple fresh signing identity/fresh pairing CA (iOS not
  contacted), webOS `rpassword` interactive prompt/fresh key fetch, Android
  phone/iOS hookless validation, and post-PR-#168 Windows managed Chromium
  `SUMMARY.md` generation (the T3-R9 matrix itself passed on all five
  platforms), plus the Apple TV protected-DRM positive hookless inference
  path, plus the inspector backlog tracked in `INSPECTOR.md`
  (INS-R11/R13; INS-R7 Android WebView bridge done and Apple WKWebView
  detection/degradation-only, merged as `be4f23a`; `RD-7` and `INS-R15`
  done; `INS-R1` closed 2026-12-23 by the iPhone Layer B QA-harness
  acceptance; `INS-R16`/`INS-R17` closed 2026-12-23).
  Both `INS-R15` device gaps closed on 2026-12-27: LG webOS real second-app
  `com.intigral.webtv` (`stc-tv`; 64 nodes rev 14, browser-shell 11/11,
  `stub` 28 nodes rev 15, detach 200; built-in `browser` still 0 CDP page
  targets and not claimed) and Tizen real cross-app between `stc-tv` and the
  Samsung-profile-signed/installed `stub` (99 nodes rev 16 STC TV Home;
  `stub` 28 nodes rev 22, heading verify unique/visible/stable `e5`,
  1920x1080 PNG 116,162 bytes, detach 200; preinstalled
  YouTube/Browser/Netflix still reject `0 debug` and Tizen uninstall is not
  claimed). Apple browser-shell and tvOS/iOS device-first validation pass on
  `appletv` (29 nodes rev 1, 10/10 live browser-shell, detached cleanly) and on
  the iPhone at `192.168.93.21`, including the iOS 27.3.1 update pass on
  production `stc tv` and the newly installed Netflix
  (`com.netflix.Netflix`): device-first no-app attach, `/api/attach` switching
  between `stc-tv` and `netflix` with new session IDs, device-first reattach,
  fresh `--app netflix`/`--app stc-tv` starts, live browser-shell 10/10 on STC
  TV, clean detach. Netflix launches to its real welcome/Sign In screen; no
  credentials were available, so authenticated Netflix browsing/streaming is
  not claimed (T3-R6 remains deferred on credentials/content). Apple `default`
  tvOS profiles were renewed on 2026-12-29 through `2027-01-05T08:19:09Z`-`:12Z`
  including `com.impresario.stub` (see top);
  `ios-523d45d` iOS profiles expire `2026-12-31T12:05Z`; iPhone `.21` is
  unavailable (did not ping on 2026-12-24 or 2026-12-27) and was not
  contacted on 2026-12-29 per user instruction.
- **Tizen:** hardware revalidation `20261208-083542-f176` passed 11/11 with the
  app pre-launched; key dispatch, DRM playback and prepare are accepted. The
  signing profile was created on 2026-12-27 through the guided Samsung account
  login (`samsung`, DUID `P7CIFS3MU3C26`, author/distributor valid through
  `2027-12-27T11:15:26Z`/`:27Z`); `stub` was re-signed/installed (`app
  install` exit 0) and `app check` passed (exit 0), and real cross-app
  `stc-tv` <-> `stub` re-attach closed the remaining `INS-R15` Tizen gap.
  Preinstalled YouTube `9Ur5IzDKqV.TizenYouTube`, Browser `org.tizen.browser`,
  Netflix `org.tizen.netflix-app` and numeric ids still reject `0 debug` and
  are not claimed; Tizen uninstall and the unsigned STC TV `.wgt` are not
  claimed. `/api/screenshot` returned a valid 1920x568 PNG on 2026-12-20, a
  1920x1080 PNG (1,978,680 bytes) on 2026-12-21, and on 2026-12-27 a 1920x1080
  loading PNG (1,957,432 bytes) right after the `stc-tv` re-attach plus a
  1920x1080 PNG on `stub` (116,162 bytes) but `NO_SCREENSHOT` after CDP degraded
  on STC TV Home. Renew the profile before `2027-12-27T11:15Z`. On 2026-12-29
  the post-`master-20261225` SEC-R4/R5 Tizen checks (signing, install, runtime
  and fresh host key) passed with CI run `52466999972` (see top).
- **Next:** validate Apple TV
  protected-DRM positive inference on production STC TV when a signed-in
  session is available (currently signed out; guest content only plays a
  clear trailer and `Watch Now` prompts sign in/sign up, with no credentials
  available). Android phone/iOS hookless validation remains deferred as
  `T3-R11`. Post-PR-#168 Windows managed-Chromium `SUMMARY.md` generation
  still needs a matrix run. The post-`master-20261225` device verification
  plan is complete for Tizen, Apple tvOS, LG webOS and Android TV with CI
  artifact `52466999972` (`3e3a9d1`); residual sub-paths listed under Open
  remain unverified. INS-R7 is merged (#166 `be4f23a`, I-263); T3-R9/HD-6 is
  validated on all five platforms (I-264, CI run `52589408844`, #167
  `a4db739`), and PR #168 (`a586884`) merged the Windows UTF-8 summary fix. Finish the full non-DRM production
  `stc tv` iOS validation
  when the device/network is available (timeout auto-detach/reattach,
  handshake-timeout reattach and numeric-keypad `type`); PR #158 is merged and
  #150/#153/#154 were closed by that merge, but the unverified remainder must
  not be claimed. `INS-R15` is done on both LG webOS and Tizen (2026-12-27);
  remaining open inspector items are INS-R11/R13. The 2026-12-23 keyboard validation
  left the iPhone at the empty production STC TV login screen because no
  credentials were in the environment; when credentials are available, restore
  production login only via env-fed helpers and verify profile picker/Home. On
  the iPhone, Netflix (`com.netflix.Netflix`) is installed and launches to its
  real welcome/Sign In screen but was not signed in, so authenticated Netflix
  browsing/streaming (T3-R6) remains blocked on account credentials/content;
  T3-R3 (local-network prompt permission reset/on-phone tap; the 2026-12-23
  Layer B bridge showed no prompt because permission was already granted),
  T3-R5 (FairPlay/DRM material) and T3-R6 remain deferred. The Flutter iOS QA
  harness was uninstalled and temporary branch/products cleaned up. The iOS
  27.3.1 DDI assets were imported from the generic `27B52` set into
  `C:\Users\user\.impresario\apple\ddi\24C101` (complete). `default` tvOS
  profiles were renewed on 2026-12-29 (Apple tvOS Phase 2) through
  `2027-01-05T08:19:09Z`-`:12Z` including `com.impresario.stub` (identity
  `14737F87C0645B68831D9AA806AAAADF` reused; same-commit product set
  `tvos-3e3a9d1` imported), `ios-523d45d` iOS
  profiles expire `2026-12-31T12:05:44Z`-`:47Z`, and the Tizen `samsung`
  profile expires `2027-12-27T11:15:26Z`-`:27Z`; renewal needs `impresario
  apple signing provision --name default --platform tvos --udid
  1145997adadd761e5d0f48a33f8666e24c4d9491 --with-stub` and `--name
  ios-523d45d --platform ios --udid 00008101-0016506A0CD0001E --with-stub`
  (the iPhone pairing alias
  under the UDID was restored by `apple import-pair`); renew the Tizen profile
  with `impresario sign tizen profile create --name samsung --duid
  P7CIFS3MU3C26 --refresh` before then. SEC-R4/SEC-R5 closed the `rsa`
  Dependabot ignore and the audit allowlist entries (I-262); any future Rust
  advisory now fails the advisory audit directly.
