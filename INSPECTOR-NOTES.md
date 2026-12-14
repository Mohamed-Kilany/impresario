# INSPECTOR-NOTES.md — Impresario Element Inspector

Working log for `TASK-INSPECTOR.md` (spec v1). It records the Phase 0 audit,
every corrected assumption, the architecture chosen for v1, the locator
grammar proposal, benchmarks, open questions and deviations.

Status legend: **done**, **in progress**, **deferred** (documented, not
claimable without hardware or owner input).

---

## 1. Phase 0 — repository audit (INS-0.1)

### 1.1 Repo map

| Spec term | Real component | Notes |
|---|---|---|
| master | `impresario` CLI (`crates/impresario-master`, binary `impresario`) | **Not** a resident master with a gRPC endpoint. `impresario service` is the resident runner; it has no gRPC server. |
| agents | per-device executors: `impresario-connector` (web/webOS/Tizen over CDP), Android agent (native ADB), Apple runner (XCTest) | Each is a tonic **server** exposing `impresario.v1.Agent`. |
| agent channel | `impresario-clients::agent_client::AgentClient` / `AgentSession` | Handshake, one command stream, out-of-band screenshots, logs, shutdown. |
| gRPC/proto | `proto/impresario/v1/impresario.proto` → `impresario-proto` | One package, one generated module (`impresario_proto::v1`). |
| DSL crate | `impresario-core` (`ast`, `parser`, `fmt`, `selectors`, `workspace`) | Parser keeps spans; formatter is whole-file. No lossless CST. |
| locator resolution | shared `impresario-locator` matcher; the connector resolves `LOCATOR` cells against inspector snapshots (INS-R4), and Android/Apple runners execute them through a master-side snapshot + `NODE_REF` rewrite | Inspector, connector and the native runner path share one Rust resolver; the ES5 script only acquires nodes and returns CSS handles, while native drivers resolve a cached revision + node id. |
| device/app model | `impresario-core::config` (`DeviceConfig`, `DevicesConfig`), `apps.rs` (`AppConfig`) | Devices have platform/type; apps bind per platform. |
| scheduler/resident | `impresario-core::resident`, `impresario-master::resident` | File-based schedules/watchers; no device session broker. |
| config | `impresario-core::config` + `settings` schema | `ImpresarioConfig` is `deny_unknown_fields`; top-level keys are validated, then deserialized. |
| helper installation | `impresario-clients::transport` + platform-specific code | Connector is spawned per device on an ephemeral loopback port. |
| MCP | `impresario mcp` (stdio, JSON-RPC 2.0, dual-era) | Calls library functions directly; no gRPC client. |
| Web console | `impresario web` (hand-written HTTP/1.1, port 7810) | One request per connection, embedded SPA, no WebSocket. |
| CLI | `impresario-master::cli` (clap) | Commands: config, workspace, validate, parse, devices, run, probe, service, mcp, web, lsp, inspect, mock-agent. |
| TUI | `impresario-master::tui` | Explicitly **out of scope** for the inspector. |

### 1.2 Corrected assumptions

1. **"master" is the CLI process, not a resident gRPC master.** `TASK-INSPECTOR`
   §3.1 assumes a long-lived master that owns devices and serves gRPC. In this
   repo the CLI owns device connections only for the duration of a command;
   the resident runner (`impresario service`) has no gRPC listener. This is the
   central contradiction; the v1 resolution is in §2.
2. **The connector already owns the web device session** and exposes
   `Agent`; a new inspector service can reuse `SessionManager`/`Session`
   without opening a second browser connection.
3. **Scene columns are platform keys**, not actor names. The parser rejects a
   duplicate platform column (`column 'web' is declared twice`). Therefore
   "two actors of the same platform" cannot currently be represented in one
   scene table. The inspector returns `AMBIGUOUS_COLUMN`/`MISSING_COLUMN`
   rather than guessing; adding actor-qualified columns is a DSL change left
   to the owner (open question 3).
4. **Existing selector syntax is `prefix:value`** per platform:
   web `css:`/`xpath:`/`text:`/`textContains:` (bare = CSS); Android
   `id:`/`text:`/`textContains:`/`desc:`/`class:`; Apple
   `accessibilityId:`/`label:`/`labelContains:`/`predicate:`/`type:`.
   There is no Playwright-style `role=...`, `testid=...` or `>>` chaining.
5. **`impresario inspect` is the existing probe CLI**, not an element
   inspector. It must not be renamed or repurposed.
6. **`impresario web` has no WebSocket and closes after one request.**
   The inspector UI therefore uses JSON + Server-Sent Events (SSE) in v1.
7. **MCP is stdio and calls library functions directly.** It is not a gRPC
   client of a resident master. Inspector MCP tools call the inspector HTTP
   API over loopback (the local frontend boundary), not device APIs directly.
8. **`impresario-core` must stay async/gRPC-free** (D-16). The locator and
   inspector-core crates are pure/sync; the connector and master own async.
9. **No local Rust build/test is available.** CI is the only compile/test
   gate; local work is limited to `cargo fmt --all`. The final inspector CI
   run `43267372004` at `e9838c8` is green (see §7). The notes never claim a
   hardware or local-test result that was not observed.

### 1.3 Baseline measurements (INS-0.3)

**Deferred.** Real devices and Appium Inspector are not available in this
environment. No numbers are invented. The hardware-free core pipeline
benchmark is implemented (`impresario inspector bench --scenario
scroll|navigate|modal`); it reports p50/p95/p99/mean for acquisition build,
prune, diff, apply, compact and serialize, view-vs-total nodes, payload bytes
and a mock single-threaded CPU budget. It does not measure CDP, a browser or a
TV; those runs and the Appium comparison remain manual and will be recorded
here only with observed results.

---

## 2. Architecture decision for v1 (spec §3 deviation)

**Decision:** the inspector is a dedicated `impresario inspector` process
that uses a shared pure `impresario-inspector-core` and `impresario-locator`,
plus an **additive** `Inspector` gRPC service on each executor. The Web UI is
served by the inspector process on port `7311` by default; MCP tools call its
loopback HTTP API.

Why this deviates from §3.1:

- There is no resident master gRPC endpoint to host the service. Extending
  `impresario service` into a device-session broker is a much larger change
  and would touch the scheduler's process model.
- A dedicated process can reuse the existing `ConnectorTransport` +
  `AgentClient` flow unchanged and hold one session per attached device.
  Runs still spawn their own connector, so v1 does **not** claim shared
  device sessions. Conflict handling is a file-lease protocol (INS-R2): the
  inspector and runs coordinate through separate lease files, but each side
  still opens its own device session. That is recorded as a deviation, not
  silently ignored.
- The core is still single-sourced: the same `impresario-locator` matcher
  resolves inspector locators and the connector run path. A `LOCATOR` cell is
  resolved against an inspector snapshot and rewritten to a unique CSS handle
  (INS-R4); no second matcher exists in the page script.

**v1 deviations (explicit):**

1. Dedicated inspector process, not a resident master service.
2. JSON + SSE, not protobuf-over-WebSocket. The HTTP gateway is still a thin
   translator; the SPA contains no acquisition logic.
3. Unary inspector RPCs (`Snapshot`, `Input`, `Watch`) rather than the full
   bidi `Session` stream. The Web UI gets SSE updates driven by an in-page
   change binding while attached (INS-R3; `Watch` is a long-poll, not a
   stream); the proto is append-only so the bidi stream can be added later
   without breaking clients.
4. Hand-written embedded SPA (same pattern as `impresario web`), not
   Preact/Vite. No external assets, CSP-safe, one binary. The scene-authoring
   flow was reworked in place on 2026-12-08 (right-bottom dock, searchable
   scene picker, inline composer); the TypeScript + Preact/Vite stack and the
   committed Playwright suite remain deferred as INS-R14.
5. **File leases, not shared sessions or a resident scheduler.** The
   inspector writes `jobs/leases/inspector.<device>.json`; runs keep
   `<device>.json`, so both sides detect contention without a broker.
   `inspector.run_conflict` is enforced: `readonly` (default) keeps the
   inspector attached read-only while a run owns the device, `exclusive`
   detaches the inspector, and `block_run` refuses the run. Runs and the
   inspector still connect independently, which some agents may refuse.
6. **Flutter support is layered; Layer A and the Layer B host adapter are
   wired into the inspector.** Android and Apple acquisition are implemented by
   their own agents and hardware-verified; web/webOS/Tizen use the connector
   snapshot. Layer A detection, `framework` raw data and the
   `FLUTTER_SEMANTICS_OFF` diagnosis landed on 2026-11-26 (I-212/I-213). The
   opt-in `impresario_flutter` package (I-218) supplies `ensureSemantics`,
   `ImpresarioTag`, the `ext.impresario.snapshot` extension and a loopback
   bridge. INS-6.2 (I-219) adds the Rust host adapter: it resolves an endpoint
   before launch, tries the newline-delimited bridge first, normalizes a
   successful snapshot through the same `convert::snapshot_from_proto` path,
   and falls back to Layer A on any failure. Failed probes back off 1/2/5/10/30
   seconds; a bridge that worked once is disabled for the rest of the
   attachment after a later failure. Android forwards the device bridge port
   over a second ADB connection; iOS/desktop use
   `IMPRESARIO_FLUTTER_BRIDGE=host:port`; web stays Layer A only. The connector
   now detects `flt-glass-pane`, clicks `flt-semantics-placeholder` once per
   page and reads `flt-semantics-identifier` as the test id. Widget-inspector
   enrichment (INS-6.3, I-220) is opt-in (`include_widgets`), in-package and
   debug/profile-only; visual fallback (INS-6.4, I-221) normalizes a screenshot
   rectangle to a fragile `region=` locator when no usable tree exists. Android
   on-device Layer B and visual acceptance passed on the A51 on 2026-12-02;
   iOS/web remain. The inspector reports the last acquisition path as
   `status.layer` (`"a"`/`"b"`).
7. **Runner execution is shared for the web family only.** The inspector,
   `impresario-inspector-core` and the connector run path all use
   `impresario-locator` for matching and synthesis. `Session::execute`
   intercepts `Strategy::Locator`, acquires a viewport snapshot through the
   same inspector acquisition path, resolves it with the shared matcher, and
   rewrites the command to a unique CSS handle from
   `window.__impresarioInspector.selectorFor(id)`. Actions and ordinary checks
   require exactly one match (a non-zero selector `index` selects one 0-based
   match); `Count` polls the full match count; `Hidden` succeeds on zero
   matches; probes are best-effort and use a never-matching selector so an
   absent element reports absent. The transient `data-impresario-locator` tag
   is released after the command. Fixture coverage lives in
   `fixtures/web/locators.html` and `run_locator_suite` (raw and
   chromiumoxide). Android and Apple use the same matcher in the master
   (INS-R4 native): the master acquires a viewport snapshot through the
   executor's `Inspector` service, resolves it, and rewrites the outgoing
   command to the additive `NODE_REF` strategy (snapshot revision + node id).
   The native driver validates the revision against its current/previous
   capture cache and answers `STALE_ELEMENT` when it is gone, so the master
   re-resolves (bounded to three attempts inside the step deadline) instead of
   acting on a stale object. `Count` and zero-match `Hidden` are answered from
   the snapshot; probes send node id `0` for an explicit miss.

---

## 3. DSL audit and locator grammar (INS-0.2)

### 3.1 Existing grammar

- A `.scene` table is `| Piece | <platform>... |`.
- A cell is a platform selector value; `-`, `~`, `none`, `null` and empty are
  absent.
- Selector parsing is in `impresario-core/src/selectors.rs`; `Strategy` is a
  closed enum mirrored in the proto.
- Existing scenes/examples use only the legacy `prefix:value` forms.

### 3.2 Proposal (additive, existing scenes unchanged)

The inspector accepts a canonical locator expression in a scene cell **in
addition to** the legacy forms. Detection is unambiguous: a cell is a locator
expression when it starts with one of the locator keywords followed by `=`
or is exactly `focused`, or when it contains a top-level `>>` or starts with
`within(`. Anything else is passed to the existing selector parser exactly as
before. This means every existing scene parses and formats identically.

Kinds:

```
role=<role>[name="..."]...     text=...       label=...
placeholder=...                alt=...        title=...
testid=...                     id=...         css=...        xpath=...
focused                        region=x,y,w,h
```

Modifiers/composition:

```
>>                              descendant scope
within(<locator>)               scope the following locator
[has=(<locator>)]               descendant must match
[has-not=(<locator>)]           descendant must not match
[nth=N] [first] [last]          positional selection
[visible=false]                 include non-visible nodes (default: visible only)
[context=NATIVE|WEBVIEW|FLUTTER|WEB]
[name="..."][exact][i]          name matching options
```

Strings may be quoted (`"..."` or `'...'`) with backslash escapes; `/.../` is
a regular expression. Bare values are accepted for `testid`, `id`, `css`,
`xpath`, roles and region. Whitespace in text/name matching is normalized.

Examples:

```
role=button[name="Sign in"]
role=button[name="Sign in"][disabled=false]
text="Welcome"
text=/^Hi, .+/
testid=login.submit
id=com.app:id/ok
within(role=dialog[name="Delete"]) >> role=button[name="Delete"]
role=list[has=(role=listitem)] >> role=button[nth=0]
```

**Approval note:** `TASK-INSPECTOR` §7.1/§12.3 asks for owner approval before
adding grammar. The owner's instruction for this task was "check and
implement"; this proposal is additive, does not change any existing scene,
and is recorded here. The owner can veto or rename any form before release;
the implementation keeps the grammar in one module so a rename is local.

### 3.3 Scene editing format

- Existing cells keep their bytes. Only the target cell/row is replaced or
  appended.
- New rows are appended after the last table row, aligned to the header
  widths where practical; existing rows are never reformatted.
- Writes are atomic (temp file + rename) and guarded by a SHA-256 revision of
  the file the client last saw.
- Column selection uses the device's `Platform` and the scene header. One
  matching column is auto-selected. Zero or multiple matches return
  `MISSING_COLUMN`/`AMBIGUOUS_COLUMN` with candidates; nothing is guessed.

---

## 4. Open questions (INS-0.4)

| # | Question | v1 answer / status |
|---|---|---|
| 1 | Meaning of master/agents | Answered in §1.2. |
| 2 | Approve locator extension? | Additive proposal in §3.2; implemented under the "implement" directive; owner may veto. |
| 3 | Column keys / same-platform devices | Platform keys; duplicates rejected by the parser. Same-platform devices return `AMBIGUOUS_COLUMN`. Actor-qualified columns deferred to the owner. |
| 4 | Run-vs-inspector conflict default | `readonly` (default) is enforced: a run proceeds, inspection continues and input is refused with `LEASE_READONLY`; `exclusive` detaches the inspector and `block_run` refuses the run. |
| 5 | Start UI automatically? | Only on `impresario inspector`. `inspector.enabled` defaults to false and is currently reserved (the resident service does not auto-start the inspector). |
| 6 | Dart package acceptable? | Yes: `sdk/flutter/impresario_flutter` (INS-6.1, I-218), opt-in, dependency-free and version-gated at Flutter `3.38.0` / Dart `3.10.0`. The host adapter (INS-6.2, I-219) is implemented; Android Layer B acceptance passed on the A51 2026-12-02, iOS/web pending. |
| 7 | Minimum OS/engine versions | Web: Chromium/WebKit with ES5 + `MutationObserver` (webOS/Tizen dev builds). Android/Apple inherit their existing agents' targets; inspector hardware acceptance used Android 11/15, iOS 18.7.8 and tvOS 26.1. |
| 8 | OCR for visual fallback | Template-only is the default; OCR is not implemented/claimed. `region` locators are always marked fragile. |
| 9 | Allow input actions? | Yes when the device session is interactive; the UI shows a read-only banner when input is refused. Scene writes are always explicit. |
| 10 | watchdog integration | No watchdog integration points exist in this repo; the additive tools/RPCs do not rename or remove existing MCP tools or agent RPCs. |
| 11 | When will runner execution use the shared locator? | **All native and web families done (INS-R4)**: the connector rewrites canonical cells to a unique CSS handle; the master resolves Android/Apple cells against an executor `Inspector` snapshot and rewrites them to `NODE_REF` (revision + node id), which the native agents validate and execute. |

---

## 5. Phase checklist

### Phase 0 — Recon and alignment

- [x] INS-0.1 Repo map and corrected assumptions (§1).
- [x] INS-0.2 DSL audit and additive locator proposal (§3); owner approval
      treated as the task's "implement" directive, recorded above.
- [ ] INS-0.3 Baseline measurements — **deferred** (no devices/Appium); no
      numbers claimed.
- [x] INS-0.4 Open questions recorded (§4).

### Phase 1 — Foundations

- [x] INS-1.1 Append-only proto: `Inspector` service/messages, `LOCATOR`
      selector strategy, `INSPECTOR` capability.
- [x] INS-1.2 `impresario-locator`: model, parser/printer, role map, matcher,
      synthesis, stability scoring, tests; the canonical `LOCATOR` strategy is
      accepted by the DSL/proto. The connector run path executes it for the web
      family, and Android/Apple execute it through the master-side snapshot +
      `NODE_REF` rewrite (INS-R4, §2 deviation 7).
- [x] INS-1.3 `impresario-inspector-core`: snapshot model, delta/diff/apply,
      pruning geometry, selection re-resolution, compact snapshot, scene
      column resolution, mock harness, tests.
- [x] INS-1.4 Capability negotiation, config section, `impresario inspector`
      and `inspector status`; the inspector is opt-in and starts no listener
      or acquisition unless the command runs. Resident auto-start is not
      implemented.

### Phase 2 — Web family first

- [x] INS-2.1 Injected viewport script (ES5): pruning, roles, names, stable
      ids, composed/shadow DOM, ancestor clip geometry, scroll hints.
      Same-origin iframe subtrees are traversed (INS-R7): the tree nests frame
      content under its `<iframe>`, frame-local geometry is mapped to top-level
      coordinates, and locators, checks, input and coordinate taps reach into
      nested frames. Cross-origin frames remain opaque, and Android/Apple
      WebView content is covered only through the platform accessibility tree.
- [x] INS-2.2 Pushed refresh (INS-R3): the ES5 observer calls a
      `Runtime.addBinding` callback on DOM mutations, scroll, resize, focus,
      transitions, history and visibility changes; the connector exposes a
      monotonic change counter through the unary `Inspector.Watch` long-poll
      and the inspector re-acquires only on a change (5 s timeout as an idle
      heartbeat), still capped at `inspector.fps` (1-30, default 4). Engines
      without the binding keep polling. Screenshots use the existing
      out-of-band capture.
- [x] INS-2.3 webOS/Tizen real-device attach — transport reuse implemented and
      smoke-tested on both TVs: LG (`lg_webos`, 2026-12-01/02) and the Samsung
      Tizen STC TV app (2026-12-08; cold attach 421 ms, 53 nodes, viewport-only
      live view, 96-132 nodes once Home settled). `NOT_INSPECTABLE` remains a
      structured degradation. Tizen `/api/screenshot` returns `NO_SCREENSHOT`;
      run-engine failure screenshots work. The `0 debug` prepare hang is fixed
      in `04aa928` (kill before debug; hardware re-run `20261208-083542-f176`).
- [x] INS-2.4 Web UI MVP: device list, screenshot + overlay, virtualized
      tree, selection, candidates, details, scene panel. The UI is present and
      exercised by the 2026-12-08 headless-Chrome smoke test, but there is no
      committed Playwright suite yet (INS-R14); the MVP is not claimed as
      Playwright-accepted.

### Phase 3 — Locator synthesis + scene authoring

- [x] INS-3.1 Synthesis + stability scoring + verification with fixtures.
- [x] INS-3.2 Lossless scene edit API (`impresario_core::scene_edit`) with
      byte-preserving tests.
- [x] INS-3.3 Scene operations, column resolution, conflict handling and
      undo. Open scenes are watched on disk: a 250 ms SHA-256 poll emits an
      SSE `update` with `kind: "scene"` when an editor, git or the user changes
      the file, while inspector writes refresh the baseline first so they are
      not reported as external edits. Stale revisions are still refused.
- [x] INS-3.4 Web UI scene flow: diff preview, commit, re-open and undo.
      Commit re-resolves the written locator cell against the live snapshot
      and reports `verified`, `warning`, `invalid` or `unavailable`; the UI
      shows the result, auto-reloads an idle scene after an external edit and
      warns without discarding a pending preview. Reworked on 2026-12-08 into
      a direct, dialog-free flow: the scene dock sits at the right-bottom, the
      scene picker searches by name/path and can create a scene inline, and a
      three-step composer adds the selected element to a new or existing row
      and column. Candidate locators carry rank, stability and live match
      count; an occupied cell needs an explicit inline confirmation; every
      write is preview → commit → verify, with row rename/remove and undo. No
      `prompt()` or `confirm()` remains in the flow. The regression test is a
      headless-Chrome smoke script in the ignored `target/` tree; it is not a
      committed Playwright suite (INS-R14).
- [x] INS-3.5 MCP inspector tools: compact view, wait-for-change, find,
      describe, suggest, verify, input, scene tools, structured errors. The
      live view is also `impresario://inspector/{device}/view`: listed while
      attached, readable with `resources/read`, and subscribable through
      `resources/subscribe`/`notifications/resources/updated` (INS-R5).

### Phase 4 — Android / Android TV

- [x] INS-4.1 Android agent inspector: UiAutomator capture, viewport pruning,
      screenshot, tap/type/scroll/focus/Select/keyboard hide and
      detach/reattach. Hardware-verified on the Galaxy A51 and Android TV on
      2026-11-15/16. INS-R8 is complete in code: Gradle packages all three APKs
      in CI, Compose `testTag` values surface as `resource-id` only when the app
      opts into `testTagsAsResourceId`, and the SPA exposes a remote D-pad plus
      keyboard bindings. Native `LOCATOR` execution is implemented through
      master-side snapshots + `NODE_REF` (INS-R4, §7).

### Phase 5 — Apple (iOS, tvOS)

- [x] INS-5.1 Apple agent inspector behind `AgentService`: bulk XCUITest
      snapshot, screenshot, focus/D-pad, scroll, Select and detach/reattach;
      iPhone Wi-Fi and tvOS hardware acceptance on 2026-11-15/16. XCTest rejects
      inspector typing on tvOS, so the run path uses focus + Select. WKWebView
      bridging remains INS-R7; native `LOCATOR` execution is implemented
      through master-side snapshots + `NODE_REF` (INS-R4, §7).

### Phase 6 — Flutter

- [x] **INS-6.1 Dart package — implemented; Android on-device acceptance passed 2026-12-02; iOS/web pending.**
      `sdk/flutter/impresario_flutter` provides `Impresario.ensureSemantics`,
      `ImpresarioTag`/`labelFallback`, viewport-pruned snapshots, the
      `ext.impresario.snapshot` extension and the optional loopback bridge,
      with an example app, unit/widget tests and a CI `flutter` job on Flutter
      `3.47.5` (run `46049803499` at `feb54ce` passed all nine jobs). Minimum
      versions are Flutter `3.38.0` / Dart `3.10.0`; older versions use Layer A
      identifiers or the QA-only label fallback. Android Layer B and visual
      acceptance passed on the A51 harness on 2026-12-02 (I-218); iOS/web runs
      remain.
- [x] **INS-6.2 Host adapter + normalizer — implemented; Android acceptance
      passed 2026-12-02; iOS/web pending.** Layer A detection, the `FLUTTER_SEMANTICS_OFF` diagnosis and
      web placeholder activation are wired. The master consumes the package's
      loopback bridge before Layer A, normalizes through the shared converter,
      backs off failed probes and forwards the Android bridge port (I-219).
      Android Layer B was observed on the A51; iOS/web remain untested.
- [x] **INS-6.3 Widget-inspector enrichment — implemented; Android enrichment
      observed on the A51.** The opt-in package maps semantics ids to user widgets behind
      `include_widgets`; `widget_type`/`widget_key` are debug/profile and
      `source_location` is debug-only. The wire adds request field 9 and node
      fields 39-41, the Web UI details pane and MCP `inspector_describe` expose
      them; the A51 harness returned `ElevatedButton` with its source location,
      while the release-only Doo build still cannot exercise them (I-220).
- [x] **INS-6.4 Visual fallback - implemented template-only; Android
      acceptance passed 2026-12-02; iOS/web pending.** `POST /api/visual/region` and MCP
      `inspector_region_locator` clamp a logical-pixel rectangle, normalize it
      to `region=x,y,w,h` and return `fragile: true` plus tree availability,
      clamping and overlap notes. The Web UI adds Region select with a drag
      overlay, auto-enables it only when the snapshot has no visible nodes or
      reports `NOT_INSPECTABLE`/`FLUTTER_SEMANTICS_OFF`, and points a
      black/uniform frame at TASK-3 instead of claiming DRM. There is no OCR or
      template hash because the grammar has no image matcher (I-221). The
      Flutter example exposes an `ExcludeSemantics` target (`visual.target`) and
      a widget test proves it stays out of the semantics snapshot. CI run
      `46589883191` at `1441737` passed all nine jobs and the aggregate gate
      after a rerun of the proto job, whose first attempt stopped in
      `bufbuild/buf-setup-action@v1` setup on GitHub API rate limiting. Android
      on-device acceptance passed on the A51; iOS/web pending.
- [ ] *Acceptance:* in the sample Flutter app, every interactive widget tagged
      with `ImpresarioTag` is selectable and produces a unique `testid` locator
      on Android, iOS and web; untagged widgets with labels produce
      `role`/`label` locators; a deliberately untagged, unlabeled widget
      triggers the diagnostic and visual fallback. *(Android passed on the A51
      with the disposable harness on 2026-12-02; iOS/web remain.)*

### Phase 7 — Hardening and release

- [x] INS-7.1 Lease/scheduler integration — **done for the file-lease
      layer** (INS-R2): `inspector.run_conflict` is enforced through separate
      inspector/run lease files (`readonly` downgrades inspector input,
      `exclusive` detaches it, `block_run` refuses the run), stale leases are
      removed by dead pid and the mode/owner is surfaced in status and the SPA.
      A resident scheduler and shared device session remain out of scope; both
      sides still connect independently.
- [x] INS-7.2 Security items: loopback default, Host/Origin checks, token,
      CSP, path sandboxing, atomic writes, secure-field masking. Deviation:
      the SPA authenticates non-loopback EventSource/initial loads with
      `?token=` (no cookie exchange yet).
- [ ] INS-7.3 Full benchmark run — **deferred** with hardware; the mock
      pipeline benchmark is implemented.
- [x] INS-7.4 Docs added (`CLI.md`, `WEB.md`, `MCP.md`, this file) and the
      anti-breakage gates are enforced (INS-R12): CI has a `proto` job
      (`buf lint` plus `buf breaking` against the previous commit in a patched
      detached worktree), the connector has a 2,000-node p95 run-path latency
      gate, `tests/handshake_matrix.rs` pins the old/new executor matrix, and
      locator cells complete and hover through the shared
      `impresario-locator` vocabulary in the pure service, the LSP and the
      VS Code/WASM front end. The existing fixture suite and the legacy
      selectors remain untouched and run alongside the new locator suite.
- [x] INS-7.5 Final checklist updated honestly (§6).

---

## 6. Definition-of-done status (honest)

| Item | Status |
|---|---|
| Web UI + MCP on all seven families + Flutter | **Partial**: web/webOS/Tizen through the connector, Android through UiAutomator, Apple through XCUITest; Flutter uses Layer A semantics plus the opt-in Layer B bridge via the host adapter (INS-6.2), with Android Layer B acceptance passed on 2026-12-02 and iOS/web pending. The live view is a subscribable MCP resource (INS-R5). |
| Viewport-only acquisition/transport/UI | **Yes**: the web script clips before returning; Android and Apple prune to the viewport in their agents. |
| Auto-update on scroll/navigation/modal/focus | **Web family: yes** (INS-R3): `MutationObserver` plus scroll/resize/focus/transition/history/visibility listeners call a `Runtime.addBinding`, and the inspector re-acquires on the connector's change counter (still capped at `inspector.fps`, default 4), with post-input refresh. Android/Apple refresh at `inspector.fps`; old engines without the binding fall back to polling. |
| Select → ranked locators → scene add with column auto-fill → verify | **Yes in the UI, Playwright-pending**: select/suggest/add/fill/replace/rename/remove/validate/undo run in a dialog-free right-bottom dock; column auto-fill, missing-column add and explicit ambiguity choice are covered. Written locator cells execute through the web connector and through Android/Apple (`NODE_REF`, INS-R4). Commit re-resolves the written cell against the live snapshot and the UI surfaces the result (INS-R6). Covered by a headless-Chrome smoke test on 2026-12-08, not yet by a committed Playwright suite (INS-R14). |
| Graceful degradation + fuzz/property suites | **Yes** (2026-11-24): converters are total; malformed, duplicate, cyclic, missing-parent and over-depth nodes are skipped into `Snapshot.degraded[]` with a node path and reason; limits bound 5,000 nodes, depth 80, text/identifiers/`raw`/messages and 256 degraded entries; non-finite geometry is clamped and control characters are stripped while RTL/bidi text is preserved. A 128-case proptest fuzzes arbitrary agent snapshots through conversion, validation, JSON round-trip and compact rendering; delta/geometry property tests remain green. |
| Flutter addressability + fallback | **Partial**: Layer A semantics with detection, `FLUTTER_SEMANTICS_OFF` diagnosis and web placeholder activation are wired; the opt-in package provides `ImpresarioTag`/identifiers and Layer B snapshots, and the host adapter (INS-6.2) consumes them with Layer A fallback and Android acceptance passed on the A51. Widget enrichment (INS-6.3) is implemented in-package behind `include_widgets` (debug/profile; source locations debug-only) and surfaced in the Web UI/MCP. Visual fallback (INS-6.4) is implemented template-only: normalized `region=` locators through `/api/visual/region` and MCP `inspector_region_locator`, always fragile, with no OCR/template hash; the Flutter example has an `ExcludeSemantics` target. Android Layer B and visual acceptance passed on the A51 2026-12-02; iOS/web remain. |
| Master changes, leases, capability negotiation, config/CLI | Capability/config/CLI done; file-lease coordination is enforced (`readonly`/`exclusive`/`block_run`) with mode/owner surfaced in status and the SPA; shared device sessions remain out of scope. |
| Anti-breakage gates | **Yes** (INS-R12): existing suites are untouched; CI `buf lint`/`buf breaking` compares `proto/` with the previous commit in a patched detached worktree; the connector executes `LOCATOR` cells through the shared matcher while `dispatch` routes every legacy selector exactly as before; `tests/handshake_matrix.rs` proves a `1.0.0` executor without `INSPECTOR` still runs, a future `1.x` with an unknown capability is tolerated and a `0.x` major mismatch is a `PROTOCOL` device error with exit 3; `run_path_locator_resolution_stays_within_budget` gates 2,000-node p95 resolution at 100 ms; the LSP and VS Code/WASM front ends complete and hover locator cells. |
| Docs + notes reviewed | Docs added; owner review pending. |

---

## 7. Test and benchmark log

**CI status: green.** The final inspector CI run `45356788456` at `d18c387`
passed every job: rustfmt, clippy (`--workspace --all-targets --locked -- -D
warnings`), `cargo test --workspace --locked --jobs 1`, the Windows release
build, editor (TypeScript, WASM corpus, VS Code host), proto (`buf lint` plus
`buf breaking`), Android (JVM unit tests, APKs) and Apple (Swift package). The
Apple Xcode run `45356788584` at the same commit passed the generated-wire job
and the unsigned tvOS/iOS build, and its generated Swift sources are
byte-identical to the committed files. No local Rust build/test ran; CI is the
authority. New tests live next to their code:

- `impresario-locator`: parser/printer round-trip, role map, matcher,
  synthesis ranking, dynamic-text rejection, stability golden cases.
- `impresario-inspector-core`: delta apply == full snapshot property,
  clipping geometry, pruning, selection re-resolution, compact snapshot,
  column resolution.
- `impresario-core::scene_edit`: byte-preserving edits on every repo scene,
  append/fill/replace/rename/remove, revision conflict.
- connector: inspector script ES5 lint, snapshot payload deserialization,
  capability advertisement.
- master: inspector HTTP routing/security tests, MCP tool schema/structured
  errors, scene preview/commit/undo, bench invariants.

INS-R4 follow-up (2026-11-23): CI run `45122513397` at `cabd15d` passed all
eight jobs (rustfmt, clippy, `cargo test --workspace`, Windows release build,
editor, Android, Apple and the aggregate gate). The workspace log shows
`locator_suite_raw_backend` and all five `locator_exec` unit tests passing.
New coverage:

- `impresario-connector/src/locator_exec.rs`: five unit tests for the wire-node
  adapter, state/visibility mapping, `within` scoping, missing parents and
  invalid locator text.
- `fixtures_suite.rs`: `locator_suite_raw_backend` and the feature-gated
  `locator_suite_chromiumoxide_backend` drive `fixtures/web/locators.html`
  through role/name, native id, `testid`, shadow DOM, ambiguity, selector
  `index`, `Count`, `Hidden`, ordinary missing checks and present/missing
  probes. The default CI job runs the raw entry.
- Connector counts: 58 unit tests (63 with `chromiumoxide-backend`); seven
  integration tests without the feature, eight with it.

INS-R5 (2026-11-23): the inspector view is a subscribable MCP resource. New
coverage:

- `crates/impresario-master/src/mcp/resources.rs`: view-URI encode/decode
  round trip and malformed-shape rejection; per-URI subscription tracking;
  static docs and missing URIs refused; watcher registration idempotent and a
  racing resubscribe keeps exactly one watcher.
- `crates/impresario-master/tests/mcp_stdio.rs`: a loopback fake inspector
  (`/api/status`, `/api/view`, `/api/wait`) proves `resources/list` advertises
  `impresario://inspector/phone/view` with `_meta` device/revision,
  `resources/read` returns the compact view, another device's URI is refused,
  a revision bump produces `notifications/resources/updated` on the protocol
  channel, and `resources/unsubscribe` is idempotent. The handshake advertises
  `resources.subscribe: true`.
- The watcher long-polls `/api/wait` for 5 s, starts once per URI, verifies the
  attached device on every wake, resyncs after a detach or inspector restart
  and stops when the subscription is removed.
- CI run `45229626731` at `d8d27e3` passed all eight jobs. The workspace log
  shows `mcp::resources::tests::a_racing_resubscription_keeps_exactly_one_watcher`,
  `view_uris_round_trip_and_reject_bad_shapes`,
  `subscriptions_are_tracked_per_uri_and_static_docs_are_refused`,
  `watch_registration_is_idempotent` and
  `inspector_view_is_listed_read_and_subscribable` passing.

INS-R6 (2026-11-23): post-commit verification and scene file watching. New
coverage:

- `crates/impresario-master/src/inspector/scene.rs`:
  `verification_reports_verified_warning_and_unavailable` covers a unique
  `testid` match, zero matches, an unparseable locator and no attached
  snapshot; `verification_warns_when_a_locator_is_ambiguous` covers two
  matches. A commit now returns `verification`
  (`verified`/`warning`/`invalid`/`unavailable`/`not_applicable`) and records
  its status in the audit trail.
- `crates/impresario-master/src/inspector/mod.rs`:
  `scene_watch_reports_external_changes_once` proves an unchanged file is
  silent, a rewrite is reported once with both revisions, an inspector write
  that refreshes the baseline is not misreported, and a deletion is reported
  once.
- The embedded SPA suite grew to 40 checks: commit shows the verification line
  and toast, an external scene event auto-reloads an idle scene, an event
  during a preview keeps the diff and warns, and reloading then adopts the new
  revision. The suite runs against the mock API with the real assets.
- CI run `45235215047` at `8cbea3c` passed all eight jobs, including the
  Windows release build. The cargo-test log shows
  `inspector::scene::tests::verification_reports_verified_warning_and_unavailable`,
  `inspector::scene::tests::verification_warns_when_a_locator_is_ambiguous` and
  `inspector::tests::scene_watch_reports_external_changes_once` passing.

INS-R3 (2026-11-24): in-page push instead of DOM polling. New coverage:

- `crates/impresario-connector/src/inspector.rs`: the injected ES5 script
  (v4) installs a `MutationObserver` plus scroll/resize/focus/transition/
  popstate/hashchange/visibility/fullscreen listeners and patched
  `history.pushState`/`replaceState`; all call the `Runtime.addBinding`
  callback. `inspector_script_is_es5` also bans post-ES5 syntax and
  `inspector_script_pushes_dom_and_navigation_changes` checks the observer,
  binding name, focus/hash/pushState hooks and the locator-tag filter.
- `crates/impresario-connector/src/backends/raw.rs`:
  `binding_calls_are_forwarded` proves a `Runtime.bindingCalled` event becomes
  a shared `BindingEvent`.
- `crates/impresario-connector/src/session.rs`:
  `change_signal_is_monotonic`, `wait_wakes_on_a_later_change` and
  `wait_returns_immediately_for_an_observed_change` cover the connector-owned
  counter; `inspector_push_is_opt_in` proves only `inspector_push=true`/`1`
  installs the binding.
- `crates/impresario-connector/tests/fixtures_suite.rs`:
  `push_watch_reports_page_changes` drives a real headless Chromium page,
  settles the load-time churn, clicks a fixture button and proves the `Watch`
  long-poll wakes with a larger sequence while `push` stays true.
- `crates/impresario-master/src/inspector/mod.rs`:
  `tick_polls_until_push_is_active` covers the `PUSH_ACTIVE`/`PUSH_FALLBACK`
  decision. The watcher serializes acquisition with `snapshot_gate`, caps
  change-driven snapshots at `inspector.fps`, uses the 5 s Watch timeout as an
  idle heartbeat, and clears its `alive` flag before abort so an in-flight
  snapshot cannot publish after detach.
- CI run `45336056795` at `ce00739` passed all eight jobs, including the
  Windows release build. The cargo-test log shows
  `push_watch_reports_page_changes`, `inspector_push_is_opt_in` and the three
  `session::change_signal_tests` passing against a real Chromium (the fixture
  suite ran 7/7, not skipped).

INS-R2 (2026-11-24): file-lease coordination between runs and the inspector.
New coverage:

- `crates/impresario-master/src/jobs.rs`:
  `inspector_lease_reserves_a_device_only_for_block_run`,
  `exclusive_inspector_lease_lets_a_run_preempt_it` and
  `stale_inspector_lease_is_not_a_blocker` cover the separate
  `inspector.<device>.json` lease, `readonly`/`exclusive`/`block_run`
  admission, ownership-checked release, persisted mode and dead-pid cleanup.
- `crates/impresario-master/src/inspector/mod.rs`:
  `run_conflict_policy_selects_the_inspector_action` pins the policy mapping.
- `crates/impresario-master/src/inspector/api.rs`:
  `read_only_lease_maps_to_a_conflict_response` proves `LEASE_READONLY`
  becomes HTTP 409 and existing `NOT_SUPPORTED`/unknown-device/transport
  statuses are unchanged.
- The SPA lease banner and disabled-input path are exercised manually through
  the JSON API; the local Playwright harness file is missing, so they are not
  claimed as re-run by that suite.
- CI run `45338868848` at `c6ae5b0` passed all eight jobs (rustfmt, clippy,
  workspace tests, Windows release build, editor, Android, Apple and the
  aggregate gate) with the INS-R2 lease code and its tests.

INS-R4 native locator execution (2026-11-24): Android and Apple runners now
execute canonical locator cells through the same resolver as the inspector and
the web connector. New coverage:

- `crates/impresario-master/src/exec.rs`: `resolve_native_locator` acquires one
  viewport `Inspector.Snapshot` inside the step deadline, converts it with the
  shared `snapshot_from_proto`, and resolves it with
  `impresario_locator::resolve`. The outgoing command is rewritten to the
  additive `NODE_REF` strategy (`snapshot_rev` + `node_id`). `Count` and
  zero-match `Hidden` are answered from the snapshot; probes send node id `0`
  as an explicit miss; a stale executor reference is re-resolved at most three
  times inside the same deadline. The planner unit tests cover unique matches,
  index selection, ambiguity, zero-match retry/expiry, `Count`, `Hidden` and
  probe misses.
- Android `UiAutomatorDriver` keeps the current and previous captures in a
  revision registry, resolves `NODE_REF` by revision + id, answers
  `STALE_ELEMENT` for an evicted revision, and drives click/long-click/set-text/
  clear/visibility/enabled/focused/bounds/text through the captured node.
  `SelectorSpecTest` pins revision validation and the explicit miss; the
  instrumented `nodeRefDrivesACapturedNodeAndRejectsStaleRevisions` clicks a
  captured home row into the Text screen and then rejects a vanished revision.
- Apple `InspectorRevisionCache` keeps the same current/previous window;
  `XCUIDriver.nodeRefMatches` resolves the captured element, and
  `InspectorProvider.watch` answers `push=false` because Apple has no in-page
  change source (the master's documented fps fallback). The committed
  `impresario.pb.swift`/`impresario.grpc.swift` are the exact CI-generated
  artifact (`A5C0CC7B…` / `7F1CD604…`), so the `NODE_REF` selector fields and
  the async `Watch` conformance cannot drift.
- The connector rejects `NODE_REF` as non-executable on web, so the
  executor-internal strategy never leaks into the connector path.
- CI run `45356788456` at `d18c387` passed all eight jobs; Apple Xcode
  `45356788584` passed the wire job and the unsigned tvOS/iOS build. Local
  Android JVM validation with JDK 21 and the cached Gradle 9.6.0:
  `gradlew --no-daemon test` and `gradlew --no-daemon assembleDebug` both
  succeeded (42 s / 25 s).
- Android phone hardware (Galaxy A51, `192.168.93.76`, Android 13, fresh
  agent install): three consecutive 16-step native-locator runs
  `20261124-094207-f9bd`, `20261124-094224-7b37` and `20261124-094242-8168`
  passed 16/16 steps each. The play uses canonical cells
  (`role=text[name="stub badge"]`, `role=button[name="Basic controls"]`,
  `testid=stub_button`, `testid=stub_counter`, `testid=stub_status`) for
  visible/enabled/text/count/hidden checks, a `NODE_REF` click into the Basic
  controls screen, then `NODE_REF` text assertions after the click. A legacy
  `id:` comparison run (`20261124-093520-751a`) still passes on the same
  device, and focused-row probes on the Text entry and Scroller rows
  (`20261124-093645-f6da`) confirm `NODE_REF` clicks across rows.
- Apple TV hardware: the inspector reaches the installation step but the TV
  rejects `host.app` with `0xe8008015` (no valid provisioning profile); the
  four profiles expired on 2026-11-23 and `apple signing provision` answers
  developer error 1100 (Apple ID session expired), so renewal needs an
  interactive `impresario account login`. The tvOS build, wire generation and
  Swift tests are green; the tvOS hardware locator run remains pending that
  login and is not claimed as observed.

Agent-payload hardening (2026-11-24): `snapshot_from_proto` in
`crates/impresario-master/src/inspector/convert.rs` treats every agent
snapshot as untrusted input. The converter is total: unknown roles and scroll
axes fall back (`generic`, `vertical`), malformed nodes are skipped and
recorded in `Snapshot.degraded[]` with `node_path: nodes[i]` and a reason, and
the rest of the tree ships. Enforced limits and rules:

- At most 5,000 retained nodes; excess keeps a parent-closed breadth-first
  subset, restores input order and records a `PARTIAL` summary. Depth is
  capped at 80 with the root at depth 0.
- 4,096 characters per text/name/identifier field, 16,384 for `raw`, 1,024
  for the device name and degraded messages. Truncated node text sets
  `text_truncated`; identifier truncation records a `PARTIAL` entry.
- Id `0`, duplicate ids, missing parents, parent cycles (including
  descendants of a bad chain) and over-depth chains are skipped with per-node
  degraded entries. Children may arrive before their parents.
- Coordinates are clamped to ±1,000,000 logical units, sizes to
  0..1,000,000, `visible_fraction` to 0..1, non-finite geometry to 0, pixel
  ratio to (0, 100] and pixel dimensions to 100,000.
- Control characters are stripped from every field; newlines/tabs survive
  display text only. Bidi/format characters such as U+202E/U+202C/U+200F are
  preserved so RTL labels keep their direction.
- Degraded entries are capped at 256, including one summary for omissions.

Tests cover malformed ids/duplicates/missing parents/cycles and their
descendants, child-before-parent order, the depth limit, parent closure under
the node cap, geometry/text/raw sanitization, large-coordinate clamps, RTL/bidi
preservation and the degraded cap. The proptest
`arbitrary_agent_payloads_are_total_and_well_formed` (128 cases) drives
arbitrary ids/parents/roles/text/floats through conversion and asserts no panic,
unique ids, retained parents with no cycles, depth/node caps, finite geometry,
bounded strings, JSON round-trip equality and terminating compact rendering.
Invalid UTF-8 cannot reach the converter because proto `string` fields are
UTF-8 validated by prost at decode. CI run `45392866814` at `df13adb` passed
all eight jobs; the cargo-test log shows all ten
`inspector::convert::tests::*` tests and the proptest passing.

INS-R7 same-origin frames (2026-11-25): the ES5 inspector and helper now walk
nested same-origin frames. The snapshot keeps one viewport: frame nodes nest
under their owning `<iframe>`, frame-local bounds are translated/scaled into
top-level coordinates through every ancestor frame, and `raw.frame` carries the
document-order path (`0`, `0/0`) while top-level nodes omit it. A frame's own
offscreen content is pruned, visibility intersects the top-level rect with the
frame clip, and the focused element is resolved through the frame chain once
per snapshot (`activeElementDeep`). Locator cells, ordinary CSS/XPath checks,
focus, hide-keyboard and the JS key fallback resolve the deep active element /
owner document, so a focused control inside a frame still receives keys. A
coordinate-only tap descends with `deepElementFromPoint`. `file://` fixtures
need `--allow-file-access-from-files`, which the test launcher now passes.
Tests: `fixture_suite_raw_backend` is joined by `frame_suite_raw_backend` and a
feature-gated chromiumoxide entry (eight integration tests without the feature,
eleven with it; the connector now has 74 unit tests by default and 79 with the
feature). `fixtures/web/frames.html` nests `frames-inner.html`, which
nests `frames-deep.html`; the suite asserts the parent chain
(`deep-frame` before `outer-frame`), top-level geometry
(inner `(155,125)`, deep `(169,279)` ±2 px), `raw.frame`, pruning of frame
offscreen content, `Hidden` for the offscreen node, locator click on
`inner-button` and `deep-button`, typing and focus in `deep-input`, a
`key_dispatch=js` `Num5` producing `key-53` in the deep document, the focused
snapshot naming `deep-input`, and a coordinate tap through both frames. Unit
tests pin the required frame helper surface and the top-level-clip visibility
rule. CI run `45776126562` at `4dd3464` passed all eight jobs; the cargo-test
log shows `frame_suite_raw_backend ... ok`, the 74 connector unit tests and all
eight default integration tests. `daadf52` corrected stale proto key naming and
kept invalid-XPath errors and top-level visibility behaviour stable; the
coordinate tap derives `deep-tap`'s centre from the post-action focused snapshot
because locator actions scroll the inner frame (`57272b0`), and the fixture
smoke check waits on `#top-button` because the body is intentionally zero-height
(`4dd3464`). Limitations: cross-origin frames
remain opaque (no CDP target auto-attach), and Android WebView / Apple WKWebView
content is covered only by the platform accessibility tree — there is no
WebView devtools DOM bridge. Frame geometry assumes axis-aligned
translation/scale, not rotation or skew.

INS-R8 is implemented in code (2026-11-25): the Android CI job assembles and
uploads all three APKs with `gradle assembleDebug`, while the runtime
`resolve_android_apks` locates them; `testIdFromResourceId` keeps the segment
after `id/` only when the app opts into `testTagsAsResourceId`
(`InspectorNodeTest` covers prefixed, plain and absent ids); the SPA ships a
`div.dpad` with up/down/left/right/ok/back/home plus arrow/Enter/Back keyboard
bindings, pinned by the `assets.rs` tests; and `focus_model` is `Dpad` for
webOS/Tizen/Android TV/tvOS and `Both` for Android/iOS (converter test). Real
Android phone/TV and Apple TV re-validation of these code paths is pending
hardware.

CI is authoritative for INS-R7/R8: run `45776126562` at `4dd3464` passed all
eight jobs, including `frame_suite_raw_backend` against real Chromium on Linux,
the Android JVM tests/APK assembly and the Apple Swift package. Locally only
`cargo fmt --all`, `git diff --check` and Node parses of both embedded ES5
scripts ran.

Benchmark harness: `impresario inspector bench` runs the hardware-free core
pipeline over deterministic synthetic snapshots (`scroll`, `navigate`, `modal`)
and emits JSON or a table with p50/p95/p99/mean for acquisition build, prune,
diff, apply, compact and serialize, view-vs-total nodes, full/delta/compact
payload bytes, a mock single-threaded CPU budget and a mock `event_to_render`
pipeline metric. It accepts `--device` only as a report label; it does not
contact a device. Real-device and Appium numbers are manual and will be
committed here only when observed.

INS-6.4 visual fallback (2026-12-01): the locator grammar has a `region=` kind
but no image/template matcher and the repository has no OCR, so the
implementation is template-only: a screenshot rectangle is clamped and
normalized to `region=x,y,w,h`, always reported fragile, and no hash or
nearby-text anchor is invented. One server path, `POST /api/visual/region`,
backs both the Web UI and MCP `inspector_region_locator`; unit tests cover
clamping, rounding, invalid rectangles, tree availability and overlap notes.
The SPA adds Region select, a drag overlay, auto-enable only for empty or
degraded trees, and a black/uniform-frame explanation that points at TASK-3.
The Flutter example adds an `ExcludeSemantics` target and a test that its text
never enters the semantics snapshot. Local JS/Dart/format checks passed; CI was
the Rust gate: run `46589883191` at `1441737` passed all nine jobs and the
aggregate gate after a rerun of the proto job past a
`bufbuild/buf-setup-action@v1` GitHub API rate limit. No hardware result is
claimed.

INS-6.3 Flutter widget enrichment (2026-11-29): implemented in the package
rather than as a host VM-service client, because the element tree and
semantics-id mapping are already in-process and the existing extension/bridge
can carry the result. `include_widgets` is opt-in; the walk skips semantics
wrappers and reports the closest user widget. Type/key are available in
debug/profile and `source_location` only in debug, because
`RenderObject.debugSemantics` is release-null and `DiagnosticsNode.toJsonMap` is
assert-gated. The host forwards the flag, sanitizes the three fields to
128/256/512 characters, shows them in the Web UI details pane and returns them
from MCP `inspector_describe`. Dart widget tests cover enrichment and the
opt-out path; Rust tests cover bridge forwarding/normalization; asset tests pin
the details rows. CI run `46198518421` at `ecc817f` passed all nine jobs and
the aggregate gate. The A51 harness returned `widget_type: "ElevatedButton"`
and `source_location: .../lib/main.dart:44:22`; the installed Doo build remains
release-only and cannot exercise enrichment.

INS-6.2 Flutter Layer B host adapter (2026-11-29): the master resolves an
endpoint before launch, tries the package's newline-delimited bridge first,
normalizes a successful snapshot through `convert::snapshot_from_proto`, and
falls back to Layer A on any failure. Failed probes back off 1/2/5/10/30 s; a
proven bridge that later fails is disabled for the attachment. Android forwards
the bridge port over a second ADB connection, iOS/desktop use
`IMPRESARIO_FLUTTER_BRIDGE`, and web stays Layer A with one-time
`flt-semantics-placeholder` activation and `flt-semantics-identifier` reads.
Unit tests cover the bridge protocol/token/error paths, malformed payloads,
platform fallback, offscreen fractions, backoff, budget forwarding and the web
script markers. CI run `46194818512` at `7763eab` passed all nine jobs.

Inspector hardware re-validation (2026-12-01/02): Android (`android-phone`,
`192.168.93.76:38891`, SM-A515F/Android 13) returned 18 Layer A nodes in 42 ms
and a 1080x2400 PNG (95,880 bytes); `testid` suggest/verify passed, a ref tap
focused the Text entry and typed `hello android`, region selection produced a
fragile locator, and detach/reattach passed. LG webOS (`lg_webos`,
`192.168.93.172`) returned 28 Layer A nodes in 159 ms and a 1920x1080 PNG
(115,146 bytes); `id=stub_title` verified unique+visible, D-pad down/up changed
focus and the key log, `region=0.0333,0.0407,0.3349,0.0556` reported
`fragile:true`/`tree_available:true`, and detach/reattach passed. T2-R3
check/install/uninstall/check passed on both; signature evidence was reported
unsupported as designed. INS-R8's CI helper/test/stub APKs installed and ran on
the A51, D-pad focus and `resource-id`→`testid` mapping worked on the native
stub, and Compose `testTagsAsResourceId` was not exercised on-device.

Flutter Layer B and visual hardware acceptance (2026-12-02): passed on the A51
with the disposable `impresario-layerb` harness
(`com.example.impresario_layerb`) and CI run `46879084323` at `d930736`. Layer B
attached with 11 nodes in 77 ms. `testid=counter.increment` was suggested at
score 100 and verified unique+visible; tap-by-ref `e6` changed `Count: 0` to
`Count: 1`; enrichment returned `widget_type: "ElevatedButton"` and
`source_location: .../lib/main.dart:44:22`; `visual.open` reached the
`ExcludeSemantics` page, whose text stayed out of the snapshot; the region
normalized to `region=0.0243,0.0923,0.7292,0.6927` with `fragile: true` and
`tree_available: true`; the screenshot was 1080x2400 (73,936 bytes); and
detach/reattach returned on Layer B. A cold `--app impresario-layerb` launch
also attached with 11 nodes. The run exposed an input bug: a Layer B-only
attachment never captures the platform tree, so the Android agent still had
`inspectorPixelRatio = 1f` and injected logical coordinates as pixels;
`d930736` falls back to `displayMetrics.density` with JVM tests, and CI
`46879084323` passed all nine jobs and the aggregate gate. The Honor `.55`
device still freezes the agent (PowerGenie) and crashes UiAutomation on `--app`,
so the final acceptance used the A51. Evidence:
`target/device-setup/hardware-evidence-20261201/`; the acceptance script is
`target/device-setup/flutter-layerb-accept.ps1`. iOS/web Layer B remains
untested.

Tizen real-device attach and key dispatch (2026-12-08): the Windows artifact from
CI `48000241441` at `b0876ca` attached to the real STC TV app
(`aMu5lvXNXE.JawwyTV`, Tizen 9.0, DUID `P7CIFS3MU3C26`) over the native SDB
transport. A cold attach after `0 was_kill` returned `session-1` in 421 ms with
53 settled inspector nodes at 1920x1080; after the Home feed loaded, viewport
snapshots held 96-132 nodes including the `Watch Now` button. `device check`
reported Tizen 9.0, the DUID and 905 apps. `/api/view`, `/api/node` and
`/api/input` worked end to end: typing the landline took 11.4 s, a coordinate
tap 2.5 s, and correlated Tizen keys under the 20 s reply budget (I-222) took
11.3-13.2 s for `ok` and `pause`; one `play` reply took 21.1 s and then wedged
the app's JS thread (`Runtime.evaluate` timeouts, degraded snapshots), so the
formal play ends paused and does not depend on resume. The later passing play
`20261208-070117-f879` saw `ok` in 1.03 s, `click => WatchNow` in 6.54 s and
`pause` in 494 ms once the app was warm; every key still waited for the device
reply, so no action overtook the next step. `/api/screenshot` still returns
`NO_SCREENSHOT` on Tizen, while run-engine failure screenshots work. The
prepare path exposed a separate issue: `0 debug` hangs while the app is already
running and replies in ~1.7 s after `0 was_kill`, so the original attach/run
used kill-before-launch; `04aa928` now sends `0 was_kill` before `0 debug`, and
the re-run with the app pre-launched (`20261208-083542-f176`) passed 11/11
steps in 1m23s with prepare completing in ~4 s. Evidence:
`target/device-setup/hardware-evidence-20261208/stc-tv/tizen/`.

Scene-authoring UI rework (2026-12-08): the inspector scene panel moved from
prompt-driven buttons in the left column to a right-bottom dock. The scene
picker is a searchable `<input list>` with an inline new-scene form; the
composer maps the current selection to a ranked locator, a new or existing
row, and a resolved column. Missing columns offer an add action, several
matching columns require an explicit chip, and an occupied cell requires an
inline confirmation before preview. Preview → Commit → Verify and undo are
unchanged; rename and remove now use the same diff/commit path. No browser
`prompt()`/`confirm()` remains. Validation: `node --check` on the assets, a
check that every `byId(...)` exists in `index.html` with no duplicate ids, and
`node target/inspector-smoke/smoke.js`, which boots the real embedded assets
against an in-memory mock API in headless Chrome. The smoke covers the bottom
right dock placement, add, empty-cell fill, confirmed replacement, rename,
remove, undo, new-scene creation, missing-column add and ambiguity choice, and
asserts zero dialogs and zero console/runtime errors; all 14 checks pass. The
harness lives in the ignored `target/` tree, so this is smoke evidence, not a
committed Playwright suite. TypeScript/Preact/Vite and the committed
Playwright tests remain INS-R14.

Android TV device-first switching (2026-12-13): the Windows artifact from CI
`49016306338` at `eefb004` plus that run's `impresario-android-agent` APKs ran
against `G03_4K_GB` (Android 11, 1920x1080 @2x, UiAutomator2,
`192.168.93.22`). `impresario inspector --device androidtv` with no `--app`
attached device-first (`app:null`, 86 settled nodes, 31 ms acquisition,
interactive lease, session `dfeb8eab-a91f-408e-9681-b459580cd414`). The app ids
were read from `pm list packages` (`com.intigral.jawwytv` for STC TV and
`com.netflix.ninja`); `/api/app` launched STC TV, backgrounded it,
launched Netflix, backgrounded it, activated STC TV and backgrounded it. Each
step was checked twice: `/api/status` reported the expected `app`
(`stc-tv` -> null -> `netflix` -> null -> `stc-tv` -> null), and an independent
`adb shell dumpsys activity activities` read `mResumedActivity` as
`...jawwytv/.standalone.StandaloneSplashActivity`,
`...launcherx/.home.HomeActivity`, `com.netflix.ninja/.MainActivity`, the
launcher, the STC TV splash again and the launcher again. Trees and
screenshots are under `target/device-setup/androidtv-inspector/evidence/`
(`switching-summary-final.json` holds the table). Caveats: the Netflix screen
returned `NO_SCREENSHOT` (the tree was still captured); one app-control
heartbeat drop after the TV had been idle for several minutes was recovered by
detach/reattach, not in place; notifications/settings were not exercised.

Apple TV device-first switching (2026-12-13): the same `eefb004` Windows
artifact and the unsigned tvOS products from Apple Xcode `49008279372` at
`173d0de` (imported as `tvos-173d0de`) ran against `AppleTV6,2` (tvOS 26.6.1
`23L781`, `192.168.93.19`, UDID `1145997adadd761e5d0f48a33f8666e24c4d9491`).
The profiles were renewed for team `GR2NDRW99B` (expire 2026-12-20) and the
working personalized image (BuildManifest `27A9269`) was imported under
`23L781` and mounted during prepare. `impresario inspector --device appletv`
with no `--app` attached device-first to PineBoard (`app:null`, 42 settled
nodes, 346 ms, session `b0fec21a-19fe-41ed-a91d-26a57e52f96a`,
`system_actions:["settings"]`). `/api/app` launched STC TV (`net.gadm.tv`;
tree title `stc tv`), backgrounded it to PineBoard, launched Netflix
(`com.netflix.Netflix`; tree title `Netflix`), backgrounded it, activated STC
TV and backgrounded it. `/api/system settings` opened TV Settings (98 nodes)
and Home returned to PineBoard; notifications returned the designed
`UNSUPPORTED_ACTION` (`docs/PARITY.md`). Status, trees and screenshots for
every step are under `target/device-setup/appletv-inspector/evidence/`
(`switching-summary.json`, `system-actions-summary.json`); the XCUITest tree
is the foreground evidence because Apple has no `dumpsys` equivalent.

Apple navigation follow (2026-12-13, I-230): a follow-up session found that an
app opened through the TV UI (remote Home tiles, not `POST /api/app`) left the
tree on PineBoard while the screenshot showed the app. Reproduced on the same
Apple TV: after `key ok` on the focused Home tile the screenshot changed
(6.2 MB -> 13.5 MB) but the tree stayed `PineBoard` with 42 nodes. Root cause:
a device-first session targets the OS proxy and has no `appId`, and Apple has
no public "frontmost bundle" call. Fix: the master now sends the configured
bundle ids for the attached platform in the additive
`InspectorSnapshotRequest.app_ids` (field 10); the XCUITest driver probes
`XCUIApplication.state` (public API) for the remembered capture target and the
candidates (plus `com.apple.TVSettings`/`com.apple.Preferences`) and snapshots
the frontmost one without changing the session target. Node handles resolve
against the captured bundle, and the revision cache resets when it changes.
`/api/apps` is also platform-filtered now (and accepts `?platform=`), so the
SPA refreshes the app picker when the device dropdown changes. Reproduce
captures are under
`target/device-setup/appletv-inspector/evidence/repro-navigation/`.

Hardware validation (2026-12-13, `AppleTV6,2`, tvOS 26.6.1 `23L781`,
`192.168.93.19`; Windows CLI from CI `49108402073` at `4633e18`, tvOS products
from Apple Xcode `49108402065` imported as `tvos-4633e18`): the inspector
attached device-first (`app:null`, 42 nodes, session
`21bfd7b2-1475-403a-9461-2ccbb9b72904`), focus was moved onto the STC TV Home
tile with the remote, and only `key ok` was sent - no `/api/app` call. The
tree went from `PineBoard` (rev 41, 42 nodes) to `stc tv` (rev 44, 43 nodes)
within 4 s while `/api/status` kept `app:null`, and Home returned it to
`PineBoard` (rev 49, 42 nodes) within 4 s. `GET /api/apps` returned the two
tvOS apps (`net.gadm.tv`, `com.netflix.Netflix`) and
`?platform=androidtv` returned none. An unconfigured app opened the same way
(Photos) leaves the tree on the PineBoard surface; that is the documented
limitation (Apple has no public frontmost-bundle API, so only configured
`app_ids` and the platform Settings bundle are probed). Evidence:
`target/device-setup/appletv-inspector/evidence/follow-navigation/`
(`20-select-trace.json`, `20-stc-tv-opened-by-remote-select*`,
`20-stc-tv-opened-by-remote-select-view.json`, `21-home-after-navigation*`,
`apps-attached.json`, `apps-tvos.json`, `apps-androidtv.json`).

The navigation-follow fix first shipped in prerelease `master-20261213`
("Master build 2026-12-13 (da04c5c)"), published from release run
`49116815296`; the bundle was downloaded and every checksum verified, and it
carried the same-SHA Windows and Android CI archives, the macOS universal CLI
and the unsigned iOS/tvOS products
(`target/release-bundle/master-20261213/`). That prerelease was removed on
2026-12-14 and replaced by `master-20261214` ("Master build 2026-12-14
(1c0d0ab)") from release run `49285737404`, which also carries the tvOS
inspector type fix (#66, PR #67). Its bundle is in
`target/release-bundle/master-20261214/`; all checksums verified, the Windows
CLI ran as `impresario 1.0.0`, both macOS binaries are two-architecture fat
Mach-O, and the published assets were downloaded back and re-verified.

Issue #66 - tvOS inspector keyboard type (2026-12-14). The no-node `type`
action selected the tvOS focus-engine element, which is the full-screen
`Keyboard` overlay; the text field that receives the characters only carries
the keyboard-focus trait. `typeText` on the Keyboard raised the fatal XCTest
failure "Neither element nor any descendant has keyboard focus", and
`continueAfterFailure = false` ended `testServe`; screenshots and key input
then timed out, while `/api/view` kept returning the cached rev-21 tree. The
original failure was reproduced on the Apple TV with the `master-20261213`
Windows CLI (Add profile -> profile name -> keyboard): `type` returned
`DEVICE_ERROR input action timed out` after 20.65 s, the runner logged
`method="testServe" status=failed`, re-attach kept the same session id and the
timeouts, and an inspector restart recovered. The fix resolves the
keyboard-focused editable (`hasKeyboardFocus == true`) instead of the Keyboard,
fails with `NOT_INTERACTABLE` before synthesize when none exists, and keeps
the D-pad focus + Select path for a field whose keyboard is not open; it is
compiled behind `#if os(tvOS)` so iOS/iPadOS is unchanged.

Verified with products from Apple Xcode `49273104785` at `65ae424` (imported
as `tvos-65ae424`, signed by `impresario apple signing verify` with the
`default` set) on `AppleTV6,2` (tvOS 26.6.1 `23L781`, `192.168.93.19`). The
profile-chooser `type` returned `NOT_INTERACTABLE` in 1.28 s and the following
screenshot/key still worked; the Add-profile keyboard `type` returned OK in
0.95 s and `/api/node` read the textbox value as `test66`; three Down presses
put D-pad focus on the keyboard `button "done"`, Select closed the keyboard,
and the Add-profile row still showed `text "test66"`. Evidence:
`target/device-setup/appletv-issue66/` (`REPRO-issue66.md`, `fixed/`,
`done-test/`); PR #67.

The same check passed device-first (`app:null`): with no `/api/app` target, STC
TV was opened from the PineBoard Home row using only remote keys (down, down,
right x4, Select), and `/api/status` kept `app:null`. On the profile-name
editor, `type` with no keyboard focus returned `NOT_INTERACTABLE` in 1.32 s
and the runner stayed alive; opening the keyboard and typing `abc` returned OK
in 0.92 s with the textbox value `test66abc`; three Down presses focused the
keyboard `button "done"`, Select closed the keyboard, and the Add-profile row
showed `text "test66abc"`. Back returned to the same chooser (two profiles plus
the add cell), so no profile was created. Evidence:
`target/device-setup/appletv-issue66/fixed-device-first/`.

---

## 8. Deviations and risks

- **Device-first sessions and runtime app switching (I-227/I-228)**: `--app`
  and `POST /api/attach.app` are optional; `POST /api/app` sends
  `AppControl{LAUNCH|ACTIVATE|TERMINATE|BACKGROUND}` with the additive
  per-command `app_id` over the shared `Agent.Session`. Android switches live;
  web navigates to the chosen app's URL; Apple retargets XCUITest to the named
  bundle and `background` returns to SpringBoard/PineBoard. The native TV
  transports own the app process, so a live switch there returns
  `APP_SWITCH_REQUIRES_ATTACH` (409) and the SPA re-attaches with the chosen
  app. An Apple attach with no app is now allowed: the driver targets
  `com.apple.springboard` on iOS and `com.apple.PineBoard` on tvOS, so the home
  screen, system dialogs and Settings are inspectable in the same session
  (I-228). The master's snapshot capture keeps using the executor's tree; the
  agent drops cached inspector handles when the target changes. No hardware is
  available this pass, so this path is unit-tested only (INS-R15).
- **System panels** (I-227/I-228): `system notifications` is full on Android
  phones, limited on Android TV (vendor shade), and unsupported elsewhere
  (XCUITest has no reliable Notification Center surface). `system settings` is
  full on Android/Android TV and iOS/tvOS: the Apple driver launches
  `com.apple.Preferences` / `com.apple.TVSettings` and retargets the snapshot
  plane to Settings. CDP cannot reach OS panels, so the connector does not
  advertise `SYSTEM_CONTROL`; the planner rejects unsupported verbs earlier
  with `IMP-DSL-013`. Refusal is deliberate: no fake success.
- **No shared device session with runs** (spec §3.2/§12.1.1): dedicated
  process; contention is possible. Mitigation: explicit read-only/busy
  errors, documented.
- **Locator cells execute on every shipped family** (spec requirement 3): the
  connector resolves `LOCATOR` through the shared matcher and a unique CSS
  handle, while Android/Apple resolve it in the master and send the additive
  executor-internal `NODE_REF` strategy (revision + node id). Native drivers
  cache the current and previous captures, validate the revision, and answer
  `STALE_ELEMENT` when it is gone; the master re-resolves up to three times
  inside the step deadline. Flutter still runs on Android/Apple semantics by
  default; the package's Layer B bridge is consumed by the host adapter
  (INS-6.2) when configured, with Layer A fallback. Mitigation: the grammar and
  matcher stay isolated in one crate and both paths use the same resolver.
- **Push binding is web-only and opt-in** (spec §6.2): the connector installs
  `Runtime.addBinding` only when the inspector session sends
  `inspector_push=true`, because CDP bindings are page-global and a runner
  session sharing the page could clobber the callback. Android and Apple stay
  on `inspector.fps` polling, and old Chromium without the binding falls back
  to polling.
- **No bidi protobuf stream** (spec §4.2): unary RPCs + SSE; append-only
  proto leaves room.
- **Flutter Layer A, the Layer B host adapter, widget enrichment and visual
  fallback are wired**: Android/Apple acquisition is implemented and
  hardware-verified, Layer A detection, `FLUTTER_SEMANTICS_OFF` diagnosis and
  web placeholder activation landed, and `sdk/flutter/impresario_flutter`
  supplies `ImpresarioTag`, the service extension, the loopback bridge and
  opt-in widget metadata (I-218, I-220). The Rust host adapter (INS-6.2, I-219)
  consumes the bridge with Layer A fallback. Widget enrichment is
  debug/profile-only and source locations are debug-only; visual fallback
  (INS-6.4, I-221) is template-only and always fragile. Android Layer B and
  visual acceptance passed on the A51 on 2026-12-02; iOS/web remain pending.
  Roles remain limited to what the app's
  `Semantics` declares. No result is fabricated when a platform lacks a
  capability.
- **Scene grammar extension**: additive and isolated; owner may veto. The LSP
  and TypeScript grammar do not yet complete/hover locator cells.
- **Same-platform actors**: not representable in the current table; explicit
  ambiguity error.
- **MCP resource subscription is view-only and attachment-scoped** (INS-R5):
  `impresario://inspector/{device}/view` is the only subscribable resource;
  the watcher emits only while that device is attached and resyncs after a
  detach or inspector restart. There is no `resources/list_changed` (the
  resource appears when an inspector is attached and disappears when it is
  not), and the long-poll window is 5 s, so notification latency is bounded by
  the published revision cadence plus that poll.
- **Token in query**: the SPA's EventSource and first non-loopback page load
  use `?token=`; a short-lived cookie exchange would avoid URL logging.
