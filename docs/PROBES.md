# Probes: showing, player and DRM truth

This document is the operational reference for `Check: Showing`, `Check: Player` and the
probe evidence model. The algorithm, vocabularies and support matrix live in
`impresario-core::probe`; executors collect evidence and the **master** recomputes every
verdict. No executor and no SDK decides PASS/FAIL (D-27, D-30).

The normative specification is `TASK.md` sections 3–7. This page records how the
implementation behaves, which source is reachable on each platform, and what remains
unverified.

## Status vocabulary

`Check: Showing` answers *is the piece really painted, loaded and not occluded?*
`Check: Player` answers *what is the media pipeline doing?* Verdicts are tri-state:

| Verdict | Meaning | Run effect |
|---|---|---|
| `pass` | Expected side reached the required confidence and nothing contradicts it. | Step passes. |
| `fail` | The opposite side reached the required confidence, or a missing piece authoritatively means no media exists. | Step fails with `CHECK_FAILED` / `IMP-PROBE-*`. |
| `unverifiable` | Neither side reached the threshold, evidence conflicts, or the platform cannot expose the fact. | Default policy fails the step (`--unverifiable fail`); `warn` records `unverifiable` and keeps the run green. |

`unverifiable` is a first-class report status. JSON reports keep it; JUnit renders it as
`skipped` with the reason; console and HTML show it explicitly. It is never silently
converted to PASS.

The default required confidence is `corroborated`. `authoritative` requires one
authoritative source; `inferred` accepts any agreeing evidence. The policy is set by
`unverifiable_policy` in config or `--unverifiable fail|warn` on `impresario run`.
MCP/daemon jobs inherit the config value.

## DSL

```text
Check: Showing => PlayerRegion
Check: not Showing => Poster
Check: Showing => PlayerRegion with coverage>=50%, decoded, source~".m3u8"
Check: Showing => Poster with coverage>=80% timeout 10s

Check: Player => VideoContainer Playing
Check: Player => VideoContainer not Playing
Check: Player => VideoContainer Paused DRM-enabled FairPlay
Check: Player => VideoContainer Playing with position>30s, resolution>=1080p, not muted
Check: Player => VideoContainer with decoder=hardware, not droppedFrames>50 timeout 20s
Check: Player => VideoContainer DRM-enabled with license=active, securityLevel=L1, not keyStatus=expired
```

`Anything` after `with` is an assertion on a player property. A bare property (`muted`,
`secure`) means truthy. `not` negates exactly one term. `Showing` supports the three
options `coverage>=N%`, `decoded`, and `source~"substring"`; `source` is web-only.
Unsupported status/property/provider combinations are rejected at plan time with
`IMP-DSL-013` and a pointer to `docs/PARITY.md`.

Keywords are case-sensitive. `Check: P` without a condition still means `is visible`;
it is not a probe.

## Evidence sources and classes

| Class | Meaning | Examples |
|---|---|---|
| `authoritative` | A direct runtime/API answer, or the app's own report. | `HTMLMediaElement`, EME `keyStatuses`, `MediaController`/MediaSession state, in-app hook, decoded image, captured-region coverage. |
| `system` | A system signal that strongly implies the fact. | secure codec held, system audio, syslog/dlog transition, a foreign session that was not attributed. |
| `heuristic` | UI or visual inference that needs corroboration. | Accessibility labels, player-control text, black protected region alone. |

A missing piece is authoritative evidence that no media exists there, so `Showing`
FAILs (and `not Showing` PASSes). A present piece whose selected region is
uniform/blank is also authoritative not-showing evidence for the coverage rule (a
solid frame is indistinguishable from background), so bare `Showing` FAILs and
`not Showing` PASSes. A present piece that is painted but has missing media facts
(no decoded/source/decoder/DRM observation) is **not** a failure; it stays
unverifiable unless another source supplies enough evidence.

### Verdict rules (implemented once in core)

1. Compute confidence for the expected and opposite sides separately.
2. If the expected side wins at the required confidence and no strong contradiction
   exists -> `pass`.
3. If the opposite side wins at the required confidence and nothing strong supports the
   expectation -> `fail`.
4. Otherwise -> `unverifiable` (insufficient or conflicting evidence).
5. The worst claim determines the step status; `UNVERIFIABLE` is converted according to
   `unverifiable_policy`.
6. Executors return `ok=true` with per-claim verdicts for reachable probes. A transport,
   selector or protocol failure is still a normal command error. The master canonicalizes
   the result: it recomputes confidence, verdicts and the reason from evidence and ignores
   executor-supplied verdicts.

## Platform matrix

`reachable` describes what the collector can expose; a third-party app can still leave a
claim unverifiable. Hardware rows marked *unverified* have fixture coverage only.

| Capability | Web / webOS / Tizen | Android / Android TV | iOS / tvOS |
|---|---|---|---|
| Showing geometry/visibility | DOM geometry + hit test | accessibility tree | XCUIElement frame/hittable |
| Showing occlusion | `elementFromPoint` | accessibility windows | XCUITest hit test |
| Showing pixels/coverage | CDP screenshot region | `UiAutomation` screenshot region | `XCUIScreen` screenshot region |
| Image decoded | `complete`, `naturalWidth`, `decode()` | optional hook only; pixels cover occupancy | optional hook only; pixels cover occupancy |
| Video decoded/frame | `readyState`, `getVideoPlaybackQuality`, `requestVideoFrameCallback` (fixtures use quality counters) | optional hook `decoded`; pixels cover presence; no frame counters | optional in-app hook; XCUITest cannot read AVPlayer |
| Player status | HTMLMediaElement/AVPlay (authoritative) | MediaSession, hookless system audio + changing SurfaceFlinger video buffer, optional hook | AVAudioSession system audio, accessibility player controls/time labels (heuristic) + protected-surface probes, optional hook |
| Player properties | HTMLMediaElement/AVPlay fields and Web APIs | MediaSession fields; hookless `secure`/`decoder`/`width`/`height`/`resolution` from codec/DRM resources and SurfaceFlinger; optional hook supplies the full set | optional hook fields; hookless `position`/`duration` heuristic fallback from player UI time labels, `secure` from gated protected-surface inference |
| DRM enabled/provider | EME hook + `media.mediaKeys` | `media.resource_manager` DRM-session/secure-codec and SurfaceFlinger secure/protected flags (SYSTEM), `dumpsys media.drm` when active, hook overrides; provider needs hook | hook authoritative; hookless protected-surface inference (black region + UI Playing + active system audio) can corroborate enabled/FairPlay only when gated; provider not inferred from black alone |
| DRM license/key status | EME session wrapper | optional hook only | in-app hook only |
| Source URL | `currentSrc`, CSS `url(...)`, media element | MediaSession metadata or optional hook; showing.source is web-only | optional hook |
| Network metadata | not implemented (`net_flow` unavailable) | not implemented | not implemented (pcapd/DVT are host-assisted and unshipped) |
| In-app hook | `window.__impresarioHook` | `:impresario-hook` + `IMPRESARIO_HOOK` logcat marker | `ImpresarioHook` Swift package over loopback |

Full per-property and source support is defined in `impresario-core::probe::support()` and
summarized in `docs/PARITY.md`. `docs/SPIKES.md` records the fallback rung for each
capability per TASK-3 §6.0.

### Web / webOS / Tizen

The connector installs a versioned, idempotent hook before page scripts and samples the
selected piece for a bounded window. It reads:

- DOM geometry, visibility, hit-testing/occlusion and computed background;
- `HTMLMediaElement`: state, position, duration, buffered, rate, volume, muted,
  dimensions, audio/subtitle tracks, source, error, looping, fullscreen, playback quality
  (total/dropped frames) and `mediaKeys`;
- images: `complete`, `naturalWidth/Height`, `currentSrc`;
- EME: requested key system, provider mapping, robustness -> security level, license
  state and key statuses;
- Tizen AVPlay: state, current time, duration and rate;
- `Page.captureScreenshot` region coverage, computed by the connector.

The probe first waits for the piece to appear (bounded by the step timeout) and, when
`decoded` is required, for decode/visibility; it adds one paint turn before capturing.
This prevents a navigation-timing race from becoming a false FAIL. A screenshot region
that is uniform reports low coverage; a protected/overlay-black region is not treated as
proof of absence.

### Android / Android TV

`ProbeCollector` lives in `agent-core` and parses structured driver snapshots; the driver
implementation is in `driver-uiautomator`.

- **Showing**: accessibility bounds/visibility + topmost window, screenshot-region
  occupancy, and optional hook values for decoded/source. The hook's dedicated `showing`
  object is authoritative; pixels alone prove occupancy, not decode.
- **Player**: `dumpsys media_session` playback state (the block for the target package; no
  fallback to another app's session) plus hookless system channels. `dumpsys audio`
  (`AudioPlaybackConfiguration` entries) is filtered to the current target pids, so
  another app's player is never attributed to this piece; `started` maps to `Playing` and
  `paused` to `Paused`, labelled `audio_playback` SYSTEM. `SurfaceFlinger` layer flags,
  buffer size and the shown video-layer buffer handle/slot for the target package are
  sampled twice during a player probe: a changing buffer maps to `Playing`, an unchanged
  buffer to `Paused`, labelled `surfaceflinger` SYSTEM (requires the same target video
  layer with buffer state in both samples; a missing value stays absent). When the optional app hook
  reports a media snapshot, it takes precedence as `app_hook` AUTHORITATIVE; MediaSession
  evidence stays `media_session`. Two independent SYSTEM channels (for example audio
  `started` plus advancing frames) corroborate `state=Playing/Paused` at the default
  confidence; a single channel is only `inferred`.
- **Properties**: `decoder` comes from the target pid's codec client name in
  `dumpsys media.resource_manager`; `secure` from a secure codec, DRM session or
  secure/protected SurfaceFlinger layer; `width`/`height`/`resolution` fall back to the
  target video layer's buffer size when MediaSession omits them. `media.resource_manager`
  codecs and `drm-session` resources are parsed only under the target pid. Framerate,
  bitrate, dropped frames and audio/video codec properties still need the hook.
- **DRM**: hookless SYSTEM signals are an active `drm-session` resource or secure codec
  held by the target pid (`media.resource_manager`) and a secure/hasProtectedContent
  SurfaceFlinger layer for the target package. Independent signals corroborate
  `drm.enabled=true`; their absence never proves DRM is disabled. `dumpsys media.drm`
  evidence is SYSTEM (not authoritative) and only when the dump names the target package
  with an active session; provider is derived conservatively and needs the hook where
  the dump does not name it. The app hook overrides and is labelled `app_hook`
  AUTHORITATIVE. `license`, `keyStatus`, `securityLevel` and `hdcp` need the hook.
- **Not available**: reliable decoded flag, framerate or dropped frames for arbitrary
  players without the hook; no network collector is shipped yet. System audio is parsed
  from `dumpsys audio` instead of global `AudioManager` state, and SurfaceFlinger /
  `media.resource_manager` parsers are app-scoped as described above.
- **Hook**: debug-only SDK requires `ImpresarioHook.start(context)` once, then writes an
  `IMPRESARIO_HOOK` JSON line including its package; the driver reads the latest line from
  logcat, rejects a foreign package and treats the snapshot as authoritative. The
  `:impresario-hook` module is built and linked by the stub app; no hardware run has read it
  yet.

The Android media stub is `agent-target-stub/.../MediaActivity.kt`: local H.264/AAC MP4,
decoded PNG, an empty image slot, a real MediaSession and D-pad controls. It asserts that
pixels and session state are actually present; no scenario reports success without drawing
or publishing state.

### Apple iOS / tvOS

XCUITest can inspect another app's accessibility tree, frames, hit testing and screenshots.
It **cannot** read that app's `AVPlayer`, decoder or FairPlay session through public APIs.
The Apple agent therefore does not invent player or DRM state:

- Showing: element presence/visibility/hittability, screenshot-region coverage, and an
  optional hook for decoded/source.
- Player/DRM hookless channels: `AVAudioSession.isOtherAudioPlaying` /
  `secondaryAudioShouldBeSilencedHint` is SYSTEM audio activity (`audio_session`; the
  runner stays silent, and `otherAudioPlaying=false` is never proof of pause by itself);
  player-control labels/identifiers and time values from the target's accessibility tree
  feed pure `NowPlayingUIHeuristics` (`now_playing_ui`, HEURISTIC; a Pause control implies
  `Playing`, Play/Resume implies `Paused`, generic toggles stay ambiguous); screenshot
  region luminance gives `coverage`, `blackFraction` and mean luminance (`screenshot_region`,
  HEURISTIC for black fraction). Elapsed/duration UI values are a HEURISTIC fallback for
  `position`/`duration` only when no hook is present.
- Protected-surface inference: when no hook reports DRM, `drm.enabled=true` and
  `FairPlay` can be corroborated only when the selected region is >=85% black **and** the
  UI reports playing **and** system audio is active (three independent sources, two
  heuristic plus one SYSTEM). A black region alone, or black with only one of the other
  signals, never yields a DRM verdict; absence (visible picture or inactive audio) never
  proves DRM disabled. Provider is never claimed from black alone. `license`, `keyStatus`,
  `securityLevel` and `hdcp` still need the hook; an in-app hook remains AUTHORITATIVE.
- Without either the hook or corroborated hookless signals, claims stay `unverifiable`; a
  missing selected element still authoritatively contradicts state.
- The Apple stub ships local H.264/AAC media, a still image, an intentionally empty image
  slot and Apple's public BipBop HLS stream. It reports through the Swift hook when the
  runner is listening.
- On 2026-11-04 the hook path ran on the physical Apple TV `RAMA (4)` (`AppleTV5,3`, tvOS
  26.1 `23J582`): `Showing` coverage+decoded and `Player` playing/position/duration/muted/
  resolution passed; `decoder=hardware` and `DRM-disabled` stayed `unverifiable` because
  the Apple collector has no decoder observation and the stub does not report DRM. A
  uniform empty slot correctly failed bare `Showing` and passed `not Showing`
  (`docs/DEVICES.md` §3.3).
- Host-assisted DVT/syslog/pcapd collectors described in TASK.md are not implemented and
  remain unverified. The Apple TV and the iPhone have both run the agent and stub over the
  pure-Rust direct-RSD path, including the iPhone's `Player => Video Playing` check on
  2026-11-15; the deeper Apple hook/decoder evidence is tvOS-only and the one-time
  local-network prompt remains untested.

### Own apps: in-app hook

The hook is debug-only and opt-in. It changes achievable confidence, never whether a play
is valid. SDKs live at `sdk/web/impresario-hook.js`, `agents/android/impresario-hook`, and
`agents/apple/Sources/ImpresarioHook`; each exposes the same JSON snapshot shape.

```json
{
  "media": {
    "state": "Playing",
    "positionSeconds": 12.5,
    "durationSeconds": 120.0,
    "rate": 1.0,
    "volume": 0.8,
    "muted": false,
    "widthPx": 1920,
    "heightPx": 1080,
    "audioTrack": "en",
    "subtitleTrack": "",
    "error": "",
    "decoded": true,
    "source": "https://media.example/movie.m3u8"
  },
  "drm": {
    "enabled": true,
    "provider": "Widevine",
    "license": "active",
    "keyStatus": "usable",
    "securityLevel": "L1",
    "hdcp": "HDCP-2.2"
  },
  "showing": {
    "decoded": true,
    "source": "https://media.example/movie.m3u8",
    "piece": "player"
  }
}
```

All fields are optional. Missing means "not observed", never false. The master maps
`source: app_hook` to `evidence_class: authoritative`.

Transport per stack:

- **Web**: include `sdk/web/impresario-hook.js`, call `ImpresarioHook.player/drm/showing`.
  The connector reads `window.__impresarioHook.snapshot`.
- **Swift**: add the `ImpresarioHook` product, call `start()` once in debug, then report.
  It POSTs the snapshot to `http://127.0.0.1:47831/hook`; the runner keeps the newest
  snapshot. Missing listener is silently ignored.
- **Android**: depend on `:impresario-hook`, call `ImpresarioHook.start(context)` once (the
   stub does this in `MediaActivity`), then report. The library logs
   `IMPRESARIO_HOOK <json>` under the `ImpresarioHook` tag, including the package name; the
   driver reads the latest line with shell identity and rejects another package's snapshot.
   Logcat must not be disabled for debug builds.

```js
// Web
ImpresarioHook.player({ state: "Playing", positionSeconds: 12.5 });
ImpresarioHook.drm({ enabled: true, provider: "Widevine", keyStatus: "usable" });
ImpresarioHook.showing({ decoded: true, source: "https://cdn.example/movie.m3u8" });
```

```swift
// Swift (debug only)
ImpresarioHook.shared.start()
ImpresarioHook.shared.report(
    media: .init(state: "Playing", positionSeconds: 12.5),
    drm: .init(enabled: true, provider: "FairPlay", keyStatus: "usable"),
    showing: .init(decoded: true, source: "https://cdn.example/movie.m3u8"))
```

```kotlin
// Android (debugImplementation)
ImpresarioHook.start(context)
ImpresarioHook.player(ImpresarioHook.Media(state = "Playing", positionSeconds = 12.5))
ImpresarioHook.drm(ImpresarioHook.Drm(enabled = true, provider = "Widevine"))
ImpresarioHook.showing(
    ImpresarioHook.Showing(decoded = true, source = "https://cdn.example/movie.m3u8"))
```

Do not report paused as playing, synthetic progress, or a guessed DRM state. The probe
rules will treat conflicting hook and platform evidence as unverifiable, which is the
correct result.

## Running probes

Probes run as planned steps and through the live inspection command:

```text
impresario run --dry-run            # check the plan and IMP-DSL-013 diagnostics
impresario run --device web1        # execute
impresario run --unverifiable warn  # keep unverifiable claims non-fatal

impresario probe showing --device web1 --piece TestScreen.Video
impresario probe player --device tv1 --selector "#video" --claim state=Playing
impresario probe drm --device web1 --piece TestScreen.Video --watch
```

`impresario probe` builds a synthetic one-step plan and runs it through the same
executor as `run`, so app reset/launch, transport preparation, screenshots,
canonicalisation and redaction are shared. Exactly one of `--piece Scene.Piece`
or `--selector` is required; `showing` always asserts `showing=present`;
`--claim` accepts a leading `not `; `--confidence` sets the minimum confidence.
Each invocation writes `report.json` (schema 3, canonical probe under the step)
plus `evidence.json` (schema 1) into the run directory and prints the verdicts,
evidence rows, observed values and window. Exit codes are 0 pass, 1
fail/unverifiable, 3 infrastructure or configuration/selector errors, 130
interrupted. `--watch` repeats at `poll_interval_ms`.

The same operation is exposed to agents as `impresario_probe_inspect`; its
`evidence.json` bundle is readable through `impresario_artifact_get` as an
`evidence` artifact.

The web console Probe screen shows the read-only plan-time support matrix
(`showing`/`player`/`drm`, strongest evidence class, properties, providers and
per-source health) for each configured device; it never touches a device. The
run view shows the same redacted `probe`, `reason` and `observed.*` details under
a failed or unverifiable step. MCP runs inherit the same planner, probe commands
and policy.

The live command and MCP tool are covered by mock-agent CLI/MCP tests. On
2026-12-30 `impresario probe` was physically run on production STC TV on
`androidtv` for `player` (`state=Playing`) and `drm` (`drm.enabled=true`),
both corroborated from hookless SYSTEM evidence (CI artifacts at `067b150`,
runs `20261230-082425-aa87` and `20261230-082441-1a50`). The `appletv`
hookless validation used the same probe through `run` (trailer navigation and
`key down` control wake in one session; clear-trailer `state=Playing`
corroborated, protected-DRM positive inference blocked by the signed-out STC
TV login); existing LG/Tizen/Apple TV hardware evidence also exercised the
same probe commands through `run`.

## Fixtures

| Fixture | Covers |
|---|---|
| `fixtures/web/media.html` + `sample.webm` + `sample.png` | Web Showing coverage/decoded/source, HTMLMedia Player state/properties for video and audio-only elements, image decode, missing piece; local and offline. |
| `fixtures/web/hook.html` + `sdk/web/impresario-hook.js` | Web in-app hook shape and connector `app_hook` evidence. |
| `fixtures/web/tizen-avplay.html` | Synthetic Tizen `webapis.avplay` API for the connector parser and Tizen-only source health; not a hardware playback result. |
| `agents/android/agent-target-stub` `MediaActivity` | Android MediaSession state, local video, decoded and empty images, screenshot coverage, D-pad controls, `:impresario-hook` reporting. |
| `agents/apple/Xcode/ImpresarioStub/MediaViewController.swift` | Apple local video/audio/image, empty image slot, public HLS, Swift hook reports. |
| Public streams | Apple BipBop HLS; no private account, FairPlay asset or license proxy is used. |

The web fixture is exercised by
`crates/impresario-connector/tests/fixtures_suite.rs::media_probes_collect_showing_player_and_drm_evidence`;
the optional hook contract is exercised by
`web_app_hook_supplies_authoritative_player_evidence`. The Android and Apple fixture apps
compile in their own toolchains. Android playback probes ran on hardware on 2026-11-16:
the Galaxy A51 phone (`run 20261116-102116-0599`) and TCL TV (`run 20261116-102211-2f1f`)
passed `Showing` coverage/decoded and `Player` Playing with position/duration/muted; Android
USB support was later removed completely (I-265), so Android devices use TCP/wireless
debugging only. The Apple TV hook/position/resolution path and the
uniform empty-slot control ran on hardware on 2026-11-04, while Apple decoder/DRM claims
remain unverifiable (`HD-1`). Web probes on all five managed Chromium archives
(Linux, macOS and Windows) were exercised by the T3-R9 CI matrix run
`52589408844` (`scripts/validate-managed-chromium.sh`; see `docs/DEVICES.md`
§4.2, `HD-6`, and the Windows `SUMMARY.md` caveat in I-264); real-TV CDP and the
`Player` probe are hardware-verified on LG/Tizen (2026-10-29).

## Unverified work

- LG webOS and Samsung Tizen TVs were hardware-verified on 2026-10-29: native
  install/update, launch, forwarded CDP and the `Player => Video Playing` probe
  passed on both (105/105 steps). On Android the 2026-11-16 phone/TV runs passed
  `Showing` coverage/decoded and `Player` state/position/duration/muted on the
  stub Media screen, and paused playback passed on both targets (stable
  position, `rate=0`, then `rate=1`); Android DRM remains vendor-dependent
  and hookless player/DRM channels are covered in the 2026-12-30 entry in
  `docs/STATUS.md`, while Android phone and iOS mobile validation is deferred
  by decision. Android USB was removed (I-265). On the Apple TV the
  hook/position/resolution path and `Showing` coverage ran on 2026-11-04;
  paused playback passed on both Apple targets on 2026-11-16; decoder/DRM
  without the hook or corroborated hookless signals stayed unverifiable.
- Apple host-side DVT/syslog/pcapd evidence remains unimplemented. The in-app hook
  over loopback is now hardware-tested (2026-11-04), including honest `unverifiable`
  decoder/DRM results. The iPhone transport and its `Player => Video Playing` check
  passed over Wi-Fi on 2026-11-15, and paused playback passed on tvOS and iPhone on
  2026-11-16, but the local-network prompt and iOS hook/decoder evidence remain
  unverified.
- Android exact decoder/codec/framerate properties and `dumpsys media.drm` semantics are
  vendor/API-level dependent; only conservative parsers are shipped.
- Public stream URLs can change; local fixtures are authoritative for CI.
- Third-party DRM streams (Widevine/FairPlay) are not used in CI.

See `docs/STATUS.md` for the current ledger and `docs/DECISIONS.md` D-26…D-43 for the
binding decisions.
