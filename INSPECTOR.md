# INSPECTOR.md — Impresario Element Inspector

Single source of truth for the inspector: product design, architecture, feature
status, backlog, verification and decisions. Last updated **2026-12-23**.

This document replaces `TASK-INSPECTOR.md`, `INSPECTOR-NOTES.md` and the
Element Inspector section of `REMAINING-TASKS.md`. Those files are retired (see
§10); non-inspector work remains in `REMAINING-TASKS.md`.

## 0. How to use this document

- **One source of truth.** Product, UX, contracts, status and open work for the
  inspector live here. Do not create another inspector notes or task file.
- **Sequencing gate.** The workstreams in §7 are picked up **after**
  `REMAINING-TASKS.md` is complete, or when `REMAINING-TASKS.md` is blocked on
  something outside this repo (hardware, credentials, owner input). An item in
  `REMAINING-TASKS.md` that is actionable now comes first. The user-directed
  2026-12-14 redesign and documentation consolidation are recorded as done
  below; they did not consume a future slot.
- **Evidence honesty is a product rule.** Report only what actually ran. Do not
  present a dry run, fixture, mock agent or `impresario mock-agent` as device
  acceptance. Device validation uses the CI Windows artifact, never a local
  build (see `AGENTS.md`).
- **Additive by default.** Protobuf is append-only; scene cells, locator syntax
  and existing CLI/MCP surfaces stay compatible. A deliberate break is an `I-nn`
  row in `docs/DECISIONS.md`.

## 1. Product definition

**What it is:** a portable, embedded web workspace for inspecting a live device
screen, resolving locators, and authoring `.scene` rows, backed by the same
locator engine the test runner uses. It ships inside the `impresario` binary on
a dedicated port (default `7311`) with its prebuilt SPA assets embedded and no
external assets at runtime, and provides an MCP front end over the same
loopback API.

**Design target:** enterprise-grade density and clarity — a calm, precise tool
that is faster and easier than Appium Inspector's desktop app while staying
portable in any browser. The screen, the selected element and the next action
are always the visual priority.

**Non-goals:** a TUI inspector, recording/replaying flows, visual regression,
replacing Appium for general use, jailbreak/root or device modification,
shipping a cloud service.

## 2. Design language

### 2.1 Principles

1. **Screen first.** The live device surface owns the center column. Chrome and
   diagnostics never compete with it.
2. **One primary task per panel.** Elements, Locators, Scenes and Session are
   four panels, not one scrolling dump. Scene authoring gets the full panel
   instead of a cramped bottom dock.
3. **Progressive disclosure.** Primary surfaces show what answers “what is this
   and what can I do?”: device, platform, app, node count, settle state,
   selection, ranked locators. Workspace paths, server URL, session id,
   revision, acquisition time, raw JSON and full capability lists live in the
   **Session** tab.
4. **Selection is shared.** Tree, screenshot overlay and details stay in sync;
   stale/offscreen selections are explained with recovery actions, never
   silently cleared.
5. **Every write is previewed.** Scene edits use the dialog-free
   preview → commit → verify → undo path. No browser `prompt()`/`confirm()`.
6. **Keyboard is a first-class path.** Command palette, search, tree movement,
   remote keys and overlays work without the mouse.
7. **Quiet visuals.** Neutral surfaces, one accent, semantic colour only for
   state (live, frozen, match, selected, warning, error). No decorative
   gradients or debug badges in primary surfaces.

### 2.2 Layout (implemented 2026-12-14; refreshed 2026-12-23)

```
┌──────────────────────────────────────────────────────────────────────────────┐
│ App bar: brand · session pill · device/app/rev · Commands · theme · help ·  │
│          Freeze · Refresh                                                    │
├──────────────┬───────────────────────────────────────────┬───────────────────┤
│ Left rail    │ Stage column                              │ Inspector panel   │
│ Connection   │  stage toolbar (live dot, device/app,     │  Elements │       │
│  device/app  │  resolution, centre)                      │  Locators │       │
│  actions     │  device viewport + screenshot + overlay   │  Scenes   │       │
│  status card │  banners (lease, Flutter, visual)         │  Session          │
│ Remote D-pad │  control deck (Tap, Region, scroll, type) │  panel body       │
│ Shortcuts    │                                           │                   │
├──────────────┴───────────────────────────────────────────┴───────────────────┤
│ Status bar: connection dot · device · nodes · state · sync · Session details │
└──────────────────────────────────────────────────────────────────────────────┘
```

- **Left rail (280 px; 264 px below 1500 px):** Connection card (device
  picker, Attach/Detach, application picker,
  Launch/Activate/Terminate/Home/Notifications/Settings,
  compact device status), Remote D-pad and key sender, shortcut reference.
  Collapsible; becomes a drawer below 1120 px.
- **Stage column:** device title and logical resolution, screenshot with overlay
  (selection, matches, focus ring, scroll hints, region rectangle), banners,
  control deck. The screenshot is centered on a dotted work surface.
- **Inspector panel (492 px; 460 px below 1500 px):** four tabs.
  - **Elements:** search (substring or locator), expand/collapse, virtualized
    tree, selection details with Overview / Attributes / Raw tabs and actions
    (Add to scene, Copy locator, Copy ref, Copy JSON).
  - **Locators:** grammar hint, resolve/verify/clear, structured result chips
    and clickable match list, ranked candidates with stability scores and copy.
  - **Scenes:** card-based scene picker with datalist, inline new-scene form,
    scene metadata, four-step composer with `#composer-progress` (Element,
    Row, Column, Review; current step and `aria-current="step"` follow filled
    locator/row/column/edit state), diff preview, commit/discard, inline
    replacement/conflict prompts, default-open scene table, validate and undo.
  - **Session:** connection, acquisition, capability chips, workspace/version
    info, diagnostic summary with copy-snapshot/copy-status.
- **Status bar (28 px):** connection indicator, device summary, live/frozen
  sync, and a `Session details` shortcut.
- **Overlays:** command palette (`Ctrl+K`), keyboard-shortcut dialog,
  toast. Clicking outside closes them; `Esc` closes the palette/shortcut dialog.

### 2.3 Visual system

- Tokens in `assets/app.css`: `--bg`, `--surface*`, `--line*`, `--text*`,
  `--accent*`, `--good`, `--warn`, `--bad`, `--focus`, `--match`. The
  2026-12-23 refresh tightens the palette, typography, spacing and card
  geometry in both themes while preserving all shell ids and ARIA contracts.
- Dark default and light theme; system preference is followed until the user
  toggles the theme, which persists in `localStorage`.
- Type: system UI stack (Segoe UI Variable/Segoe UI/system-ui); monospace for
  refs, geometry, code and diagnostics. Base 13 px, metadata 10-12 px, with
  uppercase eyebrow labels and tabular numeric badges.
- Radius 6/8/12 px; borders separate regions instead of heavy shadows; the
  refreshed workspace uses inset panels, a wider inspector column and
  responsive breakpoints at 1500, 1320, 1120 and 860 px.
- The tree row height is 26 px (`--row`), matching `ROW_HEIGHT` in `app.js`.
- `prefers-reduced-motion` disables transitions; all controls have visible
  `:focus-visible` rings; Arabic/RTL labels are preserved with `unicode-bidi:
  plaintext` on node names and details values.
- `[hidden]` is enforced globally (`display: none !important`) so controls
  shown/hidden by state (commit/discard, system actions, banners) never leak.

### 2.4 Keyboard map

| Action | Shortcut |
|---|---|
| Command palette | `Ctrl+K` |
| Search elements | `/` |
| Clear element search | `Shift+Esc` |
| Freeze / unfreeze | `F` |
| Move selection | `↑` / `↓` |
| Expand/collapse selected tree node | `Enter` |
| Back key | `Esc` |
| OK / Select | `Ctrl+Enter` |
| D-pad keys | `Ctrl` + arrows |
| Keyboard shortcuts dialog | `?` or the help button |
| Toggle theme | Command palette or toolbar button |

### 2.5 Declutter rule (what is “nonsense debugging data”)

Primary surfaces must not show server internals. The following moved to the
Session tab: workspace path, server URL, bind address, version, uptime, token
requirement, session id, revision, acquisition milliseconds, poll interval,
partial-snapshot flag, degraded count and raw snapshot summary. The top bar
keeps only a compact revision token; the left card keeps device, platform, app,
settle state, node count and lease mode.

## 3. Feature surface and status

| Area | Capability | Status |
|---|---|---|
| Shell | App bar, left rail, stage column, tabbed inspector, status bar, responsive breakpoints | **Done** 2026-12-14; TypeScript + Preact + Vite stack **done** 2026-12-17 (RD-6); refreshed visual system and four-step scene authoring **done** 2026-12-23 (I-253) |
| Elements | Virtualized tree, substring/locator search, clear/search count, expand/collapse, selection sync with overlay, hover, match/focus/scroll highlights, stale/offscreen recovery | **Done** |
| Details | Overview/Attributes/Raw tabs, breadcrumb, state chips, Flutter widget metadata, copy ref/JSON/best locator, Add to scene | **Done** |
| Locators | `/api/locator/resolve`, verify, structured result chips, match navigation, ranked candidates with stability and copy, shared grammar hint | **Done** |
| Scenes | Searchable picker, inline create, four-step composer (Element, Row, Column, Review), auto-column, ambiguous/missing column handling, inline replace confirmation, diff, commit, verify-after-commit, undo, rename/remove, external change watch | **Done** (refreshed 2026-12-23, I-253) |
| Session | Connection, acquisition, capability chips, workspace info, diagnostics and copy buttons | **Done** 2026-12-14 |
| Remote/input | D-pad, key select/send, type, scroll buttons, tap selected, region fallback + swipe, scroll-to-reveal, wheel scroll | **Done** |
| Device/app switching | Device-first attach, launch/activate/background/terminate, Home, system notifications/settings, platform-filtered app list | **Done** (device acceptance status in §8 INS-R15) |
| Chrome | Command palette, shortcuts dialog, dark/light theme, sidebar collapse, centre stage | **Done** 2026-12-14 |
| Accessibility | Focus rings, ARIA tabs/roles, reduced motion, RTL-safe text | **Audited 2026-12-16 (RD-8)**: axe (WCAG 2.1 A/AA plus best-practice) is clean in both themes across all four panels, the scene table, the command palette and the shortcuts dialog; keyboard traps, roving tablist, focusable tree rows and `unicode-bidi: plaintext` values are pinned by `tests/accessibility.spec.mjs`. Automated only: no NVDA/VoiceOver pass |
| Tests | Committed Playwright suite (mock API, CI job `inspector UI`), axe accessibility scans, Linux visual baselines, ID and asset-contract checks | **Done** 2026-12-16 (RD-8/RD-9); SPA stack migration **done** 2026-12-17 (RD-6) |
| Stack | TypeScript + Preact + Vite source under `spa/`, committed flat assets in `src/inspector/assets/`, CSP-safe, no external assets | **Done** 2026-12-17 (RD-6, I-240; supersedes I-223's hand-written no-build choice) |

## 4. Architecture (actual, not the original spec)

The inspector is a dedicated `impresario inspector` process; it does not run
inside a resident gRPC master because no such service exists in this repo.

- `crates/impresario-inspector-core` — pure snapshot model, pruning geometry,
  delta/diff/apply, selection re-resolution, compact snapshot, scene column
  resolution, mock harness.
- `crates/impresario-locator` — shared locator model, parser/printer, matcher,
  synthesis and stability scoring. Used by the inspector, connector run path,
  master-native `NODE_REF` rewrite, LSP and MCP. **One implementation only.**
- `crates/impresario-master/src/inspector/` - inspector server, HTTP API, SSE,
  leases, scene watch/edit, Flutter host adapter, visual region fallback,
  embedded assets (`assets/index.html`, `app.css`, `app.js`, `favicon.svg`).
- `crates/impresario-master/spa/` - TypeScript + Preact + Vite source for the
  embedded SPA: static accessible shell in `index.html`, typed state/API/input
  logic in `src/main.ts`, shared types in `src/types.ts`, typed HTML id map in
  `src/elements.ts`, Preact components in `src/components.tsx`, and CSS/favicon
  in `public/`. `npm run build` emits the committed flat assets above.
- `crates/impresario-core/src/scene_edit.rs` — byte-preserving `.scene` edit
  API used for every inspector write.
- Executor-side `Inspector` RPCs are additive in the shared protobuf contract
  (append-only; CI runs `buf lint` and `buf breaking`).

### 4.1 Transport and contract

- Dedicated loopback HTTP port (default `7311`); `--listen` on LAN requires a
  token. The SPA is served from embedded assets.
- **JSON + Server-Sent Events**, not protobuf-over-WebSocket (v1 deviation).
  `/api/events` pushes `hello`, `snapshot`, and `update` (full/delta/status/scene).
- Thin SPA: acquisition, pruning, locator resolution, verification and writes
  stay server-side.
- Freeze is client-side: the server keeps tracking; the client drops live
  updates and fetches one full snapshot on unfreeze.

### 4.2 HTTP API (inspector server)

`GET`: `/api/status`, `/api/devices`, `/api/apps?platform=`, `/api/snapshot`,
`/api/view`, `/api/node?id=`, `/api/node/suggest?id=`, `/api/screenshot`,
`/api/wait`, `/api/locator/resolve`, `/api/locator/verify`, `/api/scenes`,
`/api/scenes/open?path=`, `/api/audit`, `/api/config`, `/api/events`,
`/healthz`.

`POST`: `/api/attach`, `/api/app`, `/api/system`, `/api/detach`, `/api/input`,
`/api/freeze`, `/api/locator/resolve`, `/api/locator/verify`,
`/api/visual/region`, `/api/scenes/create`, `/api/scenes/preview`,
`/api/scenes/validate`, `/api/scenes/commit`, `/api/scenes/undo`.

Scene errors are structured (`SCENE_CONFLICT`, `SCENE_CONFIRM_REQUIRED`,
`SCENE_UNKNOWN_COLUMN`, `AMBIGUOUS_COLUMN`, etc.). Do not bypass
`scene_edit` with direct file writes.

### 4.3 MCP

`impresario mcp` exposes the inspector tools (devices, attach/detach, compact
view, wait-for-change, screenshot, find, describe, suggest, verify, input
including `inspector_hide_keyboard`, scene list/create/add/fill/replace/validate,
visual region). The live view is
also the subscribable MCP resource `impresario://inspector/{device}/view`.
Errors are structured for agent recovery (`AMBIGUOUS_COLUMN`, `STALE_REF`,
`NOT_INSPECTABLE`, `FLUTTER_SEMANTICS_OFF`, `CONFLICT`, `DEVICE_BUSY_READONLY`).

### 4.4 Flutter

- Layer A: accessibility semantics with detection, `FLUTTER_SEMANTICS_OFF`
  diagnosis and web placeholder activation.
- Layer B: opt-in `sdk/flutter/impresario_flutter` package
  (`ensureSemantics`, `ImpresarioTag`, `ext.impresario.snapshot`, loopback
  bridge); host adapter prefers the bridge and falls back to Layer A with
  backoff. Android bridge port forwarding is wired; iOS/desktop use
  `IMPRESARIO_FLUTTER_BRIDGE`; web stays Layer A only.
- Widget enrichment (`widget_type`, `widget_key`, `source_location`) is
  in-package, opt-in (`include_widgets`), debug/profile-only; source locations
  are debug-only.
- Visual fallback: `POST /api/visual/region` and MCP `inspector_region_locator`
  normalize a logical-pixel rectangle to a fragile `region=` locator. No OCR or
  template hash is implemented or claimed.
- Host UI hint: `/api/status` includes the resolved `bridge_endpoint` when a
  bridge endpoint is configured or forwarded; the device card and Session tab
  show the active layer and endpoint. Covered by the Rust endpoint unit test and
  the mock-API `flutter-bridge.spec.mjs` spec; no device acceptance is claimed.

### 4.5 Leases and conflicts

File leases coordinate runs and the inspector without a resident broker:
the inspector holds `jobs/leases/inspector.<device>.json`; runs keep
`<device>.json`. `inspector.run_conflict`:

- `readonly` (default): inspection stays live, input is rejected with
  `LEASE_READONLY` (HTTP 409) and the SPA shows a read-only banner.
- `exclusive`: the inspector detaches on its next tick.
- `block_run`: `lease::available` is false and runs cannot acquire the device.

Both sides still open their own device connection; shared sessions/resident
scheduler remain out of scope.

## 5. Platform support matrix

| Platform | Acquisition | Events | Input | Evidence |
|---|---|---|---|---|
| web / webOS / Tizen | Connector CDP viewport script; same-origin iframe nesting; cross-origin opaque | `Runtime.addBinding` push via `MutationObserver` and listeners; polling fallback | Tap/type/scroll/key/swipe, JS keys, hide keyboard | Fixture suites + LG webOS TV 2026-12-01/02, Samsung Tizen STC TV 2026-12-08 and 2026-12-20 (`/api/screenshot` returned `NO_SCREENSHOT` on 2026-12-17, valid PNG on 2026-12-20) |
| Android / Android TV | UiAutomator viewport capture; `resource-id` → testid; Compose `testTagsAsResourceId` | Poll at `inspector.fps` | Tap/type/scroll/focus/Select/keyboard hide; D-pad | Galaxy A51 and Android TV 2026-11-15/16; Layer B A51 2026-12-02; switching Android TV 2026-12-13; CI-artifact TV pass with notifications/settings/activate 2026-12-20 |
| iOS / tvOS | XCUITest runner viewport snapshot; device-first OS target (SpringBoard/PineBoard) | Fingerprint polling | D-pad/focus/Select, type (tvOS keyboard-focus fix #66), scroll, Home/System Settings | iPhone/tvOS 2026-11-15/16; Apple TV switching/settings 2026-12-13; CI-artifact device-first/launch/Settings pass 2026-12-20 |
| Flutter | Layer A semantics / Layer B bridge / widget enrichment / visual fallback | Same as host platform | Same as host platform | Android A51 harness 2026-12-02; Flutter web Layer A host-browser 2026-12-18; iOS QA harness Layer B 2026-12-23 (INS-R1) |

Known platform limits: Android WebView DOM content is bridged over the app's
`@webview_devtools_remote_<pid>` DevTools socket through CDP (INS-R7,
2026-12-29) and merged under the native WebView node as `context=WEBVIEW` nodes
with scaled geometry; input targeting those nodes is routed through CDP (tap,
type, scroll, swipe, focused ref-less type) while key/keyboard input stays
native. A non-debuggable WebView keeps its native accessibility subtree and
records `WEBVIEW_NOT_DEBUGGABLE`; a failed bridge records
`WEBVIEW_UNAVAILABLE`. Apple WKWebView nodes (`raw.type == "webView"`) are
detected and keep the native accessibility subtree with `WEBVIEW_UNAVAILABLE`
only: no WebKit remote-inspector bridge is implemented, tvOS has no WebKit and
no iOS device was available (I-263). Cross-origin web frames stay opaque;
Apple has no push events.

## 6. Open decisions and constraints

- **v1 deviations** (still in force): dedicated inspector process instead of a
  resident master service; JSON+SSE instead of protobuf-over-WebSocket; unary
  `Snapshot`/`Input`/`Watch` RPCs instead of bidi `Session`; the embedded SPA
  is built from TypeScript + Preact + Vite source and committed flat assets
  (I-240, superseding I-223's hand-written no-build choice); file leases
  instead of shared device sessions; Flutter layered support.
- **Locator extension** is additive (`role=`, `testid=`, `within(...)`, `>>`),
  implemented under the “implement” directive; existing `prefix:value` scene
  cells and legacy selectors remain parseable and byte-preserving.
- **Column keys are platforms**, not actors; duplicate platform columns are a
  parser error. Same-platform devices return `AMBIGUOUS_COLUMN` instead of
  guessing; actor-qualified columns remain an owner decision if ever needed.
- **Run-vs-inspector default** is `readonly`.
- **Inspector SPA stack** is TypeScript + Preact + Vite with committed flat
  embedded assets (I-240, 2026-12-17, RD-6 / INS-R14), superseding I-223's
  hand-written no-build constraint. The scene authoring flow and safety rules
  are unchanged; the bundle stays CSP-safe and embedded, and the `inspector
  UI` CI job rebuilds it and rejects committed-asset drift.
- **Visual fallback** is template-only and fragile; no OCR/template hash.
- **Android/Apple scenes**: canonical `LOCATOR` cells execute through the shared
  matcher (connector rewrites to unique CSS handle; native runs rewrite to
  `NODE_REF` with revision validation and bounded re-resolution).

## 7. Workstreams (gated after `REMAINING-TASKS.md`)

| ID | Workstream | Status | Notes / acceptance |
|---|---|---|---|
| RD-1 | Shell and design system redesign (app bar, rails, stage, tabbed panel, status bar, tokens, dark/light, responsive) | **Done 2026-12-14** | Replaced the single scrolling column layout; verified by local syntax/ID checks and headless-Chrome smoke/captures |
| RD-2 | Declutter primary surfaces; move diagnostics to Session tab | **Done 2026-12-14** | Workspace/URL/session/rev/acquisition/raw moved to Session; left card shows device state only |
| RD-3 | Command palette, shortcuts dialog, theme toggle, details tabs, tabbed inspector | **Done 2026-12-14** | `Ctrl+K`/`?`/`F`/`/` and tab switching covered by local smoke |
| RD-4 | Locator lab and scene studio presentation | **Done 2026-12-14** | Structured results, ranked candidate cards, full-panel scene composer; scene flow smoke still green |
| RD-5 | Documentation consolidation into `INSPECTOR.md`; retire old inspector docs | **Done 2026-12-14** | `TASK-INSPECTOR.md` and `INSPECTOR-NOTES.md` deleted; `REMAINING-TASKS.md` §1 moved here with non-inspector sections preserved |
| RD-6 | Committed Playwright suite against the mock server + SPA stack migration (TypeScript/Preact-or-Solid/Vite) | **Done 2026-12-17** | Playwright suite committed under `crates/impresario-master/tests/inspector-ui` (shell, palette/shortcuts, search, scene authoring, axe accessibility, Linux visual baselines) and the SPA migrated to TypeScript + Preact + Vite under `crates/impresario-master/spa/` with committed flat assets and CI typecheck/build/stale-asset gate (I-240, PR #89). Extended 2026-12-18 with mock-UI device-switching/re-attach, input/freeze/read-only and locator-lab specs. Mock-UI checks only: no device acceptance and no screen-reader pass |
| RD-7 | Device validation of the redesigned shell with the CI Windows artifact | **Done 2026-12-22** (live browser-shell passes on Android TV, Android phone, Tizen, LG webOS, Apple TV and iPhone 2026-12-21/22) | CI `d46b3c0` validated Android TV and Tizen; CI `ba4f5c7` (Windows + Android APKs) added Android phone device-first attach and live browser-shell 10/10 (plus stub launch/activate and notifications/Settings) and the Tizen alias re-attach; PR #126 CI `50784330237` fixed legacy LG SSH and validated webOS inspector attach, locator, live browser-shell 10/10 and `stub-alt` re-attach. The Apple session/profiles were renewed 2026-12-21 (PR #130 CI artifact `D690CB44...A6F1583`; tvOS profiles expire `2026-12-28T12:45Z`, iOS profiles `2026-12-28T12:46Z`); Apple TV passed `device check`, device-first inspector attach (29 nodes rev 1, layer `a`, 1920x1080 PNG 2,871,357 bytes) and live browser-shell 10/10 (`testid=ic_logo` unique/visible/stable, no dialogs/errors) then detached cleanly. A 2026-12-22 retry with master CI `75d450a` reproduced the remaining gaps: Tizen `device check` passed twice but `youtube` re-attach failed (`SDB` `early eof`/`10054` and `device closed 'shell:0 debug 9Ur5IzDKqV.TizenYouTube' before OKAY`), `stc-tv` re-attach also failed 503 `os error 10054`; LG webOS `device check` passed, `stub` attached 28 nodes rev 1, `/api/app browser` 409, `/api/attach browser` 503 `expected exactly one page target, found 0`, `stub-alt`/`stub` re-attach 200 (rev 2/3) and detach 200; iPhone `192.168.93.14` was still unreachable (ICMP and TCP 49152). On 2026-12-22 the iPhone (UDID `00008101-0016506A0CD0001E`) was re-paired at `192.168.93.21` and passed iOS/SpringBoard validation with master CI `521ac48` Windows artifact and `ios-aa5eb77` products on production `stc tv` (`net.gadm.tv`, no stub): app-based attach/search/type/Settings/notifications refusal/live-TV player overlay and clean detach; device-first Home attach (245 nodes rev 1) and STC TV follow foreground (49 -> 52 nodes), background/activate/terminate, locators, live browser-shell 10/10 on STC TV (Home 9/10 helper-suggestion condition, no errors) and clean detach. Remaining INS-R15 gaps: Tizen real cross-app YouTube attach and a real second webOS app (`browser` returned 0 CDP page targets). On 2026-12-22 the iPhone was updated to iOS 27.3.1 (`24C101`), the missing `24C101` DDI assets were imported from the generic `27B52` set, and Netflix (`com.netflix.Netflix`) was installed; with the same CI `521ac48` Windows artifact and `ios-060d1d9` products, device-first no-`--app` validation (Home, Settings, notifications 503, production STC TV profile/Home/Search/type, Netflix welcome/Sign In screen, app switching, live browser-shell 10/10), `/api/attach` switching between `stc-tv` and `netflix` (new session IDs), device-first reattach, and fresh `--app netflix`/`--app stc-tv` starts all passed and detached cleanly. Netflix was not signed in (no credentials), so authenticated Netflix browsing/streaming is not claimed. Evidence in §8.1 / `target/device-setup/live-20261221b/evidence/`, `target/device-setup/live-20261222/evidence/ios-521ac48/` and `target/device-setup/live-20261222b/evidence/ios-osupdate/`. On 2026-12-24 the master CI `51412319009` artifact (`af8f06f`) verified Apple TV/Tizen/webOS `device check`, renewed tvOS/iOS profiles through `2026-12-31T12:04Z`-`12:05Z` after restoring the iPhone UDID pairing alias, and reproduced the Tizen `youtube` 503 SDB auth `10054` and webOS `browser` 503 `expected exactly one page target, found 0` gaps while recovery attaches/detach returned 200 (evidence `target/device-setup/live-20261224/evidence/`). On 2026-12-27 the installed 1.0.0 binary also passed an 11/11 live Playwright browser-shell check against the real LG webOS `stc-tv` developer app (`com.intigral.webtv`); see INS-R15 and the 2026-12-27 entry in section 8.1 |
| RD-8 | Accessibility audit (keyboard traps, focus order, screen-reader labels, RTL labels in details/tree) | **Done 2026-12-16** | `tests/accessibility.spec.mjs`: axe scans in both themes (four panels, scene table, palette, shortcuts), Tab/Shift+Tab traps with Escape close and focus restore, tablist arrow/Home/End roving tabindex, focusable tree rows with `aria-selected`/`aria-level`/`aria-expanded`, labelled search inputs and raw-JSON region, contrast-token fixes, and RTL-safe (`unicode-bidi: plaintext`) names/values. Automated only: no screen-reader pass. PR #83 |
| RD-9 | Visual-regression snapshots for the mock UI (dark/light, elements/locators/scenes/session, mobile) | **Done 2026-12-16** | `tests/visual.spec.mjs` captures the four panels in both themes, palette and shortcuts, and the narrow stacked layout (top plus an inspector element capture). 14 committed `-linux.png` baselines are generated on the CI `ubuntu-latest` runner with pinned Chromium; non-Linux runs skip unless `IMPRESARIO_VISUAL_LOCAL=1`. The captures exposed and fixed two narrow-layout defects (sidebar `flex-shrink` to 1px, appbar flex-basis overlap). PR #85 |

## 8. Inspector backlog (migrated from `REMAINING-TASKS.md` §1)

Open items first; completed items are kept as one-line evidence records.

| ID | Item | Status / next action |
|---|---|---|
| INS-R7 | Android WebView bridge and Apple WKWebView bridge | **Android done; Apple degradation-only (2026-12-29, PR #166, I-263).** Same-origin web iframe traversal was already CI-verified. Android WebView content is now bridged over CDP: `/proc/net/unix` discovers `@webview_devtools_remote_<pid>` for the attached package, the native ADB transport forwards `localabstract:` to a loopback port, the connector's inspector script snapshots the WebView page, and the DOM is merged under the native WebView node as `context=WEBVIEW` nodes (mapped ids `1<<48 + slot*1<<36 + dom_id`, bounds scaled into the WebView rect) with native WebView descendants replaced on success. Input targeting a merged ref routes tap/type/scroll/swipe through the same CDP session (focused ref-less type resolves the focused WEBVIEW node; key/keyboard stay native). No debuggable socket records `WEBVIEW_NOT_DEBUGGABLE`; bridge failures record `WEBVIEW_UNAVAILABLE`; both keep the native subtree. Apple WKWebView nodes (`raw.type == "webView"`) are detected and record `WEBVIEW_UNAVAILABLE` without a WebKit bridge (tvOS has no WebKit; no iOS device was used per user instruction). Device validation on the Android phone (Realme RMX3997, Android 16) with CI run `52565053010` artifacts passed: 6 `context=WEBVIEW` DOM nodes, locator verify (`testid` and `context=WEBVIEW`), tap-by-ref (`webview-taps=1`), type-by-ref and ref-less type, native Back + re-entry, and detach cleanup with no lingering forward listener/process. Degradation paths remain unit-tested only (no non-debuggable WebView app on the device; tvOS has no WebView). Evidence: §8.1 and `target/device-setup/ins-r7-20261229/evidence/` |
| INS-R11 | Appium Inspector baseline and full device benchmark | **Deferred**: no Appium/device baseline available; only the mock core benchmark exists. Run on real hardware when available |
| INS-R13 | Owner review of `CLI.md`, `WEB.md`, `MCP.md`, `INSPECTOR.md` | **Deferred**: owner review |
| INS-R14 | Committed Playwright suite + SPA stack migration | **Done** = RD-6 (2026-12-17). The suite lives in `crates/impresario-master/tests/inspector-ui` (shell, palette/shortcuts, search, scene authoring, device switching/re-attach, input/freeze/read-only, locator lab, axe accessibility and Linux visual baselines against the mock API), with `check-ids.mjs`/`check-assets.mjs`; the SPA source is TypeScript + Preact + Vite under `crates/impresario-master/spa/` with committed flat assets and CI typecheck/build/drift checks in the `inspector UI` job (I-240, PR #89). The 2026-12-18 mock specs are UI regression only and do not close any device acceptance gap (RD-7/INS-R15) |
| INS-R15 | Device-first sessions and cross-platform system actions | **Done 2026-12-27** (LG webOS real second-app and Tizen signing/cross-app gaps closed): Android TV/Tizen pass 2026-12-21 on CI `d46b3c0` (incl. 10/10 live browser-shell on both; Tizen cross-app YouTube still failed at `0 debug` and recovered to `stc-tv`). Second 2026-12-21 pass on CI `ba4f5c7` Windows + Android APKs: Android phone (`192.168.93.76`) device-first attach, Home launcher, locator verify, `stub` launch, 10/10 live browser-shell, notifications/Settings and `stub` activate/clean detach; Tizen alias `stub-alt` re-attach succeeded on retry after 503 SDB `early eof`. PR #126 (merged `0047253`) enabled NISTP ECDH/AES-CTR for legacy webOS SSH; with its CI artifact, LG webOS (`192.168.93.35`) passed `device check`, `stub` attach 28 nodes/locator/114,827-byte PNG/10/10 live browser-shell, `/api/app` 409 -> `/api/attach` `stub-alt`/`stub` 200, and detached; real second app `browser` returned 503 with 0 CDP page targets. Apple TV API pass 2026-12-20 was blocked by expired profiles; the session and profiles were renewed 2026-12-21 (iOS profiles with stub expire `2026-12-28T12:46Z`, tvOS `12:45Z`), and Apple TV `appletv` then passed `device check`, device-first inspector attach (29 nodes rev 1, layer `a`, 1920x1080 PNG 2,871,357 bytes) and live browser-shell 10/10 (`testid=ic_logo` unique/visible/stable, 24 rows, no dialogs/errors) and detached cleanly. iPhone `192.168.93.14` remained unreachable before the 2026-12-22 pass; the iPhone was then re-paired at `192.168.93.21` and passed iOS/SpringBoard device-first attach, background/Home (245 nodes), STC TV follow foreground, Settings, notifications refusal (designed 503 `UNSUPPORTED_ACTION`), app ops, locators and live browser-shell 10/10 on production `stc tv` (`net.gadm.tv`, no stub) with master CI `521ac48` Windows artifact and `ios-aa5eb77` products, then detached cleanly; `netflix` (`com.netflix.Netflix`) is not installed so Netflix was not tested. On 2026-12-22 the master CI `75d450a` artifact reproduced the same Tizen (`youtube` `0 debug`/SDB failures; `stc-tv` re-attach 503) and webOS (`browser` 503 with 0 CDP page targets; `stub-alt`/`stub` 200 and detach 200) results. Flutter web Layer A host-browser live URL switch passed 2026-12-18 (CI `c5646a4`). At that point remaining: Tizen real cross-app re-attach and webOS real second-app content switch; iOS/SpringBoard is done (evidence `target/device-setup/live-20261222/evidence/ios-521ac48/`). After the 2026-12-22 iPhone update to iOS 27.3.1 (`24C101`, DDI `24C101` imported from `27B52` assets), production `stc tv` (`net.gadm.tv`) and newly installed Netflix (`com.netflix.Netflix`) passed device-first no-`--app` attach/Home/Settings/notifications refusal/app switching, `/api/attach` re-attach/switching between `stc-tv` and `netflix` (each producing a new session ID), device-first reattach, fresh `--app netflix`/`--app stc-tv` starts and live browser-shell 10/10 on STC TV, then detached cleanly; Netflix showed its real welcome/Sign In screen and was not signed in, so authenticated Netflix browsing/streaming is not claimed (evidence `target/device-setup/live-20261222b/evidence/ios-osupdate/`). The 2026-12-24 master CI `51412319009`/`af8f06f` retry reproduced Tizen `youtube` 503 SDB auth `10054` and webOS `browser` 503 `expected exactly one page target, found 0`; `stc-tv`/`stub` recovery attaches and detaches returned 200, profiles were renewed through `2026-12-31T12:04Z`-`12:05Z`, and the iPhone was unavailable (ping failed); evidence `target/device-setup/live-20261224/evidence/`. On 2026-12-27 (installed 1.0.0 binaries, no local build; evidence `target/device-setup/live-20261227/evidence/`, `SUMMARY.md`) the LG webOS real second-app gap was closed on `lg-webos` (`192.168.93.35`) using the real installed developer app `com.intigral.webtv` (`stc-tv`): `dev/listApps` showed only `com.impresario.stub` and `com.intigral.webtv` inspectable while built-in `com.webos.app.browser` still exposed 0 CDP page targets; `stub` attached 28 nodes rev 1, `/api/app stc-tv` 409 designed, `/api/attach stc-tv` 200 (settling 64 nodes rev 14, real `STC stg` page target, 1920x1080 login-screen PNG 1,731,099 bytes), `role=button[name="Explore"]` unique/visible/stable `e31`, live Playwright browser-shell 11/11 checks, return `/api/attach stub` 200 at 28 nodes rev 15 (`role=heading[name="Impresario remote stub"]` `e5`), detach 200; inspector stopped, port 7334 closed. The 2026-12-27 Tizen retry reproduced `youtube` 503 `device closed 'shell:0 debug 9Ur5IzDKqV.TizenYouTube' before OKAY`; direct SDB probes showed STC TV `aMu5lvXNXE.JawwyTV` is the only user-installed/debug-launchable app among 22 (`0 debug` launched it with debug port 39607) and preinstalled YouTube/Browser/Netflix and their numeric app ids reject `0 debug`, so the Tizen cross-app gap was then blocked on a Samsung signing profile (`IMP-SIGN-002`) or a second debug-launchable Tizen app; on 2026-12-27 the guided Samsung login created profile `samsung` for DUID `P7CIFS3MU3C26` (author/distributor valid through `2027-12-27T11:15:26Z`/`:27Z`), `stub` was re-signed/installed (`app install`/`app check` exit 0), and real cross-app re-attach succeeded (`stub` 28 nodes rev 7 -> `stc-tv` 99 nodes rev 16 real Home with `role=heading[name="My profile"]` resolve unique `e96` rev 17 before CDP degradation/`NO_SCREENSHOT`; `stub` again 28 nodes rev 22 with heading verify unique/visible/stable `e5` and 1920x1080 PNG 116,162 bytes; detach 200). Preinstalled YouTube/Browser/Netflix still reject `0 debug` and are not claimed; Tizen uninstall and authenticated STC TV login are not claimed |
| INS-R16 | iOS inspector `type` on unlabeled editable fields | **Done** (2026-12-23, PR #138 `858c86e`, I-251). Found 2026-12-22/23 on iOS 27.3.1: the production STC TV login `text_box` `e31` (parent testid `jawwy.loginSignUp.usernameTextField`, empty identifier/label/title) failed `type` with 422 `ELEMENT_NOT_FOUND`, no-ref 422 `NOT_INTERACTABLE`, and wrapper `e29` 503 timeout once. Fix: captured frame/ancestor resolution plus `hasKeyboardFocus` focus probe and coordinate field-ref focus, without tapping/resolving the live editable element (`858c86e` removed the live element tap that still wedged the driver); non-editable wrapper refs and unfocused no-ref `type` fail fast with honest 422. CI `51282696528` and Apple Xcode `51282696588` passed; validated on the iPhone (iOS 27.3.1, production `net.gadm.tv`, no stub) with CI `858c86e` artifact/`ios-858c86e` products: focused ref/no-ref and unfocused ref `type` all returned 200 and wrote synthetic markers, wrapper/unfocused probes returned 422 quickly, clear+keyboard hide worked, clean detach. Evidence: `target/device-setup/live-20261223/evidence/ios-keyboard-fix-final/` (ignored); §8.1/§11 |
| INS-R17 | iOS inspector `keyboard` dismiss action on screens that do not dismiss on an outside tap | **Done** (2026-12-23, PR #138 `858c86e`, I-251). Found 2026-12-22/23 on iOS 27.3.1: `POST /api/input {"kind":"keyboard"}` returned 422 `NOT_INTERACTABLE` when the STC TV login screen ignored the outside tap while the keyboard `Done` key tap worked. Fix: iOS keyboard visibility is derived from live `app.keyboards`, and hide waits after the outside tap then taps at most one allowlisted `Done`/`Hide keyboard` key (never Return/Go/Search/Send/Next, I-203); idempotent hide returns 200 when already hidden. CI `51282696528` and Apple Xcode `51282696588` passed; validated on device: `keyboard` returned 200 in 10.8 s (keyboard hidden, field value preserved, stayed hidden), idempotent hide 200 in 0.76 s, cleanup stayed hidden, clean detach. Evidence: `target/device-setup/live-20261223/evidence/ios-keyboard-fix-final/` (ignored); §8.1/§11 |
| INS-R1 | Flutter acquisition: package, semantics, host adapter, enrichment, visual fallback | **Done 2026-12-23** (temporary CI Flutter QA harness; iOS Layer B). Layer A/B, widget enrichment and visual fallback are implemented; Android A51 Layer B + visual acceptance passed 2026-12-02; Flutter web Layer A host-browser acceptance (semantics, locator, wrapper tap, visual fallback, screenshot, detach) passed 2026-12-18 with CI artifact `c5646a4`. iOS Layer B acceptance passed 2026-12-23 on the iPhone (iOS 27.3.1) with the CI `591b500` Windows artifact, signing `ios-523d45d`, products `ios-858c86e` and a disposable Flutter 3.47.5 QA harness (CI run `51325249088`, temporary branch, removed after the pass): Layer B attached (`bridge_endpoint: 192.168.93.21:7313`, 11 nodes rev 1), `testid=counter.increment`/`counter.value` resolved/verified unique+visible+stable, wrapper tap-by-ref `e6` changed `Count: 0` -> `Count: 1`, `visual.open` reached the `ExcludeSemantics` page (text absent from tree), `POST /api/visual/region` returned `region=0.2436,0.4028,0.5128,0.2607` (`fragile: true`, `tree_available: true`, 4 overlaps), `/api/screenshot` returned a 1170x2532 PNG (388,766 bytes), detach 200, fresh inspector attach on Layer B (new session), app terminate -> Layer A, same-process `/api/attach` returned a new Layer B session, final detach 200. Recorded limitations: one-pass signing of the nested Flutter frameworks produced an invalid outer seal (`0xe8008017`) and was worked around with the existing two-pass signing path; same-process reattach/fresh attach over the still-running packaged QA app stalled in package installation and was recovered by `app uninstall` + fresh `app install` followed by terminating the app before the next `/api/attach`. Web has no Layer B bridge (`dart:io` no-op); web widget enrichment untested. Evidence: `target/device-setup/live-20261223/evidence/ios-layerb/` (`SUMMARY.md`) |
| INS-R2 | Shared sessions, leases, scheduler preemption | **Done** for file leases: `readonly`/`exclusive`/`block_run`, HTTP 409 `LEASE_READONLY`, status/SPA surfacing. Shared device sessions/resident scheduler out of scope |
| INS-R3 | In-page push binding instead of polling | **Done**: ES5 `MutationObserver` + listeners → `Runtime.addBinding`; connector `Watch` long-poll; polling fallback |
| INS-R4 | Runner execution of canonical `LOCATOR` cells | **Done**: web/webOS/Tizen connector rewrite to unique CSS; Android/Apple master-side snapshot + `NODE_REF` with revision validation; hardware-accepted Android, tvOS execution awaits profile renewal |
| INS-R5 | MCP view resource/subscription | **Done**: `impresario://inspector/{device}/view` list/read/subscribe/unsubscribe |
| INS-R6 | Post-commit locator verification and scene file watching | **Done**: commit verifies written cells; open scenes poll SHA-256 and emit SSE scene updates; stale revisions refused |
| INS-R8 | Android helper/Compose specifics and TV D-pad | **Done in code + A51 validation**: APKs built in CI; `resource-id`→testid mapping; TV focus model; D-pad in SPA |
| INS-R9 | Android inspector hardware acceptance | **Done** 2026-11-15 (phone and TV) |
| INS-R10 | tvOS inspector hardware acceptance | **Done** 2026-11-15/16 (snapshot, screenshot, focus/input, type, keyboard hide) |
| INS-R12 | Anti-breakage gates | **Done**: `buf lint`/`buf breaking` CI job; 2,000-node p95 run-path latency gate; old/new handshake matrix; locator completion/hover in LSP and TS front end |

### 8.1 Device evidence kept for acceptance

- **Android WebView bridge device validation (2026-12-29, PR #166, I-263):**
  no local build. Used the Windows CLI/connector artifact and same-run Android
  APKs from manual CI run `52565053010` at PR head `89bfde3`:
  `impresario.exe` SHA256
  `6BD1CA98D28D6B6C9CF365282AD1CBC556BA30B82A9AB132DD376CE3F33A5BF4`,
  connector `7AF32445F1092668CFAE9188DAD16CA73FA72EBA5B8644A380F840FCE696CF07`;
  `agent-debug.apk` `9F6065AEFE36B9E9FBFBF259736AD0E8F48FE4155C041859F77DA568D3494B4B`,
  `agent-instrumentation-debug.apk`
  `E6B64EF416BD97F49976A181C614C4BBE1EC303801F5446F90B8161329FB3E1F`,
  `agent-target-stub-debug.apk`
  `2AEC1C3E1BBED9C12731CF08CB6B1FD33A8C80BC9C65FED28EB828D4D8827EAC`.
  Device `android-phone` (`10.85.185.196:38721`, wireless-debugging connect
  port found through mDNS `_adb-tls-connect._tcp` after native
  `impresario device pair`; pairing code not recorded), Realme RMX3997,
  Android 16 (`device check --refresh` exit 0, 720x1604 @2x, UiAutomator2).
  Inspector `--device android-phone --app stub --port 7341` attached 19 nodes
  rev 1; tapping the home WebView row (`testid=stub_scenario_webview`) settled
  rev 4 at 16 nodes with 0 degraded entries: 10 native nodes plus 6
  `context=WEBVIEW` DOM nodes (`source_path` `webview:0`) under the native
  WebView container, including heading, button, count, text box and echo.
  Locator verify `testid=webview-heading` and
  `role=heading[name="WebView scenario"][context=WEBVIEW]` returned count 1,
  unique/visible/stable (`e281474976710658`). Tap-by-ref on
  `testid=webview-button` `e281474976710659` returned HTTP 200 rev 5 and
  changed `webview-count` to `webview-taps=1`; tap-by-ref on
  `testid=webview-input` rev 6 then type-by-ref `ins-r7` HTTP 200 rev 7 gave
  value `ins-r7` and echo `webview-echo:ins-r7`; ref-less `type -nr` returned
  HTTP 200 rev 8 and appended to `ins-r7-nr` (echo `webview-echo:ins-r7-nr`,
  `focused=true`). Key `back` stayed native and returned home (19 nodes,
  0 WEBVIEW, 0 degraded); re-entering the WebView bridged 6 DOM nodes again
  at rev 12. Screenshots: 58,780 and 60,736-byte PNGs. While bridged the
  inspector PID listened on 7341 (inspector), 53881 (agent) and 53908
  (WebView DevTools forward); `POST /api/detach` returned HTTP 200
  (`attached:false`, nodes 0), left only 7341 (the cached WebView forward was
  released), the inspector was stopped, port 7341 closed and no
  `impresario*` processes remained. Not device-triggered: the
  `WEBVIEW_NOT_DEBUGGABLE`/`WEBVIEW_UNAVAILABLE` degradation paths (the stub
  WebView activity enables WebContents debugging and no non-debuggable
  WebView app was available) and the Apple WKWebView degradation path (tvOS
  only, no WebKit; no iOS device) remain unit-tested only. Evidence:
  `target/device-setup/ins-r7-20261229/evidence/` (ignored, `SUMMARY.md`,
  snapshots, locator/input responses, listeners, screenshots, SHA-256 list).
- **iOS inspector P0 fixes and partial device validation (2026-12-28, PR #158,
  I-261; device network lost mid-pass):** iPhone13,2, iOS 27.3.1 (`24C101`),
  UDID `00008101-0016506A0CD0001E` at `192.168.93.21`, production `stc tv`
  (`net.gadm.tv`, no stub), signing `ios-523d45d`, Apple Xcode `52243563066`
  products imported as `ios-p0-20261228`. Manual CI `52243604274`
  (`build_windows_artifact=true`) Windows artifact: `impresario.exe` SHA256
  `6B59297A2D37FD9EBD0B2988623929AF6E6EA9677828B15C7982B31CF3540ECC`,
  connector `DFE5034E6327DFF108A117336C4096B28F5EBF19880D6F8FDAFFD9C332D13342`;
  no local build. PR #158 CI `52243563065` (all jobs and `all checks`
  success) and Apple Xcode `52243563066` passed at the original
  device-validation commit `d7747e7`; after rebasing on master and adding the
  numpad fallback, PR #158 merged as `462d593` with CI run `52349699005`
  (all jobs and `all checks`) and Apple Xcode `52349699027` (Swift wire and
  unsigned tvOS/iOS build) green. The dependency audit failed only on the
  newly published `RUSTSEC-2026-0724` (zbus 5.19.0/6.6.0), fixed by PR #159
  merged as `045c349` (zbus 5.19.1/6.9.0). Device `device check iphone` passed; after uninstalling the
  stale old-team host app, the clean install was blocked by iOS's untrusted
  developer prompt until the user trusted Apple Development
  `devkilany@gmail.com (862DVHG94S)`. Inspector `--device iphone --app stc-tv
  --port 7311 --plain` attached first attempt to session
  `8294c80c-d84c-4eb8-9e6e-c5060d54b030` (40 nodes rev 3, production login).
  Verified only through inspector HTTP API (credentials supplied at runtime,
  redacted): Landline/Baity 5G tab tap 200; login `text_box` `e31` tap 200
  (1664 ms, keyboard open, node reported `focused=false`); direct-ref `type`
  200 (2156 ms, field `value` matched); new `{"kind":"clear","ref":"e32"}`
  200 (3588 ms, field emptied); keyboard Delete key tap 200 (1660 ms, no
  503); no-ref `type` 200 (1811 ms, matched); Login button tap 200 -> numeric
  OTP/PIN screen (`jawwy.login.pincodeView`, 57 nodes rev 18); four numeric
  keyboard key taps returned 200 (1406-1648 ms) and advanced to `Who's
  watching?` (47 nodes rev 25, profiles `default`/`kids`/`ab`); default
  profile cell tap 200 (4769 ms, no hittability abort, promo overlay); promo
  Close 200 -> production Home 213 nodes rev 30; `testid=jawwy.homeheader.logo`
  resolve/verify unique/visible/stable `e19`; screenshot 200 `image/png`
  2,203,200 bytes (`home.png`); Search tab tap 200 (3332 ms, 118 nodes rev
  31); search field tap 200, no-ref `type test` 200 (2078 ms) -> real results
  (`Mintaqa Amina: Medical Test`, `Beta Test`, `Goat Girl: Put To The Test`,
  etc., 135 nodes rev 34); clear on search 200 (4142 ms); direct-ref `type`
  `test` 200 (3128 ms); `{"kind":"keyboard"}` 200 (9802 ms, keyboard hidden,
  rev 40). The network then dropped (`Test-Connection 192.168.93.21` false);
  before local cleanup `/api/status` reported `attached=false`, `nodes=0`,
  `app=null` and `error="the device runner stopped: XCUITest run: test runner
  disconnected before the test plan completed; the inspector detached to
  recover. Re-attach to retry"` (`status-after-network-loss.json`), evidencing
  the dead-runner auto-detach path. Local inspector stopped, port 7311
  closed. **Not verified (device offline):** full non-DRM production flow
  (Live TV EPG/player overlay, content detail, Downloads, More/My
  Account/Settings, notifications designed 503, app switches, background/
  activate/terminate, device-first attach, clean detach and final device
  check); input-timeout auto-detach and post-timeout reattach (#153); fresh
  reattach after handshake timeouts (#154); and numeric-keyboard `type` via
  the new iOS app-target fallback added after the network loss. Issues
  #150/#153/#154 were closed by the PR #158 merge, but this full pass remains
  unverified because the device stayed offline. Evidence:
  `target/device-setup/ios-p0-20261228/evidence/` (ignored, `SUMMARY.md`,
  `home.png`, `status-after-network-loss.json`, logs).
- **LG webOS second-app and Tizen signing/cross-app validation (2026-12-27,
  installed 1.0.0 binaries, no local build):** installed `impresario.exe` SHA256
  `1786FBC80A1E45D972F5F5E6D2653A16FCF2287B2F93608CCDF45A236E33D561` and
  `impresario-connector.exe` SHA256
  `AF2A43947AC8FD9BE94AA0AFFED87CAEEC822F1D759132F9503F1F3E0D67C6BE`
  (`master-20261225` release line, `C:\Users\user\.impresario\bin\`).
  `device check` passed for `appletv` (after renewing the `default` tvOS
  profiles through `2027-01-03T09:05:40Z`-`:42Z`, identity
  `14737F87C0645B68831D9AA806AAAADF` reused), `samsung-tv` (Tizen 9.0, DUID
  `P7CIFS3MU3C26`; initially the expected `IMP-SIGN-002` warning, then passed
  again after profile `samsung` covered the DUID) and `lg-webos` (expected
  `/deviceInfo` denial warning); iPhone `192.168.93.21` did not ping and no
  iPhone validation was attempted. LG webOS `lg-webos` (`192.168.93.35`):
  built-in `browser` again had no CDP page target (`/json/list` `[]`,
  `Target.createTarget` `Not supported`, URL launch still `[]`), and
  `dev/listApps` showed exactly two inspectable developer apps,
  `com.impresario.stub` and `com.intigral.webtv` ("stc tv"). With the temp
  `stc-tv` app def extended with `webos.id: com.intigral.webtv`, inspector
  `--device lg-webos --app stub` (port 7334) attached `stub` (28 nodes rev 1,
  settled, layer `a`, session-1, 1920x1080 PNG 114,827 bytes);
  `POST /api/app {"app":"stc-tv","op":"launch"}` returned the designed 409
  `APP_SWITCH_REQUIRES_ATTACH`; `POST /api/attach {"device":"lg-webos",
  "app":"stc-tv"}` returned 200 (`attached: true`, `app: "stc-tv"`, first 1
  node rev 2, settling to 64 nodes rev 14, `degraded: []`, settled, layer
  `a`). Direct port 9998 `/json/list` showed the real page target `STC stg` at
  `file:///media/developer/apps/usr/palm/applications/com.intigral.webtv/www/index.html#/intro-page`;
  `/api/screenshot` returned a 1920x1080 PNG of the real STC TV login screen
  (1,731,099 bytes). `role=button[name="Explore"]` resolved/verified count 1,
  unique, visible, stable at `e31` rev 14. A live Playwright browser-shell
  check against the real inspector passed 11/11 checks: boot (22 visible tree
  rows, "64 nodes"), locators/scenes/session/elements tab switching, Session
  panel attached `lg-webos`/`stc-tv` session-1, node selection (4
  suggestions), `role=button[name="Explore"]` resolve/verify count 1 unique
  visible stable `e31` (1 match link/row), clear matches, filter "Explore" ->
  9 shown of 64 nodes, `Shift+Esc` back to 22 rows, command palette theme
  light -> dark, shortcuts `?` `aria-modal` + Escape, zero prompt/confirm/dialog
  calls, zero page errors and zero unexpected console errors (1 expected 422
  from the SPA auto-resolve of `css=body:nth-of-type(1)`).
  `POST /api/app {"app":"stub","op":"launch"}` returned 409;
  `POST /api/attach {"device":"lg-webos","app":"stub"}` returned 200 (28 nodes
  rev 15, settled, layer `a`), `role=heading[name="Impresario remote stub"]`
  verified unique/visible/stable `e5` rev 15 with a 114,827-byte PNG, and
  `POST /api/detach` returned 200 (`attached: false`, `nodes: 0`). The LG webOS
  real second-app content-switch gap is closed on the real installed developer
  app `com.intigral.webtv`; built-in `com.webos.app.browser` remains
  non-debuggable (0 page targets) and is not claimed. Tizen `samsung-tv`
  (`192.168.93.17`): the earlier retry reproduced `youtube` at 503
  `transport error: SDB protocol: device closed 'shell:0 debug
  9Ur5IzDKqV.TizenYouTube' before OKAY`, and direct SDB probes showed only STC
  TV `aMu5lvXNXE.JawwyTV` was user-installed/debug-launchable among 22 apps
  while preinstalled YouTube/Browser/Netflix and numeric ids rejected
  `0 debug`. The guided `sign tizen profile create --name samsung --duid
  P7CIFS3MU3C26 --refresh --timeout 900` flow then completed the Samsung
  browser login (the callback omitted the email so `--email` was supplied) and
  created profile `samsung` (author until `2027-12-27T11:15:26Z`, distributor
  until `2027-12-27T11:15:27Z`, DUID `P7CIFS3MU3C26`); `device check
  samsung-tv` passed, `app install stub --device samsung-tv` re-signed/installed
  `impresario.stub` (exit 0) and `app check stub --device samsung-tv` passed
  (exit 0, profile covers the DUID and is unexpired). Inspector `--device
  samsung-tv --app stc-tv --port 7335` attached `stc-tv` at 66 nodes rev 5
  (STC TV login screen; `/api/screenshot` `NO_SCREENSHOT`); `/api/attach stub`
  returned 200 at 28 nodes rev 7 (1920x1080 PNG 116,162 bytes);
  `/api/attach stc-tv` from `stub` recovered from two transient 503 SDB auth
  `os error 10054` failures and returned 200, settling at 99 nodes rev 16 real
  STC TV Home (`PG Entertainment My profile R18`, `degraded: []`), with
  `role=heading[name="My profile"]` resolve count 1 unique `e96` rev 17
  (subsequent verify returned count 0 and `/api/screenshot` `NO_SCREENSHOT`
  after CDP degraded at rev 21). Re-attaching `stub` returned 200 at 28 nodes
  rev 22 with `role=heading[name="Impresario remote stub"]`
  unique/visible/stable `e5` and a 1920x1080 PNG (116,162 bytes);
  `/api/detach` returned 200 (`attached: false`). This closes the Tizen real
  cross-app gap in `INS-R15`; preinstalled YouTube/Browser/Netflix still reject
  `0 debug` and are not claimed, Tizen uninstall is not claimed, and no local
  build, iPhone validation or authenticated STC TV login is claimed. Cleanup:
  inspector stopped, port 7335 closed, no `impresario`/`impresario-connector`
  processes. Evidence: `target/device-setup/live-20261227/evidence/`
  (`SUMMARY.md`, `webos/`, `webos-stc/`, `tizen/`, `tizen-signing/`; ignored).
- **Live device revalidation (2026-12-24, network restored, iPhone
  unavailable):** master CI `51412319009` at `af8f06f` Windows artifact
  (`impresario.exe` SHA256
  `3DF292F1BC3894873642AE322BCF14591541E8E17C3C4F580875BA029BFAAC39`,
  connector `0462C15669CAC1281EE4A47CEB1A02D469280F339AB0EB19A1C8E5F7C54A9DC4`)
  in `target/device-setup/windows-af8f06f`, no local build. `account status
  --online` verified the stored session; profiles renewed to
  `2026-12-31T12:04Z`-`12:05Z` (tvOS `default` and iOS `ios-523d45d` with stub;
  iPhone UDID pairing alias recreated via `apple import-pair` from
  `192.168.93.21.plist` after the iPhone stopped answering ping). `device
  check` passed for `appletv`, `samsung-tv` (expected `IMP-SIGN-002`) and
  `lg-webos` (expected `/deviceInfo` denial). Tizen `stc-tv` attached (15 nodes
  rev 3 first run, 7 nodes rev 1 second), `POST /api/attach youtube` returned
  503 `SDB authentication failed ... os error 10054`, recovery `stc-tv` 200 (7
  nodes rev 3) and detach 200. LG webOS `stub` attached (28 nodes rev 1),
  `/api/app browser` 409, `/api/attach browser` 503 `handshake rejected:
  expected exactly one page target, found 0: []`, recovery `stub` 200 (28
  nodes rev 2) and detach 200. Evidence:
  `target/device-setup/live-20261224/evidence/` (ignored, `SUMMARY.md`). INS-R15
  Tizen/webOS gaps remain open; no iPhone validation claimed.
- **iOS Flutter Layer B acceptance (2026-12-23, iOS 27.3.1, temporary CI QA
  harness):** iPhone UDID `00008101-0016506A0CD0001E` (`iPhone13,2`) at
  `192.168.93.21`, iOS 27.3.1 (`24C101`); downloaded CI `591b500` Windows
  artifact (`impresario.exe` SHA256
  `7D125E33D7B5ECF446123C54850A589274B6075D20720EECFCF99DBF32BC3EA2`,
  connector `2D87A01DF2EA7C815E280B47CADEFBCB0BEC2442AAF7C688F91BBBDCAE109BC8`),
  signing `ios-523d45d`, products `ios-858c86e`; no local build. A disposable
  Flutter 3.47.5 QA harness (`com.impresario.stub`, CI run `51325249088` on
  `macos-15`, temporary branch `wip/flutter-ios-layerb-handoff`) was signed
  with the existing two-pass path and installed (`app install` 6.1 s). One-pass
  signing of the nested Flutter frameworks had produced an invalid outer
  `CodeResources` seal (`0xe8008017`); the two-pass output passed local seal
  checks. Inspector HTTP run (`IMPRESARIO_FLUTTER_BRIDGE=192.168.93.21:7313`,
  token set, port 7333): attached Layer B (`layer: "b"`,
  `bridge_endpoint: "192.168.93.21:7313"`, 11 nodes rev 1, session
  `babc756a...`); `testid=counter.increment` resolve/verify count 1
  unique/visible/stable; tap-by-ref wrapper `e6` `Count: 0` -> `Count: 1`
  (rev 1 -> 2); `testid=counter.value` verify stable; tap-by-ref `e8`
  (`visual.open`) reached `Visual fallback demo` (rev 4, 7 nodes) with the
  `ExcludeSemantics` target text absent from the tree; region rectangle
  `{x:95,y:340,w:200,h:220}` normalized to
  `region=0.2436,0.4028,0.5128,0.2607` (`fragile: true`, `tree_available: true`,
  4 overlaps); `GET /api/screenshot` returned image/png 1170x2532, 388,766
  bytes (SHA256 `6d581ae...9a2c`), visually the real Flutter green target page;
  detach 200 (`attached:false`, `nodes:0`). Reattach: a first `/api/attach`
  after detach and a fresh inspector attach stalled installing the package over
  the still-running QA app (client aborted after 120 s, status stayed cleanly
  detached; recorded in `14-reattach-aborted-timeout.json`), then `app
  uninstall` (1.57 s) and fresh `app install` (5.92 s) recovered installation.
  Fresh inspector attached Layer B session `8277b989...` (11 nodes rev 1), then
  `/api/app {"app":"impresario-layerb","op":"terminate"}` returned 200 (Layer A,
  `app:null`, 96 nodes rev 2), same-process `/api/attach` returned Layer B
  session `e0e91d6c...` (11 nodes rev 3) and final detach returned 200
  (`attached:false`, `nodes:0`). `T3-R3` was not verified (the bridge connected
  over LAN with no prompt because `com.impresario.stub` already had
  local-network permission; permission reset/on-phone tap still needed);
  `T3-R5`/`T3-R6` remain deferred (no FairPlay asset/certificate or streaming
  credentials; not attempted). Cleanup: inspector stopped, port 7333 closed,
  no `impresario` processes, disposable harness uninstalled, `device check`
  exit 0. Evidence: `target/device-setup/live-20261223/evidence/ios-layerb/`
  (ignored, `SUMMARY.md`, JSON/PNG/logs).
- **iOS keyboard input fix validation (2026-12-23, iOS 27.3.1, production STC
  TV, no stub):** iPhone UDID `00008101-0016506A0CD0001E` at
  `192.168.93.21`; CI run `51282696528` at `858c86e` Windows artifact
  (`impresario.exe` SHA256
  `7D125E33D7B5ECF446123C54850A589274B6075D20720EECFCF99DBF32BC3EA2`,
  `impresario-connector.exe` SHA256
  `2D87A01DF2EA7C815E280B47CADEFBCB0BEC2442AAF7C688F91BBBDCAE109BC8`),
  signing `ios-523d45d`, Apple Xcode `51282696588` products imported as
  `ios-858c86e`; no local build. `device check iphone --plain` passed
  (`device-check.txt`). Device-first inspector (`--device iphone`, no
  `--app`, port 7333) attached on attempt 2 (attempt 1 transient snapshot
  acquisition timeout/gRPC unavailable) to session
  `bddbe4bc-b76f-4987-87dc-20e9bb6c9f3a` on the production STC TV
  (`net.gadm.tv`) login screen. Driven only through the inspector HTTP API;
  synthetic `x`/`y`/`z` markers only. After clearing the pre-existing session
  marker, the A-I probe suite (`probe-log.txt`, `probe-console.txt`) recorded:
  A) no-ref `type` unfocused 422 `NOT_INTERACTABLE` in 1.58 s; B) wrapper ref
  `e29` `type` unfocused 422 in 0.67 s; C) field-ref `e31` tap 200 in 2.12 s
  (keyboard visible, 104 nodes); D) focused field-ref `type x` 200 in 2.47 s
  (value `x`, keyboard settles visible); E) no-ref `type y` 200 in 1.60 s
  (value `xy`); F) `{"kind":"keyboard"}` 200 in 10.84 s (keyboard hidden,
  value preserved, 43 nodes, stayed hidden); G) idempotent `keyboard` 200 in
  0.76 s (unchanged); H) unfocused field-ref `type z` 200 in 3.85 s (length 3
  synthetic markers, inserted at the midpoint-tap caret, keyboard settles
  visible); I) wrapper ref `e30` while focused 422 in 0.65 s (value
  preserved). A fixed 700 ms snapshot omitted the keyboard transiently after
  type before it returned ~1.1 s later; the suite was rerun with polling (no
  hang). Cleanup: right-edge tap + three delete taps + `Done` tap all 200,
  field empty, keyboard hidden, login button visible
  (`cleanup-after-probes.txt`). No credentials were in the environment, so
  production login restoration was not attempted; final screen is the empty
  production STC TV login. Detach HTTP 200, status `attached:false`; inspector
  stopped, port 7333 closed, no `impresario` processes. Evidence:
  `target/device-setup/live-20261223/evidence/ios-keyboard-fix-final/`
  (ignored, `SUMMARY.md`).
- **STC TV login input + keyboard dismissal (2026-12-22/23, iOS 27.3.1,
  production, no stub):** iPhone UDID `00008101-0016506A0CD0001E` (iPhone13,2)
  at `192.168.93.21`, CI `521ac48` Windows artifact (SHA256
  `F907357279BFE464DFB8447F7BEE612DAACA5CD76FDAE540B2761A5FD5F97F9C`),
  signing `ios-523d45d`, products `ios-060d1d9`, workspace
  `target/device-setup/live-20261222/ios-workspace`,
  `inspector --device iphone --app stc-tv --port 7333 --no-tui -q`;
  production `stc tv` (`net.gadm.tv`) login screen. Driven only through the
  inspector HTTP API; no Login tap, synthetic values only. Findings:
  (1) `type` fails on the login `text_box` `e31` (empty identifier/label/title;
  parent testid `jawwy.loginSignUp.usernameTextField`):
  `{"kind":"type","ref":"e31","text":"x"}` -> HTTP 422 `ELEMENT_NOT_FOUND`
  (`the inspector node no longer exists`), no-ref -> HTTP 422
  `NOT_INTERACTABLE` (`no inspector node is focused`), parent wrapper ref
  `e29` -> HTTP 503 `DEVICE_ERROR` (`input action timed out`) once; value
  unchanged; (2) Landline/Baity 5G synthetic `114449876` entered via 9
  inspector coordinate taps on the visible numeric keyboard keys, snapshot
  value matched; (3) Mobile/Email synthetic `qa.test@example.com` entered via
  inspector taps on QWERTY/numeric keys (letters + `.`/`@`), snapshot value
  matched; (4) `{"kind":"keyboard"}` returned HTTP 422 `NOT_INTERACTABLE`
  (`the on-screen keyboard did not dismiss after the outside tap`) in both
  modes and left the keyboard visible; tapping the keyboard `Done` key centre
  (`339.7,756.0`) via `/api/input` tap returned HTTP 200, dismissed the
  keyboard (nodes 105 -> 43) and preserved the value. Field cleaned with
  delete-key taps, keyboard dismissed, final screen empty Mobile/Email login
  (`login-25-final.json`); no login submitted; detach HTTP 200, inspector
  stopped, port 7333 closed, no `impresario` processes. Mid-run the idle
  iPhone went offline; after wake, detached and reattached via `/api/attach`
  (new session `89446afb...`, HTTP 200, 48.7 s) and repeated the email test
  cleanly. An early keyboard-up tap at `y=532` hit the AutoFill bar (field
  moves to `y=323` with keyboard up); the device-stored suggestion was
  cleared via delete taps, not used or recorded, and affected intermediate
  captures were removed. Opened `INS-R16` (`type` on unlabeled editable) and
  `INS-R17` (`keyboard` outside-tap dismiss). Evidence:
  `target/device-setup/live-20261222b/evidence/ios-login/` (ignored,
  `SUMMARY.md`, JSON/PNG/logs).
- **iPhone iOS 27.3.1 update + Netflix re-attach (2026-12-22, production STC
  TV + Netflix, no stub):** the iPhone (UDID `00008101-0016506A0CD0001E`,
  iPhone13,2) was updated to iOS 27.3.1 (`24C101`); the missing `24C101` DDI
  assets were imported from the existing generic `27B52` assets (`impresario
  apple ddi import ... --build 24C101 --plain`; `apple ddi list` showed
  `24C101: complete`, `apple doctor` ready). No local build: master CI
  `51012453681` at `521ac48` Windows artifact (`impresario.exe` SHA256
  `F907357279BFE464DFB8447F7BEE612DAACA5CD76FDAE540B2761A5FD5F97F9C`,
  connector `2FB861DCBD07E8C59819BBF7A769121FD7FFE6831BDAD55B0D63046ED3B019B1`),
  signing `ios-523d45d` (profiles through `2026-12-28T12:46:25Z`-`:28Z`),
  PR #134's `ios-060d1d9` products. `app check` reported production `stc tv`
  (`net.gadm.tv`) and newly installed `netflix` (`com.netflix.Netflix`).
  Device-first (`inspector --device iphone --port 7333 --no-tui`, no `--app`;
  two transient prepare failures `XCUITest run: unexpected response from
  device` retried): initial Settings 164 nodes rev 1, notifications designed
  HTTP 503 `UNSUPPORTED_ACTION`; Home key -> SpringBoard Home 323 nodes rev 3
  (`testid=stc tv` unique/visible/stable `e220`; Home also shows `STC TV
  BETA`), tapped production `stc tv` -> profile picker -> `Test` -> production
  Home 108 nodes rev 58 (`testid=jawwy.homeheader.logo` unique/visible/stable
  `e26`); `/api/app launch netflix` -> real Netflix welcome/Sign In screen 43
  nodes rev 62 (`testid=signInButtonLabelText` unique/visible/stable `e40`; no
  sign-in attempted); in-session activate/background/terminate/launch among
  production `stc tv`, Netflix and Home all HTTP 200 (Home 323 nodes, Netflix
  43, STC TV 39-103); later Settings 155 nodes rev 228, notifications 503, Home
  key, STC TV profile picker -> kids -> `kids_exit_icon` -> profile picker ->
  Search/type `test` returned real results (148 nodes rev 272), Home 245 nodes
  rev 281, live Playwright browser-shell 10/10 (24 rows,
  `testid=jawwy.homeheader.logo`, zero dialogs/page/console/HTTP errors), clean
  detach (200, `attached:false`, `nodes:0`). Reattach via `/api/attach` while
  attached: `{"device":"iphone","app":"stc-tv"}` -> new session
  `0f186353-5e5b-4473-b3ff-998bac1aaef0` (app `stc-tv`, production profile
  picker 39 nodes rev 203, PNG 5,806,500 bytes); `{"device":"iphone","app":
  "netflix"}` -> new session `466ab92d-48be-4b7a-86c7-0b5ac6b2a2bd` (app
  `netflix`, 43 nodes rev 208, real welcome screen,
  `testid=signInButtonLabelText` unique/visible/stable `e40`, PNG 3,736,385
  bytes); back to `stc-tv` -> new session
  `1eb9b5ab-e319-4e80-bcc8-2836232d1caf` (25 nodes rev 215, PNG 5,798,310
  bytes); detach + `{"device":"iphone"}` -> new device-first session
  `df4620ac-5647-411b-8f6c-be2af50914f0` (`app=null`, 25 nodes rev 217); then
  launch netflix -> 43 nodes rev 222 `testid=signInButtonLabelText`
  unique/visible/stable, activate `stc-tv` -> 27 nodes rev 226, background ->
  Home 323 nodes rev 227 `testid=stc tv` unique/visible/stable. Fresh app-based
  CLI starts with the same artifact/workspace/signing/products both attached on
  the first attempt: `--app netflix` (session
  `b2fa5c38-2dbf-4cd3-8f03-29ab8643d2b4`, app `netflix`, 43 nodes rev 842,
  real welcome screen, verify `testid=signInButtonLabelText`, PNG 3,738,611
  bytes) and `--app stc-tv` (session
  `a7ffed87-0f1f-436a-b6a4-b13aaeef836c`, app `stc-tv`, 49 nodes rev 9,
  production profile picker, verify
  `testid=jawwy.ProfileSelectionViewController.collectionViewProfile`, PNG
  2,979,160 bytes); both detached HTTP 200, inspector processes stopped, port
  7333 closed and no `impresario` processes remained. Limitations: Netflix was
  not signed in (no credentials), so authenticated Netflix browsing/streaming
  is not claimed; notifications remain the designed 503. iOS 27.3.1 input
  observations: a profile cell-ref tap timed out while text/coordinate tap
  worked; no-ref `type` returned 422 `NOT_INTERACTABLE` while `type` with the
  textbox ref worked; a coordinate Home-tab tap with the keyboard up opened the
  iOS "Improve Siri & Dictation" sheet, dismissed via `Not Now`, then `Close`
  hid the keyboard and Home returned. Evidence:
  `target/device-setup/live-20261222b/evidence/ios-osupdate/` (ignored,
  `SUMMARY.md`, JSON/PNG/logs).
- **iPhone RD-7/INS-R15 (2026-12-22, iOS 18.7.8, STC TV production, no stub):** master CI
  run `51012453681` at `521ac48` Windows artifact (`impresario.exe` SHA256
  `F907357279BFE464DFB8447F7BEE612DAACA5CD76FDAE540B2761A5FD5F97F9C`,
  connector `2FB861DCBD07E8C59819BBF7A769121FD7FFE6831BDAD55B0D63046ED3B019B1`),
  signing `ios-523d45d` (profiles valid through `2026-12-28T12:46:25Z`-`:28Z`),
  Apple Xcode `50809330439` (`aa5eb77`) iOS products imported as
  `ios-aa5eb77`. No local build. iPhone13,2 iOS 18.7.8 (`22H352`), UDID
  `00008101-0016506A0CD0001E`, re-paired over USB at `192.168.93.21`. Scope:
  production `stc tv` (`net.gadm.tv`, distinct from `STC TV BETA`);
  `netflix` (`com.netflix.Netflix`) `app check` failed at that time (not
  installed; no Netflix icon), so Netflix was not tested in that iOS 18.7.8
  pass (superseded by the iOS 27.3.1 bullet above). App-based (`--app stc-tv`): attach
  loaded 12 -> 50 profile nodes (`testid=jawwy.profiles.editProfile`
  unique/visible/stable `e11`), selected `Test` profile to Home (174 nodes,
  `testid=jawwy.homeheader.logo` unique/visible/stable `e24`, screenshot
  1,390,395 bytes); Search tab + typed `test` returned real STC TV results
  (123 nodes), `/api/input {"kind":"keyboard"}` on that screen returned 422
  `NOT_INTERACTABLE` (outside tap did not dismiss keyboard, honest iOS
  limitation); `/api/system settings` opened Settings (160 nodes rev 14);
  `/api/system notifications` returned designed 503 `UNSUPPORTED_ACTION:
  Notification Center has no reliable XCUITest surface on Apple platforms
  (docs/PARITY.md)`; content detail "حرب الجزر" (2026, PG) opened with
  `jawwy.movieDetail.trailerPlayerView`/`jawwy.VideoPlayerView.
  playerRenderView` and a rent button (no purchase); Live TV tab opened the
  production EPG (212 nodes rev 19) and tapping the player revealed the live
  overlay (229 nodes rev 23) with `jawwy.PlayPauseButton.pauseButton`,
  `jawwy.LiveTvView.liveButton | White` and `jawwy.PlayerOverlay.timeSlider`;
  the protected AVPlayer surface is black in screenshots (no decoded-frame or
  pause/resume claim); live Playwright browser-shell 10/10 (24 rows, zero
  errors); clean detach. Device-first (`--device iphone`, no `--app`):
  attached with STC TV foreground (49 nodes rev 1, screenshot 2,966,810
  bytes); background -> SpringBoard Home (245 nodes rev 7, screenshot
  2,585,404 bytes; `testid=Weather`, `testid=stc tv`, `testid=STC TV BETA`
  unique/visible/stable; tapping production `stc tv` followed foreground STC
  TV at 52 nodes rev 12); device-first live Playwright browser-shell 10/10 on
  STC TV follow foreground (24 rows, `testid=jawwy.profiles.editProfile`,
  zero errors; Home run 9/10 helper-suggestion condition, no errors); Settings
  160 nodes rev 8; notifications same designed 503; app ops background ->
  Home, activate -> STC TV 51, terminate -> Home, activate -> STC TV 50 (all
  200); fresh device-first attach while at Home landed at Home 245 nodes
  rev 1, screenshot 2,585,321 bytes, `testid=stc tv` unique/visible/stable,
  then clean detach (200; `attached:false`, `nodes:0`). Transient failures:
  first device-first prepare `unexpected response from device` /
  `_XCT_initializationForUITestingDidFailWithError:` (retry ok); earlier
  app-based probe session (before switching to production apps) raised
  `Current context must not be nil (NSInternalInconsistencyException)` from
  `XCUIDriver.capture` -> `app.snapshot()`; PR #134 (`c402dae`, PR CI
  `51037576175` and Apple Xcode `51037576168` passed) adds
  `IMPXCUShim.snapshot(_:error:)` around `snapshotWithError:` so a transient
  snapshot failure raises `AgentError` instead of killing `testServe`; the
  iPhone re-validation with the workflow's `ios-060d1d9` products (CI
  `521ac48` Windows artifact) attached device-first to the STC TV live screen
  (212 nodes rev 1), `background` showed Home with live video in
  picture-in-picture (PiP tree 217 nodes rev 2), `terminate` revealed Home
  (245 nodes rev 3, `testid=stc tv` unique/visible/stable `e194`) and detached
  cleanly (no snapshot failure was forced; workflow compile plus regression
  check). Evidence: `target/device-setup/live-20261222/evidence/ios-521ac48/`
  (ignored, `SUMMARY.md`, JSON/PNG/logs).
- **Android/Apple inspector baseline:** 2026-11-15/16 phone/TV runs recorded in
  `docs/STATUS.md` (and git history of the retired session log).
- **Tizen real app:** 2026-12-08 STC TV app (`aMu5lvXNXE.JawwyTV`, Tizen 9.0),
  cold attach 421 ms / 53 nodes, viewport 96–132 nodes after Home; prepare
  hang fixed in `04aa928`; run `20261208-083542-f176` 11/11. `/api/screenshot`
  returns `NO_SCREENSHOT`; signing/install/uninstall blocked by `IMP-SIGN-002`.
- **Live three-TV pass (2026-12-20):** CI Windows artifact from master run
  `50498073262` at `72ade0d` (`impresario.exe` SHA256 `040E4AAE...5B92AF7D`,
  `impresario-connector.exe` SHA256 `A7156DB2...B00EE7DE`), with the Android
  agent APKs from the same run supplied explicitly. No local build was used
  for acceptance. Tizen TV `192.168.93.17` (`samsung-tv`, UA55CU8500UXSA,
  Tizen 9.0, DUID `P7CIFS3MU3C26`): attached `stc-tv`
  (`aMu5lvXNXE.JawwyTV`, 53 nodes rev 3, `degraded: []`), unique/visible/stable
  `role=button[name="Explore"]`, D-pad right input, and `/api/screenshot`
  returned a 1920x568 PNG (926,398 bytes; previously `NO_SCREENSHOT`).
  `/api/app youtube` returned 409 `APP_SWITCH_REQUIRES_ATTACH`; `/api/attach`
  with `youtube` returned 503 SDB `early eof`, and the first `stc-tv` re-attach
  returned 503 os error 10054; after `device check` and retry, `stc-tv`
  re-attached (7 nodes) and detached cleanly. Cross-app re-attach remains
  unverified/failed. Apple TV `192.168.93.19` (`appletv`, AppleTV6,2, tvOS
  26.6.1, DDI mounted): products `current` switched to `tvos-8ef4b84` (the
  prior iOS set preserved as `current-ios-backup-20261220`; profiles expire
  `2026-12-20T10:12:56Z`); device-first attach succeeded (51 nodes), `/api/app`
  launch `stc-tv` (`net.gadm.tv`) opened the STC TV login (59 nodes rev 4),
  unique `testid=jawwy.PreSignUpLoginVC.exploreButton` and
  `role=button[name="Explore"]`, D-pad down input, 1920x1080 PNG screenshot
  (2,271,392 bytes), `/api/system settings` opened Settings (98 nodes rev 9),
  and `/api/app` launch returned STC TV (59 nodes rev 12), then detached.
  Android TV `192.168.93.22` (`androidtv`, G03_4K_GB, Android 11): stale agent
  packages removed, `device check` passed with the CI agent APKs; an initial
  attach that picked up local Gradle APKs was quarantined and is not acceptance
  evidence. With the CI APKs, `stc-tv` (`com.intigral.jawwytv`) attached
  (41 nodes rev 3, `bridge_endpoint:127.0.0.1:53391`), `testid=jb_explore` and
  `role=button[name="Continue"]` unique, `testid=jb_explore` visible/stable,
  D-pad down input, 960x540 PNG screenshot (868,446 bytes); `/api/system
  notifications` opened the notifications panel (53 nodes rev 5),
  in-session `activate` returned STC TV, `/api/system settings` opened Settings
  (48 nodes rev 9, "Network & Internet"), `activate` returned STC TV (41 nodes
  rev 11), and the session detached cleanly. Evidence:
  `target/device-setup/live-20261220/evidence/` (ignored). Device API/session
  evidence only; the 2026-12-21 passes below add live browser-shell runs on
  Android TV, Tizen, Android phone and LG webOS. No install/signing claim.
- **Live Tizen/Android TV pass (2026-12-21):** CI Windows artifact from master
  run `50659615895` at `d46b3c0` (`impresario.exe` SHA256
  `38397E1E...C90BA8`, `impresario-connector.exe` SHA256 `404C6248...C594B3`)
  plus the same run's Android agent APKs supplied explicitly via
  `IMPRESARIO_ANDROID_AGENT_APK` / `IMPRESARIO_ANDROID_AGENT_TEST_APK` /
  `IMPRESARIO_ANDROID_STUB_APK`; no local build was used. Android TV
  `192.168.93.22` (`androidtv`, G03_4K_GB, Android 11): stale differently
  signed agent packages were removed with `devices check androidtv --refresh`,
  `device check` passed, `stc-tv` attached at 41 nodes rev 2 with
  `bridge_endpoint:127.0.0.1:57106` and a 960x540 PNG screenshot (868,462
  bytes). The live Playwright browser-shell pass passed 10/10 checks (boot/tab
  switching/Session/node selection with 5 suggestions/locator
  `testid=jb_explore` count 1 unique visible stable e33/clear/filter `Explore`
  and `Shift+Esc`/palette theme toggle/shortcuts/no dialogs or errors); D-pad
  `down`, `/api/system` notifications (53 nodes rev 3, PNG 1,055,119 bytes),
  in-session `activate`, Settings (50 nodes rev 6), return `activate` (41 nodes
  rev 10) and detach succeeded. Tizen TV `192.168.93.17` (`samsung-tv`,
  UA55CU8500UXSA, Tizen 9.0, DUID `P7CIFS3MU3C26`): `device check` passed with
  the `IMP-SIGN-002` warning; initial SDB auth `os error 10054` was recovered
  by `device check` + inspector restart, attaching `stc-tv` (99 nodes rev 5,
  1920x1080 PNG 1,978,680 bytes). Cross-app re-attach failed again
  (`APP_SWITCH_REQUIRES_ATTACH`, then 503 `os error 10054`/`early eof`,
  including a `stc-tv` retry), recovered with another `device check` + restart.
  The live Playwright browser-shell pass passed 10/10 checks (24 tree rows,
  tabs, Session, 4 suggestions, `role=heading[name="My profile"]` count 1
  unique visible stable e96, clear, filter `My profile` 11 rows + `Shift+Esc`,
  palette theme toggle, shortcuts, no dialogs/page errors; one expected 422
  from the SPA auto-resolve of `css=body:nth-of-type(1)`). The Tizen CDP
  channel intermittently degraded to 0 nodes with `UTF-8 encoding error` and
  screenshot 404 `NO_SCREENSHOT`, recovering after restart and degrading again
  before detach. Apple TV `192.168.93.19` (`appletv`): `device check` passed
  (AppleTV6,2, tvOS 26.6.1 `23L781`, DDI mounted) but inspector prepare failed
  installing `com.impresario.agent` with `0xe8008015` because profiles expired
  `2026-12-20T10:12:56Z`; no Apple session/UI validation is claimed. Evidence:
  `target/device-setup/live-20261221/evidence/` (ignored), `SUMMARY.md` plus
  per-step JSON/PNG files.
- **Live phone/webOS/Tizen re-attach pass (2026-12-21b):** master CI run
  `50778653823` at `ba4f5c7` Windows artifact (`impresario.exe` SHA256
  `5A60D4E5...8510EB1`, `impresario-connector.exe` SHA256 `D5BFEF2E...05A9A9`)
  plus same-run Android APKs supplied explicitly via
  `IMPRESARIO_ANDROID_AGENT_APK`/`IMPRESARIO_ANDROID_AGENT_TEST_APK`/
  `IMPRESARIO_ANDROID_STUB_APK`; PR #126 Windows artifact from run
  `50784330237` (`impresario.exe` SHA256 `0B6785B7...959116`,
  `impresario-connector.exe` SHA256 `9D5C14A0...5D8209F`). No local build was
  used; evidence under `target/device-setup/live-20261221b/evidence/`
  (ignored). Android phone `192.168.93.76` (`android-phone`, SM-A515F/a51nsxx,
  Android 13, wireless-debugging pairing code not stored, endpoint
  `192.168.93.76:34453`): `device check --refresh` passed with the CI APKs;
  device-first inspector attach (port 7324) landed on the Wireless debugging
  surface (64 nodes, `bridge_endpoint:127.0.0.1:61939`), Home moved to the
  Samsung launcher (29 nodes rev 4), `role=button[name="Gallery"]` verified
  unique/visible/stable, `/api/app` launch `stub` attached `com.impresario.stub`
  (18 nodes rev 5) with `testid=stub_title` verified and a 96,570-byte PNG,
  live Playwright browser-shell passed 10/10 checks (18 rows, 5 suggestions),
  notifications opened the shade (158-node view, PNG 208,387 bytes); after a
  fresh re-attach `/api/system settings` opened Settings directly (22 nodes),
  `stub` launch then activate succeeded (19/18 nodes) and the session detached.
  Tizen `192.168.93.17` (`samsung-tv`): `device check` passed (`IMP-SIGN-002`
  only); `stc-tv` attached at 53 nodes rev 4 (1920x568 PNG 926,398 bytes),
  later 99 nodes rev 14; real `youtube` re-attach still failed at 503 SDB
  `device closed 'shell:0 debug 9Ur5IzDKqV.TizenYouTube' before OKAY`;
  `device check` recovered `stc-tv`; second name `stub-alt` bound to the same
  STC TV id returned `/api/app` 409 `APP_SWITCH_REQUIRES_ATTACH`, first
  `/api/attach` 503 SDB `early eof`, immediate retry 200 at 15 nodes rev 25,
  then detached. LG webOS `192.168.93.35` (`lg-webos`, OpenSSH 6.1): the
  `ba4f5c7` artifact failed `No common Kex algorithm`; PR #126 (`0047253`,
  I-249) fixed the client and its CI artifact passed `device check` over SSH
  (host key trust-on-first-use, `deviceInfo` query still warned denied method
  call), installed `stub` (`com.impresario.stub`), and attached inspector
  `stub` at 28 nodes rev 1 settled/layer `a`/1920x1080 with a 114,827-byte PNG
  and unique/visible/stable `role=heading[name="Impresario remote stub"]`; live
  Playwright browser-shell passed 10/10 checks (24 rows, 4 suggestions);
  `/api/app stub-alt` returned 409, `/api/attach` `stub-alt` and back to `stub`
  both returned 200 (rev 2/3); real second app `browser` returned 503
  `handshake rejected: expected exactly one page target, found 0: []` after
  launching, `stub` recovered at rev 4 and detached cleanly. Apple TV
  `192.168.93.19` (`appletv`): `device check` passed (AppleTV6,2, tvOS 26.6.1
  `23L781`, DDI mounted) but prepare still failed installing
  `com.impresario.agent` with `0xe8008015` (profiles expired
  `2026-12-20T10:12:56Z`); at the time `account status --online` reported
  developer error 1100 "Your session has expired. Please log in." (the remote
  anisette service said "anisette not provisioned" and the client reset its
  anisette state). PR #128 (`42cf08e`, I-250) fixed the millisecond expiry
  parsing and pinned saved sessions to the anisette identity; revalidation
  with that CI artifact reported the 2027-12-13 expiry and kept `anisette.bin`
  unchanged through two online attempts, but Apple still returned 1100, so one
  interactive `account login --force` is still needed (superseded later the
  same day: the renewal succeeded and Apple TV passed device-first attach and
  the live browser-shell pass; see the Apple renewal pass below). iPhone
  `192.168.93.14` was unreachable (ICMP and TCP 49152), so iOS was not
  attempted. No local build, no screen-reader pass, and no Tizen install/sign
  claim.
- **Apple session/profile renewal + Apple TV browser-shell pass (2026-12-21):**
  PR #130 CI Windows artifact (`impresario.exe` SHA256
  `D690CB441698C9D12C5E22C654274DCEFC5DB73DFBE14B16270155BF3A6F1583`), no local
  build. When GSA was reachable, `account login --force` exited 0 after SMS
  was refused by Apple and a trusted-device 2FA code was accepted;
  `account status --online` exited 0 with token expiry
  `2027-12-21T12:44:43.000Z`. Profile renewal exited 0 reusing identities:
  `default` tvOS profiles for Apple TV UDID
  `1145997adadd761e5d0f48a33f8666e24c4d9491` expire
  `2026-12-28T12:45:43Z`-`:45Z` (certificate
  `14737F87C0645B68831D9AA806AAAADF`); `ios-523d45d` iOS profiles with stub
  for iPhone UDID `00008101-0016506A0CD0001E` expire
  `2026-12-28T12:46:25Z`-`:28Z` (certificate
  `23F84E161C06E86D31F3FCD2935EE45`). Apple TV `appletv` (`192.168.93.19`,
  AppleTV6,2, tvOS 26.6.1 `23L781`): `device check` exited 0; fresh
  `inspector --port 7330 --device appletv` attached device-first at 29 nodes
  rev 1 (`layer: a`, settled, session
  `9a5b2f95-52fd-407d-8591-6d4b22460597`, 1920x1080 PNG 2,871,357 bytes). The
  live Playwright browser-shell pass passed 10/10 checks: boot/tree (24 rows),
  tab switching, Session (attached `appletv`/`tvos`), node selection with 3
  suggestions, locator `testid=ic_logo` resolved 1 unique match and verified
  `count 1 unique visible stable e29 image ic_logo`, clear matches, filter
  `ic_logo` (5 rows) + `Shift+Esc`, theme toggle, shortcuts dialog, and zero
  dialogs/page/console/HTTP errors. `/api/detach` returned ok (`attached:
  false`, `nodes: 0`) and the inspector was stopped. iPhone `192.168.93.14`
  remained unreachable (ICMP destination host unreachable, TCP 49152 closed),
  so iOS/SpringBoard is still unvalidated. Evidence:
  `target/device-setup/live-20261221b/evidence/apple-renewal-20261221/`
  (ignored, `SUMMARY.md` plus logs, status JSON, screenshots, result JSON and
  detach); earlier failed login attempt under `../apple-login-pr130/`.
- **CI TLS provider fix + Tizen/webOS retry (2026-12-22):** PR #131 merged as
  `aa5eb77` (PR CI `50805921567`, Apple Xcode `50805921618` passed), but master
  CI `50809330519` failed in `cargo test` on
  `anisette::remote_v3::tests::stored_identity_is_required_and_round_trips`
  ("No rustls crypto provider is configured") because it built a `reqwest`
  client before any test called `init_tls()`. PR #132 calls `crate::init_tls()`
  in `RemoteV3AnisetteProvider::build_reqwest_client` and merged as `75d450a`;
  PR CI `51006245199` and master CI `51007481047` passed (CodeQL
  `51007481126` passed). With that CI Windows artifact (`impresario.exe`
  SHA256 `E0C1DC89C8BCEDE93A3691439010C3681A301347C97BBC77C8E2D27FD31390CF`,
  connector `056352E3E6CE2899E606CCC003230467D88D7193F81B337589C29003004284A4`)
  the 2026-12-22 retries found: Tizen `device check` passed twice, inspector
  needed an app, `youtube` attach failed 503 SDB `early eof`, then on a fresh
  `--app youtube` startup failed with `SDB protocol: device closed 'shell:0
  debug 9Ur5IzDKqV.TizenYouTube' before OKAY` followed by SDB auth `os error
  10054`/early eof; `stc-tv` re-attach also 503 `os error 10054` before and
  after `device check`, and the inspector was stopped without an attach. LG
  webOS `device check` passed over SSH `prisoner@192.168.93.35:9922` (2 apps,
  deviceInfo warning); `inspector --port 7332 --app stub` attached 28 nodes
  rev 1 (settled), `/api/app browser` launch returned 409
  `APP_SWITCH_REQUIRES_ATTACH`, `/api/attach browser` returned 503 `handshake
  rejected: expected exactly one page target, found 0: []`, `stub-alt`
  re-attach returned 200 (28 nodes rev 2), `stub` returned 200 (28 nodes rev 3)
  and `/api/detach` returned 200 (`attached: false`, `nodes: 0`). iPhone
  `192.168.93.14` was still unreachable (ICMP failed, TCP 49152 closed).
  Evidence: `target/device-setup/live-20261222/evidence/SUMMARY.md` (ignored,
  request/response/status files plus `tizen-retry-75d450a/` and
  `webos-retry-75d450a/`).
- **Tizen RD-7 partial (2026-12-17/18):** CI `50013723380` at `e15fbbb`,
  Samsung Tizen 9.0 `192.168.93.17`, STC TV `aMu5lvXNXE.JawwyTV`. Attached
  `stc-tv` on port 7317 (`session-1`, `layer: a`, settled, 282 ms / 7 nodes
  rev 1, later 89 nodes rev 17), served assets 200, locator resolve/verify,
  D-pad right input, `/api/screenshot` 404 `NO_SCREENSHOT`; live Playwright
  reached tabs, selection and the Locators tab before the re-attach wait
  failed. Cross-app re-attach not verified: YouTube attach 503 (`SDB protocol:
  device closed 'shell:0 debug 9Ur5IzDKqV.TizenYouTube' before OKAY`), then
  SDB auth failures (`early eof`, os error 10054) and the TV left the network
  (ping/ARP/TCP 26101 dead on 2026-12-18). Evidence:
  `target/device-setup/tizen-rd7/evidence/`; prepared live script in the
  ignored `target/device-setup/tizen-rd7/live-ui-check.cjs`.
- **Flutter web Layer A (host browser, 2026-12-18/19):** CI Windows
  artifact from run `50350883068` at `c5646a4` (PR #93) against the real
  Flutter 3.47.5 example release web build served on loopback, host Chromium.
  Attached `flutter_web` on Layer A, `/api/app` live URL switch, home snapshot
  rev 3 / 15 nodes / `degraded: []`, unique+visible+stable
  `testid=counter.increment` and `testid=counter.value`, wrapper tap ref `e22`
  changed `Count: 0` -> `Count: 1` (rev 4), `visual.open` to the visual
  fallback page (rev 5, 10 nodes, `ExcludeSemantics` text absent),
  `region=0.1445,0.2259,0.4817,0.4518` (fragile, tree available, 6 overlaps),
  1298x830 PNG screenshot (23,029 bytes), Back to home (rev 6) and detach.
  Evidence: `target/device-setup/flutter-web/evidence/pr93-50350883068-c5646a4/`.
  Host-browser evidence only; no physical device and web Layer B does not
  apply.
- **Flutter A51:** 2026-12-02 Layer B harness 11 nodes, `testid=counter.increment`
  unique+visible, tap-by-ref changed count, enrichment `ElevatedButton` /
  `main.dart:44:22`, visual `region=0.0243,0.0923,0.7292,0.6927` fragile.
- **Android TV device-first:** 2026-12-13 `G03_4K_GB` Android 11
  (`192.168.93.22`), CI `49016306338` at `eefb004`: device-first attach 86
  nodes/31 ms, app switching STC TV → launcher → Netflix → launcher → STC TV →
  launcher confirmed by `dumpsys`; evidence under
  `target/device-setup/androidtv-inspector/evidence/`.
- **Apple TV device-first:** 2026-12-13 `AppleTV6,2` tvOS 26.6.1 (`23L781`,
  `192.168.93.19`), same artifact + tvOS products from `49008279372`:
  PineBoard attach 42 nodes/346 ms, app switching confirmed, Settings 98 nodes,
  notifications `UNSUPPORTED_ACTION`; navigation follow confirmed (PineBoard
  rev 41 → stc tv rev 44 in 4 s, Home back to PineBoard rev 49); evidence under
  `target/device-setup/appletv-inspector/evidence/`. tvOS type fix #66
  verified 2026-12-14 with products `49273104785` at `65ae424` (imported as
  `tvos-65ae424`): Add-profile keyboard type OK 0.95 s, read-back `test66`,
  no-focus type `NOT_INTERACTABLE` 1.28 s; evidence under
  `target/device-setup/appletv-issue66/`. The 2026-12-15 #66 follow-up fix for
  the STC TV login history chooser was verified on the same Apple TV with the
  Arabic system UI and products from Apple Xcode `49530038950` at `8ef4b84`
  (imported as `tvos-8ef4b84`): no-ref login `type "zz"` OK in 11.13 s with
  the value read back as `zz` and the runner healthy in the same session;
  keyboard-open type OK in 1.32 s; chooser-open type refused with
  `NOT_INTERACTABLE` in 2.98 s; PineBoard no-focus type refused with
  `NOT_INTERACTABLE` in 0.57 s; the TV was left on the login form. The #66
  Add-profile checks were not rerun (TV signed out, no credentials). Evidence:
  `target/device-setup/appletv-login-history/`; PR #78 merged as `afef856`.
- **Release:** `master-20261221` from release run `50772728970` at `e2fdac6`
  carries the Windows/macOS/Linux CLIs, the VS Code VSIX, Android APKs and
  hook AAR, unsigned iOS/tvOS products, web/Flutter/Apple SDK archives and
  checksums (10 checksum entries); bundle verified in
  `target/release-bundle/master-20261221/`, and the published assets
  re-verified. It supersedes `master-20261215`, removed with its tag on
  2026-12-21. Nothing was rebuilt outside CI for that release, and no new
  physical-device acceptance is claimed for it.

## 9. Verification

### 9.1 Static checks and SPA build

- `cd crates/impresario-master/spa && npm ci && npm run check && npm run build`
  - strict TypeScript (`tsc --noEmit`) and Vite build; output is committed flat
  files in `crates/impresario-master/src/inspector/assets/`. The `inspector UI`
  CI job re-runs these and fails if the committed assets drift.
- `node --check crates/impresario-master/src/inspector/assets/app.js` - pass.
- `check-ids.mjs` - 110 `byId` refs, 123 HTML ids, no missing ids, no
  duplicates. The regex accepts both quote styles because esbuild normalizes
  the TypeScript source literals to double quotes in the generated bundle.
- `check-assets.mjs` - the asset contract (D-pad markup/keys/bindings, Flutter
  banner, widget metadata, visual-region markup/logic/style) is preserved; the
  string pins use the generated double-quoted literals with the same semantics.
- `app.css` token/dark/light and `[hidden]` behavior are covered by the
  committed RD-9 baselines; the ignored `target/inspector-smoke/` captures are
  historical only.

### 9.2 Committed Playwright suite (mock API, `inspector UI` CI job)

`crates/impresario-master/tests/inspector-ui` — **20 tests: 18 pass locally
2026-12-19, 2 visual skip off Linux** against the real embedded assets and an
in-memory mock of the inspector JSON API; no device, workspace or Rust build is
touched. (The 2026-12-16 baseline was 7 passing plus 2 visual skips; the
2026-12-18 mock specs brought it to 16 passing plus 2 visual skips.)

- **Shell:** SPA boot, panel tab switching without losing live state, Session
  diagnostics (`Attached`), scene-panel placement in the right column.
- **Commands:** `Ctrl+K` palette opens, filters to the theme command and runs
  it; `?` opens the shortcuts dialog and `Escape` closes it (and restores
  focus); `/` focuses the element filter and `Shift+Esc` clears it from inside
  the field.
- **Device switching / re-attach (2026-12-18):** `device-switching.spec.mjs`
  covers platform-filtered app lists, device-first attach/detach (including
  `null` app), a mock attach `503` with the exact Tizen SDB `0 debug` failure
  followed by Attach-button retry, Tizen `409 APP_SWITCH_REQUIRES_ATTACH`
  followed by automatic `/api/attach` (first attempt failing, retry succeeding,
  then switching back via Activate), Android in-session
  launch/activate/terminate/background, supported Notifications/Settings
  actions, and the no-app Home remote key. The mock `switching`/`readonly`
  scenarios and call logs live in `mock-server.mjs`; expected HTTP failures are
  counted by name in `watchPage` and asserted by the tests that cause them.
  Mock UI only: the device acceptance gaps for RD-7/INS-R15 stay open.
- **Input / freeze / read-only (2026-12-18):** `input.spec.mjs` covers D-pad
  buttons, the global keyboard map (`Escape`, `Ctrl+Enter`, `Ctrl+Arrow`),
  remote-key select, text entry with/without selection and Enter, tap/scroll
  refs, client-side refusal with no selection, freeze/unfreeze (`F` and toggle)
  with `/api/freeze` calls and disabled controls, and the read-only lease
  banner, disabled controls and filtered palette with zero `/api/input` calls.
- **Flutter bridge hint (2026-12-19):** `flutter-bridge.spec.mjs` runs the
  `flutter` mock scenario (`layer: "b"`, `bridge_endpoint: "127.0.0.1:7312"`)
  and checks the device card and Session tab show the Flutter bridge layer and
  endpoint, while the default Layer A session shows neither. This is mock-UI
  evidence only and does not close iOS Layer B or any device gap.
- **Locators (2026-12-18):** `locators.spec.mjs` covers ranked suggestions,
  resolve/verify/clear, match highlighting, invalid-locator `422` errors and
  the tree filter running a locator including invalid grammar.
- **Scene authoring:** selection seeds locator/row/column, preview → commit →
  verify writes a row, empty-cell fill, occupied-cell replacement with the
  inline confirmation, rename, remove, undo, new-scene creation,
  missing-column and ambiguous-column handling.
- **Error rule:** zero `prompt()`/`confirm()` calls, zero unexpected
  page/console errors; deliberate error responses are counted per class and
  exactly one deliberate `409 SCENE_CONFIRM_REQUIRED` appears in the scene
  flow.
- **Accessibility (RD-8):** axe scans with WCAG 2.1 A/AA and best-practice
  tags are empty in both themes for the four panels, the open scene table, the
  palette and the shortcuts dialog; Tab/Shift+Tab stay inside both overlays,
  Escape closes them and restores focus, palette Escape sends no device input;
  the tablist supports arrows/Home/End with a roving tabindex; tree rows are
  focusable and carry `aria-selected`/`aria-level`/`aria-expanded`; details and
  session values are `unicode-bidi: plaintext`. Automated only; no
  screen-reader pass is claimed.
- **Visual baselines (RD-9):** `tests/visual.spec.mjs` captures Elements,
  Locators, Scenes and Session in light and dark, the palette and shortcuts
  overlays, and the narrow stacked layout. The 14 committed `-linux.png`
  files were generated by the CI runner, use disabled animations/reduced
  motion with the pointer parked and focus cleared, and compare with
  `maxDiffPixelRatio: 0.002`. Regeneration is a `workflow_dispatch` input
  (`update_visual_baselines`) that uploads the artifact; non-Linux local runs
  skip unless `IMPRESARIO_VISUAL_LOCAL=1` (local captures are not committed).

The RD-6 migration keeps the same browser suite against the Vite-built assets.
Local evidence 2026-12-17: `npm ci`, `npm run check` (0 TypeScript errors),
`npm run build` (stable committed assets), `node --check`, inspector-ui
`npm run check` (110 refs / 123 ids, asset contract PASS) and `npm test`
(7 passed, 2 visual skipped on Windows).
Local evidence 2026-12-18 for the new mock specs: `node --check` on the mock,
support and spec files, inspector-ui `npm run check` (110 refs / 123 ids,
asset contract PASS) and `npm test` (16 passed, 2 visual skipped on Windows;
CI verifies the Linux visual baselines). No SPA source or committed asset
changed. PR #92 merged as `07a9174`: PR CI `50346299990` passed all jobs plus
the aggregate (`inspector UI` 18 passed including the Linux visual baselines),
dependency review `50346300129` and Rust advisories `50346300255` passed;
master CI `50348546280` and CodeQL `50348546030` passed. The `inspector UI` CI
job builds the
SPA and rejects committed-asset drift before the static checks and Playwright
run, so the mock-UI suite exercises the generated bundle. These are mock-UI
checks, not device acceptance.

`npm run check` keeps the static checks next to the browser suite:
`node --check`, the `byId`/HTML-id cross-check (110 refs, 123 ids, no missing
or duplicates) and the asset-contract pins (D-pad, Flutter banner, widget
metadata, visual fallback).

The suite replaces the former ignored `target/inspector-smoke/` harness. CI
runs it in the `inspector UI` job, which is part of the aggregate `all checks`
gate. These are **mock-UI** checks, not device acceptance and not a substitute
for RD-7.

### 9.3 CI gate (redesign merge)

CI run `49482297437` at `d39f001` passed all jobs (rustfmt, clippy, workspace
tests, Windows release build, editor, proto, Android, Apple, Flutter,
actionlint) and the aggregate gate. Dependency review `49482297489` and Rust
advisories `49482297737` passed. PR #76 merged as `9d5a288` on 2026-12-15.
Asset tests in `crates/impresario-master/src/inspector/assets.rs` still pin the
D-pad, Flutter banner, visual fallback and widget metadata strings (kept
intact). The `inspector UI` job added 2026-12-16 is now part of the same
aggregate gate. PR #83 (accessibility) then passed PR CI `49741469156` (all
jobs plus the aggregate; `inspector UI` 45 s), dependency review `49741469160`
and Rust advisories `49741469103`; master CI `49743140340` and CodeQL
`49743139785` passed at the squash commit `5f17a29`. PR #85 (visual baselines
and the narrow-layout fix) passed PR CI `49759247736` (all jobs plus the
aggregate; `inspector UI` 42 s; dependency review `49759247784`, Rust
advisories `49759000795`), and master CI `49761383335` and CodeQL
`49761383261` passed at `d0c9f92`. No device run is claimed; RD-7 remains.

### 9.4 Commands to reproduce

```sh
cd crates/impresario-master/spa
npm ci
npm run check                     # strict TypeScript (tsc --noEmit)
npm run build                     # regenerate committed src/inspector/assets

cd ../tests/inspector-ui
npm ci
npx playwright install chromium   # first run only
npm run check                     # syntax, id cross-check, asset contract
npm test                          # Playwright suite (mock API)
npm run test:visual               # visual baselines (Linux; skipped elsewhere)
```

CI runs the SPA `npm ci`/`npm run check`/`npm run build` steps and a
committed-asset freshness check before the UI suite in the `inspector UI` job.

The older ignored `target/inspector-smoke/` harness (including the visual
capture script) is retired; RD-9's committed baselines are the visual
regression. Baseline updates are generated by a manual CI run with
`update_visual_baselines` enabled and committed from its artifact.

## 10. Retired documents and mapping

| Retired | Disposition |
|---|---|
| `TASK-INSPECTOR.md` | Deleted. Product/UX/architecture/contracts/backlog live in §§1–9. Detailed phase notes and old requirements are in git history at the commit that retired it |
| `INSPECTOR-NOTES.md` | Deleted. Decisions/evidence summarized in §§4–8; full historical log in git history |
| `REMAINING-TASKS.md` §1 | Removed from that file and migrated to §8. All non-inspector work remains in `REMAINING-TASKS.md` (restructured 2026-12-21; completed rows compacted) |

Source comments that still cite `TASK-INSPECTOR` section numbers (for example
`§4` contracts, `§5` acquisition, `§6` live updates, `§9.3/§9.4` scene flow,
`§10` web UI, `§12.1` master changes, `§13.1/§13.5` robustness/visual
fallback) map to the architecture and feature sections of this document; they
are historical references, not a second spec.

## 11. Current state (last updated 2026-12-28)

- **iOS inspector P0 partial validation (2026-12-28, PR #158, I-261; device
  network lost mid-pass):** fixes for #150/#153/#154 were merged as `462d593`
  (original branch commits `d7747e7`/`7403f4b`, rebased `2358be8`/`081408e`;
  the numpad app-target fallback is CI-verified but pending device
  verification): coordinate-only guarded iOS taps/swipes, history/live
  element fallbacks, remembered editable for no-ref type/clear,
  `{"kind":"clear"}` mapped to empty Type (with Android and connector clear
  support), runner-health auto-detach with clear errors, bounded detach, and
  bounded RSD handshake retries. On the iPhone iOS 27.3.1 against production
  `stc tv`, the CI artifact verified login via landline + numeric keypad PIN,
  direct-ref/no-ref `type`, `clear`, keyboard Delete tap, profile-cell tap
  without runner death, production Home with locator resolve/verify + 2.2 MB
  PNG, Search with `test` results, and keyboard hide; after network loss
  `/api/status` showed the clear runner-disconnect auto-detach error. The full
  non-DRM production flow, timeout auto-detach (#153), handshake-timeout
  reattach (#154) and numeric-keyboard `type` fallback were not device-verified;
  #150/#153/#154 were closed by the PR merge and the remaining device checks
  stay unverified in §8.1. PR #158 CI `52349699005` and Apple Xcode
  `52349699027` passed at `462d593`; the zbus `RUSTSEC-2026-0724` fix merged
  as `045c349`. Details/evidence: §8.1,
  `target/device-setup/ios-p0-20261228/evidence/` (ignored).
- **Device validation (2026-12-27, installed 1.0.0 binaries, no local
  build):** `device check` passed for `appletv` (after renewing `default` tvOS
  profiles through `2027-01-03T09:05:40Z`-`:42Z`, identity
  `14737F87C0645B68831D9AA806AAAADF` reused), `samsung-tv` (Tizen 9.0; initially
  `IMP-SIGN-002`, then passed after creating profile `samsung` covering DUID
  `P7CIFS3MU3C26`, valid through `2027-12-27T11:15:26Z`-`:27Z`) and
  `lg-webos` (expected `/deviceInfo` denial); iPhone `192.168.93.21` did not
  ping and was not validated. The LG webOS real second-app gap in `INS-R15`
  closed on `lg-webos` (`192.168.93.35`) using the real installed developer
  app `com.intigral.webtv` (`stc-tv`): built-in `browser` still exposed 0 CDP
  page targets, and `dev/listApps` showed only `com.impresario.stub` and
  `com.intigral.webtv` inspectable. `stub` attached 28 nodes rev 1,
  `/api/app stc-tv` returned 409, `/api/attach stc-tv` returned 200 settling
  64 nodes rev 14 with the real `STC stg` page target and a 1920x1080
  login-screen PNG (1,731,099 bytes), `role=button[name="Explore"]` was
  unique/visible/stable `e31`, the live Playwright browser-shell check passed
  11/11, `/api/attach stub` returned 200 at 28 nodes rev 15
  (`role=heading[name="Impresario remote stub"]` `e5`) and detach returned
  200. On Tizen `samsung-tv` (`192.168.93.17`) the guided Samsung login
  created profile `samsung` for DUID `P7CIFS3MU3C26`; `stub` was
  re-signed/installed and `app check stub` passed; inspector `--app stc-tv`
  attached (66 nodes rev 5), `/api/attach stub` returned 200 (28 nodes rev 7,
  1920x1080 PNG 116,162 bytes), `/api/attach stc-tv` recovered from two
  transient 503 SDB auth `10054` failures to 99 nodes rev 16 real STC TV Home
  (`role=heading[name="My profile"]` resolve unique `e96` rev 17; later
  verify/screenshot hit Tizen CDP degradation / `NO_SCREENSHOT`), re-attach
  `stub` returned 200 at 28 nodes rev 22 with heading verify
  unique/visible/stable `e5` and 1920x1080 PNG 116,162 bytes, and detach
  returned 200. This closes the remaining Tizen real cross-app gap in
  `INS-R15`; preinstalled YouTube/Browser/Netflix still reject `0 debug` and
  Tizen uninstall and authenticated STC TV login are not claimed. Cleanup:
  inspector stopped, ports 7334/7335 closed, no `impresario` processes.
  Evidence: `target/device-setup/live-20261227/evidence/` (ignored,
  `SUMMARY.md`). The earlier 2026-12-24 revalidation and profile renewal record
  is kept in §8.1.
- **Inspector workspace refresh (2026-12-23, PR #140, I-253, mock UI
  only):** refreshed the embedded SPA visual system (wider 280/492 px rail
  and inspector columns, tightened dark/light tokens, cards, typography and
  spacing) and added a four-step scene authoring progress list
  (`#composer-progress`: Element, Row, Column, Review, with
  `aria-current="step"` and complete states computed in
  `renderComposerProgress()`), a grouped review section and a default-open
  scene table; all shell ids, ARIA contracts, dialog-free preview -> commit
  -> verify -> undo flow and SPA stack are preserved. Rebuilt and committed
  `src/inspector/assets/`. Local hints (Windows, mock API only): SPA
  `npm run check` and `npm run build`, `node --check` on the generated
  `app.js`, inspector-ui `npm run check` (111 `byId` refs / 124 ids, asset
  contract PASS), `npm test` 18 passed / 2 Linux-only visual tests skipped.
  All 14 Linux visual baselines were regenerated by manual CI
  `workflow_dispatch` run `51409097069` at `a8d102e` (`inspector UI` job
  success) and committed from the `inspector-visual-baselines` artifact.
  No device or hardware acceptance is claimed; PR #140 CI is the remaining
  gate. Evidence: `crates/impresario-master/tests/inspector-ui/tests/visual.spec.mjs-snapshots/`
  and CI run `51409097069`.
- **iOS Flutter Layer B acceptance and INS-R1 closed (2026-12-23, temporary
  CI QA harness):** on the iPhone (`192.168.93.21`, iOS 27.3.1 `24C101`), the
  downloaded CI `591b500` Windows artifact with signing `ios-523d45d` and
  products `ios-858c86e` attached a disposable Flutter 3.47.5 QA harness
  (CI run `51325249088`, temporary branch) on Layer B (`bridge_endpoint:
  192.168.93.21:7313`, 11 nodes rev 1) through the inspector HTTP API only.
  `testid=counter.increment`/`counter.value` passed locator resolve/verify
  (unique/visible/stable); tap-by-ref `e6` changed `Count: 0` -> `Count: 1`;
  `visual.open` reached the `ExcludeSemantics` page with target text absent
  from the tree; `/api/visual/region` returned
  `region=0.2436,0.4028,0.5128,0.2607` (`fragile: true`, `tree_available:
  true`, 4 overlaps); `/api/screenshot` returned a 1170x2532 PNG (388,766
  bytes); detach returned 200. A fresh inspector attached Layer B (new
  session), terminating the app returned Layer A, same-process `/api/attach`
  produced a new Layer B session and final detach returned 200. Recorded
  limitations: one-pass signing of the nested Flutter frameworks gave an
  invalid outer seal (`0xe8008017`), worked around with the existing two-pass
  signing path; reattach while the packaged QA app was still running stalled
  package installation until `app uninstall` + fresh `app install` and
  terminating the app first. `T3-R3` still needs a permission reset and
  on-phone tap (the LAN bridge produced no prompt because permission was
  already granted), and `T3-R5`/`T3-R6` still lack FairPlay material and
  streaming credentials. Disposable harness uninstalled; inspector stopped,
  port 7333 closed, `device check` exit 0. Evidence:
  `target/device-setup/live-20261223/evidence/ios-layerb/` (ignored,
  `SUMMARY.md`).
- **iOS inspector keyboard fix validated (2026-12-23, PR #138 `858c86e`,
  production STC TV, no stub):** with the CI `51282696528` Windows artifact
  (SHA256 `7D125E...3EA2`, connector `2D87A0...09BC8`), signing `ios-523d45d`
  and Apple Xcode `51282696588` products `ios-858c86e`, the iPhone
  (`192.168.93.21`, iOS 27.3.1 `24C101`) passed `device check` and a
  device-first inspector attach to the production STC TV login screen
  (session `bddbe4bc...`). HTTP-only probes closed `INS-R16`/`INS-R17`:
  unfocused no-ref/wrapper `type` returned fast 422 `NOT_INTERACTABLE`
  (1.58 s/0.67 s); field-ref tap 200; focused field-ref type 200 (2.47 s)
  and no-ref type 200 (1.60 s) wrote synthetic markers; `keyboard` hide 200
  (10.84 s) dismissed and preserved the value; idempotent hide 200 (0.76 s);
  unfocused field-ref type 200 (3.85 s, marker at midpoint-tap caret);
  wrapper ref while focused 422 (0.65 s). Post-type keyboard visibility
  transiently dropped for ~1.1 s then settled visible (polled, no hang).
  Field cleared, keyboard hidden, clean detach HTTP 200, inspector stopped,
  port 7333 closed. No credentials were present, so production login
  restoration was not attempted and is not claimed. Evidence:
  `target/device-setup/live-20261223/evidence/ios-keyboard-fix-final/`
  (ignored, `SUMMARY.md`).
- **STC TV login input + keyboard dismissal check (2026-12-22/23, iOS
  27.3.1, production, no stub):** with the CI `521ac48` Windows artifact
  (SHA256 `F90735...F97F9C`), signing `ios-523d45d` and products
  `ios-060d1d9`, the STC TV login screen was driven only through the
  inspector HTTP API. `type` on the login `text_box` `e31` (empty
  identifier/label/title; parent `jawwy.loginSignUp.usernameTextField`) failed
  with 422 `ELEMENT_NOT_FOUND`; no-ref `type` failed 422 `NOT_INTERACTABLE`
  (`no inspector node is focused`); wrapper ref `e29` timed out once (503);
  value unchanged (`INS-R16`). Input worked by inspector coordinate taps on
  the on-screen keyboard: Landline/Baity 5G `114449876` (numeric layout) and
  Mobile/Email `qa.test@example.com` (QWERTY + numeric keys) both matched the
  snapshot value. `POST /api/input {"kind":"keyboard"}` returned 422
  `NOT_INTERACTABLE` in both modes (keyboard stayed; `INS-R17`), while tapping
  the keyboard `Done` key centre `(339.7,756.0)` via inspector tap returned
  200, dismissed the keyboard (nodes 105 -> 43) and preserved the value. The
  field was cleared, keyboard dismissed, final screen empty Mobile/Email
  login; Login never tapped; clean detach, inspector stopped, port 7333
  closed. The idle iPhone went offline mid-run and was woken by the user;
  after detach, `/api/attach` created a new session and the email test was
  repeated cleanly. An early AutoFill bar mis-tap (tap at `y=532` while the
  field was at `y=323`) was cleared; no stored value was used or recorded and
  affected intermediate captures were removed. Fixed and closed by the
  2026-12-23 bullet above. Evidence:
  `target/device-setup/live-20261222b/evidence/ios-login/` (ignored,
  `SUMMARY.md`).
- **iPhone iOS 27.3.1 update + Netflix re-attach validation (2026-12-22):**
  the iPhone (UDID `00008101-0016506A0CD0001E`, iPhone13,2) was updated to iOS
  27.3.1 (`24C101`); `24C101` DDI assets were imported from the generic `27B52`
  set (`apple ddi import ... --build 24C101 --plain`, `24C101: complete`,
  `apple doctor` ready) and `device check` passed. Artifact: master CI
  `51012453681` at `521ac48` Windows artifact (SHA256
  `F907357279BFE464DFB8447F7BEE612DAACA5CD76FDAE540B2761A5FD5F97F9C`,
  connector `2FB861DCBD07E8C59819BBF7A769121FD7FFE6831BDAD55B0D63046ED3B019B1`),
  signing `ios-523d45d`, products `ios-060d1d9`; no local build. `app check`
  found production `stc tv` (`net.gadm.tv`) and newly installed Netflix
  (`com.netflix.Netflix`). Device-first (`--device iphone`, no `--app`; two
  transient prepare failures `XCUITest run: unexpected response from device`
  retried): initial Settings 164 nodes rev 1, notifications designed 503,
  Home key -> Home 323 nodes rev 3 (`testid=stc tv` unique/visible/stable
  `e220`; Home also shows `STC TV BETA`), tapped production `stc tv` ->
  profile picker -> `Test` -> production Home 108 nodes rev 58
  (`testid=jawwy.homeheader.logo` unique/visible/stable `e26`); `/api/app
  launch netflix` -> real Netflix welcome/Sign In screen 43 nodes rev 62
  (`testid=signInButtonLabelText` unique/visible/stable `e40`; no sign-in
  attempted); in-session activate/background/terminate/launch across both
  production apps and Home all 200; later Settings 155 nodes rev 228,
  notifications 503, Home key, STC TV kids/profile/Search/type `test` real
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
  app-based CLI `--app netflix` (43 nodes rev 842, verify
  `testid=signInButtonLabelText`, PNG 3,738,611 bytes) and `--app stc-tv` (49
  nodes rev 9, production profile picker, verify
  `testid=jawwy.ProfileSelectionViewController.collectionViewProfile`, PNG
  2,979,160 bytes) both attached on the first attempt and detached cleanly;
  inspector processes stopped, port 7333 closed, no `impresario` processes.
  Limitations: Netflix launches to its real welcome/Sign In screen, but no
  credentials were available, so authenticated Netflix browsing/streaming is
  not claimed; notifications remain the designed 503. iOS 27.3.1 observations:
  profile cell-ref tap timed out while text/coordinate tap worked, no-ref
  `type` returned 422 `NOT_INTERACTABLE` while `type` with the textbox ref
  worked, and a coordinate Home-tab tap with the keyboard up opened the iOS
  "Improve Siri & Dictation" sheet (dismissed via `Not Now` before `Close` hid
  the keyboard). This closes the iPhone re-attach/switch part of `RD-7` /
  `INS-R15` on iOS 27.3.1 as well; the remaining `INS-R15` gaps at that point
  were Tizen real
  cross-app `youtube` re-attach and LG webOS real second-app `browser` content
  switch. Evidence:
  `target/device-setup/live-20261222b/evidence/ios-osupdate/` (ignored,
  `SUMMARY.md`, JSON/PNG/logs).
- **iPhone/SpringBoard validation (2026-12-22, iOS 18.7.8, production STC TV,
  no stub):** the iPhone (UDID `00008101-0016506A0CD0001E`, iPhone13,2, iOS
  18.7.8 `22H352`) was re-paired over USB at `192.168.93.21` and validated
  with master CI run `51012453681` at `521ac48` Windows artifact
  (`impresario.exe` SHA256
  `F907357279BFE464DFB8447F7BEE612DAACA5CD76FDAE540B2761A5FD5F97F9C`,
  connector `2FB861DCBD07E8C59819BBF7A769121FD7FFE6831BDAD55B0D63046ED3B019B1`),
  signing `ios-523d45d` (profiles valid through `2026-12-28T12:46:25Z`-`:28Z`)
  and Apple Xcode `aa5eb77` products imported as `ios-aa5eb77`; no local
  build. `device check`/`apple doctor` passed. Production `stc tv`
  (`net.gadm.tv`, distinct from `STC TV BETA`) was used for every app path;
  `netflix` (`com.netflix.Netflix`) was not installed at that time (`app check`
  failed, no Home icon), so Netflix was not tested in that iOS 18.7.8 pass
  (later updated to iOS 27.3.1 with Netflix installed; see the top bullet) and
  no stub was used for acceptance. App-based (`--app stc-tv`): attach/profile (`Test`) to Home
  (174 nodes, `testid=jawwy.homeheader.logo` unique/visible/stable), Search
  tab + typed `test` returned real STC TV results (123 nodes), keyboard hide
  returned honest 422 `NOT_INTERACTABLE` on the search screen, Settings
  opened (160 nodes rev 14), notifications returned designed 503
  `UNSUPPORTED_ACTION`, content detail "حرب الجزر" opened (trailer player +
  rent button, no purchase), Live TV tab opened the production EPG (212 nodes
  rev 19) and player overlay showed `jawwy.PlayPauseButton.pauseButton`,
  `jawwy.LiveTvView.liveButton | White` and `jawwy.PlayerOverlay.timeSlider`
  (protected surface black in screenshot; no decoded-frame or pause/resume
  claim), live Playwright browser-shell 10/10 (24 rows, zero dialogs/page/
  console/HTTP errors), clean detach. Device-first (`--device iphone`):
  attached STC TV foreground (49 nodes rev 1) then background -> SpringBoard
  Home (245 nodes rev 7, screenshot 2,585,404 bytes; `testid=Weather` and
  `testid=stc tv` unique/visible/stable), tapped production `stc tv` icon to
  follow foreground (52 nodes rev 12), live browser-shell 10/10 on STC TV
  follow foreground (Home run 9/10 only because the helper selected a
  filtered row with no locator suggestions; zero errors), Settings (160 nodes
  rev 8), notifications designed 503, app ops background/activate/terminate/
  activate all 200, fresh device-first attach while already at SpringBoard
  Home landed at Home (245 nodes rev 1, screenshot 2,585,321 bytes) and
  detached cleanly (`attached:false`, `nodes:0`). Transient failures recorded:
  first device-first prepare `unexpected response from device`
  (`_XCT_initializationForUITestingDidFailWithError:`, retry succeeded); an
  earlier app-based probe session (before switching to production apps, not
  an acceptance claim) killed `testServe` with `Current context must not be
  nil` from `XCUIDriver.capture` -> `app.snapshot()`; PR #134 (`c402dae`,
  PR CI `51037576175` and Apple Xcode `51037576168` passed) adds
  `IMPXCUShim.snapshot(_:error:)` around `snapshotWithError:` so a transient
  snapshot failure becomes a normal `AgentError`; the iPhone regression check
  with the PR's `ios-060d1d9` products attached device-first to STC TV
  (212 nodes rev 1), `background` left live video in PiP over Home (217 nodes
  rev 2), `terminate` revealed Home (245 nodes rev 3, `testid=stc tv`
  unique/visible/stable `e194`) and detached cleanly. This closes the
  iOS/SpringBoard part of `RD-7`/`INS-R15`; `RD-7` is done and at that point
  `INS-R15` remained partial only for Tizen real cross-app `youtube` re-attach
  and LG webOS real second app `browser` content switch (both gaps later closed
  2026-12-27). Evidence:
  `target/device-setup/live-20261222/evidence/ios-521ac48/` (ignored,
  `SUMMARY.md`, JSON/PNG/logs).
- **Live device validation (2026-12-21, second pass):** master CI run
  `50778653823` at `ba4f5c7` (Windows artifact `impresario.exe` SHA256
  `5A60D4E5...8510EB1`, connector `D5BFEF2E...05A9A9`, plus same-run Android
  APKs supplied explicitly) validated the Android phone and Tizen re-attach,
  and PR #126 CI run `50784330237` at merged `0047253` validated LG webOS after
  the legacy-SSH fix (I-249); no local build was used. Android phone
  `192.168.93.76` (`android-phone`, SM-A515F/a51nsxx, Android 13): wireless
  debugging paired (code not stored) at `192.168.93.76:34453`,
  `device check --refresh` passed, device-first attach landed on the Wireless
  debugging surface (64 nodes, `bridge_endpoint:127.0.0.1:61939`), Home moved
  to the launcher (29 nodes rev 4), `role=button[name="Gallery"]` verified
  unique/visible/stable, `stub` launch attached 18 nodes rev 5 with
  `testid=stub_title` verified and a 96,570-byte PNG, live Playwright
  browser-shell passed 10/10 checks (18 rows), notifications opened a 158-node
  shade, a fresh re-attach opened Settings directly (22 nodes), `stub`
  launch/activate succeeded and detach was clean. Tizen `samsung-tv` attached
  `stc-tv` (53 nodes rev 4, 99 nodes rev 14, 1920x568 PNG 926,398 bytes);
  real `youtube` attach still failed at `device closed 'shell:0 debug
  9Ur5IzDKqV.TizenYouTube' before OKAY`, but alias `stub-alt` re-attached on
  the second try after a 503 SDB `early eof` (15 nodes rev 25). LG webOS
  `192.168.93.35`: PR #126 added NISTP ECDH/AES-CTR for its OpenSSH 6.1
  server; `device check` passed over SSH, `stub` was installed, inspector
  attached 28 nodes rev 1 settled/layer `a`/1920x1080 with a 114,827-byte PNG
  and unique/visible/stable `role=heading[name="Impresario remote stub"]`,
  live browser-shell passed 10/10 checks (24 rows), `/api/app stub-alt` -> 409
  then `/api/attach` `stub-alt` and back to `stub` -> 200 (rev 2/3); real app
  `browser` returned 503 with 0 CDP page targets, `stub` recovered rev 4 and
  detached. Apple TV `appletv` was blocked during that pass by expired
  profiles/session (`0xe8008015`, developer error 1100, anisette state reset);
  PR #128 fixed expiry parsing and anisette identity pinning, and PR #130
  normalized `X-Mme-Client-Info` to `<Mac OS X;...>` (merged `bb3ad63`; CI
  `50795379823` passed). Later on 2026-12-21 the interactive `account login
  --force` succeeded when GSA was reachable (trusted-device 2FA; online
  verification exit 0, token expiry `2027-12-21T12:44:43Z`), both signing sets
  were renewed (tvOS profiles expire `2026-12-28T12:45Z`, iOS
  `2026-12-28T12:46Z`), and Apple TV passed `device check`, device-first
  inspector attach (29 nodes rev 1, 1920x1080 PNG 2,871,357 bytes) and the
  live browser-shell pass 10/10 (`testid=ic_logo` unique/visible/stable, no
  dialogs/errors) and detached cleanly. iPhone `192.168.93.14` remained
  unreachable (ICMP host unreachable, TCP 49152 closed), so iOS/SpringBoard is
  not validated. Combined with the earlier same-day `d46b3c0` pass, live
  browser-shell passes now exist on Android TV, Android phone, Tizen,
  LG webOS and Apple TV. Evidence:
  `target/device-setup/live-20261221b/evidence/` (ignored), `SUMMARY.md` plus
  per-step JSON/PNG files, including `apple-renewal-20261221/`. RD-7 and
  INS-R15 remained partial at that point: the remaining gaps were
  iOS/SpringBoard (closed 2026-12-22 by the iPhone `.21` pass above), Tizen
  real cross-app re-attach, and a real second webOS app.
- **Live three-TV inspector validation (2026-12-20):** the CI Windows artifact
  from master run `50498073262` at `72ade0d`, plus the same run's Android agent
  APKs, attached to all three reachable TVs and verified inspector sessions
  without a local build. Tizen (`samsung-tv`, Tizen 9.0): STC TV attach,
  53-node login tree, Explore locator verify, D-pad input and a working
  1920x568 PNG screenshot (new; previously `NO_SCREENSHOT`); cross-app YouTube
  re-attach failed again (`APP_SWITCH_REQUIRES_ATTACH` then 503 SDB `early
  eof`) before recovering `stc-tv` after a `device check` retry. Apple TV
  (`appletv`, tvOS 26.6.1): switched `products/current` to `tvos-8ef4b84`
  (prior iOS set backed up as `current-ios-backup-20261220`), device-first
  attach, STC TV launch, locator verify, D-pad input, 1920x1080 screenshot
  (2,271,392 bytes), Settings and return launch (profiles expire
  `2026-12-20T10:12:56Z`). Android TV (`androidtv`, Android 11): with the CI
  agent APKs, STC TV attach (`bridge_endpoint:127.0.0.1:53391`), locator
  verify, input, screenshot, notifications panel, Settings and in-session
  `activate` all passed; an initial attach that picked up stale local Gradle
  APKs was discarded. That pass was device API/session evidence only; the
  2026-12-21 passes add live browser-shell passes on Android TV, Tizen,
  Android phone and LG webOS. RD-7 and INS-R15 were partial at that point
  (later closed 2026-12-27). Evidence:
  `target/device-setup/live-20261220/evidence/` (ignored). Full detail in
  §8.1.
- **MCP keyboard hide (2026-12-19):** added `inspector_hide_keyboard`, a
  no-argument MCP tool that posts the inspector's `kind: keyboard` input
  through the attached session (43 MCP tools total: 21 workspace/run/resident +
  22 inspector; the local AI inspector-act toolset has 7 tools). The
  `tools` definitions unit test pins the count and a new `mcp_stdio.rs` test
  spawns the real binary against the fake inspector to assert the tool is
  listed and sends exactly `{"kind":"keyboard"}`. This is offline/API wiring
  only; no device was contacted and physical keyboard-hide remains deferred.
- **Flutter web Layer A host-browser acceptance + wrapper tap fix
  (2026-12-18/19, PR #93):** Flutter web puts `Semantics(identifier:)` on a
  `pointer-events:none` `flt-semantics` wrapper around the tappable child, so
  inspector tap by ref on `testid=counter.increment` clicked the wrapper and
  did nothing. `clickElement` now hit-tests a `pointer-events:none` node's
  centre and clicks the descendant hit target when the point lands inside it
  (`c5646a4`); `fixtures/web/flutter-semantics.html` and
  `flutter_web_semantics_suite_raw_backend` cover it (CI cargo test log `ok`).
  PR CI `50350883068` passed all jobs plus the aggregate; dependency review
  `50350883178` and Rust advisories `50350883081` passed. Host-browser
  acceptance with that run's CI Windows artifact against the real Flutter
  3.47.5 example release web build on loopback and host Chromium passed:
  attach on Layer A, `/api/app` live URL switch, home snapshot rev 3 / 15
  nodes / `degraded: []`, unique+visible+stable `testid=` locators, wrapper tap
  `e22` `Count: 0` -> `Count: 1` (rev 4), visual-fallback page rev 5 / 10 nodes
  with the `ExcludeSemantics` target absent,
  `region=0.1445,0.2259,0.4817,0.4518` (fragile, tree available, 6 overlaps),
  1298x830 PNG screenshot (23,029 bytes), Back (rev 6) and detach. Evidence in
  the ignored `target/device-setup/flutter-web/evidence/pr93-50350883068-c5646a4/`.
  Host-browser evidence only, not physical-device acceptance; web Layer B does
  not apply. PR #93 merged as `ec332ae`; master CI `50490377599` and CodeQL
  `50490377565` passed.
- **Mock-UI switching/input/locator regression (2026-12-18):** added
  `device-switching.spec.mjs`, `input.spec.mjs` and `locators.spec.mjs` plus
  mock scenarios (`switching`, `readonly`), POST handlers for
  `/api/attach`, `/api/app`, `/api/system`, `/api/detach`, `/api/freeze`,
  `/api/input`, `/api/locator/resolve` and `/api/locator/verify`, and call
  body logging in `/__test/state`. The new specs cover the Tizen
  `APP_SWITCH_REQUIRES_ATTACH` re-attach path with an injected SDB `503`
  failure and recovery, attach/detach, Android in-session app/system actions,
  D-pad/keyboard/text/tap/scroll input, freeze gating, read-only lease gating
  and the locator lab/tree filter. Local evidence (Windows, mock API only):
  `node --check` on the changed files, inspector-ui `npm run check` (110 refs /
  123 ids, asset contract PASS) and `npm test` 16 passed / 2 visual skipped.
  No SPA source or committed asset changed. PR #92 merged as `07a9174`: PR CI
  `50346299990` passed all jobs plus the aggregate (`inspector UI` 18 passed
  including the Linux visual baselines), dependency review `50346300129` and
  Rust advisories `50346300255` passed; master CI `50348546280` and CodeQL
  `50348546030` passed. This is mock-UI coverage only; no device acceptance,
  RD-7 and INS-R15 were partial/open at that point (later closed 2026-12-27).
- **Tizen RD-7 partial device pass (2026-12-17/18, superseded in part by the
  2026-12-20 pass):** the CI Windows artifact from master run `50013723380` at
  `e15fbbb` attached to the Samsung Tizen TV (`UA55CU8500UXSA`, Tizen 9.0, DUID
  `P7CIFS3MU3C26`, `192.168.93.17`) as
  `samsung-tv` with `--app stc-tv --port 7317` from
  `target/device-setup/tizen-rd7/workspace/` (`device check`: 905 apps,
  `IMP-SIGN-002`; starting without `--app` stays unattached with
  `device unavailable: Tizen app is required for a native run`). Verified on
  the redesigned shell: `/api/status` attached (`app: stc-tv`, `platform:
  tizen`, `layer: a`, session `session-1`, `settled: true`, 282 ms / 7 nodes
  rev 1; later snapshot 89 nodes rev 17), `/api/view`,
  `/api/apps?platform=tizen` (`stc-tv`, `youtube`), locator resolve/verify
  (`role=heading[name="My profile"]` unique `e96`, `text=My profile` 11
  matches, `role=image[name="title-logo"]` unique `e31`, `role=video` 0),
  served assets 200 and `/api/screenshot` 404 `NO_SCREENSHOT`. The live
  Playwright run rendered the attached UI (`02-ui-attached.png`), switched all
  four tabs with the live tree mounted, selected a node, resolved/verified the
  heading locator and sent D-pad right (`03-ui-after-input.png`) before failing
  at the YouTube re-attach wait (no result JSON). Cross-app re-attach is still
  open: `POST /api/attach` with `app: youtube` returned HTTP 503 `DEVICE_ERROR`
  (`transport error: SDB protocol: device closed 'shell:0 debug
  9Ur5IzDKqV.TizenYouTube' before OKAY`), follow-up `stc-tv` attach hit SDB
  auth failures (`SDB I/O: early eof`, then os error 10054) and the TV left the
  network (`192.168.93.17` unreachable by ping/ARP/TCP 26101 on 2026-12-18,
  host on a different network with a working gateway), so `browser`/`netflix`
  and the full round trip were not tested. Evidence:
  `target/device-setup/tizen-rd7/evidence/`; updated live script in the ignored
  `target/device-setup/tizen-rd7/live-ui-check.cjs` (`node --check` passes).
  No install/uninstall/screenshot/playback/screen-reader claim.
- **SPA stack migration done (RD-6, 2026-12-17, PR #89):** the embedded
  inspector SPA is now TypeScript + Preact + Vite, sourced under
  `crates/impresario-master/spa/`; Vite writes the flat committed assets in
  `crates/impresario-master/src/inspector/assets/` and keeps the fixed
  `/assets/app.js` and `/assets/app.css` URLs, CSP-safe embedding and
  dialog-free scene flow unchanged (I-240 supersedes I-223's hand-written
  no-build constraint). The `inspector UI` CI job runs `npm ci`,
  `npm run check` (strict `tsc --noEmit`), `npm run build` and a
  committed-asset drift check before the existing static checks and Playwright
  suite; CodeQL ignores the generated bundle and `spa/node_modules/**` and
  analyzes the TS/TSX sources. Local evidence (Windows, mock API only):
  `npm ci`, `npm run check`, `npm run build`, `node --check`, inspector-ui
  `npm run check` (110 refs / 123 ids, asset contract PASS) and `npm test`
  (7 passed, 2 visual skipped on Windows). PR #89 merged as `e15fbbb`; PR CI
  `50012264851` passed all jobs plus the aggregate (`inspector UI` 1m0s,
  running the SPA typecheck/build/stale-asset checks and all 9 Playwright
  tests including the Linux visual baselines), dependency review
  `50012264327`, Rust advisories `50012264523`; master CI `50013723380` and
  CodeQL `50013723456` passed. No device acceptance and no screen-reader pass.
- **Playwright suite committed (2026-12-16):** the browser regression moved from
  the ignored `target/inspector-smoke/` harness into
  `crates/impresario-master/tests/inspector-ui` and runs in the new
  `inspector UI` CI job (part of the aggregate gate). Four base specs cover
  shell boot/tabs/session/scene-panel layout, `Ctrl+K` palette, `?`/`Escape`
  shortcuts, `/` search with `Shift+Esc` clear, and the full dialog-free scene
  flow; `npm run check` keeps the syntax, id (110/123) and asset-contract
  checks. The suite found and fixed two inert keyboard paths: `Escape` now
  closes the shortcuts dialog and restores focus, and `Shift+Esc` clears the
  element search from the focused filter. PR #81 merged as `c4e7cd1`; PR CI
  `49735553750` passed all jobs plus the aggregate (new job 1m0s); dependency
  review `49735553748` and Rust advisories `49735553776` passed. The SPA stack
  migration completed under RD-6 on 2026-12-17 (I-240, PR #89 merged as
  `e15fbbb`).
- **Accessibility audit done (RD-8, 2026-12-16):** axe (WCAG 2.1 A/AA plus
  best-practice) scans are clean in both themes for all four panels, the open
  scene table, the command palette and the shortcuts dialog. The audit fixed
  contrast failures in both themes (24 nodes in the initial light scan, 15 in
  the initial dark scan; raised `--text-3` and
  `--accent-strong`, dark text on the primary hover), added a `sr-only` `h1`
  inside `main`, tab ids with `aria-controls`/`aria-labelledby`, labelled
  search inputs and raw-JSON region, a labelled row-actions header, a focusable
  tree with per-row ARIA state and Home/End, palette focus restore plus
  `stopPropagation` so Escape no longer reaches the global Back key, Tab traps
  in both overlays, and `unicode-bidi: plaintext` details/session values. The
  new `tests/accessibility.spec.mjs` pins all of it; 7/7 specs pass locally.
  PR #83 merged as `5f17a29`; PR CI `49741469156` passed all jobs plus the
  aggregate; master CI `49743140340` and CodeQL `49743139785` passed.
  Automated only: no screen-reader pass, no device run.
- **Visual baselines done (RD-9, 2026-12-16):** `tests/visual.spec.mjs` captures
  Elements, Locators, Scenes and Session in light and dark, the palette and
  shortcuts overlays, and the narrow stacked layout (top plus an inspector
  element capture). The 14 committed `-linux.png` baselines were generated by
  the CI `ubuntu-latest` runner with the pinned Chromium; the spec disables
  animations/reduced motion, parks the pointer and clears focus, and compares
  with `maxDiffPixelRatio: 0.002`. Non-Linux local runs skip unless
  `IMPRESARIO_VISUAL_LOCAL=1`; regeneration is the `update_visual_baselines`
  `workflow_dispatch` input whose artifact is committed. The captures exposed
  two narrow-layout defects, both fixed: the sidebar shrank to 1px against the
  70vh stage/inspector siblings, and the appbar kept its 54px flex basis while
  wrapping and overlapped the workspace. The mock now reports
  `settled: true` so captures show the settled state. PR #85 merged as
  `d0c9f92`; PR CI `49759247736` passed all jobs plus the aggregate
  (`inspector UI` 42 s); master CI `49761383335` and CodeQL `49761383261`
  passed. Mock-UI captures only, not device acceptance.
- **Redesign merged:** the app shell, design tokens/Dark+Light, tabbed
  inspector (Elements/Locators/Scenes/Session), details tabs, command palette,
  shortcuts dialog, session diagnostics, responsive/collapsed sidebar,
  `[hidden]` enforcement, and refreshed component styles are merged on `master`
  as PR #76 (`9d5a288`, 2026-12-15). Existing behavior and asset-test strings
  are preserved.
- **Docs consolidated:** `INSPECTOR.md` is the only inspector spec/status file;
  `TASK-INSPECTOR.md` and `INSPECTOR-NOTES.md` are retired; `REMAINING-TASKS.md`
  no longer carries the inspector section; `AGENTS.md` and status references
  point here.
- **Verified locally (2026-12-16):** `npm ci`, `npm run check` and `npm test`
  (7 specs pass, 2 visual specs skip on Windows; ~13 s); the Linux visual
  baselines are verified by CI, and the #76 local 16-check smoke and
  both-theme captures remain historical evidence in the ignored `target/` tree.
  **CI:** PR runs `49735553750` (suite), `49741469156` (accessibility) and
  `49759247736` (visual) passed all jobs and the aggregate; the #76 gate was
  `49482297437` at `d39f001`. Mock-UI runs only; the partial Tizen device pass
  is recorded above and RD-7 remains open.
- **Sequencing:** `REMAINING-TASKS.md` is blocked on hardware/credentials/owner
  input; `RD-7` is done, and the LG webOS real second-app gap and Tizen
  signing/cross-app gap in `INS-R15` both closed on 2026-12-27 (real installed
  `com.intigral.webtv` developer app and `samsung`-profile-signed `stub` with
  real STC TV switching), so `INS-R15` is done. `INS-R16`/`INS-R17` closed by
  PR #138 (2026-12-23) and `INS-R1` on 2026-12-23. The Android WebView bridge
  part of `INS-R7` landed with PR #166 and was device-validated on the Android
  phone on 2026-12-29 (Apple WKWebView detection/degradation only, I-263);
  open inspector items are INS-R11/R13. Device evidence (including the
  2026-12-29 Android WebView bridge pass, the 2026-12-27 LG TV + Tizen
  signing/cross-app pass, LG webOS/Tizen/Android/Apple/iPhone browser-shell
  passes, Apple renewal and Flutter web Layer A host-browser acceptance) is
  recorded above.

## 12. Change log

- **2026-12-29 (Android WebView CDP bridge; Apple WKWebView degradation,
  INS-R7, PR #166, I-263):** added `WebViewBridge`/`AdbWebViewBridge` in
  `impresario-clients` (validated package names, `/proc/net/unix`
  `@webview_devtools_remote_<pid>` discovery matched to `pidof <package>`,
  native ADB `localabstract:` forward with per-package cache and abort cleanup),
  `crates/impresario-master/src/inspector/webview.rs` (target detection, mapped
  ids, merge/geometry scaling/collision handling, managed CDP sessions with a
  2 s failure backoff, input routing, Apple degradation, 8 unit tests), and
  `Snapshotter`/`Actor`/attach/detach wiring. `RawCdpBackend::connect`
  tolerates `-32601` for optional `Log.enable`/`Page.enable` domains and its
  `Drop` aborts the socket pumps. Added `DegradedReason::WebviewNotDebuggable`/
  `WebviewUnavailable` and wire conversion, plus the Android stub `WebView`
  scenario and updated instrumented scenario counts. Device-validated on the
  Android phone (Realme RMX3997 Android 16) with CI run `52565053010`
  artifacts: 6 `context=WEBVIEW` DOM nodes merged, locators, tap/type/ref-less
  type, native Back/re-entry and clean detach; degradation paths unit-tested
  only. Details in §8/§8.1; evidence under
  `target/device-setup/ins-r7-20261229/evidence/` (`SUMMARY.md`).
- **2026-12-23 (workspace visual refresh + four-step scene composer, PR #140,
  I-253):** restyled the embedded SPA (`spa/public/app.css`, refreshed
  dark/light tokens, wider responsive columns, card/typography/spacing
  cleanup), added `#composer-progress` (`Element`, `Row`, `Column`, `Review`)
  with `renderComposerProgress()` and `aria-current="step"`/complete states,
  grouped the review/diff/actions section, and opened the scene table by
  default; shell ids, ARIA contracts, dialog-free scene-authoring flow and
  the TypeScript/Preact/Vite stack are unchanged. Regenerated committed
  assets and 14 Linux visual baselines (manual CI run `51409097069` at
  `a8d102e`; `inspector UI` job success). Local Windows mock-API hints: SPA
  `check`/`build`, `node --check`, inspector-ui `check` (111 refs / 124 ids,
  asset contract PASS), `npm test` 18 passed / 2 visual skipped. Mock UI/CI
  only; no device acceptance claimed.
- **2026-12-23 (iOS Flutter Layer B acceptance, INS-R1 closed):** recorded the
  iPhone iOS 27.3.1 acceptance using the CI `591b500` Windows artifact,
  signing `ios-523d45d`, `ios-858c86e` products and a disposable Flutter 3.47.5
  QA harness (CI `51325249088`, temporary branch). Layer B attach (bridge
  `192.168.93.21:7313`, 11 nodes rev 1), locator resolve/verify, tap-by-ref
  `Count: 0` -> `Count: 1`, visual-fallback page (`ExcludeSemantics` text
  absent), fragile region `region=0.2436,0.4028,0.5128,0.2607`, 1170x2532 PNG
  screenshot, detach, fresh Layer B attach, app terminate -> Layer A,
  same-process Layer B reattach and final detach passed. Recorded the
  one-pass nested-framework seal mismatch (two-pass signing worked around it)
  and the reattach package-install stall over the running QA app (recovered by
  uninstall/reinstall and terminating the app first). `T3-R3`/`T3-R5`/`T3-R6`
  remain deferred/unrun. Harness uninstalled, inspector stopped, port 7333
  closed. Updated §8 INS-R1, §8.1 and §11; evidence under
  `target/device-setup/live-20261223/evidence/ios-layerb/` (`SUMMARY.md`).
- **2026-12-23 (iOS keyboard focus/dismiss fix, INS-R16/INS-R17 closed,
  I-251):** PR #138 (`6f5e7df`, `858c86e`) hardened iOS keyboard focus,
  clearing and dismissal in `AppleKeyboardInput`/`XCUIDriver` and removed the
  live element tap for editable field refs; unit tests cover clear counts and
  the Done/Hide keyboard allowlist. PR CI `51282696528` and Apple Xcode
  `51282696588` passed. Device validation on the iPhone (iOS 27.3.1,
  production `net.gadm.tv`, CI `858c86e` artifact/`ios-858c86e` products,
  signing `ios-523d45d`) passed the A-I HTTP probes (focused ref/no-ref and
  unfocused ref `type` 200; unfocused no-ref/wrapper ref fast 422; `keyboard`
  hide and idempotent hide 200 with value preserved; snapshot polling because
  the keyboard transiently left the tree ~1.1 s after type), cleared the
  field/keyboard, detached cleanly and stopped the inspector. Login
  restoration was not attempted (no credentials env); evidence under
  `target/device-setup/live-20261223/evidence/ios-keyboard-fix-final/`.
  Updated §8 rows, §8.1 and §11.
- **2026-12-23 (STC TV login input + keyboard dismissal):** recorded the
  inspector-only iPhone iOS 27.3.1 login-field check on production `stc tv`:
  `type` failed on unlabeled `text_box` `e31` (422 `ELEMENT_NOT_FOUND`; no-ref
  422 `NOT_INTERACTABLE`; wrapper `e29` 503 timeout once), while keyboard-tap
  input entered Landline/Baity 5G `114449876` and Mobile/Email
  `qa.test@example.com` exactly. `{"kind":"keyboard"}` failed 422
  `NOT_INTERACTABLE` in both modes; tapping keyboard `Done` at `(339.7,756.0)`
  dismissed with value preserved. Field cleaned, no login submitted, detached
  cleanly. Opened `INS-R16`/`INS-R17`; updated §8.1 and §11; evidence under
  `target/device-setup/live-20261222b/evidence/ios-login/` (`SUMMARY.md`).
- **2026-12-22 (iPhone iOS 27.3.1 update + Netflix re-attach validation):**
  imported `24C101` DDI assets from the generic `27B52` set for the updated
  iPhone; with master CI `521ac48` Windows artifact and `ios-060d1d9` products,
  production `stc tv` (`net.gadm.tv`) and newly installed Netflix
  (`com.netflix.Netflix`) passed device-first no-`--app` attach (Settings,
  notifications designed 503, Home, production STC TV profile/Home/Search/type
  results, Netflix real welcome/Sign In screen, app switching, live
  browser-shell 10/10, clean detach), `/api/attach` switching between `stc-tv`
  and `netflix` with new session IDs plus device-first reattach, and fresh
  `--app netflix`/`--app stc-tv` starts (both first attempt, clean detach).
  Netflix was not signed in (no credentials), so authenticated Netflix
  browsing/streaming is not claimed. Updated RD-7, INS-R15, §8.1 and §11;
  evidence under `target/device-setup/live-20261222b/evidence/ios-osupdate/`
  (`SUMMARY.md`).
- **2026-12-22 (apple-auth TLS fix + Tizen/webOS retry):** recorded PR #132
  (`75d450a`, `build_reqwest_client` calls `init_tls()`) fixing the master CI
  `cargo test` failure at `aa5eb77`; PR CI `51006245199`, master CI
  `51007481047` and CodeQL `51007481126` passed. Retried Tizen and LG webOS
  with that artifact: Tizen `device check` passed but YouTube re-attach failed
  (`device closed 'shell:0 debug 9Ur5IzDKqV.TizenYouTube' before OKAY` plus SDB
  `early eof`/10054; `stc-tv` also 503); LG webOS `device check` passed, `stub`
  attached 28 nodes, `browser` returned 409 then 503 with 0 CDP page targets,
  `stub-alt`/`stub` re-attach 200 and detach 200; iPhone still unreachable.
  Updated RD-7, INS-R15, §8.1 and §11; evidence under
  `target/device-setup/live-20261222/evidence/`.
- **2026-12-21 (Apple session/profile renewal + Apple TV browser-shell):**
  recorded the PR #130 CI artifact pass: interactive `account login --force`
  exit 0 (SMS refused, trusted-device 2FA accepted), `account status --online`
  verified with token expiry `2027-12-21T12:44:43Z`, `default` tvOS profiles
  renewed through `2026-12-28T12:45Z` and `ios-523d45d` iOS profiles with stub
  through `2026-12-28T12:46Z` (identities reused). Apple TV `appletv` passed
  `device check`, device-first inspector attach (29 nodes rev 1, layer `a`,
  1920x1080 PNG 2,871,357 bytes) and live browser-shell 10/10
  (`testid=ic_logo` unique/visible/stable, no dialogs/errors), detached
  cleanly. iPhone `192.168.93.14` remained unreachable, so iOS/SpringBoard is
  still open. Updated RD-7, INS-R15, §8.1 and §11; evidence under
  `target/device-setup/live-20261221b/evidence/apple-renewal-20261221/`.
- **2026-12-21 (Android phone, Tizen re-attach, LG webOS):** added the
  `ba4f5c7` CI Windows + Android APK pass and the PR #126 merged `0047253`
  legacy-SSH fix with its CI artifact `50784330237`. Android phone device-first
  attach, launcher/stub locators, 10/10 live browser-shell, notifications,
  direct Settings and stub launch/activate passed; Tizen real YouTube attach
  still failed at `0 debug` while alias `stub-alt` re-attach passed on retry;
  LG webOS passed `device check` over SSH, inspector attach, locator, PNG,
  10/10 live browser-shell, `stub-alt`/`stub` re-attach and clean detach, with
  real `browser` returning 503 (0 CDP page targets). Apple TV/iOS were blocked
  in that pass by expired profiles, expired stored session (1100) and an
  unreachable iPhone (superseded later the same day: session and profiles were
  renewed, Apple TV browser-shell passed 10/10, iPhone stayed unreachable; see
  the renewal entry above). Updated RD-7, INS-R15, §8.1 and §11; evidence under
  `target/device-setup/live-20261221b/evidence/`.
- **2026-12-21 (live Tizen/Android TV validation):** recorded the CI `d46b3c0`
  Windows artifact plus same-run Android APK pass: Android TV `stc-tv` attach
  (41 nodes, bridge endpoint, screenshot), live browser-shell 10/10 pass,
  input, notifications, Settings and in-session `activate`; Tizen `stc-tv`
  recovery, 99-node attach, PNG screenshot, live browser-shell 10/10 pass and
  still-failing cross-app re-attach plus intermittent CDP degradation; Apple TV
  `device check` passed but prepare failed on expired profiles. Updated RD-7,
  INS-R15 and §8.1; evidence under
  `target/device-setup/live-20261221/evidence/`.
- **2026-12-20 (live three-TV validation):** recorded the Tizen/Apple
  TV/Android TV inspector pass with the CI `72ade0d` Windows artifact and CI
  Android agent APKs: Tizen working PNG screenshot and failed YouTube re-attach
  with `stc-tv` recovery; Apple TV product-set switch, device-first attach, STC
  TV launch, Settings and return; Android TV STC TV attach, locators/input,
  notifications, Settings and in-session `activate`. RD-7/INS-R15 were partial
  at that point (later closed 2026-12-27); evidence under
  `target/device-setup/live-20261220/evidence/`.
- **2026-12-19 (MCP keyboard-hide tool):** added `inspector_hide_keyboard`
  posting `{"kind":"keyboard"}` to `/api/input`; updated the MCP tool catalog
  and local AI inspector-act toolset to 43/7 tools. Covered by the MCP
  definitions count test and a `mcp_stdio.rs` fake-inspector integration test
  (offline only; no device acceptance).
- **2026-12-18/19 (Flutter web Layer A host-browser acceptance + wrapper tap
  fix):** `clickElement` hit-tests `pointer-events:none` Flutter semantics
  wrappers so tap by `testid=` ref reaches the tappable child; added
  `fixtures/web/flutter-semantics.html` and
  `flutter_web_semantics_suite_raw_backend`. PR #93 CI `50350883068` passed
  all jobs plus the aggregate (cargo test log shows the new fixture test `ok`),
  dependency review `50350883178`, Rust advisories `50350883081`; merged as
  `ec332ae`. Host-browser acceptance with the CI Windows artifact against the
  real Flutter 3.47.5 web example passed attach, live URL switch, 15-node
  semantics, locator verify, wrapper tap count 0 -> 1, visual fallback, region
  locator, 1298x830 PNG, Back and detach; evidence in the ignored
  `target/device-setup/flutter-web/evidence/pr93-50350883068-c5646a4/`. Host
  browser only; no physical device and web Layer B is not applicable.
- **2026-12-18 (mock-UI device switching/input/locator specs):** extended the
  committed mock-API Playwright suite with `device-switching.spec.mjs`
  (platform-filtered apps, attach/detach, SDB attach `503` + retry, Tizen
  `APP_SWITCH_REQUIRES_ATTACH` re-attach with failure recovery and round trip,
  Android in-session app/system actions, no-app Home key), `input.spec.mjs`
  (D-pad/shortcut/remote/type/tap/scroll input, freeze and read-only gating)
  and `locators.spec.mjs` (resolve/verify/clear, tree match highlights,
  invalid grammar, locator filter). `mock-server.mjs` gained `switching` and
  `readonly` scenarios, POST endpoints for attach/app/system/detach/freeze/
  input/locator resolve/verify and `/__test/state` call logs; `watchPage`
  counts deliberate expected errors per class. Local Windows evidence:
  inspector-ui `npm run check` and `npm test` 16 passed / 2 visual skipped; no
  SPA source or asset changed. PR #92 merged as `07a9174`; PR CI
  `50346299990` passed all jobs plus the aggregate (18 Playwright tests
  including the Linux visual baselines), dependency review `50346300129` and
  Rust advisories `50346300255` passed; master CI `50348546280` and CodeQL
  `50348546030` passed. Mock-UI only; RD-7/INS-R15 device gaps stay open.
- **2026-12-18 (Tizen RD-7 partial evidence):** recorded the partial Tizen
  device pass on the redesigned shell using the CI `e15fbbb` Windows artifact
  from run `50013723380`: attach to the STC TV, status/snapshot/view,
  locator resolve/verify, served assets, `/api/screenshot` `NO_SCREENSHOT` and
  the live Playwright steps through tabs/selection/locator/D-pad input were
  verified; cross-app re-attach was not verified because YouTube `0 debug`
  closed, SDB auth then failed and the TV left the network. Evidence under
  `target/device-setup/tizen-rd7/evidence/`; no code or generated assets
  changed; RD-7 and INS-R15 were open at that point (later closed 2026-12-27).
- **2026-12-17 (SPA stack migration):** RD-6, branch
  `inspector/rd6-stack-migration`, PR #89: TypeScript + Preact + Vite source
  under `crates/impresario-master/spa/`, Vite-generated committed flat assets,
  static accessible shell and dialog-free scene flow preserved, CI SPA
  typecheck/build/stale-asset check, CodeQL ignores for the generated bundle
  and `spa/node_modules`, quote-style updates in the ID/asset checks, I-240 amending
  I-223. Local Windows evidence: `npm ci`, `npm run check` (0 TypeScript errors),
  `npm run build`, `node --check`, inspector-ui `npm run check` (110 refs /
  123 ids) and `npm test` (7 passed, 2 visual skipped). Merged as `e15fbbb`;
  PR CI `50012264851` passed the SPA checks and all 9 Playwright tests
  (including the Linux visual baselines) plus the aggregate, dependency review
  `50012264327` and Rust advisories `50012264523` passed, and master CI
  `50013723380`/CodeQL `50013723456` passed at `e15fbbb`. Mock-UI only; no
  device run and no screen-reader pass.
- **2026-12-16 (visual baselines):** RD-9, branch `inspector-visual-20261216`,
  PR #85, merged as `d0c9f92`: `tests/visual.spec.mjs` with 14 CI-generated
  Linux baselines, a `workflow_dispatch` baseline-update input, the mock
  `settled` status, and the narrow-layout fixes (sidebar flex-shrink, appbar
  flex basis). PR CI `49759247736` passed all jobs plus the aggregate;
  master CI `49761383335` and CodeQL `49761383261` passed. Mock-UI captures
  only; no device run.
- **2026-12-16 (accessibility):** RD-8 audit and regression, branch
  `inspector-accessibility-20261216`, PR #83, merged as `5f17a29`:
  `tests/accessibility.spec.mjs` (axe in both themes, focus traps, tablist and
  tree keyboard, RTL values), contrast token fixes, ARIA landmarks/labels and
  dialog focus restore. Local 7/7 specs; PR CI `49741469156` passed all jobs
  plus the aggregate (dependency review `49741469160`, Rust advisories
  `49741469103`); master CI `49743140340` and CodeQL `49743139785` passed. No
  device run; automated checks only, no screen-reader pass.
- **2026-12-16:** committed Playwright suite (branch
  `inspector-playwright-20261216`, PR #81, merged as `c4e7cd1`): four specs
  against the mock API, static checks, `inspector UI` CI job, keyboard fixes
  for the shortcuts dialog and the element-search clear. PR CI
  `49735553750` passed all jobs plus the aggregate; dependency review
  `49735553748` and Rust advisories `49735553776` passed. No device run.
- **2026-12-15:** branch `inspector-redesign-20261215` created from updated
  `master` (`ca1a74b`, including Dependabot #71–#73 and the security status
  update #75); local syntax, ID, asset-contract and 16-check smoke re-run
  green. CI run `49482297437` at `d39f001` passed all jobs and the aggregate;
  PR #76 merged as `9d5a288`. No device run yet.
- **2026-12-14:** Full UI redesign (shell, tokens, tabs, palette, theme,
  session diagnostics, scene panel), docs consolidation into this file,
  retirement of `TASK-INSPECTOR.md` / `INSPECTOR-NOTES.md`, inspector section
  migration from `REMAINING-TASKS.md`, local smoke expanded to 16 checks.
  Recorded as `docs/DECISIONS.md` I-236.
