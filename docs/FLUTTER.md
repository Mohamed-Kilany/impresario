# Flutter integration

The inspector supports Flutter through three layers. This page documents what
works today, what the opt-in `impresario_flutter` package provides, and what is
still missing.

| Layer | What it uses | Status |
|---|---|---|
| A — semantics tree | The platform accessibility tree (`AccessibilityNodeInfo`, iOS accessibility, Flutter web `flt-semantics`) | Wired into the inspector; detection, web placeholder activation and `FLUTTER_SEMANTICS_OFF` diagnosis are implemented; Flutter web Layer A host-browser acceptance passed 2026-12-18 |
| B — in-app snapshot | The `impresario_flutter` package (`ext.impresario.snapshot` or a loopback bridge) | Package, example, tests and the Rust host adapter (INS-6.2) are implemented; Android acceptance passed 2026-12-02; iOS acceptance passed 2026-12-23 (disposable QA harness); web has no Layer B bridge (`dart:io` is unavailable) |
| C — widget inspector | In-package `WidgetInspectorService`/`RenderObject.debugSemantics` (INS-6.3), no host VM-service client | Implemented as opt-in snapshot enrichment; debug/profile only |

The package lives at `sdk/flutter/impresario_flutter`. Its README is the API
reference; this page covers the inspector integration.

## Layer A — what the inspector sees today

Flutter paints its own pixels, so the native tree is empty unless semantics are
enabled. With semantics on, the existing acquisition paths work unchanged:

- **Android**: the UiAutomator agent reads the Flutter semantics tree as
  `AccessibilityNodeInfo`. The agent detects the `flutterEmbedding` manifest
  marker, so a release build needs no instrumentation.
- **iOS/tvOS**: the XCUITest runner reads the accessibility elements Flutter
  publishes.
- **Web**: the connector sees Flutter's `flt-semantics` DOM after accessibility
  is activated. It detects `flt-glass-pane`, clicks
  `flt-semantics-placeholder` once per page when the semantics tree is missing,
  and reports `flutterSemantics`/`flutterActivationPending`; the next snapshot
  normally carries the activated tree. An empty tree reports
  `FLUTTER_SEMANTICS_OFF`. `Semantics(identifier:)` appears as
  `flt-semantics-identifier` and is exposed as `testid=`.

Raw nodes carry `framework: "flutter" | "native"`. A detected Flutter tree with
no addressable semantics (no name, text, description, label, placeholder,
value, test id, focus, scroll action or non-generic role) adds
`FLUTTER_SEMANTICS_OFF` to `degraded[]`. The Web UI shows the Flutter banner
only for that reason, and the MCP snapshot exposes the same entry.

Layer A is release-safe and needs no app change beyond enabling semantics, but
its roles are only as good as the app's own `Semantics` widgets, and it has no
automation ids unless the app uses `Semantics(identifier:)` or the package.

## Layer B — the opt-in package

Add the package to a QA build and start a session:

```dart
import 'package:impresario_flutter/impresario_flutter.dart';

Future<void> main() async {
  WidgetsFlutterBinding.ensureInitialized();
  await Impresario.start(); // bridge on 127.0.0.1:7312 by default
  runApp(const MyApp());
}
```

`Impresario.start()`:

1. calls `SemanticsBinding.instance.ensureSemantics()` and keeps the handle
   until `stop()`;
2. registers `ext.impresario.snapshot` in debug/profile builds;
3. starts the loopback TCP bridge when `bridgePort` is not `null` (default
   `7312`; `0` selects an ephemeral port reported by `session.bridgePort`).

The bridge is the release path because it needs no Dart VM service. It is
read-only and speaks newline-delimited JSON; the protocol and the snapshot
fields are documented in the package README.

### Minimum versions and fallback

| Requirement | Minimum | Why |
|---|---|---|
| Flutter | `3.38.0` | `SemanticsData.flagsCollection`, `SemanticsBinding.addSemanticsEnabledListener` |
| Dart | `3.10.0` | Language/SDK floor of the package |

For older Flutter versions:

- use `Semantics(identifier: 'login.submit', child: ...)` directly if that
  Flutter version exposes identifiers; the inspector maps it to `testid=`;
- otherwise use a label-based fallback (`Semantics(label: 'login.submit',
  container: true)`) and a `label=` locator. This changes the accessible name,
  so keep it in QA builds.

`ImpresarioTag` uses the identifier form. `ImpresarioTag.labelFallback` is the
QA-only label form; do not use it in production UI.

### Tagging guidance

```dart
ImpresarioTag(
  id: 'checkout.pay',
  child: ElevatedButton(onPressed: pay, child: const Text('Pay')),
)
```

- Use stable, unique ids (`<screen>.<control>`), independent of user-facing
  text.
- Do not use `Key`/`ValueKey` for locators; keys do not cross the native
  accessibility boundary.
- Prefer `Semantics(identifier:)` for ids and `label` for user-facing names.
- Tag interactive controls and important read-only values. An untagged widget
  can still be found by `role`/`label`, but ids are the stable contract.

### Widget enrichment (INS-6.3)

The task's Layer C sketch queried `ext.flutter.inspector.*` from the host over
the Dart VM service. INS-6.3 implements the same enrichment inside the package
instead: a host-side VM-service client cannot reach a release build, cannot
easily map a semantics id to the widget that created it, and would add a second
transport beside the bridge. The package walks the root element
(`WidgetsBinding.instance.rootElement`), reads `RenderObject.debugSemantics` and
maps each semantics id to the closest user-created widget, skipping
`Semantics`/`MergeSemantics`/
`ExcludeSemantics`/`IndexedSemantics` wrappers so a tagged button reports
`TextButton` rather than `Semantics`.

Enrichment is opt-in. The inspector poll sets
`InspectorSnapshotRequest.include_widgets`, the bridge forwards it as
`include_widgets`, and ordinary `ImpresarioSnapshot.capture()` calls keep their
previous cost. Three additive node fields carry the result:

| Field | Availability | Meaning |
|---|---|---|
| `widget_type` | debug/profile | Closest user widget runtime type |
| `widget_key` | debug/profile | `Key`/`ValueKey` rendered as text |
| `source_location` | debug only | `file:line:column` creation site |

`RenderObject.debugSemantics` is null in release, and
`DiagnosticsNode.toJsonMap` is assert-gated, so release builds return empty
fields and profile builds omit the source location. The host sanitizes the
fields to 128/256/512 characters and the Web UI shows them in the details pane;
MCP `inspector_describe` returns the same fields through `/api/node`. The
enrichment is an authoring aid: locators still use only semantics, never widget
types or keys.

### Visual fallback (INS-6.4)

When a snapshot has no visible nodes, or reports `NOT_INSPECTABLE` or
`FLUTTER_SEMANTICS_OFF`, the inspector offers a screenshot region instead of a
tree locator. Drag a rectangle in the Web UI, or send the same logical-pixel
rectangle to `POST /api/visual/region` (MCP: `inspector_region_locator`); the
server clamps it to the screen and returns the canonical normalized
`region=x,y,w,h` locator with `fragile: true`, `tree_available`, `clamped`, the
current overlap count and notes.

A region is always a last resort: the UI never auto-selects it when a usable
tree exists. Region is auto-enabled only for the two degraded cases above, and
clicking a screenshot point with no node enables it explicitly. The locator
grammar has no template hash or nearby-text anchor and the repository has no
OCR or image matcher, so neither is claimed. A black or nearly uniform frame is
reported as a possible protected-DRM, canvas or loading surface and points to
the TASK-3 player/DRM checks. The example app includes a deliberately
unaddressable green target under `ExcludeSemantics` (`visual.target`) for manual
acceptance.

### Host adapter status

The host adapter (INS-6.2) is implemented in
`crates/impresario-master/src/inspector/flutter.rs` and wired into the inspector
attachment loop. It uses the package's loopback socket bridge, not the
VM-service extension: release builds have no VM service, and the bridge needs
no extra host tooling.

For every attachment the inspector:

1. resolves an endpoint before the app under test launches;
2. tries Layer B first on each tree acquisition;
3. falls back to Layer A when the bridge is absent, refuses the connection, is
   not a Flutter bridge, rejects the token or returns a malformed snapshot;
4. normalizes a successful bridge snapshot with the same
   `convert::snapshot_from_proto` used by Layer A, so node ids, parent repair,
   viewport clipping, budgets, `degraded[]` and `truncated` behave identically.

A failed probe backs off for 1, 2, 5, 10, then 30 seconds so a non-Flutter app
does not pay a connection attempt on every poll. Once a bridge has produced at
least one snapshot, a later failure disables Layer B for the rest of that
attachment instead of adding latency to every Layer A poll. Detaching clears
the state. `/api/status` reports the path of the last snapshot as
`"layer": "a" | "b"` and, when a bridge endpoint was resolved for the
attachment, its `"bridge_endpoint": "host:port"`. The SPA shows the active
layer and the resolved endpoint in the device card and the Session tab.

Unit tests cover the bridge protocol, token rejection, malformed payloads,
platform fallback, offscreen fractions, backoff, budget forwarding and the web
script markers. CI run `46194818512` at `7763eab` passed all nine jobs.

#### Endpoint configuration

| Environment variable | Meaning |
|---|---|
| `IMPRESARIO_FLUTTER_BRIDGE` | Unset/empty: automatic (Android forwards the device port; other platforms stay on Layer A). `off`, `none`, `0`, `false` or `disabled`: disable Layer B. Any other value: an explicit `host:port` endpoint. |
| `IMPRESARIO_FLUTTER_BRIDGE_PORT` | Device-side bridge port to forward on Android. Default `7312`; invalid or `0` values fall back to the default. |
| `IMPRESARIO_FLUTTER_BRIDGE_TOKEN` | Token sent with every bridge request. Must match `ImpresarioSession.start(bridgeToken:)`; empty means no token. |

These are environment variables rather than `InspectorConfig` fields on
purpose: `InspectorConfig` rejects unknown keys, and the endpoint is a
host/process concern that should not be written into a shared workspace file.

#### Android forwarding

Android opens a second ADB connection to forward the device's loopback bridge
port to a host loopback port. The forward is torn down with the attachment. If
the device or the ADB link refuses the second connection, the listener fails
and Layer B backs off; Layer A continues to work. Disable Layer B explicitly
with `IMPRESARIO_FLUTTER_BRIDGE=off` when the extra connection is undesirable.

#### iOS, desktop and manual forwarding

`dart:io` can listen on a loopback socket on iOS and desktop, but the host
cannot open an arbitrary TCP forward to those devices. Use an explicit
endpoint:

- iOS simulator: the app and the inspector share the host loopback, so
  `IMPRESARIO_FLUTTER_BRIDGE=127.0.0.1:7312` is enough when the app binds the
  default port;
- a physical device: forward the port with the platform's tooling and point
  `IMPRESARIO_FLUTTER_BRIDGE` at the resulting host endpoint.

The bridge remains read-only and is not exposed beyond the forwarded loopback
port.

## Platform notes

### Android

The bridge listens on the device's loopback. The inspector automatically opens
a second ADB forward from a host loopback port to device port `7312` (or
`IMPRESARIO_FLUTTER_BRIDGE_PORT`) and points Layer B at it. The forward is not
reachable from another machine. Layer A remains available when the app is a
release build with no bridge, when the device refuses the extra ADB connection,
or when `IMPRESARIO_FLUTTER_BRIDGE=off` is set.

#### Hardware acceptance (Android, 2026-12-02)

Layer B and the visual fallback passed end-to-end on a Galaxy A51 (SM-A515F,
Android 13, 1080x2400, density 2.625) using the disposable
`target/device-setup/flutter-layerb` harness (`com.example.impresario_layerb`)
and the CI-built Windows inspector from run `46879084323` at `d930736` with the
matching Android agent APKs. The inspector attached on Layer B with 11 nodes
(77 ms); `testid=counter.increment` was suggested at score 100 and verified
unique+visible; a tap by ref `e6` changed `Count: 0` to `Count: 1`; node
enrichment reported `widget_type: "ElevatedButton"` and
`source_location: .../lib/main.dart:44:22`; the `visual.open` ref reached the
`ExcludeSemantics` page, whose text stayed out of the snapshot; its region
normalized to `region=0.0243,0.0923,0.7292,0.6927` with `fragile: true` and
`tree_available: true`; the screenshot was a 1080x2400 PNG (73,936 bytes); and
detach/reattach returned on Layer B. A cold `--app impresario-layerb` launch
also attached with 11 nodes and `Count: 0`.

That run exposed an Android-agent bug: a Layer B-only attachment never captures
the platform tree, so the ratio used to turn wire logical coordinates into
device pixels was still the `1f` default and taps landed at the logical values.
`d930736` makes inspector input fall back to `displayMetrics.density` until a
Layer A capture supplies a ratio, with JVM tests; CI run `46879084323` passed
all nine jobs and the aggregate gate. The Honor `.55` device still freezes the
agent (PowerGenie) and its `--app` launch crashes UiAutomation, so acceptance
used the A51. iOS Layer B acceptance passed 2026-12-23 (see below); web has
no Layer B bridge (`dart:io` is unavailable in a browser).

### iOS and tvOS

The bridge uses `dart:io`; the app must be able to open a local listening
socket. There is no VM service in release, so use the bridge for release QA
builds. The host cannot create an arbitrary TCP forward to iOS/tvOS, so set
`IMPRESARIO_FLUTTER_BRIDGE` to a host-reachable endpoint (simulator loopback or
a manually forwarded port). Layer A works for semantics-only apps.

#### Hardware acceptance (iOS, 2026-12-23)

Layer B and visual fallback passed end-to-end on the iPhone (`iPhone13,2`, iOS
27.3.1 `24C101`, `192.168.93.21`) with the CI `591b500` Windows artifact,
signing `ios-523d45d`, `ios-858c86e` products and a disposable Flutter 3.47.5
QA harness built by temporary CI run `51325249088` (temporary branch, harness
removed after the pass; the installed release Doo build was not rebuilt). The
harness kept the package bridge on loopback `127.0.0.1:7312` and used a
temporary device-side relay on LAN port `7313` to the loopback bridge with a
bridge token; the inspector was pointed at `192.168.93.21:7313`. Results:
attached Layer B with 11 nodes rev 1, `testid=counter.increment` and
`testid=counter.value` resolved/verified unique+visible+stable, tap-by-ref
`e6` changed `Count: 0` -> `Count: 1`, `visual.open` reached the
`ExcludeSemantics` page with its text absent from the tree, the region
`{x:95,y:340,w:200,h:220}` normalized to
`region=0.2436,0.4028,0.5128,0.2607` (`fragile: true`, `tree_available: true`,
4 overlaps), `/api/screenshot` returned a 1170x2532 PNG (388,766 bytes), and
detach returned 200. A fresh inspector then attached Layer B to a new session;
after terminating the app (Layer A, 96 nodes), same-process `/api/attach`
returned a new Layer B session and final detach returned 200. Recorded
limitations: one-pass signing of the nested Flutter frameworks produced an
invalid outer seal (`0xe8008017`; the existing two-pass signing path produced
the installable bundle), and a reattach while the packaged QA app was still
running stalled package installation until uninstall/reinstall and terminating
the app first. Evidence:
`target/device-setup/live-20261223/evidence/ios-layerb/` (ignored,
`SUMMARY.md`).

### Web

`dart:io` is unavailable, so the bridge is a no-op and `bridgePort` is `null`.
The inspector stays on Layer A: Flutter web publishes `flt-semantics` nodes
after accessibility is activated, and the connector now clicks the
`flt-semantics-placeholder` once and retries on the next snapshot. It also
reads `flt-semantics-identifier` as the test id.
`ext.impresario.snapshot` is not available in a browser.

Flutter web wraps `Semantics(identifier:)` in a `pointer-events:none`
`flt-semantics` container whose tappable child carries the role. The connector
hit-tests that container's centre so a `testid=` tap by node ref reaches the
child; `fixtures/web/flutter-semantics.html` and
`flutter_web_semantics_suite_raw_backend` pin this behavior (PR #93).

A host-browser acceptance pass on 2026-12-18 used the CI Windows artifact from
run `50350883068` at `c5646a4` with the real Flutter 3.47.5 example release
build served on loopback and host Chromium: attach on Layer A, `/api/app` live
URL switch, a 15-node semantics tree with no degradation, unique/visible/stable
`testid=` locators, wrapper tap `Count: 0` -> `Count: 1`, the visual-fallback
page, `region=0.1445,0.2259,0.4817,0.4518` (fragile, tree available), a
1298x830 PNG screenshot, Back and detach. Evidence is in
`target/device-setup/flutter-web/evidence/pr93-50350883068-c5646a4/` (ignored).
This is host-browser evidence, not physical-device acceptance; web has no
Layer B bridge.

### Desktop

`dart:io` is available; the bridge behaves like iOS. Use
`IMPRESARIO_FLUTTER_BRIDGE=127.0.0.1:<port>` when the app and the inspector run
on the same machine. Layer A depends on the platform's accessibility bridge.

## Snapshot options and pruning

| Option | Default | Effect |
|---|---|---|
| `minVisibleFraction` | `0.0` | Drop nodes whose visible area is below the fraction |
| `maxNodes` | `5000` | Stop after this many emitted nodes; sets `truncated` |
| `maxDepth` | `80` | Stop descending; sets `truncated` |
| `includeRaw` | `false` | Add Flutter semantics id, flags and actions |
| `includeSecureValues` | `false` | Include secure-field values (do not enable in production) |
| `includeSystemUi` | `false` | Reserved; no-op |

Flutter already clips semantics rects to the paint/semantics clip, so most
on-screen nodes report `visible_fraction` `1.0`. The threshold still matters
for transformed/overflowing content where Flutter exposes an unclipped rect,
and fully hidden subtrees are pruned regardless. Ancestors of included nodes
and the focused node are kept so the tree stays connected.

`raw` is a JSON string (`semantics_id`, `flags`, `actions`) when enabled. Flags
and actions use `SemanticsFlag`/`SemanticsAction` names so
`impresario-locator::role_from_flutter_flags` can consume them unchanged.

## Troubleshooting

| Symptom | Cause | Fix |
|---|---|---|
| `FLUTTER_SEMANTICS_OFF` in `degraded[]` | Semantics tree absent | Call `Impresario.ensureSemantics()` or start a session in a QA build; on web the inspector clicks the placeholder once, and the next snapshot normally carries the tree |
| No `testid` nodes | App has no identifiers | Add `ImpresarioTag`/`Semantics(identifier:)`; older Flutter uses the label fallback |
| Roles are `generic` | App's `Semantics` does not declare a role | Add `button: true` etc. in the app; the inspector does not invent roles |
| Bridge connection refused | Wrong port, app not in a session, or release build without the bridge | Check `session.bridgePort`/`bridgeError`; on Android check the forwarded port, elsewhere set `IMPRESARIO_FLUTTER_BRIDGE` |
| Layer B never activates on a non-Flutter app | The automatic Android forward is unused | Expected; failed probes back off and Layer A is used. Set `IMPRESARIO_FLUTTER_BRIDGE=off` to skip them |
| `UNAUTHORIZED` | Token-enabled bridge without a token | Set `IMPRESARIO_FLUTTER_BRIDGE_TOKEN` to the same value as `bridgeToken` |
| Empty tree in a release build | No VM service and no bridge | Use the bridge path; Layer A needs semantics enabled |
| Values of password fields are empty | Secure values are omitted by default | Leave them omitted; only use `include_secure_values` in a controlled QA run |

## Tests and CI

The package has unit/widget tests for the semantics mapping, viewport pruning,
identifier and label-fallback behavior, raw mode, session lifecycle and the
loopback bridge (including token rejection). The example app has a widget test
that captures a snapshot and exercises a tagged control.

The Rust side adds unit tests for the bridge protocol (hello, params, token,
`UNAUTHORIZED`, malformed payloads), normalization through the shared converter,
platform fallback, offscreen fractions and the backoff/proven-bridge rules. The
connector tests cover the Flutter web script markers and the
`FLUTTER_SEMANTICS_OFF` diagnosis.

```sh
cd sdk/flutter/impresario_flutter
flutter pub get
dart format --output=none --set-exit-if-changed lib test
flutter analyze
flutter test

cd example
flutter pub get
dart format --output=none --set-exit-if-changed lib test
flutter analyze
flutter test
```

CI runs the same commands in the `flutter` job on Flutter `3.47.5`; run
`46049803499` at `feb54ce` passed all nine jobs for INS-6.1. The INS-6.2 Rust
changes and the INS-6.3 enrichment run in the normal CI jobs; run
`46198518421` at `ecc817f` passed all nine jobs and the aggregate gate. INS-6.4
passed local JS syntax, `cargo fmt --all`, Dart format, both `flutter analyze`
runs and `flutter test` (package 12/12, example 2/2); no local Rust build/test
ran, so CI was the Rust gate: run `46589883191` at `1441737` passed all nine
jobs and the aggregate gate after a rerun of the proto job that had first
stopped in `bufbuild/buf-setup-action@v1` setup on GitHub API rate limiting.
Android hardware acceptance passed on 2026-12-02 (see "Hardware acceptance"
above). Flutter web Layer A (semantics, locator, wrapper tap, visual fallback,
screenshot and detach) passed host-browser acceptance on 2026-12-18 with the
CI Windows artifact `50350883068` at `c5646a4` and a local Flutter 3.47.5
release web build; web Layer B is not applicable (`dart:io` is unavailable).
iOS Layer B acceptance passed 2026-12-23 on the iPhone with the temporary QA
harness above; widget enrichment and web widget enrichment remain untested on
device; no physical-device result is claimed for those paths.

## Remaining work

| Item | Status |
|---|---|
| INS-6.2 host adapter + normalizer | Implemented; Android acceptance passed on the A51; Flutter web Layer A host-browser acceptance passed 2026-12-18; iOS Layer B acceptance passed 2026-12-23; web Layer B is not applicable |
| INS-6.3 widget-inspector enrichment | Implemented in-package (opt-in, debug/profile); `ElevatedButton` and the source location were observed on the A51 |
| INS-6.4 visual fallback | Implemented template-only (normalized `region=` via `/api/visual/region` and MCP); Android acceptance passed on the A51; Flutter web host-browser visual fallback passed 2026-12-18 |
| On-device Layer B acceptance (Android/iOS/web) | Android passed 2026-12-02; iOS passed 2026-12-23 with a disposable QA harness; web has no Layer B bridge (Layer A host-browser acceptance passed 2026-12-18) |
| Host UI hint for the active layer and bridge endpoint | Implemented (host/mock UI): `/api/status` exposes `bridge_endpoint` when resolved; the device card and Session tab show the active layer and endpoint. Covered by the Rust endpoint unit test and `flutter-bridge.spec.mjs` against the mock API; no device acceptance is claimed |
