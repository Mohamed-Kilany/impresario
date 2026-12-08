# Remaining tasks

Audit date: 2026-11-16. Sources: `TASK.md`, `TASK-1.md`, `TASK-2.md`,
`TASK-3.md`, `TASK-INSPECTOR.md`, `INSPECTOR-NOTES.md`, `docs/STATUS.md`.

This file tracks work that is **not** complete. The current session's iPhone/tvOS
inspector, Android phone/TV, iPhone and tvOS stub suites, pairing, runner icon
and DDI validation are done and recorded in `docs/STATUS.md`. The standalone
local agent stack in `ai/` is complete offline; its device evidence is deferred
(section 6).

Status legend: `todo`, `in progress`, `blocked`, `deferred` (needs hardware,
credentials or an owner decision), `done`.

Device inventory available for this pass:

| Name | Platform | Address | State |
|---|---|---|---|
| `android-phone` | Android phone (SM-A515F, Android 13) | `192.168.93.76` | ready; 10-act suite complete 2026-11-16; inspector and Flutter Layer B hardware acceptance passed 2026-12-01/02 |
| `android-tv` | Android TV (G03_4K_GB, Android 11) | `192.168.93.84` | ready; 10-act suite complete 2026-11-16 |
| `iphone` | iPhone13,2, iOS 18.7.8 (22H352) | `192.168.93.14` | ready over Wi-Fi; 10-act suite complete 2026-11-16 |
| `appletv` | AppleTV5,3, tvOS 26.1 (23J582) | `192.168.93.19` | ready over Wi-Fi; inspector and 10-act suite complete 2026-11-16 |
| `android-flutter` | Android 15 (ALI-NX1) with `com.dooticketseg.app.staging` | `192.168.93.55:42937` | reachable over ADB; schema `port` support added 2026-11-26; Flutter detection verified 2026-11-26; staged app is release (no VM service); Honor PowerGenie freezes the agent and its inspector `--app` launch crashes UiAutomation, so Layer B acceptance used `android-phone` |

## 1. Element Inspector (TASK-INSPECTOR)

| ID | Remaining item | Source | Device-feasible now | Status |
|---|---|---|---|---|
| INS-R1 | Flutter acquisition: Dart package, `ensureSemantics`, `ImpresarioTag`, semantics extension, host adapter, widget-inspector enrichment, visual fallback | TASK-INSPECTOR Phase 6 / STATUS component row | Yes: real staging app (`com.dooticketseg.app.staging`) on `android-flutter`; Flutter SDK available locally; installed build is release (no VM service) | partial — Layer A semantics, keyboard-hide and Flutter detection verified 2026-11-26 (`framework=flutter`, usable-semantics check, `FLUTTER_SEMANTICS_OFF` banner; the staging build exposes semantics, so the banner stays hidden there). The opt-in `impresario_flutter` package (INS-6.1) landed 2026-11-27 with `ensureSemantics`, `ImpresarioTag`, viewport snapshots, `ext.impresario.snapshot`, a loopback bridge, an example and unit/widget tests, gated by a new CI `flutter` job (run `46049803499` at `feb54ce` passed all nine jobs); it requires Flutter 3.38/Dart 3.10. The Rust host adapter (INS-6.2) landed 2026-11-29: Layer B bridge first with shared normalization, Layer A fallback/backoff, Android port forwarding and Flutter web placeholder activation; CI run `46194818512` at `7763eab` passed all nine jobs. Widget-inspector enrichment (INS-6.3) is implemented in-package behind `include_widgets` (debug/profile; source locations debug-only) and surfaced in the Web UI/MCP. Visual fallback (INS-6.4) is now implemented template-only: `POST /api/visual/region` and MCP `inspector_region_locator` normalize a screenshot rectangle to a fragile `region=` locator, the Web UI auto-enables it only for empty/degraded trees and does not invent OCR/template hashes, and the Flutter example carries an `ExcludeSemantics` target. CI run `46589883191` at `1441737` passed all nine jobs and the aggregate gate. On-device Layer B and visual acceptance passed 2026-12-02 on the Galaxy A51 (`android-phone`, `192.168.93.76:38891`) with the disposable `impresario-layerb` harness (`com.example.impresario_layerb`): 11 Layer B nodes, `testid=counter.increment` suggested at 100 and verified unique+visible, tap-by-ref `e6` changed Count 0 to 1, enrichment reported `ElevatedButton` and `main.dart:44:22`, `visual.open` reached the `ExcludeSemantics` page without leaking its text, `region=0.0243,0.0923,0.7292,0.6927` was fragile with `tree_available:true`, the screenshot was 1080x2400 (73,936 bytes), and detach/reattach passed. The run exposed an agent bug: a pure Layer B attachment never captured Layer A, so `inspectorPixelRatio` stayed 1 and coordinate taps were injected as logical pixels; `d930736` falls back to the display density and adds JVM tests, and CI run `46879084323` passed all nine jobs and the aggregate gate. A cold `--app impresario-layerb` launch also passed on the A51. The installed Doo release build still does not ship the package and will not be rebuilt, so acceptance used the disposable harness; iOS/web Layer B remains untested |
| INS-R2 | Shared inspector sessions, leases and scheduler preemption; `inspector.run_conflict` was advisory | INS-7.1 / STATUS | Code; device regression possible | done 2026-11-24 for the file-lease layer (`633c780` + `c6ae5b0`): the inspector holds `jobs/leases/inspector.<device>.json` while runs keep `<device>.json`; `readonly` (default) keeps inspection live and rejects input with `LEASE_READONLY` (HTTP 409), `exclusive` detaches the inspector on its next tick, and `block_run` makes `lease::available` false and refuses `lease::acquire` (exit 3). Mode/owner appears in `/api/status`, `/healthz`, `/api/devices`, `inspector status` and the SPA banner. CI run `45338868848` at `c6ae5b0` passed all eight jobs. Shared device sessions and a resident scheduler remain out of scope. |
| INS-R3 | In-page push binding (`Runtime.addBinding` / `MutationObserver`) instead of polling at `inspector.fps` | INS-2.2 / STATUS | Code; web fixtures only | done 2026-11-24 (`371f117`; scoped to the inspector session in `ce00739`): the injected ES5 script installs a `MutationObserver` plus scroll/resize/focus/transition/popstate/hashchange/visibility/fullscreen listeners and patched `history.pushState`/`replaceState`; each calls a `Runtime.addBinding` callback, the connector keeps a monotonic counter and the master long-polls `Inspector.Watch` (5 s idle heartbeat), so an idle page costs no DOM traversal. Binding install is opt-in (`inspector_push=true`) so a runner sharing the page never clobbers it; engines without the binding fall back to `inspector.fps` polling. CI run `45336056795` at `ce00739` passed all eight jobs, including `push_watch_reports_page_changes` against real Chromium and `inspector_push_is_opt_in` |
| INS-R4 | Runner execution of canonical `LOCATOR` cells | INS-1.2 deviation 7 / STATUS | Code + device regression | done — web/webOS/Tizen 2026-11-23 (`cabd15d`): the connector resolves locators against the inspector snapshot with the shared `impresario-locator` matcher and rewrites to a unique CSS handle; `locators.html` covers role/name, id, testid, shadow DOM, ambiguity, `index`, `Count`, `Hidden`, ordinary checks and probes. Native Android/Apple execution landed 2026-11-24 (I-211): the master resolves the cell against the executor's snapshot and rewrites it to an additive `NODE_REF`; Android is hardware-accepted with three consecutive 16-step runs (`20261124-094207-f9bd`, `20261124-094224-7b37`, `20261124-094242-8168`), while tvOS hardware execution awaits profile renewal. CI `45356788456` and Apple Xcode `45356788584` green at `d18c387` |
| INS-R5 | MCP inspector view resource/subscription (`notifications/resources/updated`) | INS-3.5 | Code | done 2026-11-23 (`7d5fba5`; watcher handoff fix `d8d27e3`; CI run `45229626731` passed all eight jobs): an attached inspector view is listed as `impresario://inspector/{device}/view` and readable with `resources/read`; `resources/subscribe` starts one per-URI watcher that long-polls `/api/wait` and emits `notifications/resources/updated`; `resources/unsubscribe` is idempotent; a racing resubscribe keeps exactly one watcher; static docs and other devices are refused |
| INS-R6 | Post-commit locator verification and scene file watching; stale revisions are refused but nothing watches files | INS-3.3/3.4 | Code | done 2026-11-23: commit re-resolves each written locator cell against the live snapshot (`verified`/`warning`/`invalid`/`unavailable`) and returns it in `verification`; open scenes are polled by SHA-256 and external changes arrive as SSE `update` events with `kind: "scene"` (idle scene auto-reloads, pending preview warns) |
| INS-R7 | Same-origin iframe traversal, Android WebView bridge and Apple WKWebView bridge | INS-2.1 / TASK-INSPECTOR 5.5 | Code + device fixtures | partial — same-origin web iframes CI-verified in run `45776126562` at `4dd3464`: the ES5 script walks nested frames, nests their nodes under the owning `<iframe>`, maps geometry into top-level coordinates, reports `raw.frame`, and routes locators, checks, focus, JS keys, hide-keyboard and coordinate taps through the frames; `frames.html`/`frames-inner.html`/`frames-deep.html` cover it, with the raw entry running in CI and the chromiumoxide entry feature-gated (74 unit and eight integration tests by default, 79 and eleven with the feature). Android WebView / Apple WKWebView devtools DOM bridging is **not** implemented: their content is covered only through the platform accessibility tree. Cross-origin frames stay opaque. Hardware re-validation is pending devices |
| INS-R8 | Android helper/Compose specifics: helper APK packaging, `testTag`, TV focus model and remote D-pad in the inspector UI | TASK-INSPECTOR Phase 4 | Partly (Android phone/TV) | done in code — Gradle assembles/upload the three APKs in CI; Compose `testTag` surfaces from `resource-id` only with `testTagsAsResourceId` (`testIdFromResourceId` + JVM tests); the SPA has a remote D-pad and keyboard bindings; `FocusModel` is D-pad for webOS/Tizen/Android TV/tvOS and both for phone platforms. The Android JVM tests and APK assembly/upload passed in CI run `45776126562` at `4dd3464`. Real-device re-validation passed on the A51 (Android 13, 2026-12-01): the CI helper/test/stub APKs installed and ran, D-pad focus and `resource-id`→`testid` mapping worked on the native stub; Compose `testTagsAsResourceId` was not exercised on-device |
| INS-R9 | Android inspector hardware acceptance (snapshot, screenshot, input, detach/reattach) on phone and TV | STATUS component row | Yes | done 2026-11-15 (phone and TV) |
| INS-R10 | tvOS inspector hardware acceptance (snapshot, screenshot, focus, input) | TASK-INSPECTOR Phase 5 | Yes (Apple TV) | done 2026-11-16 — snapshot, screenshot, focus/D-pad, scroll, Select and detach/reattach passed 2026-11-15; type and `keyboard hide` passed 2026-11-16 |
| INS-R11 | INS-0.3 Appium Inspector baseline and INS-7.3 full benchmark; only the mock core benchmark exists | INS-0.3 / INS-7.3 | Appium baseline no; device timings yes | deferred |
| INS-R12 | Anti-breakage gates: `buf breaking`, run-path latency gate, old/new handshake matrix, LSP/TS locator-cell completion and hover | INS-7.4 | CI/code | done 2026-11-24 - new `proto` CI job (`buf lint` + `buf breaking` against the previous commit in a patched worktree), connector 2,000-node p95 run-path latency gate, `handshake_matrix.rs` (1.0.0 without `INSPECTOR`, future 1.x with an unknown capability, 0.x major mismatch), and locator completion/hover in the shared language service plus LSP and corpus probes |
| INS-R13 | Owner review of `CLI.md`, `WEB.md`, `MCP.md` and `INSPECTOR-NOTES.md` | Definition-of-done table | Owner | deferred |
| INS-R14 | Commit the scene-authoring regression as a Playwright suite against a mock server, and migrate the embedded vanilla-JS SPA to the §10.2 TypeScript + Preact/Solid + Vite stack | TASK-INSPECTOR §10.2 / §10.6 / §15.4, INS-2.4 | Code | deferred — the 2026-12-08 rework is verified by a headless-Chrome smoke driver kept in the ignored `target/` tree (14 checks: add, fill, confirmed replace, rename, remove, undo, new scene, missing/ambiguous column, no dialogs, no runtime errors). Promote it to committed Playwright tests under CI and migrate the stack; do not claim Playwright acceptance before then |

## 2. TASK-2 partials

| ID | Remaining item | Source | Device-feasible now | Status |
|---|---|---|---|---|
| T2-R1 | TUI editor/home: dedicated add/edit/remove forms for devices, apps and config (Enter opens `$EDITOR` today; Groups is the exception) | STATUS gap 19 | Code | done 2026-11-26 - Devices/Apps/Config have inline add/edit/remove forms that run the validated `device`/`app`/`config` child commands with winning-layer scope; derived `typed` config rows stay file-only (I-215). Commits `6986283`/`d1c3e9d`/`cd27ba6`, CI run `45827370984` all eight jobs green |
| T2-R2 | TV setup wizard steps for Tizen profiles and webOS Developer Mode passphrase (currently explicit CLI work) | STATUS gap 20 | Code | done 2026-11-27 - after the IP step, webOS offers to save/replace the Developer Mode passphrase (hidden terminal input; piped input warns and never queries the credential store) and Tizen lists the imported profiles plus the machine-global selection, then offers native create/import/keep; failures return to the Tizen menu, back/cancel write nothing, and neither path adds a YAML field (I-216). Commit `858e24e`, CI run `46005477703` all eight jobs green; browser/keychain success paths are not CI-tested and no TV hardware was available, so live setup remains to be exercised on hardware |
| T2-R3 | `app check` installed state, code signature and re-signing (only id/package existence today) | STATUS gap 9 / TASK-2 Phase 1B | Code + devices | done in code 2026-11-27 - `app install`/`app uninstall` reuse the runner paths and `app check --device` adds installed state plus explicit signature evidence; definition-only `app check` keeps its behavior and accepts optional app names (I-217). Commits `e08dcb0`/`68fd846`, CI run `46020952833` all eight jobs green. Hardware acceptance passed 2026-12-01: Android (`android-phone`) check installed → uninstall removed → check not installed → install succeeded → check installed; LG webOS (`lg_webos`) check not installed → install succeeded → check installed → uninstall removed → check not installed, then reinstalled for the inspector. Signature evidence was reported unsupported on both, as designed |
| T2-R4 | Clean-VM "one archive, no adb/Xcode/ares/sdb/tizen on PATH" acceptance | TASK-2 Definition of done 1 | No (needs clean VM) | deferred |
| T2-R5 | Tizen prepare: `0 debug` hangs when the target app is already running (the same request replies in ~1.7 s after `0 was_kill`) | I-222 follow-up | Code + Tizen TV | done 2026-12-08 — prepare now sends `0 was_kill` before `0 debug` (`debug_launch_cold`), with a fake-SDB test asserting the order. Commit `04aa928`, CI run `48019351280` all 10 job rows green (Windows release build included). Hardware re-validated with the app already running: `run 20261208-083542-f176` passed 11/11 steps in 1m23s and prepare completed in ~4 s with no manual kill (the previous behavior hung on `0 debug`) |

## 3. TASK-3 probes and hardware acceptance

| ID | Remaining item | Source | Device-feasible now | Status |
|---|---|---|---|---|
| T3-R1 | Android hardware probe path: `Showing` coverage/decoded and `Player` position/duration/muted on the stub Media screen | TASK-3 Android collector / HD-5 | Yes (Android phone; TV after authorization) | done 2026-11-16 — phone `run 20261116-102116-0599` (video coverage 98.94%, decoded, position 3.38 s, duration 4.021 s, muted) and TV `run 20261116-102211-2f1f` (coverage 99.74%, position 1.637 s, same duration/muted), 8/8 steps each |
| T3-R2 | Paused playback evidence on Android and Apple (stub exposed only `playing`; no pause control in the fixture UI) | HD-1 / STATUS | Code + devices | done 2026-11-16 — Android phone `run 20261116-110113-0a92` (paused 1.714 s) and TV `run 20261116-110200-b506` (3.709 s); tvOS `run 20261116-115221-d1a6` (1.664 s) and iPhone `run 20261116-115340-3b80` (3.927 s). Each 14/14 steps with `rate=0` and identical positions 2 s apart, then resumed at `rate=1`; the Apple stub gained a `Pause` button |
| T3-R3 | One-time iOS local-network prompt | HD-1 | Yes, but needs a permission reset and an on-phone tap | deferred |
| T3-R4 | Fresh personalized tvOS DDI mount (all previous runs found it already mounted) | HD-1 | Yes (Apple TV restart + real DDI) | done 2026-11-16 — imported DDI into `23J582`, restarted the TV, and `run 20261116-095124-369b` mounted it without `IMPRESARIO_APPLE_DDI` |
| T3-R5 | FairPlay/DRM test asset and certificate | HD-1 / TASK-3 DRM | No (credentials/content) | deferred |
| T3-R6 | Netflix-class streaming journey with a user account | TASK-3 Definition of done 3 | No (account/content) | deferred |
| T3-R7 | HD-8: one four-device matrix with native transports and media probes | HD-8 | All devices ready, but Apple product sets are one-platform-per-process; runs must split Apple platforms | blocked (split runs possible) |
| T3-R8 | HD-5: Android USB data path on hardware | HD-5 | No USB ADB interface exposed | deferred |
| T3-R9 | HD-6: managed Chromium on Linux/macOS | HD-6 | No (Windows host only) | deferred |
| T3-R10 | HD-2: paid-team App Store Connect API-key provisioning | HD-2 | No (paid key) | deferred |

## 4. Apple operational tasks

| ID | Remaining item | Source | Device-feasible now | Status |
|---|---|---|---|---|
| A-R1 | Re-provision the tvOS `default` and iOS `ios-523d45d` profiles before 2026-11-22 | docs/STATUS.md | Yes (account) | done 2026-11-16 — both sets refreshed with `--with-stub`, expiry now 2026-11-23; iPhone Home rerun passed |
| A-R2 | Import the working personalized tvOS DDI (build 27A9269) into the `23J582` store so future runs do not need `IMPRESARIO_APPLE_DDI` | docs/DEVICES.md / I-202 | Yes (local files) | done 2026-11-16 — `apple ddi import` completed `23J582`; tvOS doctor and suite ran without the env override |
| A-R3 | tvOS inspector acceptance (also INS-R10) | TASK-INSPECTOR Phase 5 | Yes | done 2026-11-16 |

## 5. Flutter device findings

The Flutter acceptance device is an Android 15 `ALI-NX1` running a release
Flutter build (`com.dooticketseg.app.staging`, version `0.1.0`, no debuggable
flag and no Dart VM service). It moved from `192.168.93.112:5555` to
`192.168.93.55:38103` on 2026-11-26. The 1.0.0 schema hardcoded ADB port `5555`;
an optional per-device `port` for `android`/`androidtv` is now supported, so the
dynamic wireless-debugging port no longer needs `adb tcpip 5555`.

History from the original `192.168.93.112` device (paired with
`impresario device pair`; port switched to `5555` with platform-tools because
the schema had no `port` field):

What worked with the existing Layer A path:

| Check | Result |
|---|---|
| Snapshot | Home screen: 29 nodes, including `New Events`, `Upcoming Events`, `Dining`, bottom nav `Home`/`Search`/`Tickets`/`Reservations`/`Profile` |
| Screenshot | `1200x2652` PNG, 100,594 bytes (home), 174,348 bytes (login with typed username) |
| Tap | `Login` on the welcome screen navigated to the login form; tapping the username field focused it |
| Type | `flutter-user` landed in the username textbox; `/api/node` reported `value: "flutter-user"`, `role: text_box`, `focused: true` |
| Scroll | The home content exposed `scroll: more below (3)` and horizontal carousels (`more right`) |
| Detach/reattach | Works; the form and typed value survived the reattach |

Observed gaps for INS-R1 (after the 2026-11-26 detection work):

- Roles are only as good as the app's `Semantics`: bottom-nav labels are
  `generic`, not buttons; the app's image nodes have no labels. Flutter buttons
  that set `Semantics(button: true)` (Login/Signup/Explore) correctly arrive as
  `button`.
- No `testid` for untagged widgets (the app does not ship `ImpresarioTag` or
  `Semantics(identifier:)`), and the release build exposes no VM service for
  widget-inspector enrichment. The app-side package now exists
  (`sdk/flutter/impresario_flutter`, INS-6.1) with `ImpresarioTag`, the service
  extension and the loopback bridge, and the Rust host adapter (INS-6.2) now
  consumes the bridge with Layer A fallback, but a QA build that includes the
  package is still needed; the installed release build is not debuggable and
  will not be rebuilt.
- On this Honor device the agent is **force-stopped by an OEM power manager**
  roughly every 60-90 seconds (`am_kill ... stop com.impresario.agent due to
  from pid ... by app`). Granting `POST_NOTIFICATIONS` is required for the
  foreground service to be honored; `cmd deviceidle whitelist`, the active
  standby bucket, `appops` background allowances and `settings put secure
  hsm_powermanager 0` reduce the pressure, but PowerGenie still hibernates the
  agent after roughly 60-90 seconds, so inspector commands run in short bursts
  or the inspector is reattached to reset the timer.
- Android's `uiautomator dump` is killed (`exit 137`) on this Flutter tree, so
  raw-attribute dumps through the platform tool are unavailable; Impresario's
  own capture still succeeds.

Flutter detection (2026-11-26): the Android driver reads the `flutterEmbedding`
marker from the installed app manifest, so a release build needs no
instrumentation. `PackageManager.GET_META_DATA` is required - `getApplicationInfo`
without it returns a null `metaData` and silently reports `native`. Opt-in raw
nodes now carry `framework: "flutter" | "native"`, and a detected Flutter tree
with no addressable semantics (no name/text/description/label/placeholder/value/
test id/focus/scroll/role) emits a `FLUTTER_SEMANTICS_OFF` entry in
`degraded[]`; the SPA shows a banner for that reason and nothing for a native
app. Doo Staging exposes usable semantics, so its snapshots carry no degradation
and the banner must stay hidden there; the banner path is covered by asset
tests, not by an on-device degradation. The CI-built Windows artifact from run
`45813887017` served `flutter-banner` and the `FLUTTER_SEMANTICS_OFF` logic, and
reported `framework=flutter` on all 29 Doo Staging nodes with no degradation.

Requested acceptance performed (2026-11-26, `192.168.93.55:38103`): the welcome
screen returned 16 nodes; tapping `Login` produced the 29-node form (username
and password text boxes, secure password value `***`, terms checkbox, Login
submit); `type` set the username to `flutter-user`; `keyboard hide` reduced the
screenshot from 166,669 to 121,146 bytes with the value retained. Raw nodes
reported `framework=flutter` with `class=android.widget.*` (the platform views
Flutter creates), confirming detection on the real release build. Tapping Login
with only a username and no password/terms produced no visible validation text,
so submit validation is not claimed for this round. Evidence is saved under
`target/device-setup/doo-evidence/`.

Earlier acceptance on 2026-11-16 tapped `Login` from the welcome screen, typed
`flutter-kb`, and invoked `keyboard hide`; the IME screenshot fell from 173,401
to 120,161 bytes, the value stayed `flutter-kb`, and the next snapshot still
exposed the Login submit button. A second round typed the password, checked the
terms box, hid the keyboard again (121,363 bytes), tapped Login (ref 27) and
reached the validation state (`Invalid format`, 144,390 bytes), proving submit
was reachable after the hide. On 2026-11-16 the device was refreshed first with
`device check --refresh android-flutter` after an initial check failed with
`INSTALL_FAILED_UPDATE_INCOMPATIBLE`; that round ran on `9ec8196` APKs. The
2026-11-26 probe repeated only the username-only submit and did not reproduce a
visible validation state, so it is recorded as not demonstrated rather than as a
regression.

## 6. Standalone local agent stack (`ai/`)

A self-contained CPU-only agent operates the full 42-tool Impresario MCP from
`D:\projects\impresario\ai`. The folder is ignored by git (`/ai/`); only the
ignore rule is tracked. It bundles MiniCPM5-2B Q8_0, llama.cpp b12438, Python
3.13 and `impresario.exe` 1.0.0, sets `IMPRESARIO_HOME=ai/home`, and never calls
a system `adb`.

| ID | Item | Status |
|---|---|---|
| AI-R1 | Bundle model, llama.cpp, Python, MCP host and inspector scripts; relative paths and contained home | done 2026-11-16 — `ai.cmd doctor` PASS |
| AI-R2 | Five toolsets partition the live 42 tools exactly (authoring 12, automation 9, inspector-read 9, inspector-act 6, scenes 6) | done 2026-11-16 - doctor reports missing=[] extra=[]; updated 2026-12-01 for `inspector_region_locator` in the gitignored local `ai/` stack |
| AI-R3 | Compact catalog plus one validated `call_tool` dispatcher instead of full schemas | done — 128-token dispatcher; real MCP schemas enforced locally |
| AI-R4 | CPU profile: 131k context, q8_0 KV, 8 threads, `-fa on`, thinking off | done — rendered authoring prompt about 4,100 tokens; 5.08 GiB resident at full window |
| AI-R5 | Cache-aware prompt: constant tool schema, changing catalog at the tail | done — a toolset switch processed 683–2,231 tokens, not the full prompt |
| AI-R6 | Honest evidence gate | done — 18/18 cases; rejects overclaims, `not-run` with successful calls, wrong device/run/change/keyboard claims; normalizes tool-name misspellings |
| AI-R7 | One-command scripts: doctor, start/stop, chat, inspector start/stop, refresh, validate, fmt, status | done — all exercised; validate reports 9 scenes, 3 theatres, 2 plays, 5 devices, 3 apps and one expected `IMP-DSL-054` |
| AI-R8 | Offline toolset exercise | done — authoring list/validate; automation service/schedules/watchers; inspector-read, inspector-act and scenes report blocked honestly with no inspector |
| AI-R9 | Local inspector lifecycle | done — start, status and stop; no device attached, so no device evidence was claimed |
| AI-R10 | Apple CI after the acceptance merge | done — run `43871350553` green at `4b69a29` |

Device evidence is deferred to the device network:

| ID | Item | Status |
|---|---|---|
| AI-D1 | Android phone/TV `devices_check` and 10-act stub runs | deferred |
| AI-D2 | iPhone/tvOS separate runs and Apple device regression | deferred |
| AI-D3 | Wi-Fi acceptance on all four targets | deferred |
| AI-D4 | `.112` Flutter inspector acceptance (never the 10-act suite) | deferred |
| AI-D5 | Keyboard-hide scene run through `impresario_run` (MCP has no keyboard-hide input) | deferred |
| AI-D6 | `impresario_devices_check` / `inspector_attach` evidence from this host | deferred — the current network has no devices |

Local limits: a 2B model sometimes needs one or two ledger corrections; the
inspector toolsets require an operator-started inspector; `keyboard hide` is
only available as a `.scene` action, not an MCP call.

## 7. Session log

- 2026-11-15: `android-phone` ready (A51, Android 13); stale debug-signed agent/test/stub packages were uninstalled and the CI `d90344f` APKs installed.
- 2026-11-15: `android-tv` authorized on the TV; `device check` passes (`G03_4K_GB`, Android 11, 1920x1080 @2x).
- 2026-11-15: `iphone` and `appletv` pass `device check` over Wi-Fi with `ios-523d45d` / `tvos-523d45d`.
- 2026-11-15: Android phone inspector acceptance: 18 nodes at attach; 1080x2400 screenshot (95,148 bytes); tap `Text entry`, type `android-wifi-check` (`echo:android-wifi-check`), back Home; scroll moved rows 0-12 to 17-29 only when the scrollable node ref was supplied; detach/reattach preserved the form at `rev: 13`.
- 2026-11-15: Android TV inspector acceptance: 1920x1080 screenshot; tap `Scroller`, scroll right moved rows 0-6 to 13-20; D-pad `down` moved focus `Alpha` -> `Bravo` and logged `key=DPAD_DOWN`; `Select` logged `clicked=Alpha`; detach/reattach passed.
- 2026-11-15: Apple TV inspector: snapshot 30 nodes at 1920x1080; screenshot 72,022 bytes; D-pad focus and `Select` navigation passed; `scroll down` moved the list rows 0-8 to 4-15; detach/reattach passed. `type` failed with `NOT_INTERACTABLE` because `XCUIDriver.inspectorType` taps the field; the run path already uses focus + Select for tvOS (I-198), so the inspector needs the same branch.
- 2026-11-16: `android-flutter` (`ALI-NX1`, Android 15, 1200x2652 @3.25x) added at `192.168.93.112`; paired with `impresario device pair` and now reached through Impresario's own native ADB. The wireless-debugging port was switched to `5555` once with platform-tools `adb tcpip 5555` because the 1.0.0 device schema hardcodes ADB 5555; all inspection after that used Impresario only.
- 2026-11-16: Flutter staging app validated through the inspector: tapped `Login`, typed `flutter-user` into the username textbox (`value: "flutter-user"`, `role: text_box`), tapped `Login` submit; home and login screenshots captured. Layer A semantics work; Flutter detection, role enrichment, identifiers and VM-service enrichment remain (section 5).
- 2026-11-16: CI `43824162511` at `98a978f` green. The Android phone suite improved to 9/10 (`run 20261116-073401-f967`, 107 steps, 1m57s) after I-205, but the Text act's final `back` only dismissed the IME; the TV suite (7/10, `run 20261116-073537-b24c`, 111 steps) had the same Text failure, a cascading Scroll failure and a Media status node below the 1080p screen.
- 2026-11-16: I-206 (Android `back` dismisses an open IME first) and I-207 (compact 1080p TV media profile) landed; CI `43825869219` at `9ec8196` passed all eight jobs, including Android JVM tests and APKs.
- 2026-11-16: `device check --refresh` uninstalled and reinstalled `com.impresario.agent`, `com.impresario.agent.test` and `com.impresario.stub` from the `9ec8196` APKs over native ADB on both `android-phone` and `android-tv`; both checks passed.
- 2026-11-16: Android 10-act suites passed with `9ec8196`: phone `run 20261116-075901-c09c` (10/10 acts, 107/107 steps, 95,020 ms, 12 screenshots) and TV `run 20261116-075630-6923` (10/10 acts, 111/111 steps, 94,042 ms, 12 screenshots). The TV workspace uses `scroll_max_attempts: 30` per I-70; a Scroll-only rerun passed as `run 20261116-075550-68a3` (12/12 steps, 29.6 s).
- 2026-11-16: Android `keyboard hide` validated through the inspector with `98a978f`: phone typing `kb-check` left `echo:kb-check` and a 127,567-byte IME screenshot; `POST /api/input {"kind":"keyboard"}` returned `ok`, the screenshot dropped to 53,466 bytes with the echo intact, and `back` reached Home. TV `tv-kb-check` went 63,572 -> 28,258 bytes and `back` reached Home.
- 2026-11-16: tvOS inspector typing and `keyboard hide` passed on `192.168.93.19` (`tvos-1e08df4`, `default`, real DDI): typing `tvos keyboard hide` opened the keyboard (72 nodes), `keyboard` returned 15 nodes with the textbox focused and `echo:tvos keyboard hide`, and the screenshot fell from 1,052,382 to 59,372 bytes. INS-R10 and A-R3 are complete.
- 2026-11-16: tvOS 10-act suite passed `run 20261116-064843-e86f` (10/10 acts, 111/111 steps, 217,438 ms), including the Text back-from-keyboard check, Keys, Info and Media. The iPhone suite passed `run 20261116-073058-4eeb` with `ios-1e08df4`/`ios-523d45d` (10/10 acts, 107/107 steps, 203,993 ms); a first prepare attempt failed with an XCUITest `phase=prepare` transport error and the immediate retry passed without a reboot.
- 2026-11-16: `android-flutter` re-check initially failed with `INSTALL_FAILED_UPDATE_INCOMPATIBLE`; `device check --refresh android-flutter` then uninstalled all three packages and passed (`ALI-NX1 · Android 15 · 1200x2652 @3.25x · UiAutomator2`).
- 2026-11-16: Flutter keyboard-hide acceptance passed through the inspector on port 7321: typed `flutter-kb`, `keyboard` reduced the screenshot 173,401 -> 120,161 bytes with the value retained; typed the password, checked terms, hid the keyboard again (121,363 bytes), tapped Login and reached `Invalid format` (144,390 bytes), proving submit was reachable.
- 2026-11-16: imported the personalized tvOS DDI (`BuildManifest` reports 27A9269) into the `23J582` store with `impresario apple ddi import`; `apple ddi status` now reports `23J582: complete` alongside `22H352` and `27B52`.
- 2026-11-16: tvOS `doctor` without `IMPRESARIO_APPLE_DDI` reported `DDI assets: ...\ddi\23J582` and `Apple doctor: ready.` After `apple restart`, a post-reboot doctor showed `DDI: not mounted`; the suite then mounted it and passed `run 20261116-095124-369b` (10/10 acts, 111/111 steps, 230,404 ms, 12 screenshots). T3-R4, A-R2 and INS-R10 are complete.
- 2026-11-16: refreshed the tvOS `default` and iOS `ios-523d45d` signing sets with `--with-stub`; all profiles expire 2026-11-23T09:49-09:50Z and both identities were reused. The iPhone Home act first failed at `phase=prepare` with an AFC socket error; the immediate retry passed `run 20261116-095617-51bb` (11/11 steps, 36.1 s), validating the refreshed profiles. A-R1 is complete.
- 2026-11-16: Android hardware playback probes passed on the stub Media screen. Phone `run 20261116-102116-0599` and TV `run 20261116-102211-2f1f` each completed 8/8 steps: `Showing` video coverage 98.94% / 99.74% with hook `decoded=true`, and `Player` state `Playing` with `position` 3.38 s / 1.637 s, `duration` 4.021 s and `muted=true`; poster coverage was 99.17% / 99.40%. The video check needed a 2 s settle after `MediaStatus` because the hook reports an authoritative position below 1 s at playback start. T3-R1 is complete.
- 2026-11-16: paused playback passed on all four targets with 14/14 steps each. Android phone `run 20261116-110113-0a92` paused at 1.714 s and TV `run 20261116-110200-b506` at 3.709 s via the media-key path; tvOS `run 20261116-115221-d1a6` paused at 1.664 s and iPhone `run 20261116-115340-3b80` at 3.927 s via the new Apple `Pause` button. Every run reported `rate=0`, identical positions 2 s apart, then `rate=1` after resume. Apple Xcode run `43859138304` built the pause control and idle-timer changes at `ee1aa83`. T3-R2 is complete.
- 2026-11-16: the full Apple 10-act suite also passed against the `ee1aa83` products after the Pause control was added: tvOS `run 20261116-120735-0d83` (10/10 acts, 111/111 steps, 3m36s) and iPhone `run 20261116-121116-48f2` (10/10 acts, 107/107 steps, 3m23s). The shipped cross-platform suite does not reference the Apple-only `Pause` piece, so the embedded `IMP-DSL-054` lint stays clean; the paused probe uses its own workspace scene. Main CI `43862446601` at `c02cf0d` and the final docs CI `43864841289` at `68a9ba6` are both green across all eight jobs.
- 2026-11-16: the Apple agent host (`ImpresarioAgentAppDelegate`) and the UI-test runner (`testServe`) now set `UIApplication.shared.isIdleTimerDisabled` while serving, so a long play does not let the device sleep or lock. This is best-effort because the foreground app owns the final idle-timer state; no device verification was requested for this point.
- 2026-11-16: the standalone `ai/` stack verified its bundle and the exact 41-tool partition. The rendered authoring prompt fell from 6,205 to about 4,100 tokens after the compact catalog and constant `call_tool` dispatcher replaced the full schemas; the CPU profile is 131k context, q8_0 KV, 8 threads, `-fa on`, thinking off, 5.08 GiB at full window.
- 2026-11-16: offline toolset exercise passed. Authoring listed devices and validated the workspace; automation read service status, schedules and watchers; inspector-read, inspector-act and scenes each reported `blocked` with the exact no-inspector error. The evidence gate passed 18/18 cases, including overclaim, `not-run`, keyboard-hide, device-name and misspelling cases. The repeated multi-step workspace task that previously claimed a device check ended with `DEVICES: none contacted` and only `impresario_validate` evidence.
- 2026-11-16: inspector lifecycle start/status/stop passed locally with `device: (none)`; no device was attached and no device evidence was produced. Device acceptance remains deferred to the device network (AI-D1 to AI-D6).
- 2026-11-26: `android-flutter` moved to `192.168.93.55:38103`. `8ec85d0` added the optional per-device Android ADB `port`, the Windows artifact was refreshed, `device check android-flutter --plain` passed, and `device list` shows `tcp 192.168.93.55:38103` without `adb tcpip 5555`.
- 2026-11-26: Flutter detection was added to the Android driver and the debug APKs were rebuilt and installed with `device check --refresh android-flutter`. The first run still reported `framework=native`: `getApplicationInfo(pkg, 0)` does not populate `metaData`. Adding `PackageManager.GET_META_DATA` fixed it; Doo Staging raw nodes then reported `framework=flutter` (16 nodes, no `degraded[]`).
- 2026-11-26: Layer A re-acceptance on Doo Staging: tap `Login` produced the 29-node form (username/password text boxes, secure value `***`, terms checkbox, Login submit); `type` set `flutter-user`; `keyboard hide` cut the screenshot from 166,669 to 121,146 bytes with the value retained. A Login tap with only the username and no password/terms left the form unchanged and produced no validation text, so that probe is recorded as not demonstrated for this round. Evidence is saved under `target/device-setup/doo-evidence/`.
- 2026-11-26: Honor freeze workaround: granting `POST_NOTIFICATIONS` made the foreground service effective (`isForeground=true`); the deviceidle whitelist, active standby bucket, background appops allowances and `settings put secure hsm_powermanager 0` were applied as well. PowerGenie still hibernated the agent after roughly 60-90 seconds, after which a snapshot timed out until the inspector was reattached; work on this device stays in short bursts.
- 2026-11-26: Flutter detection and the `FLUTTER_SEMANTICS_OFF` SPA banner committed as `d3235ec`; CI run `45813887017` passed all eight jobs (rustfmt, clippy, workspace tests, Windows release build, editor, Android JVM/APKs, proto, Apple). The Windows artifact from that run served `flutter-banner` on `/` and the `FLUTTER_SEMANTICS_OFF` logic on `/assets/app.js`, and its snapshot of Doo Staging reported `framework=flutter` on all 29 nodes with an empty `degraded[]` (semantics are on, so the banner correctly stays hidden). Doo Staging evidence is in `target/device-setup/doo-evidence/` (`08`-`11` are from the CI artifact).
- 2026-11-26: T2-R1: Devices, Apps and Config gained dedicated add/edit/remove forms mirroring Groups; saves run the validated CLI child commands with `--workspace`/`--global` scope (adds target the workspace, edits/removes the winning layer, global-only keys force `--global`), names/keys are locked on edit, and derived `typed` config rows stay file-only. `device add/edit` also gained `--port` for android/androidtv. Commits `6986283`/`d1c3e9d`/`cd27ba6`; CI run `45827370984` passed all eight jobs.
- 2026-11-27: T2-R2: the device wizard now runs platform setup after the IP step. webOS reports the saved passphrase state on a terminal, always asks whether to save/replace the six-character passphrase, reads it hidden through `rpassword`, and writes it to the OS credential store keyed by device name; piped/scripted input reads a plain line with an explicit warning and does not touch the store. Tizen lists the imported profiles and the machine-global `IMPRESARIO_TIZEN_PROFILE` selection (default `samsung`) and offers native create (Samsung browser login), PKCS#12 import, or keep; profile names are validated before browser/keychain work, failures return to the setup menu, and back/cancel propagate without writing. Device files still contain only name/type/IP/port. Commit `858e24e`; CI run `46005477703` passed all eight jobs. The create/import browser and keychain success paths are not CI-tested and no TV hardware was available, so live webOS/Tizen setup remains unverified.
- 2026-11-27: T2-R3: `app install <app> --device <d>` and `app uninstall <app> --device <d>` reuse the same transport install/remove paths as a run, and `app check [app...] --device <d>` adds the installed state plus the strongest signature evidence each platform can provide; definition-only `app check` is unchanged. Device selectors accept names, `@group` and `all`; the app's exact platform entry is required, relative packages resolve against the workspace file, web devices are rejected, and definition errors exit 2 before hardware. Tizen inspects the configured `.wgt` and requires an unexpired profile covering the TV's DUID, reporting an unsigned source package as re-signed by the runner; Android, Apple and webOS report installed-signature verification as unsupported because no native reader exists. The Apple shortcut uses pairing + RSD + `InstallationProxy` without a DDI mount or signing. Tizen uninstall sends the full configured app id to `vd_appuninstall`. Commits `e08dcb0` + `68fd846`; CI run `46020952833` passed all eight jobs. No phone or TV was reachable on the current network, so hardware acceptance remains pending.
- 2026-12-01: INS-6.4: template-only visual fallback. `POST /api/visual/region` and MCP `inspector_region_locator` clamp a logical-pixel rectangle, normalize it to `region=x,y,w,h` (four decimals) and return `fragile: true` with tree availability, clamping, overlap and notes; there is no OCR or template hash because neither exists in the grammar/matcher. The Web UI adds Region select with a drag overlay, auto-enables it only when no visible nodes are present or the snapshot reports `NOT_INSPECTABLE`/`FLUTTER_SEMANTICS_OFF`, and explains black/uniform frames as possible DRM/canvas/loading with a TASK-3 pointer. The Flutter example adds `VisualFallbackPage` under `ExcludeSemantics` (`visual.target`) and tests that it stays out of semantics. Unit and asset tests were added; JS syntax, `cargo fmt`, Dart format, both Flutter analyzers and tests (package 12/12, example 2/2) passed locally. No local Rust build/test ran; CI run `46589883191` at `1441737` passed all nine jobs and the aggregate gate (the proto job's first attempt stopped in `bufbuild/buf-setup-action@v1` setup on GitHub API rate limiting before lint/breaking ran; the rerun passed). No hardware result is claimed.
- 2026-12-01/02: hardware re-validation completed on the A51 (`android-phone`, `192.168.93.76:38891`) and the LG webOS TV (`192.168.93.172`). Android inspector smoke: Layer A, 18 nodes/42 ms, 1080x2400 PNG (95,880 bytes), `testid` suggest/verify, a ref tap focused Text entry and typed `hello android`, region selection, and detach/reattach. LG: Layer A, 28 nodes/159 ms, 1920x1080 PNG (115,146 bytes), `id=stub_title` unique+visible, D-pad focus, region `0.0333,0.0407,0.3349,0.0556` with `fragile:true`/`tree_available:true`, and detach/reattach. T2-R3 check/install/uninstall/check passed on both with signature verification unsupported as designed; INS-R8 helper APK, D-pad and `resource-id`→`testid` checks passed on the native stub. Flutter Layer B and visual acceptance passed on the A51 with the disposable harness; the INS-R1 row carries the details and the `d930736` agent-scaling fix. The Honor `.55` device remains limited by PowerGenie and an UiAutomation app-launch crash, so it was not used for the final acceptance.
- 2026-11-29: INS-6.3: Flutter widget enrichment is implemented in the opt-in package behind `include_widgets`. The walk maps semantics ids to the closest user-created widget (skipping semantics wrappers), returns `widget_type`/`widget_key` in debug/profile and `source_location` in debug builds, and returns empty fields in release. The wire adds `InspectorSnapshotRequest.include_widgets` and `InspectorNode` fields 39-41; the inspector poll opts in, the converter sanitizes to 128/256/512 characters, the Web UI details pane shows the three rows, and MCP `inspector_describe` receives them through `/api/node`. Dart widget tests cover enrichment and the opt-out path; Rust tests cover bridge forwarding and normalization; asset tests pin the UI rows. This intentionally replaces the host-side VM-service client sketched in TASK-INSPECTOR §8.3. CI run `46198518421` at `ecc817f` passed all nine jobs and the aggregate gate. No hardware result is claimed: the installed Doo build is release and ships neither the package nor a VM service.
- 2026-11-29: INS-6.2: the Rust host adapter for Flutter Layer B is implemented. The inspector resolves the package's loopback bridge before launch, tries it first, normalizes successful snapshots through the shared converter and falls back to Layer A on any failure with 1/2/5/10/30-second probe backoff (a previously working bridge is disabled for the attachment after a later failure). Android forwards the device bridge port (default `7312`) over a second ADB connection and tears it down with the attachment; iOS/desktop use `IMPRESARIO_FLUTTER_BRIDGE=host:port`; `IMPRESARIO_FLUTTER_BRIDGE_TOKEN` matches `bridgeToken`; `IMPRESARIO_FLUTTER_BRIDGE=off` disables Layer B. The connector detects Flutter web, clicks `flt-semantics-placeholder` once per page, reports `flutterActivationPending`, reads `flt-semantics-identifier` and diagnoses `FLUTTER_SEMANTICS_OFF` when no addressable nodes appear. `/api/status` reports the last acquisition path as `layer`. Unit tests cover the protocol, token rejection, malformed payloads, normalization, platform fallback, backoff and the web markers. On-device Layer B acceptance remains pending (the Android Flutter device was unreachable and there is no iOS/web app); no hardware result is claimed.
- 2026-11-27: INS-6.1: added the opt-in `sdk/flutter/impresario_flutter` package. It provides `Impresario.ensureSemantics()`, `ImpresarioTag` (identifier) plus a QA-only `ImpresarioTag.labelFallback`, viewport-pruned snapshots in the inspector node shape, the `ext.impresario.snapshot` VM-service extension (debug/profile) and a loopback newline-delimited JSON bridge (default `127.0.0.1:7312`, optional token; release path). Minimum Flutter is `3.38.0` / Dart `3.10.0` because of `SemanticsData.flagsCollection` and `SemanticsBinding.addSemanticsEnabledListener`; older versions use Layer A identifiers or a label fallback. The example app and widget/unit tests pass locally, and a new `flutter` CI job pins Flutter `3.47.5` and is part of the aggregate gate. The Rust host adapter (INS-6.2), widget-inspector enrichment (INS-6.3), visual fallback (INS-6.4) and on-device Layer B acceptance remain pending; no hardware result is claimed. CI run `46049803499` at `feb54ce` passed all nine jobs, including the new `flutter` job.
- 2026-12-08: I-222 Tizen key dispatch accepted on the real STC TV app (`aMu5lvXNXE.JawwyTV`, Tizen 9.0, DUID `P7CIFS3MU3C26`) with the Windows artifact from CI run `48000241441` at `b0876ca` (all nine jobs green). Attach, live view, type/tap and D-pad keys worked; manual keys took 11.3-13.2 s under the 20 s Tizen reply budget, and the formal Tizen-only play `20261208-070117-f879` passed 11/11 steps in 1m17s with authoritative `Loading` → `Playing` → DRM-enabled (`eme_hook` + `media_keys`) → `Paused` evidence. Two Tizen limitations remain. (1) Prepare: `0 debug` hangs while the app is already running; after `0 was_kill` the same request replies in ~1.7 s, so this validation killed the app before attach/run (T2-R5). (2) The Play key that resumed after pause took 21.1 s and then wedged the app's JS thread (`Runtime.evaluate` timeouts, degraded snapshots); the acceptance ends paused and does not rely on resume. `app check stc-tv` still fails with `IMP-SIGN-002` because the `samsung` signing profile is not on this machine, and install/uninstall still need the STC TV `.wgt`. Inspector `/api/screenshot` also returns `NO_SCREENSHOT` on Tizen while run-engine failure screenshots work. Evidence: `target/device-setup/hardware-evidence-20261208/stc-tv/tizen/` and `ai/workspace/reports/20261208-070117-f879/`. No LG command was run.
- 2026-12-08 (later): T2-R5 fixed. Tizen prepare now terminates the app before `0 debug` (`debug_launch_cold`), because `0 debug` hangs while an instance is already running and replies in ~1.7 s after `0 was_kill`; a fake-SDB test asserts that `0 was_kill` precedes `0 debug`. Commit `04aa928`; CI run `48019351280` passed all 10 job rows including the Windows release build. Hardware re-validation with the STC TV app pre-launched and left running (`0 was_execute`, 15 s settle): `run 20261208-083542-f176` passed 11/11 steps in 1m23s with the same authoritative `Loading`/`Playing`/DRM/`Paused` evidence, and prepare completed in ~4 s without a manual kill. Evidence: `target/device-setup/hardware-evidence-20261208/stc-tv/tizen/play-run-6-*` and `prepare-fix-evidence.txt`.
