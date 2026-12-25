# IMPRESARIO.md

Orientation for an AI reader: **what this repository is and what has been
built**. Usage lives in `README.md`; the normative spec is `TASK.md`. Last
updated 2026-12-25.

## What it is

Cross-platform UI test automation for **web, webOS, Tizen, Android, Android TV,
iOS and tvOS**: one DSL, one CLI, and an executor that runs *on the target* (or
next to it) instead of driving taps from the host.

## Vocabulary

- **workspace** - `impresario.config` (defaults/endpoints),
  `impresario.devices.config` (minimal device definitions: name, exact type,
  IP), `impresario.apps.config` (per-platform app metadata), `*.scene`
  (table-form per-platform selectors), `*.theatre` (reusable stages) and
  `*.play` (acts of steps with `Perform:` and optional `Examples:` tables).
- **play**, **scene**, **theatre**, **act**, **stage**, **piece**, **actor**
  and **audience** - a play is acts of steps; a scene resolves selector names
  per platform; theatres compose stages; the **planner** expands a play per
  device and rejects anything a platform cannot do *before* hardware is touched.
- **device** vs **app** - devices are separate from apps; a play binds to an app
  with `App:` or `--app`, and one run never mixes two apps.
- **profiles and layers** - global settings/devices/apps merge with workspace
  files; profiles select named run settings, schedules, watchers and device
  leases.

## What has been built

| Piece | Path | What it is |
|---|---|---|
| spec + DSL | `TASK.md`, `crates/impresario-core` | scanner/parser/AST, config, validation, planner and the single source of truth for the platform support matrix; also the shared probe evidence model/evaluator and byte-preserving scene edit API |
| locator + inspector core | `crates/impresario-locator`, `crates/impresario-inspector-core` | shared locator grammar/matcher/printer/synthesis (one implementation for inspector, connector run path, LSP and MCP); normalized snapshots, pruning, geometry and scene resolution |
| wire contract | `proto/impresario/v1/impresario.proto`, `crates/impresario-proto` | one gRPC `Agent` service for every platform plus the additive `Inspector` RPCs and generated Rust bindings |
| master | `crates/impresario-master` | the `impresario` binary: CLI, planner, parallel executor, reporters (console/JUnit/JSON/HTML), jobs daemon and leases, resident scheduler/notifications, embedded web console and persistent web service/installer, LSP server, MCP server (43 tools) and inspector server/SPA |
| transports | `crates/impresario-clients` | master-side `AgentClient`, per-family transports (native Android ADB, connector, native webOS/Tizen, pure-Rust Apple, mock), `MockAgent` test double |
| web executor | `crates/impresario-connector` | web/webOS/Tizen over CDP (raw + chromiumoxide backends, `launch:headless`, inline frame support) |
| Apple auth/device | `crates/impresario-apple-auth`, `crates/impresario-apple-device` | Apple ID GrandSlam login/2FA, encrypted session and anisette store, teams/profiles/App Store Connect API keys; pure-Rust Apple pairing, RSD, DDI, signing, AFC/InstallationProxy install and direct-RSD XCUITest launch |
| Android agent | `agents/android` | Kotlin gRPC agent, UiAutomator driver, Compose/release-helper APK and stub app under test |
| Apple agent | `agents/apple` | Swift `AgentCore`/`ImpresarioWire`/`AgentService` plus Xcode-only host, stub and XCUITest runner targets (built unsigned by CI) |
| client SDKs | `sdk/flutter/impresario_flutter`, `sdk/web` | opt-in Flutter semantics/identifier/bridge/enrichment package and optional web hook SDK |
| editor | `editors/vscode`, `crates/impresario-language`, `crates/impresario-language-wasm` | VS Code client (LSP or standalone WASM), grammar/snippets, and the shared language service |
| docs | `docs/` | see `README.md` documentation table, `docs/STATUS.md` dated evidence and `docs/DECISIONS.md` |

## How it fits together

1. The master plans and, per device, installs/starts the executor: native
   Android ADB (`libadb`), native webOS SSH/SFTP/luna, native Tizen SDB,
   pure-Rust Apple device services, or spawning the connector (which can drive a
   managed Chromium). There is no `adb`/`xcodebuild`/`simctl` shell-out (D-19).
2. Everything after that travels over the network as gRPC to the executor:
   commands in order, results/events/logs back, screenshots out of band. The
   additive `Inspector` service exposes live snapshots and input to the
   inspector and shared locator path.
3. The executor owns platform semantics (touch vs D-pad, keys, text entry,
   focus) and answers `UNSUPPORTED_ACTION` rather than faking success.
4. The same protocol is driven by several front ends: `impresario run` (and
   detached jobs/daemon, schedules/watchers), the embedded web console
   (`impresario web` and the persistent `web-service`; the former TUI was
   removed in I-255), the inspector SPA, `impresario lsp` and `impresario mcp`,
   so people and AI agents can validate, run, inspect and read
   reports/screenshots.

## Rules that shaped it

- Unsupported combinations fail loudly (`UNSUPPORTED_ACTION`) and are
  documented in `docs/PARITY.md`; deliberate deviations are recorded as `I-nn`
  in `docs/DECISIONS.md`, and open non-inspector work as IDs in
  `REMAINING-TASKS.md`.
- TV platforms get D-pad semantics, phones get touch (`swipe` is refused on TV,
  `focus` on touch); playback checks return `pass`, `fail` or `unverifiable`
  and never guess missing evidence.
- **Evidence honesty:** report only what ran; a dry run, fixture, mock agent or
  `impresario mock-agent` is never device acceptance. CI is the only
  authoritative Rust build/test gate; device validation uses downloaded CI
  artifacts (`README.md` and `AGENTS.md` list the commands).
- Protobuf field numbers, scene formatting/cells and existing locator syntax
  stay append-only/additive and byte-preserving where documented.

## Verified versus not

- CI runs the Rust fmt/clippy/workspace tests, Windows CLI/connector build,
  editor typecheck/tests/VSIX, inspector SPA rebuild + Playwright/axe/visual
  suite, Android JVM tests/APKs, Apple Swift package, Flutter SDK checks and
  proto lint/breaking checks.
- Live device evidence (web, Android phone/TV, webOS/Tizen TVs, Apple TV and
  iPhone) is recorded with dates, run IDs and artifact hashes in
  `docs/STATUS.md` and `INSPECTOR.md`; the latest passes validated the
  device-first inspector/browser-shell path on Android TV, Android phone, Tizen,
  LG webOS and Apple TV on 2026-12-21, and on the iPhone (re-paired at
  `192.168.93.21`, production `stc tv`, no stub) on 2026-12-22.
- Open limits are tracked, not hidden: the Apple ID session and tvOS/iOS
  profiles were renewed on 2026-12-21 (token expires 2027-12-21; profiles
  expire 2026-12-28). Apple TV `appletv` passed `device check`, device-first
  inspector attach and the live browser-shell pass 10/10, and the iPhone
  passed iOS/SpringBoard validation on 2026-12-22 (app-based and device-first
  attach at Home/STC TV, Settings, notifications refusal as designed, app ops,
  locators, live browser-shell 10/10 on STC TV). The phone was then updated to
  iOS 27.3.1 (`24C101`, DDI assets imported from the generic `27B52` set) and
  Netflix (`com.netflix.Netflix`) installed; production `stc tv` and Netflix
  passed device-first no-`--app` attach, `/api/attach` switching with new
  sessions, device-first reattach, fresh `--app netflix`/`--app stc-tv` starts,
  live browser-shell 10/10 and clean detach. Netflix launches to its real
  welcome/Sign In screen but was not signed in (no credentials), so
  authenticated Netflix browsing/streaming is not claimed; other gaps include
  Tizen real cross-app re-attach and a real second webOS app (both retried
  2026-12-22 with the master CI `75d450a` artifact with the same failures), iOS
  Flutter Layer B, Android USB, non-Windows managed Chromium, a clean-VM check,
  and the nightly fuzz target (the stable proptest suite covers never-panics).
  See the current-gaps summary in `docs/STATUS.md`, `REMAINING-TASKS.md` and
  `INSPECTOR.md` §8.

## Pointers

- `README.md` - quick start, repository layout, requirements, tests and the
  full documentation index.
- `TASK.md`, `TASK-1.md`-`TASK-3.md` - the normative specification set.
- `docs/STATUS.md` - dated verification records, per-component state and known
  gaps; `AGENTS.md` - contributor/AI-agent orientation and current priorities.
- `docs/DECISIONS.md` - every deliberate decision/deviation (`D-nn`, `I-nn`).
- `INSPECTOR.md` - Element Inspector single source of truth (design, API,
  platform matrix, backlog, evidence).
- `REMAINING-TASKS.md` - open non-inspector work tracked by ID.
