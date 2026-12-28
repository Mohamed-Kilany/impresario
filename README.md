# impresario

Cross-platform UI test automation for **web, webOS, Tizen, Android, Android TV,
iOS and tvOS** — one workspace DSL, one CLI, and executors that run *on the
target* (or next to it) instead of shelling out taps from the host.

- **One workspace, every platform.** Table-form `*.scene` files hold
  per-platform selectors, reusable `*.theatre` stages compose scenes, and
  `*.play` files bind acts with `Perform:` and optional `Examples:` tables.
  `impresario.config`, `impresario.devices.config` and `impresario.apps.config`
  complete the workspace. The planner expands a play per device and rejects
  anything the target cannot do before hardware is touched (`IMP-DSL-013`).
  `impresario fmt` canonicalises every file kind; pre-release table/theatre forms
  are the only accepted schema.
- **Planner-first, native execution.** The master installs and starts one
  executor per device; every command, result and probe travels over gRPC
  (`proto/impresario/v1/impresario.proto`) to the executor, which owns platform
  semantics and returns `UNSUPPORTED_ACTION` instead of faking a step. Android
  and Android TV use Impresario's native ADB transport (no `adb` binary), Apple
  platforms use pure-Rust pairing/RSD/AFC/signing and direct-RSD XCUITest
  launch (the XCUITest bundles are built by Xcode/CI), webOS uses native
  SSH/SFTP/luna, Tizen uses native SDB, and web/webOS/Tizen CDP runs through
  the connector. Managed Chromium is an optional verified download. See
  `docs/PROTOCOL.md` and `docs/DECISIONS.md` (D-19).
- **Honest support matrix.** TVs get D-pad semantics, phones get touch,
  `swipe` is refused on TV platforms and `focus` on touch platforms; the
  generated matrix is in `docs/PARITY.md`.
- **Playback truth, not just pixels.** `Check: Showing => Piece` and
  `Check: Player => Piece ...` collect DOM/HTMLMedia/EME, Android
  MediaSession/MediaDrm/accessibility or XCUITest evidence and return `pass`,
  `fail` or `unverifiable` from one core evaluator. Missing evidence is never
  guessed. Opt-in debug-only in-app hooks exist for web, Android and Apple apps.
  See `docs/PROBES.md`.
- **Element Inspector.** `impresario inspector` serves an embedded SPA for
  live snapshots, locator synthesis/verification, geometry-pruned trees and
  dialog-free preview → commit → verify → undo scene authoring. Web, Android,
  Android TV, iOS, tvOS, Tizen, webOS and Flutter (Layer A/B) are supported
  through the additive `Inspector` gRPC service and 22 `inspector_*` MCP tools.
  Design, status and evidence live in `INSPECTOR.md`.
- **Flutter integration.** The opt-in `sdk/flutter/impresario_flutter` package
  adds semantics guidance, QA identifiers, a loopback snapshot bridge (Layer B)
  and widget enrichment; Flutter web Layer A and Android Layer B are covered.
  See `docs/FLUTTER.md`.
- **Editor language support.** `impresario lsp` speaks LSP 3.17 over stdio and
  the VS Code extension (`editors/vscode`) can either launch it or run the same
  `impresario-language` service bundled as WASM with no child process. See
  `docs/LSP.md`.
- **Connect an AI agent (MCP).** `impresario mcp` serves a Model Context
  Protocol server over stdio with 43 tools (workspace/run/resident and
  `inspector_*`) and `impresario://` resources, speaking both the current
  stateless protocol revision and the legacy `initialize` handshake. See
  `docs/MCP.md`.
- **Web console, persistent service, installer.** The interactive UI is the
  embedded browser console (`impresario web`), with Workspaces, Setup, Apple,
  Tizen, Doctor, Runs, Tests, Coverage, Probe, Groups, Devices, Apps, Config,
  Resident, Docs and API screens. The bare `impresario` command is always the
  script-safe plain dashboard (`--no-tui`/`--plain` remain accepted
  compatibility flags). `impresario web-service` runs the console in a
  detached background process on preferred port 55555 (falling back through
  55575), writes state under `~/.impresario/service/web.json` and installs
  logon autostart only on explicit consent. `impresario install` integrates an
  unpacked master/connector/agents/stubs payload under `~/.impresario`, updates
  PATH, creates launchers and starts the service; releases also ship unsigned
  native installers for all three hosts: `impresario-setup-windows-x64.exe`
  (Inno Setup, per-user, opt-in autostart), `impresario-setup-macos-universal.pkg`
  (unsigned universal package with `Impresario Console.app`) and
  `impresario-setup-linux-x64.deb` (unsigned amd64 package with an application
  menu entry). The macOS/Linux installers run the per-user `impresario install`
  flow on first launch, and every OS also ships a full-payload generic zip
  (OS CLI + connector, all Android/Apple agents, TV stubs and SDKs) with
  `install.sh` on macOS/Linux and `install.cmd` on Windows. Its assets are
  compiled into the binary and mutations spawn the CLI, so validation and
  redaction stay single-sourced. See `docs/WEB.md` and `docs/CLI.md`.
- **Background jobs and resident runner.** `run --detach` hands work to a
  per-user daemon; `jobs`, `attach`, `logs`, `stop`, `rm`, `report` and `wait`
  work from any shell; device leases prevent concurrent jobs on one device;
  schedules, watchers, notifications and profiles are managed by `service`,
  `schedule`, `watch` and `profile`. See `docs/CLI.md` and
  `docs/SCHEDULING.md`.
- **Reports you can file.** Console tree, JUnit XML, `report.json` and a
  self-contained HTML report (screenshots inlined). Secrets are redacted from
  every artifact and `unverifiable` results are carried through.

## Repository layout

| Path | What |
|---|---|
| `crates/impresario-core` | DSL scanner/parser/AST, config, validation, planner, probe model/evaluator, scene edit API, platform support matrix |
| `crates/impresario-proto` | generated Rust gRPC bindings (vendored protoc) for `proto/impresario/v1/impresario.proto` |
| `crates/impresario-locator` | shared locator grammar, matcher, printer and ranked synthesis (one implementation for inspector, connector run path, LSP and MCP) |
| `crates/impresario-inspector-core` | normalized snapshot conversion/pruning, diff/apply, geometry, scene resolution and locator support |
| `crates/impresario-clients` | master-side `AgentClient`, transports (native ADB, webOS SSH, Tizen SDB, connector, pure-Rust Apple), `MockAgent` test double |
| `crates/impresario-connector` | web/webOS/Tizen CDP executor (raw CDP and chromiumoxide backends, `launch:headless`) |
| `crates/impresario-apple-auth` | Apple ID GrandSlam login/2FA, encrypted session store, remote anisette v3 state, developer teams/App IDs/profiles, App Store Connect API keys |
| `crates/impresario-apple-device` | pure-Rust Apple pairing/RSD, DDI, signing, AFC/InstallationProxy install and direct-RSD XCUITest launch |
| `crates/impresario-language` / `impresario-language-wasm` | shared editor service (diagnostics, completion, navigation, formatting, refactoring) and its WASM binding |
| `crates/impresario-master` | the `impresario` binary: CLI, embedded web console and persistent web service/installer, planner, executor, reporters, LSP, MCP, inspector server; inspector SPA source in `spa/`, Vite-built assets in `src/inspector/assets/` |
| `agents/android` | Kotlin agents/drivers: `:agent`, `:agent-instrumentation`, `:agent-core`, `:driver-uiautomator`, `:agent-target-stub`, `:impresario-hook` |
| `agents/apple` | Swift package: `AgentCore`/`ImpresarioWire`/`AgentService`, `ImpresarioHook`, plus Xcode-only host/stub/XCUITest targets built unsigned by `Apple Xcode` |
| `sdk/flutter/impresario_flutter` | opt-in Flutter package: `Impresario.ensureSemantics()`, `ImpresarioTag`, loopback bridge, widget enrichment and example |
| `sdk/web` | optional web JavaScript hook SDK |
| `editors/vscode` | VS Code client (LSP or standalone WASM), TextMate grammar, snippets and packaging |
| `fixtures/`, `examples/` | CDP/media/Flutter/lang-corpus fixtures and the canonical example workspace |
| `vendor/` | patched third-party crates (`apple-codesign`, `idevice`, `srp`); read each `PATCHES.md` before changing |
| `docs/` | detailed reference: see the documentation table below |

## Requirements

- Rust stable **1.89+** (`Cargo.toml` `rust-version`). The core CLI needs
  nothing else for validation, formatting, planning, dry runs or mock-agent
  workflows. CI is the authoritative compile/test gate; local scoped runs are
  hints only (see `AGENTS.md`).
- Optional, only for the matching targets:
  - **Chrome/Chromium** for live `web` runs, or the pinned managed browser:
    `impresario tools install chromium` (explicit consent and SHA-256
    verification).
  - **JDK 17+ and Android SDK 36** only to build/test the Android agent; using
    an Android device needs no `adb` (native `libadb` transport). See
    `docs/DEVICES.md` §2.
  - **Swift 6.2** for the Swift package build/tests on Linux (CI); **macOS +
    Xcode** only to build the XCUITest host/runner bundles (CI builds them
    unsigned in `apple-xcode.yml`). Pairing, signing, install and session start
    are pure Rust on Windows, macOS and Linux. See `docs/DEVICES.md` §3.
  - **Flutter 3.47.5** (package minimum Flutter 3.38 / Dart 3.10) for the opt-in
    Flutter SDK tests and example. See `docs/FLUTTER.md`.
  - **Node 22+** for the inspector SPA build and Playwright inspector UI suite
    (CI uses Node 22), and **Node 24+** for the VS Code extension tests
    (`test-electron` 4; CI uses Node 24).
  - **buf** for `buf lint` / breaking-change checks on the proto.
- Impresario does not shell out to `adb`, `xcodebuild`, `xcrun`, `simctl`,
  `devicectl`, `ideviceinstaller`, `ares-*`, `sdb`, `tizen` or `openssl` at
  runtime (D-19); documented host prerequisites (for example Apple's Windows
  Mobile Device Service) are reported by `impresario doctor`.

## Quick start (works from a clean clone)

### 1. Install the CLI

Release bundles include unsigned native installers for every desktop host:

- **Windows:** `impresario-setup-windows-x64.exe` (built by the `Release
  artifacts` workflow with Inno Setup). Double-clicking it installs the master,
  connector, Android/tvOS/iOS agents, TV/web stubs and launchers under
  `%USERPROFILE%\.impresario`, adds `bin\` to the user PATH, starts the
  persistent web console on port 55555 (falling back when busy), and offers an
  **unchecked** logon-autostart task.
- **macOS:** `impresario-setup-macos-universal.pkg` (unsigned universal
  package). It installs the payload under `/usr/local/lib/impresario` and
  `Impresario Console.app` in Applications; the first launch of the app
  performs the per-user install under `~/.impresario` and opens the persistent
  console.
- **Linux:** `impresario-setup-linux-x64.deb` (unsigned amd64 package built on
  Ubuntu 24.04, glibc 2.39+). It provides `impresario`, an application-menu
  entry and the same first-launch per-user integration and persistent console.

The generic zips (`impresario-windows-x64.zip`,
`impresario-macos-universal.zip`, `impresario-linux-x64.zip`) carry the same
complete home-layout payload as the native installers — host CLI and connector,
Android agent APKs/hook, tvOS/iOS Apple products, webOS/Tizen TV stubs,
fixtures and SDKs. On macOS/Linux run `./install.sh`; on Windows run
`install.cmd` (both call `impresario install --from` for a non-root per-user
install). Every platform's launchers call `impresario web-service open`, and
logon autostart is only installed after explicit consent (`--autostart`,
`web-service autostart enable` or the Windows installer checkbox). See
`docs/CLI.md` for the installers and `web-service` reference. From a checkout:

```sh
cargo install --path crates/impresario-master --locked
# needed for live web/webOS/Tizen CDP runs (not for dry runs):
cargo install --path crates/impresario-connector --locked
```

Unpacked archives and other platforms can integrate a home-layout payload with
`impresario install --from <payload-dir>`; `impresario web` starts the embedded
console in the foreground, or `impresario web-service start` runs it in the
background.

### 2. Create and validate a workspace

```sh
impresario workspace new demo --example   # writes config, devices, apps, scenes/, theatres/ and plays/
cd demo
impresario validate    # parse + resolve the whole workspace, no device touched
impresario fmt         # canonicalise the generated files
impresario doctor      # what each platform needs, what was found, and the fix
```

The committed `examples/` workspace is canonical (`impresario fmt --check`
passes); a fresh `workspace new --example` scaffold needs `impresario fmt` once,
and validation reports one expected `IMP-DSL-054` warning for the unused
`LogoutButton` piece in the scaffold scene (exit code 0).

### 3. Plan a run without hardware

The planner expands every act for the selected device and reports what would
run without opening a transport. The example play interpolates
`${env.TEST_PASSWORD}`, so set it first:

```sh
export TEST_PASSWORD=impresario
impresario run --play plays/login.play --device living_room_tv --dry-run
```

In PowerShell: `$env:TEST_PASSWORD = "impresario"`.

A configured device is only a name, an exact `type` and an `ip`; transport,
ports, pairing and signing details are derived during planning. The example
devices file contains `living_room_tv` (`webOS`, `192.168.1.50`) plus Android
phone/TV, iOS and tvOS examples, and a commented `local_chrome` (`web`). The
generated `impresario.apps.config` defines `shop`, and `plays/login.play` binds
it with `App: shop`; `--app NAME` overrides the header and a run never mixes two
apps.

`impresario mock-agent` (decision I-77) remains available for the automated
suite, but it is a test harness: production devices always use the normal
per-platform transport, and connector/agent ports are allocated dynamically.
A mock/fixture run is never device acceptance.

### 4. Run on a real target (optional)

- **web** — uncomment the `local_chrome` device in
  `impresario.devices.config` (or point the app's `platforms.web.url` at your
  page) and run with `--device local_chrome`; the connector starts headless
  Chrome. A remote browser is the same device type with its host IP and must
  expose CDP on port `9222` (`docs/DEVICES.md` §1).
- **webOS / Tizen** — configure the TV's `type` and `ip`; native SSH/SDB
  transports handle install, launch and CDP forwarding. Signing and packaging
  are covered in `docs/SIGNING.md`; device runbooks and recorded evidence are in
  `docs/DEVICES.md` §1.3–1.4 and `INSPECTOR.md`.
- **android / androidtv** — build or download the CI agent APKs and use the
  native Wi-Fi ADB transport; `docs/DEVICES.md` §2 gives exact commands and
  hardware acceptance records.
- **iOS / tvOS** — `impresario agent` and `account login` set up the
  machine-global Apple session, signing set, products and DDI; `device check`
  and `run` then use the pure-Rust host path. Xcode is needed only to build the
  XCUITest bundles (CI does this unsigned); see `agents/apple/README.md` and
  `docs/DEVICES.md` §3. Live device evidence is in `docs/STATUS.md`.

### 5. Inspect a running app

```sh
impresario inspector --device living_room_tv   # http://127.0.0.1:7311/
```

Use the Elements, Locators, Scenes and Session tabs; scene edits are
dialog-free preview → commit → verify → undo. See `INSPECTOR.md` for the
feature surface, platform matrix, API and device evidence.

## Editor support

`editors/vscode` is a ready-to-package client with a TextMate grammar, snippets
and two interchangeable modes: the embedded LSP (when `impresario` is on
`PATH`, or via `impresario.serverPath`) or the bundled WASM service (no child
process, no runtime network access). Both use the same `impresario-language`
service and shared corpus; Neovim and any LSP 3.17 client also work. See
`docs/LSP.md`.

## Connect an AI agent (MCP)

`impresario mcp` serves the Model Context Protocol over stdio
(newline-delimited JSON-RPC 2.0), so MCP-capable agents can validate workspaces,
inspect devices, run plays against hardware, read reports/screenshots and drive
the running inspector. It exposes 43 tools and `impresario://` resources and
supports both the current stateless revision (`_meta`/`server/discover`) and the
legacy `initialize` handshake.

```json
{
  "mcpServers": {
    "impresario": { "command": "impresario", "args": ["mcp"] }
  }
}
```

`docs/MCP.md` has per-client wiring plus the full tool and resource tables; the
design is recorded in `docs/DECISIONS.md` (I-80, I-185, I-191).

## Tests

CI is the only authoritative Rust gate (see `AGENTS.md` for the exact
commands/jobs and `.github/workflows/ci.yml` for the full matrix). The core
checks are:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 cargo test --workspace --locked --jobs 1
cargo build --locked -p impresario-master -p impresario-connector --release
```

- **Inspector SPA + UI:** in `crates/impresario-master/spa`, run `npm ci`,
  `npm run check` and `npm run build`; the committed `src/inspector/assets/`
  must match. The Playwright/axe/visual suite is in
  `crates/impresario-master/tests/inspector-ui` (`npm ci`,
  `npx playwright install chromium`, `npm run check`, `npm test`). These are
  mock-API checks, not device acceptance.
- **Editor:** in `editors/vscode`, `npm ci`, `npm run check` and `npm test`
  cover TypeScript/ESLint, the WASM corpus and extension host; `npm run
  build:wasm` needs the `wasm32-unknown-unknown` target.
- **Flutter:** in `sdk/flutter/impresario_flutter` and its `example/`, run
  `flutter pub get`, `dart format --output=none --set-exit-if-changed lib test`,
  `flutter analyze` and `flutter test` (CI pins Flutter 3.47.5).
- **Android:** `cd agents/android && gradle --no-daemon test`, then
  `gradle --no-daemon assembleDebug` (CI uses Gradle 9.6.0, JDK 17 and Android
  SDK 36). Hardware suites are scripted in
  `agents/android/tools/run-tv-suite.ps1`.
- **Apple:** `cd agents/apple && swift build && swift test`; Xcode-only targets
  are compiled unsigned by `.github/workflows/apple-xcode.yml`. Development
  provisioning and device validation use recorded CI artifacts.
- **Proto:** `buf lint`; CI also runs `buf breaking` against a patched base
  revision.
- **Device evidence honesty:** report only what actually ran, keep unverifiable
  results `unverifiable`, and record evidence paths. Never present a dry run,
  fixture, mock agent or `impresario mock-agent` as device acceptance. Device
  validation uses CI artifacts rather than local builds.

## Documentation

| Doc | Contents |
|---|---|
| `INSPECTOR.md` | Element Inspector single source of truth: product, design, architecture, platform matrix, backlog, verification and history |
| `docs/DSL.md` | workspace syntax, table scenes/theatres, plays, selectors, text entry, timeouts, `Showing`/`Player` probes |
| `docs/PROBES.md` | evidence/verdict model, per-platform reachability, fallback rungs, SDK hook contract |
| `docs/PROTOCOL.md` | wire protocol, sequences, rules, error codes |
| `docs/DEVICES.md` | per-platform setup, runbooks and recorded hardware evidence |
| `docs/PARITY.md` | action/check/key support per platform, generated + reconciled |
| `docs/FLUTTER.md` | Flutter Layer A/B, package usage, widget enrichment, visual fallback and limits |
| `docs/LSP.md` | language server features, settings, editor setup |
| `docs/MCP.md` | MCP tools, resources, per-client wiring and security |
| `docs/WEB.md` | embedded web console: guided flow, screens (including Workspaces and Doctor), JSON API, action catalogue, security model |
| `docs/CLI.md` | CLI commands, web console/service and installer, jobs/daemon, leases, profiles, resident runner, test explorer, acceptance checklist |
| `docs/CONFIG.md` | generated configuration keys and layered file precedence |
| `docs/SCHEDULING.md` | schedules, watchers, notifications, resident delivery and limits |
| `docs/SIGNING.md` | webOS IPK, Tizen WGT/profile signing and Apple signing runbook |
| `docs/ERRORS.md` | every `IMP-*` diagnostic code with cause and fix |
| `docs/THIRD_PARTY.md` | third-party dependencies, licenses, managed payloads and references |
| `docs/DECISIONS.md` | binding decision log (`D-nn` and implementation `I-nn` deviations) |
| `docs/STATUS.md` | dated verification records, per-component state, known gaps and risks |
| `docs/SPIKES.md` | historical TASK-2 feasibility spike evidence and verdicts |
| `AGENTS.md` | contributor/AI-agent orientation, CI commands, change-safety rules and current state |
| `IMPRESARIO.md` | short architecture and vocabulary tour |
| `REMAINING-TASKS.md` | open non-inspector work tracked by ID |
| `TASK.md`, `TASK-1.md`–`TASK-3.md` | normative specification set this repository implements |

## Security notes

- Agent tokens travel in gRPC metadata (`x-impresario-token`) and are read from
  the environment, never from files; unauthenticated calls are rejected.
- `RunAction.text` is never logged at INFO or above, and configured secrets are
  redacted from every report artifact.
- The global Apple session and anisette state are AES-256-GCM encrypted files
  under `~/.impresario/apple/`; the key lives in the OS credential store and
  Apple ID passwords are never stored or logged. Do not commit signing
  profiles, keys, pairing records or tokens.
- Reports may contain screenshots of the application under test — treat the
  `reports/` directory as sensitive.
- Dependency advisories are tracked as `SEC-R1`–`SEC-R5` in
  `REMAINING-TASKS.md` (all closed as of 2026-12-28); `.cargo/audit.toml` has
  an empty allowlist, and any new advisory fails the Rust audit until a
  compatible migration is done and CI verifies it.

## License

MIT OR Apache-2.0 (see the workspace `Cargo.toml`).
