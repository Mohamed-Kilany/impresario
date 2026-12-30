# Status

Current development status and dated verification records. Last updated
2026-12-30.

`AGENTS.md` "Current state"/"Next" is the short operational summary;
`INSPECTOR.md` is the Element Inspector single source of truth;
`REMAINING-TASKS.md` tracks open non-inspector work by ID; `docs/DECISIONS.md`
holds every deliberate decision/deviation (`D-nn`/`I-nn`). Sections below are
dated records kept as evidence, with newer work near the top and older records
kept as history. "Verified" means the stated command or device run actually
took place; CI is the only authoritative Rust build/test gate, and device
validation uses downloaded CI artifacts, never local builds. Unverifiable or
unrun checks stay `unverifiable`/not claimed.

## Current gaps at a glance (2026-12-30)

- **Android USB removal and hookless probes (2026-12-30, PR #169,
  I-265/I-266):** Android USB (`nusb`, native ADB USB transport, `usb://`
  and serial targets, USB discovery/wizard/doctor/web surfaces) is removed
  completely, closing `HD-5`/`T3-R8` by removal; Android is TCP/wireless
  only and Apple `impresario apple pair-usb` is unchanged. Android phone and
  iOS hookless validation is deferred as `T3-R11` by user decision.
  Hookless player/DRM probes were validated on production STC TV with CI
  artifacts at `067b150`: `androidtv` `probe player` state=Playing (run
  `20261230-082425-aa87`) and `probe drm` `drm.enabled=true` (run
  `20261230-082441-1a50`) were corroborated from hookless SYSTEM
  sources; `appletv` clear trailer state=Playing was corroborated (run
  `20261230-085723-dfc1`), while DRM gating correctly stayed unverifiable on
  the visible picture. Apple TV protected-DRM positive inference remains
  blocked by the signed-out STC TV login (no credentials). PR CI
  `52708528280`, manual CI `52708535496` and Apple Xcode `52711494852`
  passed at `067b150` and PR #169 merged as `5aacd23`; details, run IDs,
  hashes and evidence are in the 2026-12-30 section below. Dependabot alert
  #37 (`minimatch` 11.0.13, `GHSA-p9q2-3w37-w9wr`, patched 11.0.25) was fixed
  by PR #170 merging `minimatch` 11.0.31 as `a4024fb`; alert state `fixed`
  (2026-12-30T14:56:25Z), zero open Dependabot alerts, master CI
  `52774960447` at `a4024fb` passed all jobs and `all checks`.
- **Apple:** the Apple ID session and tvOS/iOS signing profiles were renewed
  on 2026-12-21 with the PR #130 CI artifact (`bb3ad63`, run `50795379823`):
  the interactive login completed 2FA (SMS refused, trusted-device code
  accepted) and `account status --online` verified the session, token expires
  `2027-12-21T12:44:43Z`; `default` tvOS profiles expire
  `2026-12-28T12:45:43Z`-`:45Z` and `ios-523d45d` iOS profiles expire
  `2026-12-28T12:46:25Z`-`:28Z` (both identities reused). On 2026-12-24 both
  sets were renewed again with the master CI `51412319009` artifact at
  `af8f06f`: `default` tvOS profiles now expire `2026-12-31T12:04:50Z`-`:51Z`
  and `ios-523d45d` iOS profiles (with stub) expire
  `2026-12-31T12:05:44Z`-`:47Z`, both identities reused. On 2026-12-27 the
  installed 1.0.0 binary renewed the `default` tvOS profiles again (identity
  `14737F87C0645B68831D9AA806AAAADF` reused) through
  `2027-01-03T09:05:40Z`-`:42Z`; the `ios-523d45d` iOS profiles remain valid
  through `2026-12-31T12:05:44Z`-`:47Z`. The iPhone pairing was stored under
  the IP key `192.168.93.21`, so the UDID alias `00008101-0016506A0CD0001E`
  was restored with `apple import-pair` (the IP record was kept); the iPhone
  itself was unavailable on 2026-12-24 and did not ping on 2026-12-27. It was
  reachable again on 2026-12-28 for a partial production validation pass;
  network access was lost mid-pass and the device did not ping at the end of
  the session. On 2026-12-22 the
  iPhone (UDID `00008101-0016506A0CD0001E`) was re-paired over USB at
  `192.168.93.21`, and iOS/SpringBoard validation passed on the production
  `stc tv` app (`net.gadm.tv`, not `STC TV BETA`, no stub) with master CI
  `521ac48` Windows artifact and Apple Xcode `aa5eb77` iOS products; the phone
  was then updated to iOS 27.3.1 (`24C101`, DDI assets imported from the
  existing generic `27B52` set) and Netflix (`com.netflix.Netflix`) installed.
  With the same CI `521ac48` Windows artifact and `ios-060d1d9` products,
  device-first no-`--app` attach (initial Settings, Home, production STC TV
  profile/Home/Search/type results, Netflix real welcome/Sign In screen, app
  ops, live Playwright browser-shell 10/10 on STC TV, clean detach),
  `/api/attach` switching between production `stc tv` and Netflix (each new
  session ID), device-first reattach, and fresh `--app netflix`/`--app stc-tv`
  starts all passed. Netflix launches to its real welcome/Sign In screen; no
  credentials were available, so authenticated Netflix browsing/streaming is
  not claimed. On 2026-12-23 an iOS Flutter Layer B acceptance pass used a
  disposable CI-built Flutter 3.47.5 QA harness (CI run `51325249088`) with
  the `591b500` Windows artifact, signing `ios-523d45d` and `ios-858c86e`
  products: Layer B attach, locator resolve/verify, tap-by-ref `Count: 0` ->
  `Count: 1`, visual-fallback page/region, 1170x2532 PNG screenshot, detach,
  fresh Layer B attach and in-process Layer B reattach after terminating the
  app passed (closes `INS-R1`); the harness was uninstalled and `device check`
  passed. The LAN bridge produced no local-network prompt because
  `com.impresario.stub` already had permission, so `T3-R3` still needs a
  permission reset/on-phone tap; `T3-R5` (FairPlay/DRM asset) and `T3-R6`
  (full streaming journey) remain deferred (no FairPlay material or streaming
  credentials available). PR #128's expiry/identity fixes and PR #130's
  client-info normalization remain in place. The `ios-523d45d` iOS profiles
  expire `2026-12-31` and will need renewal again by then. On 2026-12-29 a tvOS-only
  post-`master-20261225` pass (`appletv`, CI artifact `52466999972`,
  `tvos-3e3a9d1` products) renewed the `default` tvOS profiles (now through
  `2027-01-05T08:19Z`) including `com.impresario.stub`, passed signing
  verification, the full 111-step stub suite and the device-first inspector;
  iPhone/iOS was not contacted per user instruction.
- **iOS inspector P0 (2026-12-28, PR #158, I-261):** fixes for #150/#153/#154
  were implemented (original `d7747e7`/`7403f4b`, rebased `2358be8`/`081408e`)
  and merged as `462d593`; CI run `52349699005` (all jobs/`all checks`) and
  Apple Xcode `52349699027` passed, and the numpad app-target fallback is
  CI-verified but not device-verified. The full non-DRM production `stc tv`
  validation was interrupted by device network loss after login, profile tap,
  Home, Search and keyboard-hide checks passed. Remaining device checks (Live
  TV/EPG/player, content detail, Downloads, More/Settings, notifications, app
  switching/system ops, timeout auto-detach and post-timeout/handshake
  reattach, numeric-keyboard `type`) are still blocked on network access;
  #150/#153/#154 were closed by the merge but are not fully device-verified.
  PR #159 merged as `045c349` (zbus 5.19.1/6.9.0 for
  `RUSTSEC-2026-0724`); #155 (`934cfd5`), #156 (`d7bb443`) and #160
  (`116e187`, nusb 0.2.10 plus `nusb::MaybeFuture` wait migration, superseding
  closed #157) also merged. Details:
  `## iOS inspector P0 fixes and partial validation (2026-12-28)` below.
- **Inspector:** a 2026-12-23 visual refresh (PR #140, I-253, mock UI only)
  modernized the embedded SPA tokens/layout and added a four-step scene
  composer; Linux visual baselines were regenerated by CI run `51409097069`
  and committed. Live device-first/browser-shell passes exist for Android TV,
  Android phone, Tizen, LG webOS, Apple TV, iPhone and Flutter web
  (2026-12-18-27). On 2026-12-27 the LG webOS real second-app gap in `INS-R15`
  closed on `lg-webos` (`192.168.93.35`) with the real installed developer app
  `com.intigral.webtv` (`stc-tv`): `/api/attach` 200, real `STC stg` page
  target, 64 nodes rev 14, real login-screen 1920x1080 PNG 1,731,099 bytes,
  `role=button[name="Explore"]` unique/visible/stable `e31`, live Playwright
  browser-shell 11/11, return to `stub` 28 nodes rev 15 and detach 200;
  built-in `com.webos.app.browser` still exposes 0 CDP page targets. The
  remaining Tizen real cross-app gap in `INS-R15` also closed on 2026-12-27:
  the guided `sign tizen profile create` flow completed the Samsung browser
  login and created profile `samsung` for DUID `P7CIFS3MU3C26`
  (author/distributor valid through `2027-12-27T11:15:26Z`/`:27Z`);
  `device check` passed with profile coverage; `app install stub` re-signed
  and installed `impresario.stub` and `app check stub` passed (both exit 0);
  real cross-app re-attach succeeded both ways (`stc-tv` 99 nodes rev 16 real
  STC TV Home with `role=heading[name="My profile"]` resolve unique `e96`
  rev 17 before Tizen CDP degradation / `NO_SCREENSHOT`; `stub` 28 nodes
  rev 22, heading verify unique/visible/stable `e5`, 1920x1080 PNG 116,162
  bytes, detach 200). Preinstalled YouTube/Browser/Netflix still reject
  `0 debug` and are not claimed; Tizen uninstall and authenticated STC TV
  login are not claimed. The
  2026-12-22 iPhone passes closed the iOS/SpringBoard part of `INS-R15` and
  `RD-7` (device-first Home/STC TV attach, Settings, notifications refusal as
  designed, app ops, live browser-shell 10/10), and the iOS 27.3.1 update pass
  additionally validated device-first no-`--app`, `/api/attach` re-attach/switch
  between production `stc tv` and Netflix with new sessions, and fresh
  `--app netflix`/`--app stc-tv` starts (Netflix real welcome/Sign In screen,
  not signed in).
  Inspector backlog: `INS-R7` is implemented and Android WebView device-validated
  on 2026-12-29 (PR #166 merged as `be4f23a`, I-263; Apple WKWebView
  detection/degradation only, degradation paths unit-tested only), leaving
  `INS-R11` and `INS-R13`;
  `INS-R1` closed on 2026-12-23 with the iPhone Layer B QA-harness acceptance;
  `INS-R16`/`INS-R17` closed on 2026-12-23 with PR #138 (`858c86e`: CI
  `51282696528`, Apple Xcode `51282696588`) after production STC TV login-screen
  validation on the iPhone (`type` by field ref/no-ref and `keyboard` hide
  returned 200 and worked; unfocused/wrapper probes returned honest 422);
  `RD-7` and `INS-R15` are done, see `INSPECTOR.md` §7-§8.
- **Other deferred/open items:** `T2-R4` (clean-VM), `T3-R3` (iOS local-network
  prompt), `T3-R5` (FairPlay/DRM asset), `T3-R6` (streaming journey),
  `T3-R7` (four-device matrix), `T3-R10` (paid-team API key), `T3-R11`
  (mobile Android phone/iOS hookless validation, deferred by decision),
  `HD-2`/`HD-8` (`HD-5` closed by removal, I-265), and local `ai/` stack
  device evidence `AI-D1`..`AI-D6`. `T3-R9`/`HD-6` was validated by
  five-platform CI matrix run `52589408844` (section below); only
  post-PR-#168 Windows `SUMMARY.md` generation awaits a future matrix run.
- **Security / post-release device validation:** `SEC-R4` (rsa 0.9.10 /
  Dependabot #31) and `SEC-R5` (curve25519-dalek 4.1.3) are merged on `master`
  (#162 `f2f9497`, I-262) together with #163 (`3e3a9d1`, russh 0.67.1) and
  #164 (`9f5b611`, rpassword 8.0.0): the workspace, vendored
  `apple-codesign`/`idevice` and vendored `libadb` 0.6.0 use `rsa` 0.10.0 and
  `curve25519-dalek` 5.1.1, `Cargo.lock` no longer contains either vulnerable
  version, `.cargo/audit.toml` has an empty `ignore = []` baseline, and the
  `rsa` Dependabot ignore is removed. Device passes on 2026-12-29 with manual
  CI run `52466999972` at `3e3a9d1` (attempt 2 passed all jobs/`all checks`):
  Tizen validated WGT signing/verification, re-signed install, inspector
  runtime and a fresh SDB host key, but not SDB AUTH or fresh profile creation;
  Apple tvOS validated profile provisioning (existing identity), signing
  verification, the full 111-step stub suite and the device-first inspector
  (iOS was not contacted; fresh signing identity / fresh pairing CA creation
  were not run); LG webOS validated SSH transport with the legacy NISTP KEX
  and encrypted RSA key, `app install`/`check`, inspector runtime and
  screenshot/detach, but not the `rpassword` interactive prompt or fresh key
  fetch; Android TV validated native ADB/APK install (`libadb` patched with
  `rsa` 0.10), the protobuf 4.37.1 agent, inspector runtime and the full
  111-step stub suite (with `scroll_max_attempts: 30` per I-70), but the
  Android phone was offline and USB/nusb ADB was not exercised. No
  authenticated app login or DRM check was attempted on any device. See
  `## SEC-R4/SEC-R5 Tizen device verification (2026-12-29)`,
  `## SEC-R4/SEC-R5 Apple tvOS device verification (2026-12-29)`,
  `## SEC-R4/SEC-R5 LG webOS device verification (2026-12-29)`,
  `## SEC-R4/SEC-R5 Android TV device verification (2026-12-29)` below and
  `## SEC-R4/SEC-R5 crypto migration (2026-12-28, PR #162, I-262)`.
  `RUSTSEC-2026-0724` (zbus 5.19.0/6.6.0) was fixed by PR #159 merged as
  `045c349` (lockfile update to zbus 5.19.1/6.9.0). Dependabot #155
  (`taiki-e/install-action` 2.91.8) merged as `934cfd5`, #156 (thiserror 2.0.24
  / uuid 1.30.0) as `d7bb443`, and #160 (nusb 0.2.10 with
  `nusb::MaybeFuture::wait` in `adb.rs`, superseding closed #157) as
  `116e187`. SEC-R1/SEC-R2/SEC-R3 are closed (SEC-R3 closed by I-259, which
  removed the setup-swift action and its stale ignore); the Rust advisory audit
  and full editor npm audit run in CI.
- **Tooling:** the `cargo-fuzz` target needs nightly/`cargo-fuzz` and is
  shipped unverified; the stable proptest never-panics suite runs in CI.

## Android USB removal and hookless player/DRM probe validation (2026-12-30, PR #169, I-265/I-266)

PR #169 (`feat/android-usb-removal-hookless-probes`, code commit `5e2aa45`
plus Cargo.lock advisory fix `067b150`) removes Android USB completely
(I-265) and adds hookless player/DRM probes for `androidtv` and `appletv`
(I-266). The lockfile fix moves `zbus` 5.19.2/6.10.0 and `zvariant` 5.15.2 to
resolve `RUSTSEC-2026-0740`/`RUSTSEC-2026-0741`; `Rust advisories (cargo
audit)` passes on the unchanged dependency graph.

- **CI gates at `067b150`:** PR CI run `52708528280` passed all jobs and
  `all checks` (rustfmt, clippy, cargo test, Windows/macOS platform checks,
  editor, inspector UI, Flutter, Android JVM/APKs, Apple SwiftPM, proto,
  actionlint), plus Dependency review `52708528274` and Rust advisories
  `52708528254`. The PR Apple Xcode run `52708528258` generated the wire
  sources but its macOS build job was cancelled while queued; manual
  `workflow_dispatch` Apple Xcode run `52711494852` passed (Swift wire
  generation and unsigned tvOS/iOS build). Manual CI run `52708535496`
  (`workflow_dispatch`, `build_windows_artifact=true`) passed and supplied
  the Windows CLI/connector and Android APKs used below.
- **Merge and follow-up gates:** PR #169 merged as `5aacd23` on 2026-12-30.
  PR CI `52767527489` at `43459d8` passed all jobs/`all checks` with
  Dependency review `52767527454` and Rust advisories `52767527448`; master
  CodeQL `52769678701` and Apple Xcode `52769678778` passed at `5aacd23`.
  Master CI `52769678987` at `5aacd23` had its macOS `platform check` job
  cancelled twice by the runner (no logs) and the run was cancelled when the
  next push landed. PR #170 (Dependabot) merged as `a4024fb`, bumping
  `minimatch` 11.0.13 -> 11.0.31 in `editors/vscode/package-lock.json`
  (with `@isaacs/nonrecursive-glob-match` 1.1.14 and `brace-expansion` 5.1.6)
  and fixing Dependabot alert #37 (`GHSA-p9q2-3w37-w9wr`/`CVE-2026-162207`,
  medium, dev transitive; patched in 11.0.25); the alert is `fixed`
  (2026-12-30T14:56:25Z) with zero open Dependabot alerts. Master CI
  `52774960447` at `a4024fb` passed all jobs and `all checks` including
  `platform check (macos-15)` (1m50s) and the editor npm audit.
- **Artifacts (same commit, hashes in the ignored evidence
  `target/device-setup/hookless-20261230/evidence/00-sha256.txt`):**
  `impresario-windows-x64` artifact digest
  `sha256:047cfb7b3301eedb7541e7ee63b698e9c8298f581d9a770ee103c42b84846658`;
  `impresario.exe` SHA256
  `352D28BAE9C0769D72B26469F30151E988115C5C64D04DE4AF1198D3F949D748`,
  `impresario-connector.exe` SHA256
  `76665ECE8EF90AC35CFE6ED1D92B3C8DBA0EE0355F9B0A1960A886E121C171A8`;
  Android agent artifact digest
  `sha256:4a648db711c5295a9ac1adad511531a210d67302f97093ee5032c3d9a451c96c`
  with `agent-debug.apk` SHA256
  `FE60827983714B21955799C5967E88E413B62C2E8428DD020F2BE0DFA6736812`,
  `agent-instrumentation-debug.apk` SHA256
  `E6860502625EA55802E185D8109698DCC74B76F6ACCF87A8D8704DF94D04B341`,
  `agent-target-stub-debug.apk` SHA256
  `F3D95B4993D1A6DA8B7F78B701307FA557819612CD00617FD063BDDE33632CAD`;
  Apple Xcode artifact `impresario-apple-unsigned` digest
  `sha256:7289feec6f3348c799e775b54e05df91a738b56f47d9a507a6b949f82edd1ee8`,
  imported as `tvos-067b150` and verified with
  `apple signing verify --name default --products tvos-067b150 --with-stub`
  (exit 0). No local Rust build or test binary was used.
- **Android USB removal (I-265, closes HD-5/T3-R8 by removal):** `nusb` and
  the native ADB USB backend/feature/module are deleted; `AdbTarget` accepts
  only `HOST:PORT`/`tcp://` and rejects `usb://`/serials; USB discovery,
  wizard, doctor, web table and USB logcat/forward branches are removed;
  `TransportKind::Usb` and `DeviceConnection.serial` are removed as the
  deliberate schema break recorded in I-265. Apple `impresario apple pair-usb`
  and Apple pairing are untouched. Android phone/iOS hookless validation is
  deliberately deferred as `T3-R11`, not dropped.
- **Android TV production STC TV validation (`androidtv`, `G03_4K_GB`,
  Android 11, 1920x1080 @2x, `192.168.93.22` TCP ADB):** target was the
  installed production `stc tv` package `com.intigral.jawwytv` at
  `com.intigral.jawwytv.feature.player.PlayerActivity` (branded `stc tv`,
  `JawwyApplication`); the Impresario stub was never targeted, launched or
  probed. `device check --refresh --plain` and `device check --plain` exited 0.
  `probe player --device androidtv --app stc-tv --selector
  "id:com.intigral.jawwytv:id/fl_player_container" --claim "state=Playing"
  --json` exited 0 (run `20261230-082425-aa87`): verdict pass, confidence
  `corroborated`, evidence `audio_playback`/`media_state` = `Playing` and
  `surfaceflinger`/`frame_advancing` = `Playing` (both SYSTEM; no hook).
  `probe drm` with claim `drm.enabled=true` exited 0 (run
  `20261230-082441-1a50`): verdict pass, confidence `corroborated`, evidence
  `media_drm`/`drm_session` = true, `media_codec`/`secure_codec` = true and
  `surfaceflinger`/`protected_surface` = true (all SYSTEM; no hook). The
  temporary `com.impresario.agent`, `com.impresario.agent.test` and
  `com.impresario.stub` packages were uninstalled with `adb shell pm
  uninstall`; final focus remained the production `PlayerActivity` with
  active production audio. Evidence:
  `target/device-setup/hookless-20261230/evidence/android/` (outputs and
  report/evidence JSON copies for both runs).
- **Apple TV production STC TV validation (`appletv`, `AppleTV6,2`,
  tvOS 26.6.1 `23L781`, 1920x1080, `192.168.93.19`, production `net.gadm.tv`):**
  `device check appletv --plain` exited 0 with products `tvos-067b150`.
  Inspector attach reached production `stc-tv` (59 nodes rev 3, layer a; no
  login-screen snapshot/screenshot was saved). Guest `Explore` -> `Spies In
  Disguise` detail -> `Play trailer` played a visible clear trailer with
  controls (`Pause`, `00:00:36`/`00:01:25`, progress slider); controls
  auto-hid and `key down` woke them while playback advanced
  (`00:00:14` -> `00:00:22`). A DSL run with `app_reset: never` navigated to
  the trailer inside the same runner session, waited for controls to hide,
  woke them with `key down`, then probed:
  `run --play plays/probe-tvos.play --device appletv --unverifiable warn
  --plain` exited 0 (run `20261230-085723-dfc1`, 42.9 s; `TrailerPlaying`
  passed 15.1 s, `TrailerDrmGating` unverifiable). `state=Playing` was
  `pass`/`corroborated` from `audio_session`/`audio_active` = `Playing`
  (SYSTEM), `now_playing_ui`/`player_controls` = `Playing` (HEURISTIC) and
  `screenshot_region`/`region_black_fraction` = 0.5705 (HEURISTIC), with no
  hook. `drm.enabled=true` on the visible clear trailer was `unverifiable`
  (confidence `none`; only `region_black_fraction` = 0.2799 heuristic, so
  the gated protected-surface inference did not fire and no DRM evidence was
  fabricated). An earlier harness attempt `20261230-085530-aff8` started on
  the Details screen instead of the player and correctly returned
  `state=Playing` fail with `Paused` audio/UI evidence; it is retained under
  the evidence directory as the negative control. **Blocker:** production STC
  TV on Apple TV was signed out at the login screen; guest content only
  offers `Play trailer`, the content play button says `Subscribe now`, and
  `Watch Now` prompts to sign in/sign up. No credentials were available, so
  authenticated protected playback and the positive protected-surface
  inference path on Apple TV were not device-exercised (unit tests only);
  positive `drm.enabled=true` hardware evidence is Android TV only.
  Android phone and iOS/iPhone validation were not attempted (`T3-R11`).
  Evidence:
  `target/device-setup/hookless-20261230/evidence/apple/` (inspector status,
  screenshots, run output, report copies). Summary + hashes:
  `target/device-setup/hookless-20261230/evidence/SUMMARY.md` and
  `00-sha256.txt` (ignored).

## T3-R9/HD-6 managed Chromium five-platform validation (2026-12-29)

PR #167 merged the T3-R9/HD-6 implementation (I-264) into `master` as
`a4db739` (validated commit `7d2e71d`). Manual `workflow_dispatch` CI run
`52589408844` at `7d2e71d` completed `success` on all five `managed chromium`
jobs with release CLI/connector binaries built by CI (no local binary):

| Platform | Runner | Job ID | Pinned Chrome for Testing 155.0.8059.84 SHA-256 | Host setup used (restored on exit) |
|---|---|---|---|---|
| `linux64` | `ubuntu-24.04` | `162746751980` | `cf0f049892dea22e6a6db26d47ed0d7776b7158edcbec4634086633df8bafcbc` | `kernel.apparmor_restrict_unprivileged_userns` 1 -> 0; temporarily renamed `/usr/bin/{google-chrome,google-chrome-stable,chromium,chromium-browser}` for the post-remove check |
| `linux-arm64` | `ubuntu-24.04-arm` | `162746659393` | `1692a407908867de88eb1f1b2a93ca47c348d8fb2e3c04752d966e0f2e0344b4` | `kernel.apparmor_restrict_unprivileged_userns` 1 -> 0 |
| `mac-arm64` | `macos-15` | `162746656793` | `13b9e98ce56f5ce18e100a009f455c9285f399e7c9dc8a76fdf2f3a9755bb5f2` | `sandbox-exec` hid `/Applications/Google Chrome.app` for the post-remove check |
| `mac-x64` | `macos-15-intel` | `162746745346` | `d805a173118daa5f6f5cf464500789e1e00022a9a6aed8abfec821ab828fa862` | `sandbox-exec` hid `/Applications/Google Chrome.app` for the post-remove check |
| `win64` | `windows-latest` | `162746659166` | `507f2a031441d10c62b5e3d4e863f09ac1198a571c1419976cbd8387f639afde` | AppContainer ACLs applied during extraction; temporary system Chrome/Edge hiding for the post-remove check |

Each platform passed 16/16 checks (downloaded artifacts, not local runs):
generated workspace `validate`; consent refusal without `--yes` exits 2 with
the exact refusal message and leaves the isolated home empty with no
tools/cache download; `tools list --json` shows the pinned version/SHA-256 and
no install; `tools install chromium --yes` exits 0 with `checksum ok`;
`tools list --json` reports the executable under
`tools/chromium/155.0.8059.84/<platform>`; `doctor --json` reports `web` ready,
`managed (tools/chromium)` and device detail `launch · launch:headless`;
headless smoke play exits 0 (`steps=3`); media play exits 0 (`steps=3`,
`probes=3`, sources `dom,eme_hook,html_media,screenshot_region`); hook play
exits 0 (`steps=4`, `probes=2`, sources
`app_hook,dom,eme_hook,html_media,screenshot_region`); missing-piece play exits
1 with `CHECK_FAILED` and `state=Playing=fail`; `tools remove chromium` removes
the payload with no managed files left; post-remove play with system browsers
hidden exits 3 with `DEVICE_UNAVAILABLE 'no Chromium found'` and no downloads
or installed payload.

Evidence was downloaded to ignored
`target/device-setup/t3-r9-20261229/evidence/{linux64,linux-arm64,mac-arm64,mac-x64,win64}/`.
The Linux and macOS artifacts include `SUMMARY.md`, `environment.txt`,
`checks.tsv`, logs, JSON reports, workspace and installed path. The `win64`
artifact includes `checks.tsv` (16/16 pass), `environment.txt`, `doctor.json`,
reports, logs and workspace, but no `SUMMARY.md`: Windows Python encoded the
middle dot in `doctor`'s `launch · launch:headless` detail as the legacy raw
byte `0xB7` in `checks.tsv`, so the summary writer raised `UnicodeDecodeError`
after all checks had passed. PR #168 (`fix/t3-r9-windows-summary-utf8`, code
commit `7f00cfd`) exports `PYTHONUTF8=1`/`PYTHONIOENCODING=utf-8` and reads
`checks.tsv` with `errors="replace"`. No post-fix Windows matrix run has been
dispatched, so fixed Windows `SUMMARY.md` generation remains unverified
pending that run. Local hints only for the fix: `bash -n`, embedded Python
compile and `cargo fmt --all -- --check`; no local test or binary was run.

## INS-R7 Android WebView bridge device verification (2026-12-29)

No local build. Device validation used the Windows CLI/connector artifact and
same-run Android APKs from manual CI run `52565053010` at PR #166 head
`89bfde303d92d6714099a955c2d5ed1faf916b8c`:

- `impresario.exe` SHA256
  `6BD1CA98D28D6B6C9CF365282AD1CBC556BA30B82A9AB132DD376CE3F33A5BF4`
- `impresario-connector.exe` SHA256
  `7AF32445F1092668CFAE9188DAD16CA73FA72EBA5B8644A380F840FCE696CF07`
- `agent-debug.apk` SHA256
  `9F6065AEFE36B9E9FBFBF259736AD0E8F48FE4155C041859F77DA568D3494B4B`
- `agent-instrumentation-debug.apk` SHA256
  `E6B64EF416BD97F49976A181C614C4BBE1EC303801F5446F90B8161329FB3E1F`
- `agent-target-stub-debug.apk` SHA256
  `2AEC1C3E1BBED9C12731CF08CB6B1FD33A8C80BC9C65FED28EB828D4D8827EAC`

Device `android-phone` (`10.85.185.196:38721`, Realme RMX3997, Android 16,
720x1604 @2x, UiAutomator2; wireless-debugging connect port from mDNS
`_adb-tls-connect._tcp` after native `impresario device pair`; pairing code
and dynamic port not stored). Workspace:
`C:\Users\user\AppData\Local\Temp\opencode\ins-r7-20261229` (temporary device
`android-phone`, app `stub` id `com.impresario.stub`). Evidence:
`target/device-setup/ins-r7-20261229/evidence/` (ignored, `SUMMARY.md`).

- **Device check/attach (pass):** `device check android-phone --refresh
  --plain` exit 0 over native ADB after installing the CI APK set; inspector
  `--device android-phone --app stub --port 7341 --no-tui -q` attached 19 nodes
  rev 1, layer `a`.
- **WebView DOM merge (pass):** tapping the `WebView` home row
  (`testid=stub_scenario_webview` `e16`) settled rev 4 at 16 nodes with 0
  degraded entries: 10 native nodes plus 6 `context=WEBVIEW` DOM nodes
  (`source_path` `webview:0`, bounds scaled into the native WebView rect)
  parented under the native WebView container. DOM nodes: document root and
  `testid=webview-heading` (heading), `webview-button`, `webview-count`,
  `webview-input` (text_box), `webview-echo`.
- **Locators/input (pass):** `testid=webview-heading` and
  `role=heading[name="WebView scenario"][context=WEBVIEW]` verified count 1,
  unique/visible/stable `e281474976710658`. Tap-by-ref on
  `testid=webview-button` returned HTTP 200 rev 5 and changed the count to
  `webview-taps=1`; tap-by-ref on `testid=webview-input` (HTTP 200 rev 6)
  then type-by-ref `ins-r7` (HTTP 200 rev 7) set value `ins-r7` and echo
  `webview-echo:ins-r7`; ref-less `type -nr` with the WEBVIEW text box focused
  returned HTTP 200 rev 8 and produced `ins-r7-nr` / `focused=true`. Key
  `back` stayed native and returned the home screen (19 nodes, 0 WEBVIEW,
  0 degraded); re-entering the WebView re-bridged 6 DOM nodes at rev 12.
  Screenshots from the WebView screen were 58,780 and 60,736-byte PNGs.
- **Detach cleanup (pass):** while bridged the inspector PID listened on
  7341 (inspector), 53881 (agent) and 53908 (WebView DevTools forward); after
  `POST /api/detach` HTTP 200 (`attached:false`, nodes 0) only 7341 remained
  (the cached WebView forward was released), the inspector was stopped, port
  7341 closed and no `impresario*` processes remained.
- **Not device-triggered:** `WEBVIEW_NOT_DEBUGGABLE` (no DevTools socket) and
  `WEBVIEW_UNAVAILABLE` bridge-failure degradation keeping the native subtree
  are unit-tested only (the stub WebView always enables WebContents debugging;
  no non-debuggable WebView app was available). Apple WKWebView
  detection/`WEBVIEW_UNAVAILABLE` degradation is unit-tested only: no iOS
  device was used (tvOS-only instruction) and tvOS has no WebKit. Android TV
  WebView was not re-run; validation was on the phone.

## SEC-R4/SEC-R5 Tizen device verification (2026-12-29)

No local build. Device validation used the Windows artifact from manual CI
run `52466999972` (`workflow_dispatch`, `build_windows_artifact=true`) at
`master` commit `3e3a9d132497e362a5abded0bf3a1f1b4794ee24` (includes #162
`f2f9497`, #163 `3e3a9d1`, #164 `9f5b611`):

- `impresario.exe` SHA256
  `A77B341488BBA286367137572E7350C08DE74C4DE7DDDA2B06C897B9A0EDF972`
- `impresario-connector.exe` SHA256
  `B4931982B089B630554B98B8FAE712EE7CDC86DBE341638C447930EA8395E6E8`

The `windows (release artifact, manual dispatch)` job passed and uploaded
`impresario-windows-x64`; on attempt 2 the run passed all jobs and
`all checks` (the first attempt's `platform check (macos-15)` job had been
cancelled; the rerun succeeded). Same-run artifacts also supplied the Android
APKs used in the Android phase. Evidence:
`target/device-setup/sec-r4-r5-20261229/evidence/tizen/` (ignored,
`SUMMARY.md`).

Device `samsung-tv` (`192.168.93.17:26101`, `UA55CU8500UXSA`, Tizen 9.0, DUID
`P7CIFS3MU3C26`):

- **Baseline/profile:** `impresario --version` `1.0.0`;
  `sign tizen profile show samsung` reported the existing profile valid until
  `2027-12-27T11:15:26Z`/`:27Z`; `device check samsung-tv --plain` exit 0
  (SDB handshake, Tizen 9.0, DUID, profile covers DUID and is unexpired).
- **WGT signing/verification:** `sign tizen package <fixture stub.wgt>
  --profile samsung --duid P7CIFS3MU3C26` exit 0, produced
  `stub-signed.wgt` (145,864 bytes, SHA256
  `0B8FBEBFE723FEFE409472873ACC67D12C17AE5207934149D19102D7E96F0960`);
  `sign tizen check stub-signed.wgt` exit 0 (`verified ... impresario.stub
  1.0.0, 8 entries`). Negative checks all exit 2 with `IMP-SIGN-007`:
  unsigned source (missing `author-signature.xml`), tampered distributor
  `SignatureValue`, tampered author `SignatureValue`, and appended byte to
  `index.html` (author digest mismatch). This exercised PKCS#12 loading,
  RSA/XML-DSig author+distributor signing and the `zip` path with `rsa`
  0.10.0.
- **Install/check:** `app install stub --device samsung-tv` exit 0
  (`installed impresario.stub on samsung-tv (Tizen, re-signed)`; connector
  re-signed the unsigned fixture and TV accepted `0 vd_appinstall`);
  `app check stub --device samsung-tv` exit 0 (installed, profile covers
  DUID and unexpired).
- **Inspector/runtime:** `impresario inspector --device samsung-tv --app
  stub --port 7336 --no-tui -q` attached `stub` at 28 nodes rev 1,
  `settled: true`, `layer: "a"`, `session-1` (exercises `0 debug`, SDB `tcp:`
  forwarding and CDP). `POST /api/locator/verify` for
  `role=heading[name="Impresario remote stub"]` returned count 1,
  unique/visible/stable `e5` rev 1; `/api/screenshot` returned a valid
  1920x1080 PNG (116,162 bytes); `POST /api/input {"kind":"key","key":"right"}`
  returned HTTP 200 rev 2 and the snapshot showed `key=right`, `code=39`,
  `focus=stub_scenario_text`; `POST /api/detach` returned HTTP 200. Inspector
  stopped, port 7336 closed, no `impresario*` processes remained.
- **Fresh SDB host key:** after backing up `~/.impresario/keys/tizen_adbkey`
  (SHA256 `C6D74E67...28F66C`) and moving it aside, `device check samsung-tv
  --plain -vv` exit 0 in 0.37 s generated a new 1217-byte PKCS#8 RSA key
  (SHA256 `AE9DF9A4...7F67BAD`) via `getrandom::SysRng`/`rsa` 0.10.0; a second
  check with that key exit 0. Debug logs showed only `SDB handshake complete`
  and no AUTH token/public-key requests. The original key was restored
  (SHA256 verified) and `device check` exit 0; the temporary backup was
  deleted.
- **Not verified/unverifiable on device:** the TV issued no SDB AUTH
  challenge even for the fresh key, so `sign_token` (RSA/SHA-1) and
  `android_public_key` (mincrypt blob) remain CI-only; fresh `sign tizen
  profile create` (new key/CSR/PKCS#12, Samsung account login) was not run
  because it requires interactive Samsung browser login/2FA, so material
  creation remains unverified on device (`profile add` was not run separately;
  PKCS#12 loading is covered by signing/install). No Tizen uninstall,
  preinstalled-app `0 debug`, or authenticated STC TV login was claimed.

## SEC-R4/SEC-R5 Apple tvOS device verification (2026-12-29)

No local build. Same Windows artifact from manual CI run `52466999972` at
`3e3a9d1` (SHA256 above). Only tvOS (`appletv`) was contacted per the user's
instruction that only tvOS is available; iPhone/iOS was not contacted. Fresh
same-commit unsigned Apple products from Apple Xcode run `52480303912`
(`workflow_dispatch`, both jobs success) were downloaded and imported as
`tvos-3e3a9d1`; the pre-existing `current` tvOS product set (2026-12-20) was
also exercised. Evidence:
`target/device-setup/sec-r4-r5-20261229/evidence/apple/` (ignored,
`SUMMARY.md`).

Device `appletv` (`192.168.93.19`, `AppleTV6,2`, tvOS 26.6.1 `23L781`, UDID
`1145997adadd761e5d0f48a33f8666e24c4d9491`):

- **Baseline/provisioning:** `account status --online` verified the Apple
  session (team `GR2NDRW99B`, developer token expires `2027-12-21T12:44:43Z`);
  `apple doctor --host 192.168.93.19 --plain` exit 0 (DDI `23L781` complete
  and mounted). `apple signing provision --name default --platform tvos
  --udid 1145997adadd761e5d0f48a33f8666e24c4d9491 --with-stub` exit 0,
  reusing identity certificate `14737F87C0645B68831D9AA806AAAADF`/key and
  creating profiles for `com.impresario.agent`, `com.impresario.stub`,
  `com.impresario.agent.tests.xctrunner`, `com.impresario.agent.tests`
  expiring `2027-01-05T08:19:09Z`-`:12Z`; `apple signing status --name
  default` lists all four. `apple signing verify --name default --products
  current --with-stub` and `--products tvos-3e3a9d1 --with-stub` exit 0,
  signing host/runner/nested XCTest/stub bundles with
  `_CodeSignature/CodeResources` through `apple-codesign` CMS signing with
  `rsa` 0.10.0.
- **Recovery:** the first two suite prepares failed at the RSD testmanagerd
  DTX handshake (idle device); `impresario apple restart --host
  192.168.93.19` exit 0 rebooted the TV. After a transient post-reboot
  InstallationProxy socket failure and DDI remount, the TV was on the tvOS
  "Who's watching?" profile chooser; the suite's 9/10 `FOCUS_UNREACHABLE`
  results were that system screen and cleared once the user selected a
  profile (screenshots kept under `report-20261229-082424-9240-profile-picker/`).
- **Full stub suite:** `IMPRESARIO_APPLE_PRODUCTS=tvos-3e3a9d1 impresario
  run --play ...\stub-tests --device appletv --app stub --plain` exit 0, run
  `20261229-085731-6f3b`, 10/10 acts, 111/111 steps, 0 failed (3m24s); report
  and 12 screenshots kept. An earlier full pass with `current` products (run
  `20261229-085202-1c89`) also passed 10/10 acts, 111/111 steps. This
  exercised signing/install of host/runner/nested/stub, DDI mount,
  direct-RSD XCUITest startup, gRPC agent session, input checks
  (D-pad/OK/long-press/text/scroller/selection/flags/keys), info/media checks
  and teardown.
- **Inspector device-first:** `IMPRESARIO_APPLE_PRODUCTS=tvos-3e3a9d1
  impresario inspector --device appletv --port 7338 --no-tui -q` attached
  `app: null`, platform `tvos`, 42 nodes rev 1, `settled: true`, `layer: "a"`
  (session `67c77636-f22a-46f4-bc7a-7409c90c5e6d`); `/api/snapshot` HTTP 200
  (30,458 bytes), key `right` input HTTP 200, `/api/screenshot` HTTP 200
  1920x1080 PNG (3,169,108 bytes), `/api/detach` HTTP 200; inspector stopped,
  port 7338 closed, no `impresario*` processes remained. The same flow with
  `current` products (port 7337) passed 42 nodes rev 1, key input HTTP 200,
  1920x1080 PNG (3,139,370 bytes), detach 200; `testid=ic_logo` verify
  returned count 0 on PineBoard (recorded in `15-locator-ic_logo.txt`).
- **Not verified:** `apple signing provision --new-identity` (fresh RSA
  keygen/CSR/PKCS#12) was not run to avoid creating/revoking a developer
  certificate; fresh lockdown pairing / `idevice::ca` certificate generation
  was not run (existing pairing/tunnel reused; pair-verify/RSD/DDI/install/
  XCUITest were exercised); `apple-codesign` remote-signing OAEP/SPAKE2 paths
  are not used by device flows; iOS/iPhone was not contacted per instruction
  (`ios-523d45d` profiles expire `2026-12-31T12:05Z`); no authenticated app
  login or DRM/FairPlay check was attempted.

## SEC-R4/SEC-R5 LG webOS device verification (2026-12-29)

No local build. Same Windows artifact from manual CI run `52466999972` at
`3e3a9d1` (attempt 2 passed all jobs/`all checks`). Evidence:
`target/device-setup/sec-r4-r5-20261229/evidence/webos/` (ignored,
`SUMMARY.md`).

Device `lg-webos` (`192.168.93.35`, LG webOS TV with an OpenSSH 6.1 server
offering only NISTP ECDH KEX):

- **Transport/credential store:** `device passphrase lg-webos --status` exit 0
  (`saved`; value never displayed); stored encrypted key
  `~/.impresario/keys/webos/192.168.93.35.pem` reused; `device check lg-webos
  --plain` exit 0 (`SSH prisoner@192.168.93.35:9922`, host key TOFU pinned,
  `2 app(s) installed`, expected `deviceInfo` luna `Denied` warning). Exercised
  `russh` 0.67.1 NISTP handshake and `rsa` 0.10.0 SSH auth with the legacy
  encrypted PEM key.
- **App lifecycle:** `app check stub` before/after exit 0; `app install stub
  --device lg-webos --plain` exit 0 (`installed com.impresario.stub on
  lg-webos (webOS)`), exercising deterministic IPK packaging, SFTP upload and
  luna `dev/install`.
- **Inspector/runtime:** `impresario inspector --device lg-webos --app stub
  --port 7339 --no-tui -q` attached `stub` 28 nodes rev 1, settled, layer `a`,
  session `session-1`; `/api/snapshot` HTTP 200 (27,016 bytes);
  `role=heading[name="Impresario remote stub"]` count 1, unique/visible/stable
  `e5`; key `right` input HTTP 200 rev 2; `/api/screenshot` HTTP 200,
  1920x1080 PNG, 115,569 bytes; `/api/detach` HTTP 200; inspector stopped,
  port 7339 closed, no `impresario*` processes.
- **Not verified:** `rpassword` 8.0.0 hidden interactive prompt (passphrase
  already saved; no TTY prompt run); fresh `/webos_rsa` key fetch (stored key
  reused); no authenticated app login/DRM.

## SEC-R4/SEC-R5 Android TV device verification (2026-12-29)

No local build. Same Windows artifact from manual CI run `52466999972` at
`3e3a9d1`, plus the same-run `impresario-android-agent` artifact downloaded to
`target/device-setup/android-52466999972`; APK SHA256s and logs in
`target/device-setup/sec-r4-r5-20261229/evidence/android/` (ignored,
`SUMMARY.md`). Workspace temp `stub` gained `android`/`androidtv` id
`com.impresario.stub`; Android phone `192.168.93.76` did not ping.

Device `androidtv` (`192.168.93.22:5555`, `G03_4K_GB` / TCL Smart TV Pro,
Android 11, 1920x1080 @2x):

- **Native ADB/install/handshake:** `device check androidtv --refresh --plain`
  exit 0 (refresh reported the three agent packages absent, then probe passed
  as `UiAutomator2` via native ADB over TCP, no `adb` binary); the next
  `device check` installed the three same-run APKs through `prepare` and
  passed; `app check stub --device androidtv --plain` exit 0. Exercised the
  patched `libadb` 0.6.0 transport (`rsa` 0.10.0 / `curve25519-dalek` 5.1.1)
  and the protobuf 4.37.1 agent artifact.
- **Inspector/runtime:** `impresario inspector --device androidtv --app stub
  --port 7340 --no-tui -q` (CLI APK env vars set) attached 18 nodes rev 1,
  settled, layer `a`, `bridge_endpoint 127.0.0.1:55323`; `/api/snapshot` HTTP
  200 (14,876 bytes); `testid=stub_title` count 1, unique/visible/stable `e9`;
  key `right` input HTTP 200; `/api/screenshot` HTTP 200, 1920x1080 PNG, 55,534
  bytes; `/api/detach` HTTP 200; inspector stopped, port 7340 closed, no
  `impresario*` processes.
- **Full stub suite:** with the default `scroll_max_attempts: 10`, run
  `20261229-090606-0655` failed only `Scroll` (`scrollto => Row29`,
  `ELEMENT_NOT_FOUND` after 10 steps; rows 3-9 visible, matching I-70's TV
  budget); with the documented workspace `scroll_max_attempts: 30`, run
  `20261229-090758-2198` passed 10/10 acts, 111/111 steps, 0 failed (1m20s),
  with report and 12 screenshots kept.
- **Not verified:** Android phone/Android 13 specifics (offline); USB/nusb ADB
  transport (TV used native ADB over TCP); authenticated app login/DRM or the
  `impresario-android-hook` AAR runtime.

## SEC-R4/SEC-R5 crypto migration (2026-12-28, PR #162, I-262)

No local build is used as device acceptance; CI is the authoritative Rust gate.
Branch `fix/sec-r4-r5` merges `origin/master` at `462d593` and closes SEC-R4
and SEC-R5 (decision I-262):

- **Workspace:** `rsa = "=0.10.0"` (`pkcs1v15`), `sha1 = "=0.11.0"`,
  `getrandom = "=0.4.4"` (`sys_rng`); the `rsa-russh`/`pkcs1-russh` aliases are
  removed because `russh`/`ssh-key` share `rsa` 0.10; `libadb` 0.6.0 is
  patched via `[patch.crates-io]` to the new `vendor/libadb` (MIT) because
  published `libadb` 0.6.x through 0.10.0 require `rsa` 0.9 and
  `curve25519-dalek` 4. Tizen signing/SDB auth, Apple provisioning/signing
  tests and the webOS PEM fallback are ported to the rsa 0.10 API and unified
  `signature` 3 / `pkcs8` 0.11 / `digest` 0.11 types; Tizen ECDSA output stays
  raw `r||s` and the SDB/ADB public-key blob layout is unchanged.
- **Vendored crates:** `vendor/apple-codesign` moves to `rsa` 0.10.0,
  `spake2` 0.5.0-pre.0 and `getrandom` 0.4.4 while keeping its
  `x509-certificate` 0.24 types and converting at the RSA boundary (PKCS#1
  parse, explicit-hash OAEP, `to_pkcs8_der_vec`). `vendor/idevice` moves to
  `rsa` 0.10.0, `ed25519-dalek` 3 and `x25519-dalek` 3 (curve25519-dalek
  5.1.1) and assembles the same root/device CA certificate TBS directly because
  rsa 0.10 emits spki 0.8 while `x509-cert` 0.2.5 uses spki 0.7.
  `vendor/libadb` moves pairing to curve25519-dalek 5.1.1, hkdf 0.13.0, sha1
  0.11.0 and chacha20 0.10.2 (replacing rand_chacha 0.3); keys, SPAKE2 (pinned
  vectors), TLS identities, mincrypt key blob and tests are ported, and the
  *ring* rustls provider stays. Patch details are in each crate's `PATCHES.md`.
- **Advisory baseline:** `Cargo.lock` contains `rsa` 0.10.0 and
  `curve25519-dalek` 5.1.1 only (no `rsa` 0.9.10 / `curve25519-dalek` 4.1.3);
  `ed25519-dalek` 3.0.0 and `x25519-dalek` 3.0.0 are new. `.cargo/audit.toml`
  has `ignore = []` (2-entry baseline closed), and `.github/dependabot.yml`
  drops the `rsa` ignore.
- **Local hints only:** `cargo fmt --all -- --check` clean;
  `cargo check --workspace --all-targets --locked --jobs 1` exit 0 after
  merging `origin/master`; `cargo clippy --workspace --all-targets --locked
  --jobs 1 -- -D warnings` exit 0 after merging `origin/master`;
  `cargo test -p impresario-clients --lib --locked --jobs 1` 85 passed and
  `cargo test -p impresario-apple-device --lib --locked --jobs 1` 38 passed
  earlier on the branch; `cargo metadata --locked` exit 0.
- **CI evidence:** at code head `9f8c98a`, PR #162 CI run `52357111615` passed
  all jobs and `all checks` (rustfmt, clippy, cargo test, platform checks on
  windows-latest and macos-15, editor, inspector UI, proto, android, apple,
  flutter; the manual Windows artifact job skipped as designed);
  Dependency audit run `52357111489` passed with the empty allowlist and
  Dependency review run `52357111388` passed. The docs-only commit recording
  this evidence re-runs CI before merge.
- **Not claimed:** no device validation was run on the migrated Tizen SDB,
  Apple signing/provisioning or ADB pairing paths; device network remained
  unavailable. CI unit/integration tests and the now-empty Rust advisory audit
  are the evidence gate. Follow-up (2026-12-29): Tizen, Apple tvOS, LG webOS
  and Android TV device validation passed on `samsung-tv`, `appletv`,
  `lg-webos` and `androidtv` with manual CI run `52466999972` (`3e3a9d1`,
  attempt 2 all jobs/`all checks` passed); see the four
  `## SEC-R4/SEC-R5 ... device verification (2026-12-29)` sections above.

## iOS inspector P0 fixes and partial validation (2026-12-28)

No local build. PR #158 (`fix/ios-inspector-p0-150-153-154`) at `d7747e7`
(rebased as `2358be8`/`081408e`; merged as `462d593`) implements:

- **#150 input:** iOS inspector taps and swipes use guarded coordinate helpers
  against captured frames (`XCUIShim.tapCoordinate`/`dragCoordinate`), never
  live `isHittable`/element taps; node lookup falls back from the current
  revision to the previous revision's latest handle; `type` with a direct
  field ref falls back to the field's live identity when iOS does not report
  `hasKeyboardFocus`, and no-ref `type` falls back to the last inspector
  editable or (new, pending device verification) the application proxy while
  a keyboard is visible for numeric PIN/OTP screens; clear uses a bounded
  multi-pass delete loop; the keyboard hide path is unchanged from I-251.
- **#153 clear/recovery:** `POST /api/input {"kind":"clear"}` is additive and
  maps to `InspectorInputKind::Type` with empty text (no protobuf enum break).
  Apple `XCUIDriver` clears the target field on empty Type (including
  `clearText` on iOS and `clearTVText` on tvOS); Android `UiAutomatorDriver`
  clears the node or focused field; the connector inspector helper is script
  v7 and exports `clearText` for empty Type. The master checks runner health,
  auto-detaches with a clear status error when the runner dies or an
  input/snapshot/screenshot times out, bounds detach shutdown/teardown to 2 s,
  and propagates the runner failure reason through
  `DeviceTransport::failure_reason`; the runner records the failure reason in
  `session.rs`.
- **#154 handshake recovery:** vendored `idevice` bounds the RSD testmanagerd
  handshake to 2 attempts x 15 s with reconnect/retry guidance in the final
  error.

CI: PR #158 CI run `52243563065` at `d7747e7` passed all jobs and `all
checks`; Apple Xcode `52243563066` passed; manual CI `52243604274`
(`build_windows_artifact=true`) built `impresario.exe` SHA256
`6B59297A2D37FD9EBD0B2988623929AF6E6EA9677828B15C7982B31CF3540ECC`
and connector
`DFE5034E6327DFF108A117336C4096B28F5EBF19880D6F8FDAFFD9C332D13342`.
PR #158's dependency audit initially failed only on the new
`RUSTSEC-2026-0724` (zbus 5.19.0/6.6.0). PR #159 (`7a8253a`) updated the
lockfile to zbus 5.19.1 and 6.9.0 and merged as `045c349`; PR #158 was then
rebased on master with the numpad fallback and merged as `462d593`, with CI
run `52349699005` (all jobs/`all checks`) and Apple Xcode `52349699027`
(Swift wire and unsigned tvOS/iOS build) green. Issues #150/#153/#154 were
closed by the merge; the remaining device checks below stay unverified.

Partial device validation used the CI Windows artifact, signing `ios-523d45d`
and Apple Xcode `52243563066` products imported as `ios-p0-20261228` on the
iPhone13,2 (iOS 27.3.1 `24C101`, UDID `00008101-0016506A0CD0001E` at
`192.168.93.21`), production `stc tv` (`net.gadm.tv`, not `STC TV BETA`, no
stub). `device check iphone` passed. After uninstalling the old-team host app
and installing the new-team app, the user trusted Apple Development
`devkilany@gmail.com (862DVHG94S)`; the inspector attached on the first
post-trust attempt (session `8294c80c-d84c-4eb8-9e6e-c5060d54b030`, 40 nodes
rev 3, layer `a`). Verified through the inspector HTTP API only (credentials
supplied at runtime and redacted from all files):

- Production login: `Landline/Baity 5G` tab tap 200; login `text_box` `e31`
  tap 200 (1.66 s, keyboard visible, node `focused=false`); direct-ref `type`
  with the landline 200 (2.16 s, field `value` matched); new `clear` 200
  (3.59 s, field emptied); keyboard Delete key tap 200 (1.66 s, no 503);
  no-ref `type` 200 (1.81 s, matched); Login tap 200 -> numeric PIN screen;
  four numeric keyboard key taps returned 200 (1.39-1.65 s) and advanced to
  `Who's watching?` (47 nodes rev 25). Note: one mistaken selector tapped the
  PIN text cell instead of a keyboard key and returned 200 without entering a
  digit; keyboard key taps were reliable.
- Profile picker / Home: default profile-cell tap 200 (4.77 s; no hittability
  abort or runner death), promo Close 200 -> production Home (213 nodes rev
  30). `testid=jawwy.homeheader.logo` resolved/verified unique/visible/stable
  `e19`; `/api/screenshot` returned HTTP 200 `image/png` 2,203,200 bytes.
- Search: tab tap 200 (3.33 s), field tap 200, no-ref `type test` 200 (2.08 s)
  returned real production results (135 nodes rev 34), `clear` 200 (4.14 s),
  direct-ref `type test` 200 (3.13 s), `{"kind":"keyboard"}` hide 200 (9.80 s,
  keyboard hidden at rev 40).
- After device network loss, `/api/status` returned `attached=false`,
  `nodes=0`, `app=null` and `error="the device runner stopped: XCUITest run:
  test runner disconnected before the test plan completed; the inspector
  detached to recover. Re-attach to retry"` (saved status JSON). Local
  inspector stopped and port 7311 closed.

**Not verified / open:** the full non-DRM production flow (Live TV EPG/player
overlay, content detail, Downloads, More/My Account/Settings, notifications
designed 503, app switch/background/activate/terminate, device-first attach,
clean detach and final `device check`), input-timeout auto-detach and
post-timeout reattach (#153), fresh reattach after handshake timeouts (#154),
and numeric-keyboard `type` via the app-target fallback are blocked on device
network restoration. Issues #150/#153/#154 were closed by the PR #158 merge,
but these device checks remain unverified. Evidence:
`target/device-setup/ios-p0-20261228/evidence/` (ignored, `SUMMARY.md`,
`home.png`, `status-after-network-loss.json`, logs).

## LG webOS real second-app and Tizen signing/cross-app validation (2026-12-27)

No local build; the installed 1.0.0 binaries from the `master-20261225` line
(`impresario.exe` SHA256
`1786FBC80A1E45D972F5F5E6D2653A16FCF2287B2F93608CCDF45A236E33D561`,
`impresario-connector.exe` SHA256
`AF2A43947AC8FD9BE94AA0AFFED87CAEEC822F1D759132F9503F1F3E0D67C6BE`) were
used. `device check` passed for `appletv` (AppleTV6,2, tvOS 26.6.1 `23L781`;
`default` tvOS profiles renewed through `2027-01-03T09:05:40Z`-`:42Z`, identity
`14737F87C0645B68831D9AA806AAAADF` reused), `samsung-tv` (Tizen 9.0, DUID
`P7CIFS3MU3C26`; initially the expected `IMP-SIGN-002` warning, then passed
again after profile `samsung` was created and covered the DUID) and `lg-webos`
(expected `/deviceInfo` denial warning); iPhone `192.168.93.21` did not ping.

LG webOS `lg-webos` (`192.168.93.35`): the built-in `browser` path again
returned 0 CDP page targets (`/json/list` `[]`, `Target.createTarget` `Not
supported`, URL launch still empty), and `dev/listApps` exposed exactly two
inspectable developer apps: `com.impresario.stub` and `com.intigral.webtv`
("stc tv"). Using the real installed developer app `com.intigral.webtv`
(`stc-tv` with a temp `webos.id`), inspector `--device lg-webos --app stub`
(port 7334) attached `stub` (28 nodes rev 1, settled, layer `a`, 114,827-byte
PNG). `/api/app stc-tv` returned the designed 409 `APP_SWITCH_REQUIRES_ATTACH`;
`/api/attach {"device":"lg-webos","app":"stc-tv"}` returned 200, settling to 64
nodes rev 14 (`degraded: []`, settled, layer `a`) with the real CDP page target
`STC stg` at
`file:///media/developer/apps/usr/palm/applications/com.intigral.webtv/www/index.html#/intro-page`
and a 1920x1080 PNG of the real STC TV login screen (1,731,099 bytes).
`role=button[name="Explore"]` resolved/verified count 1, unique, visible,
stable at `e31` rev 14. A live Playwright browser-shell check against the real
inspector passed 11/11 checks (boot 22 visible tree rows/"64 nodes", tab
switching, Session attached `lg-webos`/`stc-tv` session-1, node selection 4
suggestions, locator resolve/verify `e31`, clear matches, filter "Explore" ->
9 shown of 64, `Shift+Esc` back to 22 rows, palette theme light -> dark,
shortcuts `?` `aria-modal` + Escape, zero dialogs/page errors/unexpected
console errors with 1 expected 422 auto-resolve of `css=body:nth-of-type(1)`).
`/api/attach {"device":"lg-webos","app":"stub"}` returned 200 (28 nodes
rev 15), `role=heading[name="Impresario remote stub"]` verified `e5` with a
114,827-byte PNG, and `/api/detach` returned 200 (`attached: false`,
`nodes: 0`). The LG webOS real second-app content-switch gap in `INS-R15` is
closed on `com.intigral.webtv`; built-in `com.webos.app.browser` remains
non-debuggable (0 page targets) and is not claimed.

Tizen `samsung-tv` (`192.168.93.17`): the earlier retry reproduced `youtube`
at 503 `device closed 'shell:0 debug 9Ur5IzDKqV.TizenYouTube' before OKAY`,
and direct SDB probes showed only STC TV `aMu5lvXNXE.JawwyTV` was
user-installed/debug-launchable among 22 apps while preinstalled YouTube
`9Ur5IzDKqV.TizenYouTube`, Browser `org.tizen.browser`, Netflix
`org.tizen.netflix-app` and their numeric ids rejected `0 debug`. The guided
`sign tizen profile create --name samsung --duid P7CIFS3MU3C26 --refresh
--timeout 900` flow then completed the normal Samsung browser login (the user
completed login + 2FA; the callback omitted the email address so `--email` was
supplied) and created profile `samsung`: 1 DUID (`P7CIFS3MU3C26`), author
valid until `2027-12-27T11:15:26Z`, distributor valid until
`2027-12-27T11:15:27Z`; no password is stored by the command beyond the
OS-keychain profile import. `device check samsung-tv` then passed (exit 0,
profile covers DUID `P7CIFS3MU3C26`), `app install stub --device samsung-tv`
re-signed and installed `impresario.stub` (exit 0), and `app check stub
--device samsung-tv` passed (exit 0: `impresario.stub installed`, profile
`samsung` covers the DUID and is unexpired). Inspector `--device samsung-tv
--app stc-tv --port 7335` attached `stc-tv` at 66 nodes rev 5 (STC TV login
screen; `/api/screenshot` `NO_SCREENSHOT`) and `/api/attach stub` returned 200
at 28 nodes rev 7 (1920x1080 PNG 116,162 bytes). `/api/attach stc-tv` from
`stub` recovered from two transient 503 SDB auth `os error 10054` failures and
returned 200, settling at 99 nodes rev 16 real STC TV Home (`PG Entertainment
My profile R18`, `degraded: []`); `role=heading[name="My profile"]` resolved
count 1 unique `e96` rev 17, then subsequent verify returned count 0 at rev 18
and `/api/screenshot` returned HTTP 404 `NO_SCREENSHOT` after Tizen CDP
degraded (rev 21 snapshot: CDP connection closed, invalid UTF-8). Re-attaching
`stub` returned 200 at 28 nodes rev 22; `role=heading[name="Impresario remote
stub"]` verified unique/visible/stable `e5`, `/api/screenshot` returned a
1920x1080 PNG (116,162 bytes), and `/api/detach` returned 200 (`attached:
false`, `nodes: 0`). This closes the Tizen real cross-app gap in `INS-R15`;
preinstalled YouTube/Browser/Netflix still reject `0 debug` and are not
claimed, Tizen uninstall is not claimed, and no authenticated STC TV login,
iPhone validation or local build is claimed. Cleanup: inspector stopped, port
7335 closed, no `impresario`/`impresario-connector` processes. Evidence:
`target/device-setup/live-20261227/evidence/` (ignored, `SUMMARY.md`,
`webos/`, `webos-stc/`, `tizen/`, `tizen-signing/`).

## Build warning cleanup and installer doc staging (2026-12-25, I-259/I-260)

Every Cargo/Kotlin/Swift/Xcode warning surfaced in release run `51806997205`
and master CI run `51805133624` is cleaned up at the source in PR #144
(`fix/build-warnings`, merged as `37fb439` on 2026-12-25 and included in
release `master-20261225`): Cargo manifests drop unused `bytes`/`prost-build`
workspace dependencies and `impresario-core`'s unused `regex` dependency, every
workspace crate inherits `workspace.package.authors`, and `Cargo.lock` drops
the stale `regex` edge. Vendored `idevice` migrates its rustls builders to the
explicit process-default provider (`builder_with_provider`; same *ring*
provider, I-246) and vendored `apple-codesign` replaces `core::u32::MAX`,
removes the unused private `ServerPayload`, and makes elided lifetimes
explicit. Android fixes the Kotlin compiler warnings in `agent-core` and
`driver-uiautomator` (nullable protobuf `bodyCase`, ignored `runCatching`
result, impossible non-null Elvis, deprecated `AccessibilityNodeInfo.isChecked`
replaced by API-36 `getChecked()` with a guarded legacy fallback, and
`uiautomator` exposed as `api` so consumers see `UiDevice` in the public default
argument). Apple fixes the Xcode/Swift warnings: `XCUIDriver.swift` drops the
redundant `try` on non-throwing `onMain` calls, `StubComponents.swift`
replaces the deprecated `UIButton.titleRect(forContentRect:)` override with a
`layoutSubviews()` title inset, and `agents/apple/project.yml` declares all four
`UISupportedInterfaceOrientations` on the iOS agent/stub targets. CI moves to
Node-24 actions (`checkout@v7`, `setup-node@v7`, `setup-java@v6`,
`download-artifact@v8`), installs `buf` 1.47.2 with a pinned SHA-256 and Swift
6.2.1 with the swift.org key/signature check directly instead of the Node-20
`buf-setup-action`/`setup-swift` actions, and removes the stale setup-swift
Dependabot ignore (SEC-R3 closed). `editors/vscode/package.json` declares the
two reviewed install scripts (`@vscode/vsce-sign@2.1.1`, `esbuild@0.28.2`) in
npm 11 `allowScripts`. Upstream tooling warnings that cannot be fixed here
(`sdkmanager` deprecation from `android-actions/setup-android@v4.0.4`, Node
`DEP0040`/`DEP0169` inside VS Code or its host, Xcode
`appintentsmetadataprocessor` metadata-skip notes for targets without
AppIntents, and Node `DEP0005` `Buffer()` inside `actions/download-artifact`'s
runtime) are not suppressed and are recorded in I-259.

PR #144 also fixed installer payload docs staging discovered while validating
the `d9d7bc9` bundle: `README.md`/`INSTALL.txt` are now staged in
`Stage the home-layout payload` before building the `.exe`/`.pkg`/`.deb` on
all three OSes, `packaging/macos/build-pkg.sh` and
`packaging/linux/build-deb.sh` reject a payload missing either file, and
`tests/ci_workflow.rs` pins the staging-before-packaging order and script
checks. PR #144 added the temporary `.github/workflows/publish-release.yml`
manual publisher used for the release (removed in this docs follow-up; I-260).
PR #144 CI run `51820023993` at `f3ff069` passed all jobs and `all checks`,
Dependency review `51820023976` and Dependency audit `51820024030` passed, and
Apple Xcode run `51820023984` passed Swift wire generation (3m44s) and the
macOS unsigned tvOS/iOS build (8m29s) with only the upstream DEP0005 runtime
warning remaining. Master CI run `51821821279` at `37fb439` passed all jobs
and `all checks` on attempt 3 (the `macos-15` platform check was canceled on
attempts 1 and 2); master CodeQL run `51821821244` passed all three languages
and master Apple Xcode run `51821821236` passed both jobs. Local hints
(Windows, not acceptance):
`cargo fmt --all -- --check`, `cargo metadata --locked --no-deps`, `cargo check
--offline --jobs 1 -p apple-codesign -p idevice` (no warnings), `node` JSON
parse of `editors/vscode/package.json`, PyYAML parse/order check of
`release.yml`/`publish-release.yml`, `bash -n` on the packaging scripts and `git
diff --check` passed; no local JDK or Xcode was available, so CI is the gate.

## TUI removal, persistent web console service, native installers and PR CI gate (2026-12-25, I-255/I-256/I-257)

The terminal UI was removed completely: `crates/impresario-master/src/tui/`
(`app.rs`, `render.rs`, `mod.rs`, `snapshots.rs` and the 11 snapshots),
`tests/tui_pty.rs`, the TUI-only helpers in `jobs_cmd.rs`/`definitions.rs`, and
the `ratatui`, `crossterm` and dev-only `portable-pty` dependencies. A bare
`impresario` now always prints the script-safe plain dashboard (never reads
stdin, exits 0) and points to `impresario web`; `--no-tui` and `--plain` stay
accepted global compatibility flags, and the old `ui.theme`/`ui.history_size`
settings remain accepted. Existing CLI commands, flags, JSON shapes, HTTP
endpoints and the curated action allowlist were not removed or changed.

Interactive parity moved into the embedded web console: `#/workspaces` lists
active/remembered workspaces, switches/reuses existing `workspace_use`/
`workspace_add`/`workspace_remove` actions and creates a skeleton through
`workspace_new`; `#/doctor` renders the existing `/api/doctor` JSON report
(platform status/rung/found/needed/fixes, tools and config/device errors);
`#/start` offers the skeleton form when the active workspace has no config or
DSL files; run/job artifacts add an "Open in new tab" Blob URL action. The
embedded console remains embedded/CSP-safe and every mutation still spawns
the CLI child.

Added `impresario web-service start|stop|restart|status [--json]|logs
[--lines N]|open|autostart enable|disable|status`. `start` runs the existing
`impresario web` server in a detached child (`CREATE_NO_WINDOW` with an
explicit Win32 handle-inheritance list on Windows so a piped caller's
stdout/stderr is not kept open by the detached server, `setsid` on Unix),
prefers port **55555** and falls back through
`55555..=55575` when the default port is busy, records
`$IMPRESARIO_HOME/service/web.json` only after `/api/meta` answers as
`impresario`, writes child output to `service/web.log`, is idempotent when the
recorded process is healthy and clears stale state. An explicit busy
non-default port fails with exit 3 and `--port 0` asks the OS for a free port.
`open` opens the recorded URL or starts the service when it is not running, so
desktop launchers work. Logon autostart is never installed implicitly:
`web-service autostart enable` (or `install --autostart` / the installer's
unchecked task) writes a per-user hook (Windows Startup `.cmd`, macOS
LaunchAgent `com.impresario.web.plist`, Linux `systemd --user` unit with
`default.target.wants` symlink or XDG `.desktop` fallback) separate from the
resident runner hooks; `disable` removes them.

Added `impresario install [--from DIR] [--port 55555] [--autostart]
[--no-start] [--no-launchers] [--json]`: copies a home-layout payload (`bin`,
`agents`, `fixtures`, `sdk`, `hooks`, `apple/products/*`) under
`$IMPRESARIO_HOME`, ensures the running binary is in `bin/` (same-path safe),
seeds `stub-tests` without overwriting user files, updates the user PATH,
reports missing components honestly (including unusable Apple product sets),
starts the service unless `--no-start`, creates launchers unless
`--no-launchers` and installs autostart only with `--autostart`; a failed
service start exits 3. Installed-home runtime fallbacks resolve the connector
from `$IMPRESARIO_HOME/bin`, Android APKs from `$IMPRESARIO_HOME/agents/android`
after the workspace checkout, and Apple product sets from `current` then
`tvos`/`ios` (explicit `IMPRESARIO_APPLE_PRODUCTS` stays strict).

Release packaging: `.github/workflows/release.yml` builds the Windows, macOS
and Linux host binaries itself from the release commit (`windows` job on
`windows-latest`, `macos` on `macos-15`, `linux` on `ubuntu-24.04`). The host
build jobs upload raw host binaries only (`impresario-windows-x64`,
`impresario-macos-universal-bin`, `impresario-linux-x64-bin`). The `android`
packaging job downloads the same-SHA CI APKs/hook AAR and uploads completed
`impresario-android-agent-zip` and `impresario-android-hook-zip` artifacts;
the reusable Apple Xcode call (`apple`) builds the same-run unsigned Apple
products. The `windows-installer`, `macos-installer` and `linux-installer` jobs
declare `needs` on their host build, `apple` and `android` (PR #143) and stage
their complete home-layout payload from those completed artifacts plus TV stubs
from the checkout, so agents are never built concurrently with the installers.
Each installer job then builds **both** its native installer and its full-payload
generic archive (`impresario-windows-x64.zip`, `impresario-macos-universal.zip`,
`impresario-linux-x64.zip`; I-258). The generic archives carry the OS CLI +
connector, all Android/Apple agents, TV stubs, fixtures and SDKs; Windows adds
`install.cmd` (`packaging/windows/install-from-archive.cmd`) and macOS/Linux add
`install.sh` (`packaging/unix/install-from-archive.sh`), each running
`impresario install --from <archive-root>` so the non-root flow copies the
complete payload into `$IMPRESARIO_HOME`. `packaging/windows/impresario.iss`
(Inno Setup 6) and the `windows-installer` job stage the payload from the
completed Windows build, Android agent/hook zips and Apple products, import
Apple products through `impresario apple products import` (`tvos`/`ios`),
package the TV stubs with `fixtures/tv-stub/build.ps1`, and
build/checksum/upload `impresario-setup-windows-x64.exe`. The installer
extracts to `%USERPROFILE%\.impresario`, runs `impresario install --port 55555
--no-launchers [--autostart]`, creates Start Menu and optional desktop
shortcuts that invoke `web-service open`, leaves the autostart task unchecked
by default, and uninstalls by stopping the service and removing the
web-service autostart hook.

PR CI gate (I-257): `ci.yml` no longer runs the `windows (release build)`
artifact job on pull requests/pushes. The gate instead has a `platform-check`
matrix (`windows-latest` and `macos-15`) running `cargo check --locked -p
impresario-master -p impresario-connector` to type-check platform-specific
`cfg(windows)`/`cfg(target_os = "macos")` Rust code without release artifacts.
The Windows release build is now the opt-in `windows-artifact` job, triggered
only by `workflow_dispatch` with the new `build_windows_artifact=true` input
(default false) for temporary debugging/device-validation artifacts named
`impresario-windows-x64`; `gate` does not depend on it. `tests/ci_workflow.rs`
pins the matrix, the manual dispatch condition, gate exclusion and the release
workflow's same-run Windows artifact download. Commit `9d49cf2` passed PR CI
run `51791867325` (all jobs and `all checks`, including `platform check
(windows-latest)` 2m50s and `platform check (macos-15)` 2m59s; `windows
(release artifact, manual dispatch)` skipped as intended), while `clippy` ran
in 42s versus the previous 10m22s Windows release artifact build on PRs.
`ci_workflow.rs` also passed locally (2 tests).

Native macOS/Linux packaging (I-256): `release.yml` adds `macos-installer`
(`macos-15`) and `linux-installer` (`ubuntu-24.04`). Both declare `needs` on
the macOS/Linux host build, the `apple` job and the `android` packaging job
(PR #143), download the completed host binaries, Android agent/hook zips and
Apple products, and stage the home-layout payload with
`packaging/unix/stage-payload.sh` (Apple products imported through `impresario
apple products import`; webOS/Tizen TV stubs built with `impresario package`). `packaging/macos/build-pkg.sh` builds the unsigned
universal `impresario-setup-macos-universal.pkg` with `pkgbuild` (payload under
`/usr/local/lib/impresario/payload`, `/usr/local/bin` wrappers, and
`/Applications/Impresario Console.app`); `packaging/linux/build-deb.sh` builds
the unsigned amd64 `impresario-setup-linux-x64.deb` with `dpkg-deb` (payload
under `/usr/lib/impresario/payload`, `/usr/bin/impresario`,
`impresario-connector`, `impresario-console`, and
`/usr/share/applications/impresario-console.desktop`). Each packaged console
launcher runs `impresario install --from <system payload> --no-launchers
--no-start` on first launch or version change, records
`$IMPRESARIO_HOME/.package-version`, then runs `web-service restart --open`;
later launches call `web-service open`. Logon autostart stays explicit-only via
`web-service autostart enable`. Each installer job also builds the generic
full-payload zip from the same staged payload (`install.sh` on macOS/Linux,
`install.cmd` on Windows, running `impresario install --from <archive-root>`).
The `.exe`, `.pkg`, `.deb` and all three full-payload zips are included in the
release bundle and `SHA256SUMS.txt`. The packages are unsigned/not notarized;
Windows taskbar pinning, macOS Gatekeeper/Launchpad and Linux desktop-menu
behavior are left to the OS UI/desktop.

Manual release workflow evidence (2026-12-25): run `51793681279` at `9d49cf2`
completed green after the user reran the cancelled Apple job; all jobs passed
including `Windows installer (Inno Setup)` 1m43s, `Linux installer (unsigned
deb)` 1m09s, `macOS installer (unsigned pkg)` 1m15s and `Bundle release
assets`. Downloaded artifacts under `target/release-validation/51793681279/`:
`windows/impresario-setup-windows-x64.exe` 74,419,248 bytes,
`linux/impresario-setup-linux-x64.deb` 82,457,248 bytes,
`macos/impresario-setup-macos-universal.pkg` 135,415,563 bytes. `dpkg-deb -c`
and extraction/listing of the macOS pkg `Payload` (Windows bsdtar) showed each
native installer carries `payload/bin/impresario` and
`payload/bin/impresario-connector`, all three Android APKs and
`impresario-hook-debug.aar`, tvOS/iOS `host.app`/`runner.app`/`stub.app`
products, `stub.ipk`/`stub.wgt`, `sdk/web/impresario-hook.js`,
`sdk/apple/ImpresarioHook.swift` and `fixtures/web`; the Windows staging step
required all those files before Inno Setup compiled successfully. The audit
found that run's generic zips still carried only host CLI/connector, so I-258
moved full-payload archive creation into the installer jobs; the follow-up
release run verifies the new archives.

Local hints (not acceptance; CI is the authoritative gate): earlier Windows
runs of `cargo fmt --all -- --check`, `node --check
crates/impresario-master/src/web/assets/app.js`, `git diff --check`,
`--test web_service_cli` (3 passed), `--test web_cli` (3 passed), `--test
config_doc` (1 passed), `--lib web_service::tests` (8 passed), the clients
Apple-product fallback test and scoped clippy passed. PR #142's first Linux
clippy run failed only on a new Rust 1.101 `clippy::unnecessary_lazy_evaluations`
lint in `crates/impresario-master/src/inspector/api.rs` (`map_or_else(||
pb::Direction::Unspecified, direction_to_proto)`), changed to `map_or` with no
behavior change. Commit `6be357e` then passed PR CI run `51790465502` (all jobs:
`rustfmt`, `clippy`, `cargo test` 4m34s, `windows (release build)` 10m22s,
`android`, `apple`, `editor`, `flutter`, `inspector UI`, `proto`, `workflows`,
`all checks`, Dependency review, Rust advisories); the 10m22s Windows artifact
build on every PR motivated the I-257 gate change. The macOS/Linux packaging
scripts pass `bash -n` locally and `tests/ci_workflow.rs` (2 passed) pins the
new jobs/artifacts plus the archive `install.sh`/`install.cmd` `--from`
flow.

PR #142 merged into `master` as `af09d93` on 2026-12-25 after PR CI run
`51798079195` at head `7475e7f` passed all jobs and `all checks`; master CI
`51798773710` at `af09d93` and post-merge CodeQL `51798773743` passed.
`crates/impresario-master/tests/web_cli.rs` no longer includes HTTP response
bodies or malformed-response status/error text in `HttpResponse::json` or
malformed-response panic messages (the web wizard tests assert account
responses contain no tokens), fixing CodeQL alert #42
(`rust/cleartext-logging`); local `--test web_cli` passed 3/3. The same
post-merge CodeQL analysis opened alerts #43 (`rust/cleartext-logging` in
`tests/web_cli.rs`) and #44-#46 (`rust/log-injection` in
`tests/web_service_cli.rs`) on response/assertion diagnostics. PR #143
(`fix/release-agent-deps-codeql`, commit `3356119`, merged as `d9d7bc9` on
2026-12-25) replaced those panic/assertion messages with constants, added the
installer `needs`/artifact dependency flow above, and updated
`tests/ci_workflow.rs` pins and I-258. PR #143 local hints passed
`cargo fmt --all -- --check`, `git diff --check`, `--test ci_workflow` (2/2),
`--test web_cli` (3/3) and `--test web_service_cli` (3/3); PR CI run
`51801598258` passed all checks after macOS runner-capacity retries, and
upstream CI `51791867325` at `9d49cf2` had already cleared the earlier gate
run. Master CI run `51805133624` at `d9d7bc9` passed all jobs and `all checks`
on attempt 9 (earlier attempts were queued/cancelled for macOS arm64 runner
capacity; the final `platform check (macos-15)` passed in 1m21s). Master CodeQL
run `51805133581` at `d9d7bc9` passed actions, rust and javascript-typescript;
alerts #42-#46 are all `fixed` with zero open CodeQL alerts. No clean-VM installer
execution, Gatekeeper/desktop-menu acceptance, taskbar pinning or
logon-autostart live validation was performed, so `T2-R4` remains deferred.

## Release `master-20261225` (2026-12-25)

An initial release run `51806997205` at `d9d7bc9` (attempt 4, all 13 jobs
green) was downloaded to `target/release-validation/51806997205-release.zip`
(733,399,871 bytes), extracted to `target/release-validation/51806997205/`, and
validated with `validate_release.py` (not a repo script): all 13 checksums
matched, the three full-payload zips, Android APKs/AAR, 122-file Apple archive,
hook zips, VSIX 1.0.0 and binary formats were valid (extracted Windows
CLI/connector ran `1.0.0`), but the `.deb` and `.pkg` payloads omitted
`README.md`/`INSTALL.txt` because docs were staged after installer packaging
(the Windows `.exe` used the same staging order and was only checked as PE and
size). That unpublished draft was deleted rather than published with the gap;
the previous prerelease `master-20261221` was never touched. PR #144 fixed the
staging order and merged as `37fb439` (I-259/I-260).

Release run `51822994587` at `37fb439` passed all 13 jobs on attempt 2 and
uploaded `impresario-release`; it was downloaded to
`target/release-validation/51822994587-release.zip`
(733,090,926 bytes), extracted to
`target/release-validation/51822994587/` and validated with
`validate_release.py` (local helper, not a repo script; log
`release-validation-51822994587.log`): `ALL RELEASE VALIDATION CHECKS PASSED` —
14 files present, all 13 SHA-256 checksums matched, all three full-payload zips
contained the 20 required entries, host binaries were PE / ELF64 x86_64 /
arm64+x86_64 fat Mach-O, the Linux `.deb` (23 entries) and macOS `.pkg` (22
entries) payloads included the CLI, connector, all agents and
`README.md`/`INSTALL.txt`, the Windows `.exe` was checked as a PE file/size
only, and the Android APKs/AAR, 122-file Apple archive, hook archives and VSIX
1.0.0 were valid. The extracted Windows CLI/connector ran `--version`
(`impresario 1.0.0`, `impresario-connector 1.0.0`) as a local hint. Release
logs show only the recorded upstream warnings (Node `DEP0005` inside
`actions/download-artifact` and Xcode `appintentsmetadataprocessor`
metadata-skip notes); no project compiler warnings remain. No clean-VM
installer execution, Gatekeeper/desktop-menu/taskbar validation or new
physical-device acceptance is claimed (`T2-R4`).

The prerelease
[`master-20261225`](https://github.com/Mohamed-Kilany/impresario/releases/tag/master-20261225)
("Master build 2026-12-25 (37fb439)", tag target `37fb439`) was published from
that validated `impresario-release` bundle with the temporary manual
`workflow_dispatch` publisher (run `51826833034`, 2m30s): all 14 assets
uploaded, all 13 GitHub asset SHA-256 digests matched `SHA256SUMS.txt`, and
the release was published at `2026-12-25T18:11:22Z` (prerelease, 14 assets,
tag `master-20261225` pointing at `37fb439`). The temporary
`.github/workflows/publish-release.yml` helper exists only on the merge commit
and is removed by this docs PR. The previous prerelease
[`master-20261221`](https://github.com/Mohamed-Kilany/impresario/releases/tag/master-20261221)
("Master build 2026-12-21 (e2fdac6)") remains published and unmodified.

## Dependabot minor-patch PRs #145-#148 (2026-12-25)

After PR #144 merged as `37fb439`, Dependabot opened four grouped update PRs;
each was reviewed, rebased where needed, verified with green PR CI and the
required checks, and squash-merged one by one with its branch deleted:

- #145 (`typescript-eslint` 8.76.0 -> 8.77.0 in `editors/vscode`, only
  `package-lock.json` changed) was already based on `37fb439`; CI run
  `51821952137` and required checks were green, merged as `d7a9ac7`.
- #146 (`taiki-e/install-action` 2.91.3 -> 2.91.6 in
  `.github/workflows/dependency-audit.yml`) was rebased onto `d7a9ac7`; CI run
  `51823459682`, Dependency review `51823459839` and Dependency audit
  `51823459765` passed, merged as `228df9f`.
- #147 (Android `com.google.protobuf` `protoc`/`protobuf-java`/`protobuf-kotlin`
  4.37.0 -> 4.37.1 in the three Gradle build files) was rebased onto `228df9f`;
  CI run `51824180416` passed on attempt 2 (the first attempt's queued
  `macos-15` platform check was canceled), Dependency review `51824180511` and
  Dependency audit `51824180457` passed, merged as `2c7140d`.
- #148 (cargo minor-patch group: `tokio` 1.54.2 -> 1.55.0, `libc` 0.2.191 ->
  0.2.192, `zip` 9.10.0 -> 9.10.1, `notify-rust` 4.19.0 -> 4.19.1, `plist`
  1.10.5 -> 1.11.0, with transitive `cc` 1.16.0 / `shlex` 2.0.1 and related
  lockfile updates; direct pins in `Cargo.toml` updated for `libc`, `zip` and
  `notify-rust`) was rebased onto `2c7140d`; CI run `51825543886`, Dependency
  review `51825543945` and Dependency audit `51825543809` passed, merged as
  `2a6734b`.

## Live device revalidation and Apple profile renewal (2026-12-24)

The devices network returned with the iPhone (`192.168.93.21`) unavailable
(ping failed); Apple TV `.19`, Tizen `.17`, LG webOS `.35`, Android TV `.22`
and Android phone `.76` answered ping. Validation used only the downloaded
master CI `51412319009` Windows artifact at `af8f06f`
(`target/device-setup/windows-af8f06f`; `impresario.exe` SHA256
`3DF292F1BC3894873642AE322BCF14591541E8E17C3C4F580875BA029BFAAC39`,
`impresario-connector.exe` SHA256
`0462C15669CAC1281EE4A47CEB1A02D469280F339AB0EB19A1C8E5F7C54A9DC4`); no local
build. `account status --online` verified the session (exit 0, developer token
`2027-12-21T12:44:43.000Z`). `apple signing provision` reused both identities
and renewed the `default` tvOS profiles through `2026-12-31T12:04:50Z`-`:51Z`
and the `ios-523d45d` iOS profiles with stub through
`2026-12-31T12:05:44Z`-`:47Z`; because only `192.168.93.21.plist` existed, the
iPhone UDID pairing alias was created with `apple import-pair` from that file
before provisioning (exit 0, original kept). `device check` passed for
`appletv` (AppleTV6,2, tvOS 26.6.1 `23L781`, DDI mounted), `samsung-tv` (Tizen
9.0, DUID `P7CIFS3MU3C26`, 905 apps, expected `IMP-SIGN-002`) and `lg-webos`
(SSH `prisoner@192.168.93.35:9922`, 2 apps, expected denied `/deviceInfo`
warning). INS-R15 retries reproduced the remaining gaps: Tizen `stc-tv` attached
(15 nodes rev 3 / 7 nodes rev 1) but `POST /api/attach youtube` returned 503
`SDB authentication failed ... os error 10054`, recovery `stc-tv` 200 (7 nodes
rev 3) and detach 200; LG webOS `stub` attached (28 nodes rev 1), `/api/app
browser` returned 409, `/api/attach browser` 503 `handshake rejected: expected
exactly one page target, found 0: []`, recovery `stub` 200 (28 nodes rev 2)
and detach 200. No Tizen/webOS cross-app pass is claimed; evidence under
`target/device-setup/live-20261224/evidence/` (ignored, `SUMMARY.md`).

## Web console setup wizards (2026-12-24, PR #141, I-254)

The embedded web console (`crates/impresario-master/src/web/assets/`, embedded
via `include_str!`) gained three guided setup screens (`#/onboarding` Setup,
`#/apple`, `#/tizen`) and four additive read models (`/api/account`,
`/api/apple`, `/api/tizen`, `/api/onboarding`) that show status and terminal or
environment handoffs without accepting or returning secrets. Curated actions
added: `device_discover` (POST-only, optional timeout 1-60 s, parsed JSON under
`data.discovery`), `device_passphrase_clear`, `account_logout`,
`tizen_profile_add` (name and PKCS#12 paths only; passwords come from the
console process environment or the terminal keychain flow) and
`tizen_profile_remove`; `device_add`/`device_edit` accept an optional ADB
`port` only for `android`/`androidtv`, and the device read models add `port`.
No new `prompt()`/`confirm()` was added; add/edit forms are inline and
removal/logout confirmations use the existing `#dialog`.

Local Windows hints: `node --check` on `app.js`, `cargo fmt --all -- --check`,
scoped `cargo test -p impresario-master --lib web::` (the new read-model test
passes; the pre-existing `workspace_reads_and_writes_stay_inside_the_workspace`
fails locally on Windows verbatim paths only) and the new `tests/web_cli.rs`
case (mock API, isolated home). PR #141 initial CI run `51580491155` failed the
`android` job only on unresolvable Gradle plugin artifacts (same transient on
the follow-up run's early attempt; it passed on attempt 4 of run `51582217431`).

Real-console validation used only the PR #141 CI Windows artifacts (no local
build) against the real workspace/home. The first artifact (run `51580491155`
at `c944f2d`, `impresario.exe` SHA256
`C56817E9E723EBA567D1C7401AAD9F75052954F790E5694BC69F51B4D9EDE47B`)
returned 200 for `/api/account` (logged in, session verified), `/api/apple`
(renewed `default`/`ios-523d45d` sets valid to `2026-12-31`, products and DDI
complete), `/api/tizen` (0 imported profiles, default `samsung`),
`/api/onboarding` (6 devices, device ports), POST `device_discover` (3 USB/0
mDNS/0 errors) and POST `device_check` (`appletv`, `samsung-tv`, `lg-webos`,
exit 0). It caught that `/api/onboarding` reports device `platform` as
lowercase `webos`, while the backend and Setup screen checked `webOS`, so the
webOS passphrase column was missing; commit `c919a61` fixed both to `webos`
and added a unit assertion. The follow-up artifact (run `51582217431` attempt
4 at `c919a61`, all jobs passed; `impresario.exe` SHA256
`1DA59764F3252CFC911C82A2DE436852BCFF2B8B099497025FB25870F03039C3`,
connector `C909CEC2F82C0D688FF3A1B3473FC6EA35AE0B93BA0B8E6D9953A629E504F5CE`)
verified `/api/onboarding` now returns `lg-webos` `webos_passphrase:
{"saved":true}` with no value, plus a real Playwright pass over the Setup,
Apple and Tizen screens (5/5 checks, `console2` evidence; Setup discovery
rendered 3 USB devices and 0 wireless; Apple showed signed-in account, renewed
`2026-12-31` profiles, products and DDI; Tizen showed default `samsung` and
0 password inputs) with zero dialogs, prompts, confirms, page/console/HTTP
errors. Evidence: `target/device-setup/live-20261224/evidence/` (ignored,
`SUMMARY.md`); no iPhone, Tizen cross-app or webOS second-app acceptance was
claimed.

## Inspector workspace refresh (2026-12-23, PR #140, I-253, mock UI only)

The embedded SPA visual system was refreshed under
`crates/impresario-master/spa/` (tokens, typography, spacing, wider 280/492 px
rail/inspector columns and responsive breakpoints) and the Scenes tab gained a
four-step composer progress list (`#composer-progress`: Element, Row, Column,
Review, with `aria-current="step"` and complete states from
`renderComposerProgress()`), a grouped review section and a default-open scene
table. No scene-authoring API/rule or shell test contract changed and no
`prompt()`/`confirm()` was added. Local Windows mock-API checks were hints
only: SPA `npm run check`/`npm run build`, `node --check` on generated
`app.js`, inspector-ui `npm run check` (111 refs / 124 ids, asset contract
PASS) and `npm test` (18 passed, 2 Linux-only visual skipped). Manual CI
`workflow_dispatch` run `51409097069` at `a8d102e` regenerated the 14 Linux
visual baselines (`inspector UI` job success); the artifact was committed
under `crates/impresario-master/tests/inspector-ui/tests/visual.spec.mjs-snapshots/`.
No device or hardware acceptance was involved or claimed.

## iOS Flutter Layer B acceptance (2026-12-23)

The iPhone (UDID `00008101-0016506A0CD0001E`, `iPhone13,2`, iOS 27.3.1
`24C101`, `192.168.93.21`) passed Layer B acceptance with the downloaded CI
`591b500` Windows artifact (`impresario.exe` SHA256
`7D125E33D7B5ECF446123C54850A589274B6075D20720EECFCF99DBF32BC3EA2`,
`impresario-connector.exe` SHA256
`2D87A01DF2EA7C815E280B47CADEFBCB0BEC2442AAF7C688F91BBBDCAE109BC8`),
signing `ios-523d45d`, products `ios-858c86e` and a disposable Flutter 3.47.5
QA harness built by temporary CI run `51325249088` (branch
`wip/flutter-ios-layerb-handoff`; not committed; the installed release Doo
build was not rebuilt). The harness kept the package bridge on loopback
`127.0.0.1:7312` and added a temporary device-side LAN relay on port `7313`
with a bridge token; the inspector used `IMPRESARIO_FLUTTER_BRIDGE=192.168.93.21:7313`.
No local build was used.

Harness signing: a first one-pass signing attempt failed on-device with
`0xe8008017`; its outer `CodeResources` recorded pre-sign hashes for the nested
`Frameworks/App.framework/App` and `Frameworks/Flutter.framework/Flutter`
(2 mismatches) while the nested framework seals verified. Two-pass signing via
the temp product-set `runner` slot + original `PlugIns/ImpresarioAgentTests.xctest`
produced an installable bundle (local seal checks passed; `app install` 6.1 s;
signed `Runner` SHA256 `EE3B2CAE695EC709C9201B83BCA321F10163FAC39FAC3F881714A4E82C98B22F`).

Layer B acceptance through the inspector HTTP API (port 7333):

- Attach: `layer: "b"`, `bridge_endpoint: "192.168.93.21:7313"`, app
  `impresario-layerb`, 11 nodes, rev 1, settled true, session
  `babc756a-bbae-4238-a5ed-067acdd3b482`.
- `testid=counter.increment` resolve/verify: count 1, unique/visible/stable;
  tap-by-ref wrapper `e6` changed `Count: 0` -> `Count: 1` (rev 1 -> 2);
  `testid=counter.value` verify unique/visible/stable.
- Tap-by-ref `e8` (`visual.open`) reached the `Visual fallback demo` page (rev
  4, 7 nodes); the `ExcludeSemantics` target text is absent from the tree.
- `POST /api/visual/region {x:95,y:340,w:200,h:220}` returned
  `region=0.2436,0.4028,0.5128,0.2607` (`fragile: true`, `tree_available:
  true`, 4 overlaps); resolve returned 4 matches.
- `GET /api/screenshot` returned image/png 1170x2532, 388,766 bytes (SHA256
  `6d581ae7e61a99f5dbe31ce568f99ce02fc8c8006b2d3be33b9df970e5909a2c`), showing
  the real green visual-fallback target on the device.
- Detach HTTP 200 (`attached:false`, `nodes:0`). A first same-process
  `/api/attach` after detach did not return within 120 s (client aborted;
  status stayed cleanly detached, no new XCUITest log lines; inspector stopped)
  and a fresh inspector attach also stalled installing the package over the
  still-running QA app. `app uninstall` (1.57 s) and a fresh `app install`
  (5.92 s) recovered installation; fresh inspector attached Layer B session
  `8277b989-4e42-4df3-a9aa-a9133925cd10` (11 nodes rev 1);
  `POST /api/app {"app":"impresario-layerb","op":"terminate"}` returned 200
  (Layer A, `app:null`, 96 nodes rev 2); same-process `/api/attach` returned
  Layer B session `e0e91d6c-c0b0-4469-866c-6d375c110836` (11 nodes rev 3) and
  final detach returned 200 (`attached:false`, `nodes:0`). The running-package
  install stall is recorded as an operational limitation, not a pass.
- Cleanup: inspector stopped, port 7333 closed, no `impresario` processes;
  disposable harness uninstalled; `device check iphone --plain` exit 0.

`T3-R3` was not verified: the LAN bridge connected with no prompt because
`com.impresario.stub` already had local-network permission from earlier runs;
a permission reset and on-phone tap are still needed. `T3-R5` (no FairPlay
asset/certificate/license server; D-40) and `T3-R6` (no STC TV/Netflix
credentials) remain deferred; no authenticated streaming or DRM claim is made.
Evidence: `target/device-setup/live-20261223/evidence/ios-layerb/` (ignored,
`SUMMARY.md`, JSON/PNG/logs). This closes `INS-R1`.

## iOS keyboard input fix validation (2026-12-23)

The iPhone (UDID `00008101-0016506A0CD0001E`, iPhone13,2, iOS 27.3.1 `24C101`,
`192.168.93.21`) on production `stc tv` (`net.gadm.tv`, no stub) was validated
through the inspector HTTP API only with the CI run `51282696528` at `858c86e`
Windows artifact (`impresario.exe` SHA256
`7D125E33D7B5ECF446123C54850A589274B6075D20720EECFCF99DBF32BC3EA2`,
`impresario-connector.exe` SHA256
`2D87A01DF2EA7C815E280B47CADEFBCB0BEC2442AAF7C688F91BBBDCAE109BC8`), signing
`ios-523d45d` and Apple Xcode run `51282696588` products imported as
`ios-858c86e`; no local build. PR CI `51282696528` passed all jobs plus the
aggregate and Apple Xcode `51282696588` passed. `device check iphone --plain`
passed (`device-check.txt`). Device-first inspector (`--device iphone`, no
`--app`, port 7333) attached on attempt 2 (attempt 1 hit transient snapshot
acquisition timeout/gRPC unavailable) to session
`bddbe4bc-b76f-4987-87dc-20e9bb6c9f3a` on the production STC TV login screen;
driven only through the inspector HTTP API with synthetic `x`/`y`/`z` markers.

The final A-I probe suite (`probe-log.txt`, `probe-console.txt`) passed:

- A) unfocused no-ref `type` -> 422 `NOT_INTERACTABLE` in 1.58 s;
- B) unfocused parent wrapper ref `e29` `type` -> 422 `NOT_INTERACTABLE` in
  0.67 s;
- C) field ref `e31` `tap` -> 200 in 2.12 s, keyboard visible, 104 nodes;
- D) focused field-ref `type x` -> 200 in 2.47 s, marker `x` written;
- E) no-ref `type y` while focused -> 200 in 1.60 s, value `xy`;
- F) `{"kind":"keyboard"}` -> 200 in 10.84 s, keyboard hidden, value preserved,
  43 nodes, stayed hidden;
- G) idempotent `keyboard` -> 200 in 0.76 s, unchanged;
- H) unfocused field-ref `type z` -> 200 in 3.85 s, synthetic marker length 3
  (inserted at the midpoint-tap caret), keyboard visible;
- I) wrapper ref `e30` while focused -> 422 `NOT_INTERACTABLE` in 0.65 s,
  value preserved.

After `type`, snapshots transiently omitted the keyboard for about 1.1 s before
it settled visible; the probe suite uses snapshot polling and never hung. An
earlier fixed-sleep run and an over-specific marker-order assertion are kept in
ignored attempt subdirectories, recorded in the evidence summary. Cleanup
(right-edge tap, three delete taps, `Done` tap; all 200) left the field empty
and the keyboard hidden; detach returned HTTP 200 (`attached:false`), the
inspector was stopped, port 7333 closed and no `impresario` processes remained.
No credentials were present in the environment, so production login restoration
was not attempted and the device remains on the empty production STC TV login
screen; authenticated state is not claimed. Evidence:
`target/device-setup/live-20261223/evidence/ios-keyboard-fix-final/` (ignored,
`SUMMARY.md`).

## STC TV login input + keyboard dismissal (2026-12-22/23)

The iPhone (UDID `00008101-0016506A0CD0001E`, iPhone13,2, iOS 27.3.1 `24C101`,
`192.168.93.21`) on production `stc tv` (`net.gadm.tv`, no stub) was checked
through the inspector HTTP API only with the CI `521ac48` Windows artifact
(SHA256 `F907357279BFE464DFB8447F7BEE612DAACA5CD76FDAE540B2761A5FD5F97F9C`),
signing `ios-523d45d` and products `ios-060d1d9`; no local build. `type` failed
on the login `text_box` `e31` (empty identifier/label/title; parent
`jawwy.loginSignUp.usernameTextField`): `{"kind":"type","ref":"e31"}` returned
422 `ELEMENT_NOT_FOUND`, no-ref returned 422 `NOT_INTERACTABLE` (`no inspector
node is focused`), and parent wrapper ref `e29` returned 503 `input action
timed out` once; value unchanged (`INS-R16`). Input via inspector coordinate
taps on the on-screen keyboard worked: Landline/Baity 5G `114449876` and
Mobile/Email `qa.test@example.com` both matched the snapshot values.
`{"kind":"keyboard"}` returned 422 `NOT_INTERACTABLE` in both modes and left
the keyboard up; tapping the keyboard `Done` key centre `(339.7,756.0)` via
inspector tap returned 200, dismissed the keyboard (nodes 105 -> 43) and
preserved the value (`INS-R17`). The field was cleared, keyboard dismissed,
final screen empty Mobile/Email login, Login never tapped, clean detach (HTTP
200), inspector stopped and port 7333 closed. The idle phone went offline
mid-run; after wake, detach + `/api/attach` (new session `89446afb...`, HTTP
200) repeated the email test cleanly. Evidence (including the AutoFill mis-tap
and removed intermediate captures note):
`target/device-setup/live-20261222b/evidence/ios-login/` (`SUMMARY.md`).
Opened `INS-R16`/`INS-R17` in `INSPECTOR.md`; both closed by the 2026-12-23
keyboard fix validation section above.

## iPhone iOS 27.3.1 update and Netflix re-attach (2026-12-22)

The iPhone (UDID `00008101-0016506A0CD0001E`, iPhone13,2, `192.168.93.21`) was
updated from iOS 18.7.8 to iOS 27.3.1 (build `24C101`). `device check iphone
--plain` passed but warned that the `24C101` developer image assets were
missing; the existing generic `27B52` DDI assets (`Image.dmg`,
`Image.dmg.trustcache`, `BuildManifest.plist`) were imported with `impresario
apple ddi import 'C:\Users\user\.impresario\apple\ddi\27B52' --build 24C101
--plain` (`ddi-import.txt`), after which `apple ddi list` showed `24C101:
complete` (`ddi-status.txt`) and `apple doctor` reported `ready`
(`apple-doctor.txt`). Artifact: master CI run `51012453681` at `521ac48`
Windows artifact (`impresario.exe` SHA256
`F907357279BFE464DFB8447F7BEE612DAACA5CD76FDAE540B2761A5FD5F97F9C`,
`impresario-connector.exe` SHA256
`2FB861DCBD07E8C59819BBF7A769121FD7FFE6831BDAD55B0D63046ED3B019B1`), signing
`ios-523d45d` (profiles valid through `2026-12-28T12:46:25Z`-`:28Z`) and PR
#134's `ios-060d1d9` products; no local build. Evidence is in the ignored
`target/device-setup/live-20261222b/evidence/ios-osupdate/` (`SUMMARY.md`,
request/response JSON, logs, PNGs).

Real apps: `app check --device iphone --plain` (`app-check.txt`) reported both
`stc-tv` (`net.gadm.tv`, production STC TV, not `STC TV BETA`) and `netflix`
(`com.netflix.Netflix`) installed. **No stub was used for any acceptance
claim.** Netflix launches to its real welcome/Sign In screen; no credentials
were available, so authenticated Netflix browsing/streaming was not tested and
is not claimed.

Device-first inspector (`inspector --device iphone --port 7333 --no-tui`, no
`--app`; two initial prepare attempts failed transiently with `XCUITest run:
unexpected response from device: unexpected response` and the third attached):
- Initial foreground was iOS Settings > General: `app=null`, 164 nodes rev 1,
  screenshot 467,190 bytes; `testid=com.apple.settings.general.autoFillAndPasswords`
  verified unique/visible/stable; `/api/system notifications` returned the
  designed HTTP 503 `UNSUPPORTED_ACTION: Notification Center has no reliable
  XCUITest surface on Apple platforms (docs/PARITY.md)`.
- Home key -> SpringBoard Home 323 nodes rev 3, screenshot 3,205,752 bytes;
  `testid=stc tv` unique/visible/stable `e220` (the page also shows `STC TV
  BETA`; no Netflix icon matched on the first page/tree). Tapping production
  `stc tv` -> profile selection (50 nodes rev 14); tapping the `Test` cell ref
  timed out, tapping the `Test` text ref reached production STC TV Home (108
  nodes rev 58, screenshot 2,457,848 bytes) with
  `testid=jawwy.homeheader.logo` unique/visible/stable `e26`.
- `/api/app {"app":"netflix","op":"launch"}` -> HTTP 200, real Netflix
  welcome/Sign In screen 43 nodes rev 62, screenshot 1,287,305 bytes;
  `testid=signInButtonLabelText` unique/visible/stable `e40`; no sign-in was
  attempted.
- In-session switching in one device-first session (all HTTP 200): activate
  `stc-tv` 102 nodes (production Home), activate `netflix` 43 nodes
  (welcome), activate `stc-tv` 103 nodes, background `stc-tv` -> Home 323 nodes
  (`testid=stc tv` unique/visible/stable), launch `netflix` 43 nodes
  (`testid=signInButtonLabelText` unique/visible/stable), terminate `netflix`
  -> Home 323 nodes, launch `stc-tv` -> profile selection 39 nodes, terminate
  `stc-tv` -> Home 323 nodes, activate `stc-tv` -> profile selection 39 nodes.
- `/api/system settings` opened Settings (155 nodes rev 228, screenshot 240,726
  bytes; `testid=Settings` verified unique/visible/stable), notifications again
  designed 503, Home key returned Home (323 nodes rev 231, `testid=stc tv`
  unique/visible/stable `e220`).
- Production STC TV UI flow: from Home tapped production `stc tv` -> profile
  picker (27 nodes rev 232); a `kids` text-ref tap returned HTTP 503
  `DEVICE_ERROR input action timed out` but completed to the kids profile Home
  (`kids_exit_icon` present, 96 nodes rev 247); tapping
  `testid=kids_exit_icon` (unique/visible/stable `e23`) returned to the profile
  picker (50 nodes rev 249, screenshot 4,435,951 bytes; profiles `Test`,
  `kids`, `default`, `new`); coordinate-tapping `Test` at `(78.3, 638)` reached
  production Home (238 nodes rev 263, `testid=jawwy.homeheader.logo`
  unique/visible/stable `e26`). Tapping the Search tab at `(189.8, 792)`
  opened `stctv_app.SearchView` (115 nodes rev 269); a no-ref `type` returned
  HTTP 422 `NOT_INTERACTABLE: no inspector node is focused`, while
  `/api/input {"kind":"type","ref":"e15","text":"test"}` returned HTTP 200 and
  produced real production results (148 nodes rev 272: `Beta Test`, `Mintaqa
  Amina: Medical Test`, `Totally Spies!: It's Totally A Test`, `Goat Girl:
  Put To The Test`, `Big City Greens: Splits: Fitness Test`). With the keyboard
  up, a coordinate Home-tab tap opened the iOS "Improve Siri & Dictation"
  sheet; it was dismissed via coordinate tap at `Not Now` `(195, 780)`, the
  `Close` button (`role=button[name="Close"]`) dismissed the keyboard,
  `SearchView` settled at 119 nodes rev 277, and tapping the Home tab
  (`testid=jawwy.tabbar.home_screen`, center `324.0,792.0`) returned to
  production Home (245 nodes rev 281, screenshot 5,679,958 bytes).
- Live Playwright browser-shell pass against `http://127.0.0.1:7333/` on
  production STC TV Home: **10/10** checks (24 tree rows, session attached,
  `testid=jawwy.homeheader.logo` resolved 1 match and verified
  unique/visible/stable `e26`, 3 locator suggestions, filter/theme/shortcuts,
  zero dialogs/page/console/HTTP errors;
  `ios27-devicefirst-stc-live-ui-2-console.txt`). A first attempt with filter
  `search_screen` was 9/10 (only "select node and locator suggestions" failed
  because the selected filtered row had no suggestions; zero errors).
- `/api/detach` -> HTTP 200 `attached:false`, `nodes:0`.

Reattach / app switching via `/api/attach` in the same inspector process:
- `/api/detach` then `/api/attach {"device":"iphone","app":"stc-tv"}` -> HTTP
  200, app `stc-tv`, new session `0f186353-5e5b-4473-b3ff-998bac1aaef0`,
  production profile picker 39 nodes rev 203, screenshot 5,806,500 bytes.
- `/api/attach {"device":"iphone","app":"netflix"}` while attached -> HTTP 200,
  app `netflix`, new session `466ab92d-48be-4b7a-86c7-0b5ac6b2a2bd` (session ID
  changed), real Netflix welcome/Sign In screen 43 nodes rev 208,
  `testid=signInButtonLabelText` unique/visible/stable `e40`, screenshot
  3,736,385 bytes.
- `/api/attach {"device":"iphone","app":"stc-tv"}` -> HTTP 200, app `stc-tv`,
  new session `1eb9b5ab-e319-4e80-bcc8-2836232d1caf`, production profile picker
  25 nodes rev 215, screenshot 5,798,310 bytes.
- `/api/detach` then `/api/attach {"device":"iphone"}` (no app) -> HTTP 200,
  `app=null`, new session `df4620ac-5647-411b-8f6c-be2af50914f0`, 25 nodes rev
  217 following the STC TV profile selection, screenshot 5,797,887 bytes.
  Post-reattach: launch `netflix` -> 43 nodes rev 222
  `testid=signInButtonLabelText` unique/visible/stable; activate `stc-tv` -> 27
  nodes rev 226 (profile selection); background `stc-tv` -> Home 323 nodes rev
  227 (`testid=stc tv` unique/visible/stable `e220`), all HTTP 200.
- `/api/detach` -> HTTP 200 `attached:false`, `nodes:0`; inspector stopped and
  port 7333 closed.

Fresh app-based CLI starts (same artifact/workspace/signing/products, both
attached on the first attempt):
- `inspector --device iphone --app netflix --port 7333 --no-tui`: session
  `b2fa5c38-2dbf-4cd3-8f03-29ab8643d2b4`, app `netflix`, 43 nodes rev 842,
  real welcome/Sign In screen, `testid=signInButtonLabelText` verified
  unique/visible/stable `e40`, screenshot 3,738,611 bytes; detach 200.
- `inspector --device iphone --app stc-tv --port 7333 --no-tui`: session
  `a7ffed87-0f1f-436a-b6a4-b13aaeef836c`, app `stc-tv`, 49 nodes rev 9,
  production profile picker (profiles `Test`, `kids`, `default`, `new`),
  `testid=jawwy.ProfileSelectionViewController.collectionViewProfile` verified
  unique/visible/stable `e17`, screenshot 2,979,160 bytes; detach 200.
- Inspector processes stopped; port 7333 closed and no `impresario` processes
  remained.

Limitations/observations: Netflix was not signed in (no credentials), so
authenticated Netflix browsing/streaming is not claimed; notifications remain
the designed 503; two device-first prepare attempts failed transiently with
`unexpected response from device` while both app-based starts attached on the
first attempt; iOS 27.3.1 profile cell-ref taps timed out while text/coordinate
taps worked, no-ref `type` returned 422 while `type` with the textbox ref
worked, and a coordinate Home-tab tap with the keyboard up hit the iOS "Improve
Siri & Dictation" onboarding sheet (dismissed via `Not Now`). Evidence:
`target/device-setup/live-20261222b/evidence/ios-osupdate/` (ignored,
`SUMMARY.md`).

## iPhone 192.168.93.21 validation (iOS 18.7.8, STC TV production, 2026-12-22)

The previously unreachable iPhone (UDID `00008101-0016506A0CD0001E`,
iPhone13,2, iOS 18.7.8 build `22H352`, name "Rama’s iPhone") was re-paired
over USB at `192.168.93.21` (`impresario apple pair-usb --save
192.168.93.21 --wait 60 --plain`, exit 0; pairing record
`C:\Users\user\.impresario\apple\pairing\192.168.93.21.plist`). All evidence
is in the ignored `target/device-setup/live-20261222/evidence/ios-521ac48/`
(`SUMMARY.md` plus request/response JSON, logs and PNGs).

Artifact and products: no local build. Downloaded master CI run `51012453681`
at `521ac48` Windows artifact (`impresario.exe` SHA256
`F907357279BFE464DFB8447F7BEE612DAACA5CD76FDAE540B2761A5FD5F97F9C`,
`impresario-connector.exe` SHA256
`2FB861DCBD07E8C59819BBF7A769121FD7FFE6831BDAD55B0D63046ED3B019B1`), signing
set `ios-523d45d` (profiles valid through `2026-12-28T12:46:25Z`-`:28Z`), and
Apple Xcode run `50809330439` at `aa5eb77` iOS products imported as
`ios-aa5eb77` (the older `ios-523d45d` products predate #44 and failed
device-first with `app_id` required). `device check iphone --plain` and
`apple doctor` passed (`iphone-device-check-after-pair.txt`,
`apple-doctor-iphone.txt`); DDI mounted.

Real apps: the workspace
`target/device-setup/live-20261222/ios-workspace/impresario.apps.config` maps
`stc-tv` to iOS `net.gadm.tv` (production STC TV, distinct from the
`STC TV BETA` icon on the Home screen) and `netflix` to iOS
`com.netflix.Netflix`. `impresario app check --device iphone --plain`
(`iphone-app-check-2.txt`) reported `stc-tv` `net.gadm.tv installed`, while
`netflix` `com.netflix.Netflix is not installed` at that time (before the iOS
27.3.1 update and Netflix install later that day); the Home screen showed no
Netflix icon. **No stub was used for the production-app acceptance pass**
(an earlier app-based probe session before switching to production apps hit
the transient snapshot crash recorded below and was discarded), and **Netflix
testing is blocked/not claimed** because the app is not installed and no App
Store install/account was available.

App-based inspector (`inspector --device iphone --app stc-tv --port 7333`,
no stub):
- Attached (12 nodes rev 1 loading) and loaded the production STC TV profile
  screen (`testid=jawwy.profiles.editProfile` unique/visible/stable `e11`,
  50 nodes rev 6), selected the signed-in `Test` profile, and reached STC TV
  Home (174 nodes rev 14) with `testid=jawwy.homeheader.logo`
  unique/visible/stable `e24`; screenshots included
  `iphone-stc-screenshot-profile-loaded.png` (1,390,395 bytes).
- Tapped the Search tab and typed `test` into the search field via
  `/api/input`; the real STC TV search screen returned results (e.g. "Beta
  Test") with 123 nodes (`iphone-stc-view-typed.json`,
  `iphone-stc-screenshot-typed.png`). `/api/input {"kind":"keyboard"}` on
  that search screen returned HTTP 422 `NOT_INTERACTABLE: the on-screen
  keyboard did not dismiss after the outside tap` (honest documented iOS
  outside-tap limitation; `iphone-stc-input-keyboard-hide-search-raw.txt`).
- `/api/system settings` opened real iOS Settings (160 nodes rev 14, PNG
  182,315 bytes); `/api/system notifications` returned the designed HTTP 503
  `UNSUPPORTED_ACTION: Notification Center has no reliable XCUITest surface
  on Apple platforms (docs/PARITY.md)` (`iphone-system-notifications-raw.txt`).
- `/api/app` launch/activate/background/terminate were exercised; `launch`
  relaunched STC TV to profile selection, `activate` returned to it.
- Opened the real production content detail "حرب الجزر" (2026, PG) with
  `jawwy.movieDetail.trailerPlayerView` / `jawwy.VideoPlayerView.
  playerRenderView` and a rent button; no purchase was made
  (`iphone-stc-playback-detail.png`, 1,213,123 bytes).
- STC TV production Live TV: opened the Live TV tab (212 nodes rev 19),
  showing the real EPG grid (CBC Sofra/Fatafeat/LBC/TLC/Travel Channel/Al
  Kahera Wal Nas) and the player surface; a player tap revealed the live
  controls overlay (229 nodes rev 23) with `jawwy.PlayPauseButton.pauseButton`
  (pause action, player presents as playing),
  `jawwy.LiveTvView.liveButton | White` ("Is Live Arabic"),
  `jawwy.playerOverLay.titleLabel` ("مطبخ منال العالم: الحلقة 18") and
  `jawwy.PlayerOverlay.timeSlider`. The protected AVPlayer surface is black
  in screenshots; no decoded-frame/FairPlay or pause/resume claim is made
  (an attempted pause tap closed the overlay and the next overlay still
  showed the pause action). Evidence `iphone-stc-liveplay-*`.
- Live Playwright browser-shell pass **10/10** on production STC TV (24 tree
  rows, locator `testid=jawwy.profiles.editProfile` unique/visible/stable,
  zero dialogs/page/console/HTTP errors; `iphone-live-ui-result.txt`), then
  clean `/api/detach` (200; `attached:false`, `nodes:0`).

Device-first inspector (`inspector --device iphone --port 7333`, no `--app`):
- With STC TV foreground, attached device-first (49 nodes rev 1, layer `a`,
  screenshot 2,966,810 bytes). `/api/app background` moved to the real
  SpringBoard Home screen (245 nodes rev 7, screenshot 2,585,404 bytes,
  status `app` empty); locators `testid=Weather`, `testid=stc tv` and
  `testid=STC TV BETA` were unique/visible/stable, and tapping the production
  `testid=stc tv` icon made capture follow foreground STC TV (52 nodes
  rev 12).
- Device-first live Playwright browser-shell pass **10/10** on STC TV follow
  foreground (24 rows, `testid=jawwy.profiles.editProfile`,
  `Application device surface`, zero dialogs/page/console/HTTP errors;
  `iphone-devicefirst-stc-live-ui-result.txt`). A Home-screen run was 9/10
  because the helper selected a filtered row with no locator suggestions; no
  app/browser errors (`iphone-devicefirst-live-ui-result.txt`).
- `/api/system settings` opened Settings (160 nodes rev 8, PNG 180,774
  bytes); `/api/system notifications` returned the same designed 503
  `UNSUPPORTED_ACTION`. `/api/app` ops: background -> Home 245 nodes,
  activate `stc-tv` -> STC TV 51 nodes, terminate `stc-tv` -> Home 245 nodes,
  activate again -> STC TV 50 nodes, all HTTP 200.
- Fresh device-first attach with the iPhone already on SpringBoard Home:
  attached directly at Home (245 nodes rev 1, screenshot 2,585,321 bytes,
  `testid=stc tv` unique/visible/stable), then clean detach (200;
  `attached:false`, `nodes:0`).

Transient failures recorded: the first device-first prepare attempt failed
with `XCUITest run: unexpected response from device` after
`_XCT_initializationForUITestingDidFailWithError:`; a retry attached cleanly.
An earlier app-based probe session (before switching to production apps) hit
`XCUITest case issue: Current context must not be nil
(NSInternalInconsistencyException)` from `XCUIDriver.capture` ->
`app.snapshot()` -> `snapshotWithParameters:error:` ->
`resolveOrRaiseTestFailure:` -> `+[XCTContext currentContext]`, killing
`testServe` (`iphone-inspector-app-stub.err.log`). PR #134
(`fix/apple-snapshot-exception`) wrapped the bulk snapshot in
`IMPXCUShim.snapshot(_:error:)` (`@try/@catch` around `snapshotWithError:`)
and used it from `XCUIDriver.capture`, turning a transient snapshot failure
into a normal `AgentError` instead of killing `testServe`. PR CI run
`51037576175` and Apple Xcode run `51037576168` passed; PR #134 merged as
`c402dae`. The same iPhone re-validation with the workflow's unsigned iOS
products imported as `ios-060d1d9` and the CI `521ac48` Windows artifact
attached device-first to the STC TV live screen (212 nodes rev 1), `background`
showed SpringBoard Home with the live video in picture-in-picture (PiP tree
217 nodes rev 2), `terminate` revealed the full Home screen (245 nodes rev 3,
`testid=stc tv` unique/visible/stable `e194`) and detach returned 200
(`attached:false`, `nodes:0`); no snapshot failure was forced, so this is a
device regression check plus the workflow compile of the shim for tvOS/iOS
(`iphone-pr134-*`).

Remaining/not claimed (iOS 18.7.8 pass): Netflix (`com.netflix.Netflix`) was
not installed at that point (later installed and validated in the iOS 27.3.1
pass above); T3-R3 local-network prompt (needs a permission reset and on-phone
tap), T3-R5 FairPlay/DRM, and T3-R6 full Netflix-class streaming journey remain
deferred; no decoded-frame or pause/resume claim is made for the protected
live-TV player surface. Free-team Apple profiles expire `2026-12-28` and need
renewal again afterwards.

## Apple session/profile renewal and Apple TV browser-shell (2026-12-21)

When GSA was reachable again, the interactive login with the PR #130 CI
Windows artifact (`impresario.exe` SHA256
`D690CB441698C9D12C5E22C654274DCEFC5DB73DFBE14B16270155BF3A6F1583`) completed:
SMS was refused by Apple ("This phone number cannot be used at this time"), a
trusted-device 2FA code was accepted, `account login --force` exited 0, and
`account status --online` exited 0 with "Session verified with Apple." and
developer token expiry `2027-12-21T12:44:43.000Z`.

Profile renewal with the same artifact then exited 0 for both signed sets,
reusing their existing identities/keys:
- `default` tvOS, device `1145997adadd761e5d0f48a33f8666e24c4d9491` (Apple TV):
  certificate `14737F87C0645B68831D9AA806AAAADF` reused; `com.impresario.agent`,
  `.tests`, `.tests.xctrunner` profiles expire `2026-12-28T12:45:43Z`-`:45Z`.
- `ios-523d45d` iOS with `--with-stub`, device
  `00008101-0016506A0CD0001E` (iPhone): certificate
  `23F84E161C06E86D31F3FCD2935EE45` reused; profiles for the agent host,
  `.tests`, `.tests.xctrunner` and `com.impresario.stub` expire
  `2026-12-28T12:46:25Z`-`:28Z`.

Apple TV `192.168.93.19` (`appletv`, AppleTV6,2, tvOS 26.6.1 `23L781`):
`device check` exited 0. A fresh `inspector --port 7330 --device appletv`
attached device-first (29 nodes rev 1, layer `a`, settled, session
`9a5b2f95-52fd-407d-8591-6d4b22460597`, 1920x1080 PNG 2,871,357 bytes) and the
live Playwright browser-shell pass passed 10/10 checks: boot/tree (24 rows),
tabs, Session (attached `appletv`/`tvos`), node selection with 3 suggestions,
locator `testid=ic_logo` resolved 1 unique match and verified
unique/visible/stable (`e29 image ic_logo`), clear matches, filter `ic_logo`
(5 rows) + `Shift+Esc`, theme toggle, shortcuts dialog, and zero
dialogs/page/console/HTTP errors. `/api/detach` returned ok and status showed
`attached: false`, `nodes: 0`. No system Settings/action or app switch was
re-run in this pass beyond the browser-shell; earlier Apple TV app/launch/
Settings evidence remains in the dated records below.

The iPhone (`192.168.93.14`) remained unreachable (ICMP destination host
unreachable, TCP 49152 not reachable), so iOS/SpringBoard attach/switch/
Settings/notifications were not validated even though `ios-523d45d` profiles
are renewed. Evidence is in the ignored
`target/device-setup/live-20261221b/evidence/apple-renewal-20261221/`
(`SUMMARY.md`, login/status logs, signing status, device check, status JSON,
screenshots, browser-shell result and detach JSON; the earlier failed login
attempt remains under `../apple-login-pr130/`).

## CI fix for the apple-auth TLS provider and 2026-12-22 device retry

PR #131 merged as `aa5eb77` (PR CI run `50805921567` and Apple Xcode
`50805921618` passed), but the master CI run `50809330519` at `aa5eb77` failed
in `cargo test (ubuntu-latest)`: `impresario-apple-auth --lib` test
`anisette::remote_v3::tests::stored_identity_is_required_and_round_trips`
panicked in `reqwest` with "No rustls crypto provider is configured" because
it constructed `RemoteV3AnisetteProvider` before another test had called
`init_tls()` (I-246 uses `rustls-no-provider` with the ring provider installed
by `init_tls()`).

PR #132 fixed the ordering dependence by calling `crate::init_tls()` in
`RemoteV3AnisetteProvider::build_reqwest_client` before building the client
(`crates/impresario-apple-auth/src/anisette/remote_v3/mod.rs`). PR #132 merged
as `75d450a`; PR CI run `51006245199` passed all jobs and the aggregate, and
master CI run `51007481047` at `75d450a` passed all jobs including `cargo
test`, the aggregate `all checks`, and the CodeQL run `51007481126` passed
too. The
downloaded master CI Windows artifact (`target/device-setup/windows-75d450a`):
`impresario.exe` SHA256
`E0C1DC89C8BCEDE93A3691439010C3681A301347C97BBC77C8E2D27FD31390CF` and
`impresario-connector.exe` SHA256
`056352E3E6CE2899E606CCC003230467D88D7193F81B337589C29003004284A4`.

Retries on 2026-12-22 with that artifact (no local build; evidence in the
ignored `target/device-setup/live-20261222/evidence/`, `SUMMARY.md` plus
request/response/status files):
- **Tizen `192.168.93.17` (`samsung-tv`):** `device check` passed twice
  (`Tizen 9.0`, DUID `P7CIFS3MU3C26`, 905 apps, expected `IMP-SIGN-002`
  warning) and SDB 26101 was reachable. Inspector start was device-first
  (`Tizen app is required for a native run` error as designed); `/api/attach`
  with `youtube` failed 503 SDB `early eof`, then on a fresh `--app youtube`
  startup returned `transport error: SDB protocol: device closed 'shell:0
  debug 9Ur5IzDKqV.TizenYouTube' before OKAY`, followed by SDB auth `os error
  10054`/early eof. `stc-tv` re-attach also returned 503 SDB `os error 10054`
  before and after a repeated `device check`; no app was attached in this
  retry, and the inspector processes were stopped. Real cross-app YouTube
  re-attach remains failing/unverified.
- **LG webOS `192.168.93.35` (`lg-webos`):** `device check` exited 0 over SSH
  `prisoner@192.168.93.35:9922` (2 apps installed; the expected `/deviceInfo`
  luna query warning remained). `inspector --port 7332 --app stub` attached at
  28 nodes rev 1 (`layer: a`, settled). `/api/app` `browser` launch returned
  409 `APP_SWITCH_REQUIRES_ATTACH` as designed and `/api/attach` with
  `browser` returned 503 `handshake rejected: expected exactly one page target,
  found 0: []`. Re-attach `stub-alt` returned 200 (28 nodes rev 2), back to
  `stub` returned 200 (28 nodes rev 3), and `/api/detach` returned 200
  (`attached: false`, `nodes: 0`); the inspector was stopped. Real second-app
  `browser` content switch remains unverified.
- **iPhone `192.168.93.14`:** still unreachable on 2026-12-22 (ICMP failed,
  TCP 49152 closed), so iOS/SpringBoard was not attempted at that address;
  `ios-523d45d` profiles remain valid through `2026-12-28T12:46Z`. (Later on
  2026-12-22 the iPhone was re-paired at `192.168.93.21` and the iOS/SpringBoard
  checks passed; see the iPhone validation section above.)

## Apple GrandSlam client-info fix and login attempt (2026-12-21, PR #130)

`crates/impresario-apple-auth` now normalizes Apple's `X-Mme-Client-Info`
macOS token from `<macOS;...>` to `<Mac OS X;...>` (`normalize_apple_client_info`
in `anisette/mod.rs`, applied in remote v3 `get_client_info` and
`GrandSlam::base_headers`; `URL_BAG_CLIENT_INFO` updated). PR #130 merged as
`bb3ad63`; PR CI run `50795379823` passed all jobs. The downloaded CI Windows
artifact (`target/device-setup/windows-pr130/impresario.exe`, SHA256
`D690CB441698C9D12C5E22C654274DCEFC5DB73DFBE14B16270155BF3A6F1583`) contains
`<Mac OS X;27.0;26A5378j>` (3 occurrences, 0 of the old constant).

A live interactive login with that CI artifact exited 1 after ~24 s with
`Failed to send initial login request` (`grandslam.rs:163`; reqwest/hyper
`UnexpectedEof`: peer closed connection without sending TLS `close_notify`).
Three scoped Rust probe attempts failed the same way; Python probes in the
evidence directory saw mostly `RemoteDisconnected`/timeouts with occasional
HTTP 200 for both normalized and minimal headers, indicating intermittent GSA
edge connectivity from this host rather than header spelling. **No live login
success is claimed.** The stored session still returns developer error 1100 and
the profiles still expired `2026-12-20T10:12:56Z`; evidence is in the ignored
`target/device-setup/live-20261221b/evidence/apple-login-pr130/`. Next: retry
`impresario account login --force` when GSA is reachable, verify
`account status --json`/`--online`, then `impresario apple signing provision`
and the Apple browser-shell/iOS checks. (Later the same day the login,
provisioning and Apple TV browser-shell pass succeeded; see the renewal
section above.)

## Documentation refresh (2026-12-21)

Audited all first-party Markdown and its link graph: the only broken relative
link was `crates/impresario-apple-auth/UPSTREAM-README.md` -> upstream
`examples/minimal/` (now a provenance note and plain upstream path). Rewrote
`README.md` for the current architecture/features/requirements/commands and
updated `IMPRESARIO.md`, `REMAINING-TASKS.md` (open IDs retained; completed
rows compacted and stale session log removed, evidence preserved here and in
git history), this file, `docs/CLI.md`, `docs/DEVICES.md`, `docs/THIRD_PARTY.md`,
`INSPECTOR.md`, `AGENTS.md`, `.github/SECURITY.md`,
`.github/pull_request_template.md` and `editors/vscode/README.md` (Node 24+).
Normative specs (`TASK*.md`) and the append-only decision log were left intact.
Verification: relative-link check, documented-command spot checks against the
PR #130 CI artifact (`workspace new --example` + `fmt` + `validate` + dry-run),
and `git diff --check`; CI is the final gate. The same docs branch was later
updated with the successful Apple session/profile renewal and Apple TV
browser-shell evidence above; PR #131 merged as `aa5eb77` (PR CI run
`50805921567` passed, including `inspector UI` and the aggregate; Apple Xcode
run `50805921618` passed). The post-merge master CI failure in the apple-auth
TLS test was fixed separately by PR #132 (`75d450a`; see the CI fix section
above).

## Device-first inspector and system actions (2026-12-12)

I-227/I-228 make the inspector device-first and add cross-platform system
automation:

- `impresario inspector --app` and `POST /api/attach` no longer require an
  app. `GET /api/apps` lists the configured apps, and `POST /api/app`
  launches/activates/backgrounds/terminates one on the attached device through
  the shared `Agent.Session`, using the additive `AppControl.app_id`.
  `/api/status` reports the current `app` and the platform's `system_actions`;
  the SPA has an app picker plus Launch/Activate/Home/Terminate and
  Notifications/Settings buttons.
- `AppOp.ACTIVATE` (5) brings a running app forward without a cold start
  (Android launcher intent without force-stop, Apple `XCUIApplication.activate`).
- `system notifications | settings` maps to `SystemControl` (field 17) and
  the `SYSTEM_CONTROL` capability (14). The planner rejects unsupported
  platforms (`IMP-DSL-013`), the master checks the capability, and the
  executor answers `UNSUPPORTED_ACTION` when the device refuses. Android
  implements both via its instrumented shell; `androidtv` notifications are
  limited (vendor shade). Apple implements Settings through
  `com.apple.Preferences` / `com.apple.TVSettings` (I-228); Notification Center
  is refused honestly. The CDP connector refuses both.
- I-228 makes the Apple session device-first: an empty `app_id` targets
  `com.apple.springboard` on iOS and `com.apple.PineBoard` on tvOS, so the home
  screen, system dialogs and Settings are inspectable without pinning an app.
  Apple now switches apps in-session by retargeting XCUITest; `app background`
  (SPA **Home**) returns to the OS surface and drops cached inspector handles.
  The native TV transports own the app process, so live switching on
  `webos`/`tizen` still returns `APP_SWITCH_REQUIRES_ATTACH` (HTTP 409) and the
  SPA re-attaches; `web` switches live by navigating to the app's URL.

Verified: PR #44 merged as `173d0de`; its final head `fd33712` passed CI
run `49006848299` (all jobs plus the aggregate), Apple Xcode `49006848255`
(Swift wire generation and unsigned tvOS/iOS test bundles), advisory audit
`49006848237`, dependency review `49006848216` and CodeQL `49006848207`.
No local Rust build/test ran. No device was reachable during this pass, so
runtime app switching and system-panel behavior were **unverifiable on
hardware** at the time (INS-R15); the executor, proto-conversion and
support-matrix paths are covered by the CI unit tests. The hardware gaps were
then closed on 2026-12-13 by the Android TV and Apple TV passes below (attach,
in-session switching, Home, Settings and the notifications refusal); iOS,
webOS/Tizen re-attach, the web switch and the Android system panels remain
open.

## Android TV device-first switching verified (2026-12-13)

The CI Windows artifact from run `49016306338` at `eefb004` and the same run's
`impresario-android-agent` APKs were used against the Android TV
`G03_4K_GB` (Android 11, 1920x1080 @2x, UiAutomator2, `192.168.93.22`).
`impresario inspector --device androidtv` with no `--app` attached
device-first: `app:null`, 86 settled nodes, 31 ms acquisition, interactive
lease, session `dfeb8eab-a91f-408e-9681-b459580cd414`. `POST /api/app` then
launched STC TV (`com.intigral.jawwytv`; resumed
`com.intigral.jawwytv/.standalone.StandaloneSplashActivity`), backgrounded it
to the launcher (`com.google.android.apps.tv.launcherx/.home.HomeActivity`),
launched Netflix (`com.netflix.ninja`; resumed `com.netflix.ninja/.MainActivity`),
backgrounded it, activated STC TV in-session, and backgrounded it again. Every
transition was confirmed independently with
`adb shell dumpsys activity activities` (`mResumedActivity`) and the inspector
tree; snapshots, screenshots and `switching-summary-final.json` are in
`target/device-setup/androidtv-inspector/evidence/`. Caveats: Netflix returns
`NO_SCREENSHOT` (tree only), and one app-control heartbeat drop after an idle
period required a clean detach/re-attach. `system notifications|settings` were
not exercised in this pass.

## Apple TV device-first switching verified (2026-12-13)

The same Windows artifact (`49016306338` at `eefb004`) ran against the new
Apple TV (`AppleTV6,2`, tvOS 26.6.1 build `23L781`, `192.168.93.19`, UDID
`1145997adadd761e5d0f48a33f8666e24c4d9491`) with the unsigned tvOS products
from Apple Xcode `49008279372` at `173d0de`, imported as `tvos-173d0de`.
Profiles for team `GR2NDRW99B` were renewed for the UDID and expire
2026-12-20; the working personalized image (BuildManifest `27A9269`) was
imported under the device's `23L781` store and mounted during prepare.
`impresario inspector --device appletv` with no `--app` attached device-first
to PineBoard: `app:null`, 42 settled nodes, 346 ms acquisition, interactive
lease, session `b0fec21a-19fe-41ed-a91d-26a57e52f96a`,
`system_actions:["settings"]`. `/api/app` launched STC TV (`net.gadm.tv`; tree
title `stc tv`), backgrounded it to PineBoard, launched Netflix
(`com.netflix.Netflix`; tree title `Netflix`), backgrounded it, activated STC
TV in-session and backgrounded it. `/api/system settings` opened the real TV
Settings app (98 settled nodes) and Home returned to PineBoard; notifications
returned the designed `UNSUPPORTED_ACTION`. Every step captured status, a
compact tree and a screenshot (6-17 MB) in
`target/device-setup/appletv-inspector/evidence/` (`switching-summary.json`,
`system-actions-summary.json`). Apple has no independent foreground-package
probe like `adb dumpsys`; the XCUITest tree and screenshots are the evidence.

## Apple TV navigation follow and per-platform app picker (2026-12-13)

I-230 fixes the inspector following an app opened by TV navigation instead of
`POST /api/app`. The master sends the configured bundle ids for the attached
platform in the additive `InspectorSnapshotRequest.app_ids` (field 10); the
XCUITest driver probes `XCUIApplication.state` for those ids plus the platform
Settings bundle and snapshots the frontmost one, resolving node handles against
the captured bundle. `/api/apps` is filtered by the attached platform (and
accepts `?platform=`), and the SPA reloads the picker when the device changes.

Hardware check: the `4633e18` Windows CLI artifact (CI `49108402073`) and tvOS
products from Apple Xcode `49108402065` (`tvos-4633e18`) on the Apple TV
(`AppleTV6,2`, tvOS 26.6.1 `23L781`, `192.168.93.19`). Device-first attach
(`app:null`, 42 nodes); with focus on the STC TV tile, a remote-only `key ok`
took the tree from `PineBoard` (rev 41) to `stc tv` (rev 44, 43 nodes) in 4 s
with `app:null`, and Home restored `PineBoard` (rev 49) in 4 s. `GET /api/apps`
returned `net.gadm.tv`/`com.netflix.Netflix`; `?platform=androidtv` returned
none. An unconfigured app (Photos) opened the same way keeps the OS surface;
only configured apps and platform Settings are probed. Evidence:
`target/device-setup/appletv-inspector/evidence/follow-navigation/`.

## tvOS inspector typing fix (2026-12-14, issue #66)

The inspector `type` action without a node/ref selected the `hasFocus == 1`
element; on tvOS that is the full-screen `Keyboard` overlay, while the text
field that receives the characters only carries the keyboard-focus trait.
Calling `typeText` on the Keyboard recorded a fatal XCUITest failure and
`continueAfterFailure = false` ended `testServe`, so screenshots and key input
timed out until the inspector restarted; `/api/view` kept serving the cached
last tree. Reproduced on `AppleTV6,2` (tvOS 26.6.1 `23L781`, `192.168.93.19`)
with the `master-20261213` Windows CLI: `type` returned `DEVICE_ERROR input
action timed out` after 20.65 s and the runner logged `Neither element nor any
descendant has keyboard focus`; re-attaching the same inspector did not recover,
while restarting it did (`target/device-setup/appletv-issue66/`).

The fix is in the Apple runner only (`XCUIDriver.swift`, behind `#if os(tvOS)`):
resolve the editable element with `hasKeyboardFocus == true` first, throw
`NOT_INTERACTABLE` before `typeText` when none is reachable, keep the D-pad
focus + Select path for a field whose keyboard is not open, and leave
node-targeted typing and iOS/iPadOS untouched. Apple Xcode `49273104785` at
`65ae424` built the products; they were imported as `tvos-65ae424` and signed
with the `default` set (`impresario apple signing verify`). On the same Apple TV,
the profile-chooser `type` returned `NOT_INTERACTABLE` in 1.28 s and
screenshot/key input kept working; the Add-profile keyboard `type` returned OK
in 0.95 s and the textbox value read back as `test66`; moving to the keyboard
`done` button (third Down) and pressing it closed the keyboard and retained the
name. Evidence: `target/device-setup/appletv-issue66/fixed/` and
`done-test/`; PR #67.

Device-first (`app:null`) confirmation followed: STC TV was opened from the
PineBoard Home row with the remote only (no `/api/app` target), the
profile-name screen's no-focus `type` returned `NOT_INTERACTABLE` in 1.32 s
with the runner alive, the keyboard `type` returned OK in 0.92 s and the
textbox read `test66abc`, and the keyboard `done` closed the keyboard with the
name retained. `/api/status` stayed `app:null`, the session id was unchanged,
the screenshot/key path kept working, and the profile chooser still showed the
same two profiles plus the add cell, so no profile was created. Evidence:
`target/device-setup/appletv-issue66/fixed-device-first/`.

Release packaging: `.github/workflows/release.yml` (workflow_dispatch on
master) assembles a Windows zip from the same-SHA CI artifact, a macOS
universal zip and a Linux x86_64 zip built in this run (Linux on Ubuntu 24.04,
glibc >= 2.39), the Android agent APKs and debug hook AAR from CI, the VS Code
extension VSIX from CI, the web, Flutter and Apple in-app SDKs packaged
from the same checkout, and the unsigned Apple products by calling
`apple-xcode.yml` as a reusable workflow; it uploads one `impresario-release`
artifact with `impresario-windows-x64.zip`, `impresario-macos-universal.zip`,
`impresario-linux-x64.zip`, `impresario-android-agent.zip`,
`impresario-android-hook.zip`, `impresario-apple-unsigned.zip`,
`impresario-flutter-sdk.zip`, `impresario-web-hook.zip`,
`impresario-apple-hook.zip`, `impresario-<version>.vsix` and
`SHA256SUMS.txt` covering every zip and VSIX. It has `contents: read`, so the
GitHub release is published from those artifacts after the run. The
Linux/VSIX/hook/SDK additions (2026-12-21) landed in PR #123 as `73950a3`
(PR CI `50764733850`, master CI `50767104349`, CodeQL `50767104471`) and are
guarded by `tests/ci_workflow.rs`, actionlint and the full CI gate. Release
run `50772728970` at `e2fdac6` exercised them on 2026-12-21 and published
`master-20261221`.

The previous prereleases `master-20261213` (release run `49116815296` at
`da04c5c`), `master-20261214` (release run `49285737404` at `1c0d0ab`), the
older `master-20261125` (release run `45591832048` at `4012e98`) and
`master-20261215` (release run `49547239042` at `2613e64`, which carried only
the Windows/macOS CLIs, Android APKs, unsigned Apple products and four
checksums) were all removed with their tags. The earlier prerelease
[`master-20261221`](https://github.com/Mohamed-Kilany/impresario/releases/tag/master-20261221)
("Master build 2026-12-21 (e2fdac6)", tag target `e2fdac6`) remains published
alongside `master-20261225` and was published from
release run `50772728970` (all jobs passed, including the reusable Apple Xcode
workflow). The Windows, Android and VS Code assets are the same-SHA CI
artifacts from run `50770821200`; macOS/Linux and the source SDK archives were
built/packaged in the release run. The `impresario-release` artifact was
downloaded to `target/release-bundle/master-20261221/`; all 10 SHA-256 entries
verified, the Windows CLI ran as `impresario 1.0.0`, the Linux binaries are
ELF64 x86_64, both macOS binaries are fat Mach-O with two architectures
(arm64 + x86_64), the Android hook AAR contains `classes.jar`, the Apple
archive contains both `build-ios/` and `build-tvos/` products, and the VSIX is
`impresario` 1.0.0. The published assets were downloaded back from the release
and re-verified against `SHA256SUMS.txt`. Nothing was rebuilt outside CI. No
new physical-device acceptance is claimed for this build; the latest live
Tizen/Android TV validation (2026-12-21) used the CI Windows artifact from run
`50659615895` at `d46b3c0`.

## tvOS login history chooser typing fix (2026-12-15, #66 follow-up)

The #66 follow-up reported that `type` on STC TV's Mobile/Email login field
times out. Reproduced on `AppleTV6,2` (tvOS 26.6.1 `23L781`,
`192.168.93.19`, Arabic system UI) with the `master-20261214` host CLI and the
#66 tvOS products (`tvos-65ae424`): with the field focused,
`POST /api/input {"kind":"type","text":"zz"}` returned HTTP 503
`DEVICE_ERROR "input action timed out"` after 20.27 s; the runner logged
`Neither element nor any descendant has keyboard focus` with focused
`Cell "Previously Used Emails"` (the labels are localized on the Arabic
system), `testServe` ended, and snapshots timed out until the inspector
restarted. Evidence: `target/device-setup/appletv-login-history/`
(`inspector-refpath2.err.log`, `14-type-noref-login-error.json`).

The login field reports `hasKeyboardFocus` while no keyboard exists, so the
#66 rule selected it and skipped Select; `typeText` then opened the system
history chooser and the XCUITest fatal assertion ended the runner. The fix is
tvOS-only in `XCUIDriver.swift` plus the pure `AgentCore.TvTextEntryStep` /
`TvTextEntryState` helper (`agents/apple/Sources/AgentCore/TvTextEntry.swift`,
with unit tests): a visible keyboard types; a visible history chooser walks
Down to its last cell and selects the localized new-entry option; a D-pad
focused field presses Select; a focused cell always blocks typing even while
a covered field keeps its keyboard-focus trait; otherwise the driver returns
`NOT_INTERACTABLE` before `typeText`. Keyboard detection uses the element
type and `UIKeyboardLayoutStar Preview`, and after Select the chooser is
recognised structurally by its focused cell with the English labels only as a
fast path, so Arabic needs no translated-string match. Focused-cell queries use the numeric
`hasFocus == 1` predicate from the reporter's dump (boolean `true` matched no
cell on tvOS 26.6.1), there is no per-cell snapshot fallback, and the walk
counts Downs from one cell-list read with 0.8 s between presses and a 12 s
deadline. It applies to the run path (`typeText`/`deleteAll`) and inspector
`type` with or without a node ref; the focused non-editable cell still
answers `NOT_INTERACTABLE`, preserving #66.

Intermediate builds showed two failure modes that shaped the final fix:
`00139f7` timed out at 20.16 s because a per-cell snapshot fallback wedged the
input queue, and `f5fd027` returned a clean `NOT_INTERACTABLE` in 16.98 s
because the 0.2 s-per-step walk left focus short of the last cell; manual
Arabic remote checks confirmed the chooser's last cell is the new-entry
option and focus clamps there. Final verification used CI Apple Xcode
`49530038950` at `8ef4b84` (products imported as `tvos-8ef4b84`; CI
`49530038946` passed at the same commit) on the same Arabic TV:

- no-ref login `type "zz"`: OK in 11.13 s, field read back as `zz`, 74 nodes,
  rev 6, `UIKeyboardLayoutStar Preview` visible, runner error empty and the
  same session id;
- keyboard-open no-ref `type "q"`: OK in 1.32 s;
- chooser-open no-ref `type "zz"`: `NOT_INTERACTABLE` in 2.98 s
  (`a tvOS list owns focus; select the text field again`), runner healthy;
- PineBoard (`app:null`, 42 nodes) no-focus `type "zz"`: `NOT_INTERACTABLE`
  in 0.57 s (`no editable element has keyboard focus; select a text field
  first`), runner healthy;
- STC TV left parked on the Arabic login form (rev 17, focused field, no
  keyboard or chooser open).

The #66 Add-profile regression checks were not rerun: the TV is signed out
and no credentials are available. The PineBoard no-focus refusal and
keyboard-open typing above exercised those guards instead. The inspector
still cannot recover automatically after any fatal XCUITest failure; that is
a separate residual defect, not fixed here. Evidence:
`target/device-setup/appletv-login-history/` (`fixed-8ef4b84/`,
`guards-8ef4b84/`, scripts, logs); PR #78 merged as `afef856` on
2026-12-15. PR CI `49536255230` and Apple Xcode `49536255321` passed at
`3eb46d4`; master CI `49541061424` and CodeQL `49541061506` passed at
`afef856`.

## Inspector Playwright suite committed (2026-12-16)

The browser regression moved out of the ignored `target/inspector-smoke/`
harness into `crates/impresario-master/tests/inspector-ui` (RD-6/INS-R14,
Playwright half) and runs in the new `inspector UI` CI job. The suite serves
the real embedded assets from an in-memory mock of the inspector JSON API, so
it needs no device, workspace or Rust build. Four specs cover shell
boot/tabs/session/scene-panel layout, `Ctrl+K` palette filtering and command
execution, `?`/`Escape` shortcuts, `/` search with `Shift+Esc` clear, and the
full dialog-free scene flow (selection seeding, preview -> commit -> verify,
empty-cell fill, occupied-cell inline confirmation, rename, remove, undo, new
scene, missing/ambiguous columns). It asserts zero `prompt()`/`confirm()`,
zero page/console errors and exactly one deliberate `409
SCENE_CONFIRM_REQUIRED`. `npm run check` keeps `node --check`, the
`byId`/HTML-id cross-check (110 refs, 115 ids at that merge; 123 after the
accessibility ids in #83) and the asset-contract pins next to the browser
suite.

The suite found two keyboard paths that were documented but inert, and they
are fixed: `Escape` closes the shortcuts dialog and restores focus, and
`Shift+Esc` clears the element search while the filter is focused. Local
evidence 2026-12-16: clean `npm ci`, `npm run check`, `npm test` 4/4 in
~4.4 s. PR #81 merged as `c4e7cd1`; PR CI `49735553750` passed all jobs plus
the aggregate (new job 1m0s), dependency review `49735553748` and Rust
advisories `49735553776` passed. This is mock-UI evidence, not device
acceptance. The SPA stack migration completed under RD-6 on 2026-12-17
(I-240, PR #89); RD-7 (device pass) remains next.

## Inspector accessibility audit (RD-8, 2026-12-16)

The inspector shell now passes an automated accessibility regression: axe
(WCAG 2.1 A/AA plus best-practice) reports zero violations in both themes for
all four panels, the open scene table, the command palette and the shortcuts
dialog. The audit fixed contrast failures in both themes (24 nodes in the
initial light scan, 15 in the initial dark scan; `--text-3` and
`--accent-strong` raised, dark text on the primary hover),
added a `sr-only` `h1` inside `main`, tab/panel ids with
`aria-controls`/`aria-labelledby`, labelled search inputs and raw-JSON region,
a labelled row-actions header, a focusable tree with per-row ARIA state and
Home/End, palette focus restore plus `stopPropagation` so Escape no longer
reaches the global Back key, Tab traps in both overlays, and
`unicode-bidi: plaintext` details/session values. The new
`tests/accessibility.spec.mjs` pins the scans and the keyboard/RTL behaviour.
Local evidence 2026-12-16: `npm run check` (110 refs / 123 ids) and `npm test`
7/7 in ~13 s. PR #83 merged as `5f17a29`; PR CI `49741469156` passed all jobs
plus the aggregate (`inspector UI` 45 s), dependency review `49741469160` and
Rust advisories `49741469103` passed; master CI `49743140340` and CodeQL
`49743139785` passed. Automated only: no screen-reader (NVDA/VoiceOver) pass
and no device acceptance; RD-7 remains (RD-9 is recorded below).

## Inspector visual baselines (RD-9, 2026-12-16)

The mock UI now has committed visual baselines: `tests/visual.spec.mjs` captures
Elements, Locators, Scenes and Session in light and dark, the command palette
and shortcuts dialog in both themes, and the narrow stacked layout (a viewport
top capture plus a separate inspector element capture). The 14 `-linux.png`
files were generated by the CI `ubuntu-latest` runner with the pinned
Playwright Chromium, because text rasterization differs across platforms;
non-Linux local runs skip the spec unless `IMPRESARIO_VISUAL_LOCAL=1`, and
local captures are never committed. Captures disable animations and reduced
motion, park the pointer, clear focus and compare with `maxDiffPixelRatio:
0.002` (default per-pixel threshold). Regeneration is a manual `ci.yml`
`workflow_dispatch` with `update_visual_baselines` enabled: it updates and
uploads the snapshot directory, which is committed and re-verified by the next
normal run.

The captures exposed two narrow-layout defects, both fixed: at <=860px the
sidebar shrank to 1px (its default flex-shrink against the 70vh stage and
inspector siblings), and the appbar kept its 54px flex basis while wrapping,
overlapping the workspace. The mock `/api/status` now reports `settled: true`
so baselines show the settled state. Local evidence 2026-12-16: `npm run check`
(110 refs / 123 ids) and `npm test` (7 passed, 2 visual skipped on Windows) in
~13 s. PR #85 merged as `d0c9f92`; PR CI `49759247736` passed all jobs plus the
aggregate (`inspector UI` 42 s), dependency review `49759247784` and Rust
advisories `49759000795` passed; master CI `49761383335` and CodeQL
`49761383261` passed. Mock-UI captures only: no device acceptance and no
screen-reader pass.

## Inspector SPA stack migration (RD-6, 2026-12-17)

The embedded inspector SPA migrated from hand-written vanilla JS to TypeScript
+ Preact + Vite (I-240, superseding I-223's no-build constraint) under
`crates/impresario-master/spa/`. The static accessible shell stays in
`index.html`; `src/main.ts` owns the typed API/state/input logic, `src/types.ts`
and `src/elements.ts` hold shared types and the typed `byId` map, and Preact
components in `src/components.tsx` render the virtualized tree, command palette,
locator results/matches, details/composer suggestions, composer rows/columns
and scene table. `vite.config.ts` writes flat committed files (`app.js`,
`app.css`, `favicon.svg`, `index.html`) into
`crates/impresario-master/src/inspector/assets/`, preserves the server's fixed
`/assets/app.js` and `/assets/app.css` URLs, and keeps the bundle CSP-safe,
embedded and free of external assets. The dialog-free scene authoring flow and
the ARIA/id contracts are unchanged. Strict `tsc --noEmit` uses the recorded
`useUnknownInCatchVariables: false` exception for legacy catch handlers.

The `inspector UI` CI job now runs `npm ci`, `npm run check`, `npm run build`
and a committed-asset freshness check before the existing static checks and
Playwright suite. CodeQL ignores the generated `app.js` and `spa/node_modules`
and analyzes the TS/TSX sources. The ID check accepts esbuild's double-quoted
literals (110 refs / 123 ids); `check-assets.mjs` and Rust `assets.rs` pins use
the generated double-quoted literals with the same semantics. Local evidence
(Windows, mock API only) on 2026-12-17: `npm ci`, `npm run check` (0 TypeScript
errors), `npm run build`, `node --check`, inspector-ui `npm run check` and
`npm test` (7 passed, 2 visual skipped). PR #89 merged as `e15fbbb`; PR CI
`50012264851` passed all jobs plus the aggregate (`inspector UI` 1m0s, running
the SPA checks and all 9 Playwright tests including the Linux visual
baselines), dependency review `50012264327`, Rust advisories `50012264523`;
master CI `50013723380` and CodeQL `50013723456` passed at `e15fbbb`. Mock-UI
only: no device acceptance and no screen-reader pass.

## Tizen RD-7 partial device pass (2026-12-17/18)

The redesigned inspector shell was attached to the Samsung Tizen TV
(`UA55CU8500UXSA`, Tizen 9.0, DUID `P7CIFS3MU3C26`, `192.168.93.17`) with the
CI Windows artifact from master run `50013723380` at `e15fbbb` (downloaded to
`target/device-setup/windows-e15fbbb/`) and a dedicated workspace under
`target/device-setup/tizen-rd7/workspace/`. `device check` succeeded (Tizen 9.0,
905 apps, `IMP-SIGN-002` signing-profile warning). Started from the workspace
with `--device samsung-tv --app stc-tv --port 7317`; without `--app` the
inspector stayed unattached with `device unavailable: Tizen app is required for
a native run`.

Confirmed over the real TV on the redesigned SPA/API:

- `/api/status`: attached to `samsung-tv` with `app: stc-tv`, `platform: tizen`,
  `layer: a`, session `session-1`, `settled: true`; the first recorded status
  had `acquisition_ms: 282` (7 nodes, rev 1) and a later snapshot reached 89
  nodes (rev 17). `/api/view` and `/api/apps?platform=tizen` (`stc-tv`,
  `youtube`) returned live data.
- `/api/locator/resolve` and `/api/locator/verify`: `role=heading[name="My
  profile"]` resolved uniquely (`e96`, 1 visible match), `text=My profile`
  matched 11 nodes, `role=image[name="title-logo"]` resolved uniquely (`e31`),
  and `role=video` returned 0 (`unique: false`, `stable: false`).
- `/api/screenshot` returned HTTP 404 `NO_SCREENSHOT` (the known Tizen
  executor gap).
- The served assets `/`, `/assets/app.js` and `/assets/app.css` returned 200.
- The live Playwright run reached the attached redesigned shell
  (`02-ui-attached.png`), switched all four tabs with the live tree still
  mounted, selected a node with details, resolved/verified the heading locator
  in the Locators tab, and sent D-pad `right` through `/api/input`
  (`03-ui-after-input.png`). The old script then failed waiting for a YouTube
  re-attach and did not write its result JSON.

Not verified / blockers:

- Tizen cross-app re-attach (INS-R15) was still open at that point (later
  closed 2026-12-27). The live script switched to
  `youtube` and timed out waiting for the new app/tree; the recorded `POST
  /api/attach` with `app: youtube` returned HTTP 503 `DEVICE_ERROR`:
  `transport error: SDB protocol: device closed 'shell:0 debug
  9Ur5IzDKqV.TizenYouTube' before OKAY`. A follow-up re-attach to `stc-tv` hit
  SDB authentication failures (`SDB I/O: early eof`, then `An existing connection
  was forcibly closed by the remote host. (os error 10054)`), and a later retry
  timed out (`Tizen SDB connect did not finish within 10s`) as the TV left the
  network. On 2026-12-18 `192.168.93.17` did not answer ping or ARP and TCP
  26101 timed out from a host on a different network (gateway reachable), so
  `browser`/`netflix` and the full re-attach round trip were not tested. The
  prepared live script was updated in the ignored
  `target/device-setup/tizen-rd7/live-ui-check.cjs` (parameterized second app,
  always-written result JSON, Attach-button recovery; `node --check` passes).
- No Tizen `app check`/install/uninstall (missing Samsung signing profile
  `IMP-SIGN-002`), no executor screenshot, no playback/resume, and no
  screen-reader pass are claimed.

Evidence: `target/device-setup/tizen-rd7/evidence/` (status, snapshots, view,
locator results, screenshot error, app list, attach failures, logs and UI
screenshots).

## Inspector mock-UI device switching, input and locator specs (2026-12-18)

No devices are reachable from the current network, so the remaining
device-only RD-7/INS-R15 checks stay open; this pass extended the no-device
browser regression instead. `crates/impresario-master/tests/inspector-ui`
gained three mock-API specs and corresponding `mock-server.mjs` support (no SPA
source or committed asset changed):

- `tests/device-switching.spec.mjs`: platform-filtered app lists,
  device-first attach/detach (including `app: null`), a deliberate attach
  `503` with the Tizen SDB `0 debug` failure text followed by Attach-button
  retry, the Tizen `409 APP_SWITCH_REQUIRES_ATTACH` answer followed by an
  automatic `/api/attach` re-attach (first attempt fails with the same SDB
  error, retry succeeds, then switching back via Activate), Android in-session
  launch/activate/terminate/background, Notifications/Settings system actions,
  and the no-app Home remote key.
- `tests/input.spec.mjs`: D-pad buttons, Escape/Ctrl+Enter/Ctrl+Arrow
  shortcuts, remote-key select, type with/without a node ref, tap and scroll
  refs, client-side refusal with no selection, freeze/unfreeze via toggle and
  `F` with `/api/freeze` and disabled controls, and the read-only lease banner,
  disabled controls and filtered palette with zero `/api/input` calls.
- `tests/locators.spec.mjs`: ranked suggestions, resolve/verify/clear, tree
  match highlighting, invalid-locator `422` errors and the locator filter in
  the element search.
- `mock-server.mjs` now has `switching` (detached Tizen/Android devices,
  per-platform apps, one-shot YouTube attach failure) and `readonly` (lease
  owner `run-42`) scenarios, POST handlers for `/api/attach`, `/api/app`,
  `/api/system`, `/api/detach`, `/api/freeze`, `/api/input`,
  `/api/locator/resolve` and `/api/locator/verify`, and call-body logs under
  `/__test/state`. `tests/support.mjs` `watchPage` counts deliberate error
  responses per class (`404 NO_SNAPSHOT` on detached boot, `503` attach,
  `409 APP_SWITCH_REQUIRES_ATTACH`, `422` locator) and those tests assert the
  counts.

Local Windows evidence (mock API only): `node --check` on the changed JS files,
inspector-ui `npm run check` (110 `byId` refs / 123 HTML ids, asset contract
PASS) and `npm test` 16 passed / 2 visual skipped on Windows (CI runs the
Linux visual baselines). These are mock-UI checks, not device acceptance; the
partial Tizen RD-7 pass and the open RD-7/INS-R15 device checks are unchanged.
PR #92 merged as `07a9174`: PR CI `50346299990` passed all jobs plus the
aggregate (`inspector UI` 18 passed including the Linux visual baselines),
dependency review `50346300129` and Rust advisories `50346300255` passed;
master CI `50348546280` and CodeQL `50348546030` passed.

## Flutter web Layer A host-browser acceptance and wrapper tap fix (2026-12-18/19)

This is host-browser evidence, not physical-device acceptance. Flutter web has
no Layer B bridge (`dart:io` is unavailable in a browser), so the pass covers
Layer A (`flt-semantics`) only.

**Tap fix (PR #93).** Flutter web puts `Semantics(identifier:)` (used by
`ImpresarioTag`) on a `pointer-events:none` `flt-semantics` wrapper around the
tappable child. Inspector tap by node ref clicked the wrapper itself, so a
`testid=counter.increment` tap was a no-op even though the child and coordinate
taps worked. The connector's `clickElement` now hit-tests the wrapper centre
and clicks the descendant hit target when the point lands inside the node;
`fixtures/web/flutter-semantics.html` and
`flutter_web_semantics_suite_raw_backend` pin the behavior. PR CI
`50350883068` at `c5646a4` passed all jobs plus the aggregate (cargo test log
shows `flutter_web_semantics_suite_raw_backend ... ok`), dependency review
`50350883178` and Rust advisories `50350883081`; PR #93 merged as `ec332ae`
and master CI `50490377599` / CodeQL `50490377565` passed.

**Acceptance run.** The CI Windows x64 artifact from run `50350883068` at
`c5646a4` (`impresario.exe` SHA-256
`E9591F13303616FD922B1DD51E2851BE9E7E26A76A125BCE15C73AF4F3ED7463`) was run
with an isolated `IMPRESARIO_HOME` and workspace
`target/device-setup/flutter-web/workspace/` against a local Flutter 3.47.5
release web build of the committed example package, served on
`http://127.0.0.1:8123/` and opened by host Playwright Chromium through
`CHROME_BIN`:

- attach: `flutter_web`, `platform: web`, `layer: a`, session `session-1`,
  settled; `/api/apps` listed `impresario_example` and
  `POST /api/app {"app":"impresario_example","op":"launch"}` switched the live
  page URL (web live URL switch);
- home snapshot rev 3, 15 nodes, `degraded: []`: heading `Impresario Flutter
  example`, `testid=counter.value` = `Count: 0`, `testid=counter.increment`,
  `testid=visual.open`; both `testid` locators verified unique, visible and
  stable (one match each);
- tap by ref `e22` (the `generic` `pointer-events:none` wrapper carrying
  `counter.increment`) changed `Count: 0` -> `Count: 1` in rev 4; the child is
  role `button`;
- tap `visual.open` opened `Visual fallback demo` (rev 5, 10 nodes, `Back`
  button, `ExcludeSemantics` target text absent from the tree);
- `POST /api/visual/region` for logical `(150,150,500,300)` returned
  `region=0.1445,0.2259,0.4817,0.4518`, `fragile: true`,
  `tree_available: true`, `clamped: false`, `matches: 6`;
- `/api/screenshot` returned a 1298x830 PNG (23,029 bytes);
- Back returned to home (rev 6, `Count: 1`); `/api/detach` reported
  `attached: false`.

Evidence: `target/device-setup/flutter-web/evidence/pr93-50350883068-c5646a4/`
(`run.json`, status/apps/snapshots/locator/input/region/screenshot/detach JSON,
`12-visual-fallback.png` and `notes.md`, all ignored). No physical device, no
web Layer B, no iOS/Android/desktop Flutter acceptance and no screen-reader
pass are claimed. The local Flutter build and static server are host fixtures;
the inspector/connector came from CI.

## yaml-edit 0.3.6 CST migration (2026-12-19)

`yaml-edit` moves from 0.3.2 to `=0.3.6` (I-243, SEC-R3), dropping the
deprecated `YamlValue` API. `settings::edit_set` builds list values with
`SequenceBuilder`/`build_document` and passes the CST sequence to
`try_set_path`; `resident::config::set_enabled` passes a `bool` scalar through
`AsYaml`. The other lossless edit paths already used CST nodes/builders. The
yaml-edit ignore is removed from `.github/dependabot.yml`; rustls and
setup-swift remain open in SEC-R3. Local scoped hint: `cargo test -p
impresario-core --locked --jobs 1 --lib settings::` 12 passed. PR #97 merged as
`129433c`: PR CI `50495031038` and master CI `50496159099` passed all jobs, and
CodeQL `50496159048` passed. No device was involved.

## Live Tizen/Android TV inspector validation (2026-12-21)

Two of the three configured TVs were validated with CI artifacts only (no
local build): the `impresario-windows-x64` artifact from master CI run
`50659615895` at `d46b3c0` (`impresario.exe` SHA256
`38397E1EBA5BD29680D56E1601554CA69708E7198AB1879FCA61468B97C90BA8`, version
1.0.0; `impresario-connector.exe` SHA256
`404C6248F1C1B23E7672ED8DF310AF6F8CD8CC1195F9F46D591AF18422C594B3`), and
the `impresario-android-agent` APKs from the same run supplied explicitly via
`IMPRESARIO_ANDROID_AGENT_APK`, `IMPRESARIO_ANDROID_AGENT_TEST_APK` and
`IMPRESARIO_ANDROID_STUB_APK` (`agent-debug.apk`
`BD195954CEABEAFEF313A32A4B04776EF4841A99131B26713E56FAD3392D2241`,
`agent-instrumentation-debug.apk`
`F252EFD2AA68532B5F6CDAF1D2F95785889D4BE73F147FA60CE89030741D2485`,
`agent-target-stub-debug.apk`
`6F1DA6C02736B669A00A9EFC47E80374D1583AC8E36B26738A8DAE379EF74E91`).
Evidence: `target/device-setup/live-20261221/evidence/` (ignored),
`SUMMARY.md` and per-step JSON/PNG files.

- **Android TV `192.168.93.22` (`androidtv`):** stale differently signed
  `com.impresario.agent`, `.test` and `com.impresario.stub` packages were
  uninstalled with `devices check androidtv --refresh` before `device check`
  passed (`G03_4K_GB`, Android 11, 1920x1080 @2x, UiAutomator2) with the CI
  APKs. Inspector attached `stc-tv` (`com.intigral.jawwytv`) at 41 nodes
  rev 2, settled, `degraded: []`, `bridge_endpoint: 127.0.0.1:57106`, with a
  960x540 PNG screenshot (868,462 bytes). The live Playwright browser-shell
  pass against the real embedded SPA on `http://127.0.0.1:7322/` passed 10/10
  checks: boot/tree, tab switching, Session tab (`Attached`, `androidtv`,
  `stc-tv`, bridge endpoint), node selection with 5 locator suggestions,
  locator resolve/verify `testid=jb_explore` (`count 1 unique visible stable
  e33 button Explore`), clearing matches, element filter `Explore` (9 rows)
  and `Shift+Esc`, command palette theme toggle, shortcuts dialog and no
  dialogs or browser errors. D-pad `down` input succeeded; `/api/system`
  `notifications` opened the panel (53 nodes rev 3, PNG 1,055,119 bytes);
  in-session `activate` returned STC TV; `/api/system` `settings` opened
  Settings (50 nodes rev 6); `activate` returned STC TV (41 nodes rev 10);
  the session detached cleanly.
- **Tizen TV `192.168.93.17` (`samsung-tv`):** `device check` passed
  (`UA55CU8500UXSA`, Tizen 9.0, DUID `P7CIFS3MU3C26`, only the
  `IMP-SIGN-002` signing warning). Initial SDB authentication failed with
  `os error 10054`; after `device check` and an inspector restart, `stc-tv`
  (`aMu5lvXNXE.JawwyTV`) attached at 99 nodes rev 5, settled,
  `degraded: []`, with a 1920x1080 PNG screenshot (1,978,680 bytes).
  Cross-app re-attach still failed: `/api/app` `youtube` returned 409
  `APP_SWITCH_REQUIRES_ATTACH`; `/api/attach` with `youtube` returned 503 SDB
  `os error 10054`, then 503 `early eof` after a `device check`; retrying
  `stc-tv` also returned 503 `os error 10054`. After another `device check`
  and inspector restart, `stc-tv` re-attached at 99 nodes rev 5 and the live
  Playwright browser-shell pass on `http://127.0.0.1:7321/` passed 10/10
  checks: boot/tree (24 visible rows), tab switching, Session tab (`Attached`,
  `samsung-tv`, `tizen`, `stc-tv`), node selection with 4 locator
  suggestions, locator resolve/verify `role=heading[name="My profile"]`
  (`count 1 unique visible stable e96 heading My profile`), clearing matches,
  element filter `My profile` (11 rows) and `Shift+Esc`, command palette theme
  toggle, shortcuts dialog and no dialogs or page errors. The single console
  error was an expected 422 from the SPA auto-resolve of
  `css=body:nth-of-type(1)` (rejected locator grammar). The Tizen CDP channel
  intermittently degraded during the pass (`CDP read failed: UTF-8 encoding
  error`, 0 nodes, screenshot 404 `NO_SCREENSHOT`); another restart recovered
  99 nodes, and the channel degraded again before detach. Cross-app re-attach
  remains failed/unverified.
- **Apple TV `192.168.93.19` (`appletv`):** `device check` passed
  (AppleTV6,2, tvOS 26.6.1 `23L781`, UDID
  `1145997adadd761e5d0f48a33f8666e24c4d9491`, DDI mounted, signing set
  `default`, products `current`). Inspector device-first prepare failed
  installing `com.impresario.agent` with `0xe8008015 (A valid provisioning
  profile for this executable was not found.)` because the signing profiles
  expired `2026-12-20T10:12:56Z`; no Apple session or UI validation is claimed.
- **Scope:** live browser-shell passes now exist on Tizen and Android TV;
  Apple remains blocked by expired signing profiles. No screen-reader pass, no
  Tizen install/uninstall claim (`IMP-SIGN-002`), and no webOS/LG device
  commands were run. Remaining RD-7/INS-R15 gaps are recorded in
  `INSPECTOR.md` §8.1, RD-7 and INS-R15.

## Live Android phone, Tizen re-attach and LG webOS validation (2026-12-21)

Second 2026-12-21 validation pass, again from CI artifacts only (no local
build). Master CI run `50778653823` at `ba4f5c7` supplied the Windows artifact
(`impresario.exe` SHA256
`5A60D4E50A04D92DFF62E13117413BA10E397A45C40CC70712E6AB69F8510EB1`; version
1.0.0; `impresario-connector.exe` SHA256
`D5BFEF2E5F7EC39527D2DE0E55930B08E074F9AE65D6F26E0D3CD288CD05A9A9`) and the
same-run Android APKs supplied explicitly via `IMPRESARIO_ANDROID_AGENT_APK`,
`IMPRESARIO_ANDROID_AGENT_TEST_APK` and `IMPRESARIO_ANDROID_STUB_APK`
(`agent-debug.apk` `1D7F0EED...DCD548C`,
`agent-instrumentation-debug.apk` `0E27B392...BFEA1F`,
`agent-target-stub-debug.apk` `90AEC67B...3F3FFF7`). PR #126 supplied the
Windows artifact from CI run `50784330237` (`impresario.exe` SHA256
`0B6785B7B56C0764A04A39AFC4831584354DED352C0AAA356A01734A19959116`,
`impresario-connector.exe` SHA256
`9D5C14A06FC0C14BA227CE2CA9802E470D3A3E4CE962AA3FE39EB9A4C5D8209F`).
Evidence: `target/device-setup/live-20261221b/evidence/` (ignored),
`SUMMARY.md` and per-step JSON/PNG files.

- **Android phone `192.168.93.76` (`android-phone`, SM-A515F/a51nsxx,
  Android 13):** wireless-debugging pairing was performed with the phone's
  pairing endpoint/code (not stored) and mDNS reported connect endpoint
  `192.168.93.76:34453`. `device check android-phone --refresh` removed the
  stale agent/test/stub packages and installed the three CI APKs; the check
  passed (`a51nsxx · Android 13 · 1080x2400 @2.625x · UiAutomator2`).
  Device-first inspector attach (no `--app`, port 7324) landed on the open
  Wireless debugging settings surface (64 nodes rev 1, `layer: a`, `app: null`,
  `bridge_endpoint: 127.0.0.1:61939`, `system_actions:
  [notifications, settings]`). Input `key=home` moved to the Samsung launcher
  (29 nodes rev 4); `role=button[name="Gallery"]` resolved count 1 unique and
  verified unique/visible/stable. `/api/app` launch `stub` attached
  `com.impresario.stub` (18 nodes rev 5, `Impresario Stub` / `stub badge`,
  96,570-byte PNG), and `testid=stub_title` resolved/verified unique, visible
  and stable `e10`. The live Playwright browser-shell pass on the real SPA
  passed 10/10 checks (18 tree rows, tab switching, Session with
  `android-phone`/`stub`/`127.0.0.1:61939`, 5 locator suggestions, clear,
  filter `Basic` + `Shift+Esc`, palette theme toggle, shortcuts, no
  dialogs/page errors). `/api/system notifications` opened the shade (158-node
  view, 208,387-byte PNG); in the first sequence Settings reported ok while
  the shade stayed captured and `stub` activate returned 503. After a fresh
  device-first re-attach, `/api/system settings` opened Settings directly
  (`Settings` title, 22 nodes, PNG captured), then `stub` launch and activate
  both succeeded (19/18 nodes) and the session detached cleanly.
- **Tizen TV `192.168.93.17` (`samsung-tv`):** `device check` passed (Tizen
  9.0, DUID `P7CIFS3MU3C26`, 905 apps, only the expected `IMP-SIGN-002`
  warning). `stc-tv` (`aMu5lvXNXE.JawwyTV`) attached at 53 nodes rev 4
  (`layer: a`, settled, 1920x568 PNG 926,398 bytes), later 99 nodes rev 14.
  Real cross-app YouTube attach still failed: `/api/attach` with `youtube`
  returned 503 `transport error: SDB protocol: device closed 'shell:0 debug
  9Ur5IzDKqV.TizenYouTube' before OKAY`; `device check` recovered `stc-tv`
  (HTTP 200). A second configured name `stub-alt` bound to the same STC TV id
  returned `/api/app` 409 `APP_SWITCH_REQUIRES_ATTACH`, the first
  `/api/attach` returned 503 `SDB authentication failed: SDB I/O: early eof`,
  and the immediate retry returned 200 (`app: stub-alt`, 15 nodes rev 25),
  then detached cleanly. The re-attach API sequence works after an SDB retry;
  switching to the real YouTube app remains blocked at its `0 debug` launch
  channel.
- **LG webOS TV `192.168.93.35` (`lg-webos`):** the passphrase is stored in the
  OS credential store for `lg-webos` (never in the repo/docs). The first
  `device check` with the `ba4f5c7` artifact failed `No common Kex algorithm`:
  this TV runs OpenSSH 6.1 and offers only `ecdh-sha2-nistp256/384/521` (plus
  weak SHA-1 DH groups), AES-CTR ciphers, `hmac-sha2-256/512` and `ssh-rsa`.
  PR #126 (`fix/webos-legacy-ssh-kex`) enables russh `kex-ecdh` and
  `cipher-aes-ctr` and advertises NISTP ECDH after curve25519 (no SHA-1 DH or
  CBC added); its unit test pins the order/fallback list. PR CI
  `50784330237` passed all jobs plus the aggregate, Dependency review
  `50784329457` and Rust advisories `50784329713`; merged as `0047253`
  (I-249). With the PR #126 CI artifact, `device check lg-webos` passed over
  SSH (`webOS TV · webOS unknown · 0x0 @1x · SSH/luna (native)`, host key
  trust-on-first-use, 1 app installed; the `deviceInfo` luna query still
  warned `Denied method call "query" for category "/deviceInfo"` without
  failing the check). `app check stub browser --device lg-webos` reported
  neither installed; `app install stub --device lg-webos` installed
  `com.impresario.stub`. Inspector `--device lg-webos --app stub --port 7327`
  attached (`app: stub`, `layer: a`, settled, 28 nodes rev 1, 1920x1080,
  114,827-byte PNG). `role=heading[name="Impresario remote stub"]` resolved
  count 1 unique `e5` and verified unique/visible/stable. The live Playwright
  browser-shell pass passed 10/10 checks (24 rows, 4 suggestions, clear,
  filter `Basic` 10 rows + `Shift+Esc`, palette theme toggle, shortcuts, no
  dialogs/page errors; one expected 422 from `css=body:nth-of-type(1)`).
  `/api/app` for `stub-alt` returned 409 `APP_SWITCH_REQUIRES_ATTACH`;
  `/api/attach` with `stub-alt` returned 200 (28 nodes rev 2) and back to
  `stub` returned 200 (28 nodes rev 3). Attaching the real second configured
  app `browser` (`com.webos.app.browser`) returned 503 `handshake rejected:
  expected exactly one page target, found 0: []` and left the inspector
  detached, so a real browser-app content switch is not claimed; a following
  `stub` attach recovered at 28 nodes rev 4 and `/api/detach` returned
  attached false. No screen-reader or webOS install-signature claim.
- **Apple TV `192.168.93.19` (`appletv`) and iPhone:** `device check appletv`
  passed on the current CI artifact (AppleTV6,2, tvOS 26.6.1 `23L781`, UDID
  `1145997adadd761e5d0f48a33f8666e24c4d9491`, DDI mounted). Inspector
  device-first prepare still failed installing `com.impresario.agent` with
  `0xe8008015 (A valid provisioning profile for this executable was not
  found.)`; the `default` signing profiles expired `2026-12-20T10:12:56Z`.
  `account status --online` reported developer error 1100 (`Your session has
  expired. Please log in.`) after the remote anisette service said "not
  provisioned" and the client reset its anisette state. Profile renewal needs
  an interactive `impresario account login --force` (no password/2FA in this
  session). The iPhone at `192.168.93.14` was unreachable (ICMP and TCP 49152
  failed), so iOS/SpringBoard was not attempted. No Apple session or UI
  validation is claimed.
- **Apple session expiry/anisette identity fix (2026-12-21, PR #128 merged
  `42cf08e`, I-250):** the stored `xcode.auth` app token had `expiry =
  1828692517768`, which decodes as milliseconds (`2027-12-13T10:08:37.768Z`,
  one year after `session.bin` was written on 2026-12-13), while
  `TokenRecord::expires_at_unix` treated values above `1_000_000_000` as Unix
  seconds (`59918-12-17`), so `is_expired(300)` was never true and
  `load_session` never proactively refreshed the token. Independently, Apple
  binds a developer token/session to the anisette machine identity; when
  `ani.jkcoxson.com` returned "-45061 not provisioned" the old client reset
  `anisette.bin` and provisioned a new identity, after which the stored
  token/session returned 1100. `TokenRecord::expires_at_unix` now decodes Unix
  milliseconds, absolute seconds, short relative values and duration-only
  fallbacks (unknown stays 0). `RemoteV3AnisetteProvider::require_stored_identity`
  pins session reopen (`load_session`/`verify`) to the saved identity:
  missing/unprovisioned state or server `-45061` returns a clear error without
  provisioning, `provision` refuses force reset, and `AppleCredentials`
  records a SHA-256 identity fingerprint (legacy sessions bind on first load,
  mismatch is rejected; explicit `account login` keeps unpinned provisioning
  for a new identity). PR CI run `50790332810` passed all jobs plus the
  aggregate, Dependency review and Rust advisories. Validation with that run's
  CI Windows artifact (`impresario.exe` SHA256
  `064254825896792916529E552EDB01C5E20A839FF90941F8416BE577ACAB9F5A`) used
  the stored files after backing them up to a temp directory: offline
  `account status --json` reported `expires_at_unix: 1828692517`
  (2027-12-13T10:08:37Z); `account status --online` returned developer error
  1100 (`Your session has expired. Please log in.`) without a reset message
  and with `anisette.bin` unchanged (SHA256 `047DAB05...B3611E`); `session.bin`
  changed once to bind the legacy session, then a second online run left both
  files unchanged. Apple still rejects the stored session, so one final
  interactive `impresario account login --force` is required before profile
  renewal and Apple browser-shell/iOS checks. Evidence:
  `target/device-setup/live-20261221b/evidence/apple-fix-pr128/` (ignored).

## Connector scroll auto-wait and fixture race fix (2026-12-21)

Two recent master CI runs each hit an intermittent connector fixture failure:
`50740012114` attempt 1 (at `ec6d393`) failed
`flutter_web_semantics_suite_raw_backend` with `[raw] missing tappable child
under wrapper`, and `50743688190` attempt 1 (at `c041776`) failed
`fixture_suite_raw_backend` with `scroll: the element css:#scroller did not
appear within the timeout`. Root causes were in the tests and the scroll path:
the web `scroll` implementation performed one find probe and ignored the
command timeout when a container selector was supplied, and several fixture
tests waited only for `body`, which is visible on a freshly launched
Chromium's `about:blank` page before the fixture document commits. `scroll`
now polls the container up to the command timeout, the scroll fixture adds a
delayed `#late-scroller` case, and the fixture suites wait for real fixture
elements (`#locator-title`, `#flutter-button`, `#locator-click`). PR #116 CI
run `50745273941` attempt 2 passed all jobs plus the aggregate (`cargo test`
includes the delayed-container case); attempt 1's Android job failed only on
transient Kotlin plugin resolution and passed on rerun. The format gate
(`cargo fmt --all -- --check`) and `git diff --check` are clean; no local cargo
build/test was run and no device was involved. Evidence is the CI run and the
committed fixture changes.

## Dependency updates (2026-12-21)

- **russh 0.66.2 (PR #111, merged `d46b3c0`):** workspace `russh` moved
  0.65.4 -> 0.66.2 keeping `default-features = false` and
  `features = ["ring", "rsa", "flate2"]`; no source changes were required.
  PR CI `50658210071` passed all jobs plus the aggregate, Dependency review
  `50658210093` and Rust advisories `50658210113` passed; master CI
  `50659615895` and CodeQL `50659615877` passed.
- **test-electron 4.0.0 on Node 24 (PR #115, merged `59aa819`):**
  `@vscode/test-electron` moved 3.1.0 -> 4.0.0 (declares `node >=24.5`) and
  the `editor` CI job moved `actions/setup-node` from 22 to 24; #110 was
  superseded because it ran v4 on Node 22 with an `EBADENGINE` warning. PR CI
  `50659665244`, Dependency review `50659665236` and Rust advisories
  `50659665196` passed; master CI `50738434486` and CodeQL `50738434428`
  passed.
- **notify 9.0.1 / notify-debouncer-full 0.8.0 (PR #113, merged `ec6d393`):**
  the workspace `notify` dependency moved 8.2.0 -> 9.0.1 together with
  `notify-debouncer-full` 0.7.0 -> 0.8.0, superseding #112 whose debouncer
  bump left direct `notify` 8.2.0 and exposed incompatible `Watcher` traits.
  `Cargo.lock` drops old `notify` 8.2.0 and `fsevent-sys` 4.1.0; no source
  changes were required. Local scoped
  `cargo check -p impresario-master --lib --tests --locked --jobs 1` passed
  as a hint only; PR CI `50738476243` passed all jobs plus the aggregate,
  Dependency review `50738476290` and Rust advisories `50738476312` passed;
  merged as `ec6d393`. Master CI `50740012114` attempt 1 failed only in
  `flutter_web_semantics_suite_raw_backend` (`missing tappable child under
  wrapper`, an existing connector fixture test outside the dependency-only
  change); attempt 2 passed. CodeQL `50740012203` passed. No device was
  involved in these dependency changes.
- **zip 9.10.0 (PR #118, merged `da28125`):** workspace `zip` moved 9.9.0
  -> 9.10.0 with the same `default-features = false` and `deflate-flate2`
  feature; `Cargo.lock` also moves `termina` and `zip` to `windows-sys`
  0.101.0 while the direct `impresario-master` pin stays 0.61.2. PR #118's
  first run failed only the Android job on transient Kotlin plugin
  resolution; after updating the branch onto `4d69c31`, PR CI `50752013094`
  passed all jobs plus the aggregate, Dependency review `50752013112` and
  Rust advisories `50752013079` passed; merged as `da28125`, with master CI
  `50753111549` and CodeQL `50753111465` passing. No local cargo build/test
  and no device were involved.
- **quick-junit 0.9.0 (PR #119, merged `1f5b270`):** reporting `quick-junit`
  moved 0.8.0 -> 0.9.0, replacing `chrono` timestamp handling with `jiff`
  1.1.1 / `rfc3339-jiff` 0.2.0; `Cargo.lock` keeps `jiff` 0.2.38 for
  `notify-rust` and adds `jiff` 1.1.1, `jiff-core` 1.1.1 and `jiff-static`
  1.1.1, and moves `termina`/`zip` to `windows-sys` 0.101.0. Dependabot
  rebased the branch onto `da28125`; PR CI `50753454661` passed all jobs plus
  the aggregate, Dependency review `50753454632` and Rust advisories
  `50753454634` passed; merged as `1f5b270`, with master CI `50755150070`
  and CodeQL `50755150041` passing. No local cargo build/test and no device
  were involved.
- **TypeScript 7.1.2 blocked (PR #117, closed):** Dependabot's
  `typescript` 5.9.3 -> 7.1.2 PR failed the `editor` job in CI
  `50745860535` because `npm ci` hits ERESOLVE: `typescript-eslint` 8.76.0
  (latest stable; canary 8.76.1-alpha.23 has the same constraint) declares
  peer `typescript >=4.8.4 <6.1.0`. `.github/dependabot.yml` now ignores
  semver-major `typescript` updates for `editors/vscode` (I-247); the
  extension stays on 5.9.3 until typescript-eslint supports TypeScript 7 and
  a deliberate migration passes CI. PR #117 was closed unmerged; no device
  was involved.
- **mdns-sd 0.23.1 (PR #121, merged `0c16e61`):** workspace `mdns-sd` moved
  0.21.6 -> 0.23.1. The 0.23.0 release changed subtype browsing semantics
  (primary service browsing is unchanged; Impresario browses primary
  `_remotepairing-manual-pairing._tcp.local.`, `_adb-tls-connect._tcp.local.`,
  `_adb-tls-pairing._tcp.local.` and `_adb._tcp.local.` services and does not
  use subtypes), so no source changes were needed. PR CI `50759015548` passed
  all jobs plus the aggregate, Dependency review `50759015329` and Rust
  advisories `50759015328` passed; merged as `0c16e61`, with master CI
  `50760807220` and CodeQL `50760807141` passing. No local cargo build/test
  and no device were involved.
- **ureq 3.6.0 blocked (PR #122, closed):** Dependabot's `ureq` 2.12.1 ->
  3.6.0 PR failed `clippy`, `cargo test` and `windows (release build)` in CI
  `50759028491`: `impresario-clients/src/tizen_cert.rs` uses the removed
  `into_reader` and `RequestBuilder::set` methods, and `impresario-master`
  has the same 2.x `AgentBuilder`/`set`/`into_reader` calls. ureq 3.6 also
  defaults rustls to `aws-lc-rs`, adding `aws-lc-rs`/`aws-lc-sys`/`cmake` to
  the lockfile contrary to the ring-only/no-CMake policy (I-246).
  `.github/dependabot.yml` now ignores semver-major `ureq` updates (I-248);
  PR #122 was closed unmerged and `ureq` stays pinned at `=2.12.1`. No local
  cargo build/test and no device were involved.

## Live three-TV inspector validation (2026-12-20)

All three configured TVs were reachable and validated with CI artifacts only
(no local build): the `impresario-windows-x64` artifact from master CI run
`50498073262` at `72ade0d` (`impresario.exe` SHA256
`040E4AAEC4CD87719E23E50B063036097065319B6A2B7950E8AED2AC5B92AF7D`, version
1.0.0; `impresario-connector.exe` SHA256
`A7156DB2CDE792136B02DE2807F84A031E8064BBD45D2B2AD1548DAAB00EE7DE`), and
the `impresario-android-agent` APKs from the same run supplied via
`IMPRESARIO_ANDROID_AGENT_APK`, `IMPRESARIO_ANDROID_AGENT_TEST_APK` and
`IMPRESARIO_ANDROID_STUB_APK`. An initial Android TV attach that picked up
pre-existing local Gradle debug APKs was discarded; all Android results below
use the CI agent artifact. Evidence:
`target/device-setup/live-20261220/evidence/` (ignored).

- **Tizen TV `192.168.93.17` (`samsung-tv`):** UA55CU8500UXSA, Tizen 9.0, DUID
  `P7CIFS3MU3C26`, 905 apps; `device check` passed with only
  `IMP-SIGN-002` warning. Inspector attached `stc-tv`
  (`aMu5lvXNXE.JawwyTV`) on the STC TV login screen: 53 nodes rev 3,
  `degraded: []`; `role=button[name="Explore"]` was unique, visible and
  stable; D-pad `right` input passed; `/api/screenshot` returned a 1920x568
  PNG (926,398 bytes), unlike the `NO_SCREENSHOT` seen on 2026-12-17.
  Cross-app re-attach remains failed/unverified: `/api/app` with `youtube`
  returned 409 `APP_SWITCH_REQUIRES_ATTACH` as designed, `/api/attach` with
  `youtube` returned 503 `DEVICE_ERROR` (`SDB authentication failed: SDB I/O:
  early eof`), and the first `stc-tv` re-attach returned 503 os error 10054.
  After `device check` and a retry, `stc-tv` re-attached (7 nodes) and detached
  cleanly.
- **Apple TV `192.168.93.19` (`appletv`):** AppleTV6,2, tvOS 26.6.1 `23L781`,
  UDID `1145997adadd761e5d0f48a33f8666e24c4d9491`, DDI mounted, `device check`
  passed. `~/.impresario/apple/products/current` was switched from the iOS
  product set to `tvos-8ef4b84` (the prior iOS set preserved as
  `current-ios-backup-20261220`); signing profiles expire
  `2026-12-20T10:12:56Z`, so further tvOS device work needs renewal. Device-first
  attach (no app) succeeded on the Settings/Network screen (51 nodes).
  `/api/app` launch of `stc-tv` (`net.gadm.tv`) opened the STC TV login screen
  (59 nodes rev 4); `testid=jawwy.PreSignUpLoginVC.exploreButton` and
  `role=button[name="Explore"]` were unique and the testid locator verified
  unique/visible/stable; D-pad `down` input passed; screenshot was a 1920x1080
  PNG (2,271,392 bytes). `/api/system` `settings` opened Settings (98 nodes
  rev 9), `/api/app` launch returned STC TV (59 nodes rev 12), and the session
  detached cleanly.
- **Android TV `192.168.93.22` (`androidtv`):** G03_4K_GB, Android 11,
  1920x1080; stale `com.impresario.agent.test`, `com.impresario.agent` and
  `com.impresario.stub` packages were uninstalled, and `device check` passed
  with the CI APKs. Inspector attached `stc-tv` (`com.intigral.jawwytv`,
  STC TV login) at 41 nodes rev 3 with
  `bridge_endpoint: 127.0.0.1:53391` (Flutter Layer B status field from #104).
  `testid=jb_explore` (unique `e33`, visible/stable) and
  `role=button[name="Continue"]` were unique; D-pad `down` input passed; the
  screenshot was a 960x540 PNG (868,446 bytes). `/api/system` `notifications`
  opened the notifications panel (53 nodes rev 5), in-session
  `/api/app {"app":"stc-tv","op":"activate"}` returned STC TV, `/api/system`
  `settings` opened Android TV Settings (48 nodes rev 9, "Network & Internet"),
  `activate` returned STC TV (41 nodes rev 11), and the session detached
  cleanly. This confirms the `system_actions` capability advertised by
  `/api/status` on the current agent.
- **Scope:** device API/session validation only. At that point the Tizen
  2026-12-17 live Playwright UI pass was the only browser-shell run; there had
  been no browser-shell pass on Apple/Android, no screen-reader pass, and no
  signing/install claim. Full detail and remaining gaps: `INSPECTOR.md` §8.1,
  RD-7 and INS-R15.

## Dependabot #98–#103 and p256 0.14 migration (2026-12-20)

The open dependency PRs were updated onto current `master` one at a time and
squash-merged in order after their CI passed (all jobs plus the aggregate,
Dependency review and Rust advisories):

- #98 `typescript-eslint` 8.76.0 in `editors/vscode` -> `8368855` (PR CI
  `50500790789`, Dependency review `50500790773`, Rust advisories
  `50500790775`).
- #99 `eslint` 10.17.0 in `editors/vscode` -> `41e49f8` (PR CI `50608536890`,
  Dependency review `50608536801`, Rust advisories `50608536741`).
- #100 `taiki-e/install-action` 2.91.3 -> `8610593` (PR CI `50609830994`,
  Dependency review `50609830976`, Rust advisories `50609831090`).
- #101 `actions/upload-artifact` 4 -> 7 -> `70dcedf` (PR CI `50610916973`,
  Dependency review `50610916977`, Rust advisories `50610917021`).
- #102 cargo minor-patch group (tokio 1.54.2; tonic, tonic-prost and
  tonic-prost-build 0.14.11; tracing 0.1.45; tracing-subscriber 0.3.24; tar
  0.4.47; p12-keystore 0.4.3) -> `7faf9e1` (PR CI `50611682199`, Dependency
  review `50611682141`, Rust advisories `50611682124`).
- #103 `p256` 0.13.2 -> 0.14.0 with the code migration below -> `9ee0bd6`
  (PR CI `50612742942`, Dependency review `50612742902`, Rust advisories
  `50612742971`).

`p256` 0.14 uses the `signature` 3 / `pkcs8` 0.11 / `spki` 0.8 traits while
`rsa` 0.9 and `p384` 0.13 still use the `signature` 2 / `pkcs8` 0.10 / `spki`
0.7 family, so both families now coexist explicitly.
`crates/impresario-clients/src/tizen_sign.rs` imports the p256 pkcs8/spki and
signature hazmat traits under aliases (`P256DecodePrivateKey`,
`P256DecodePublicKey`, `P256EncodePublicKey`, `P256PrehashSigner`,
`P256PrehashVerifier`) and calls them for P-256 key parsing, SPKI encoding,
`sign_prehash` and verification; the emitted signature remains raw `r||s`.
`crates/impresario-apple-auth/src/dev/app_store_connect.rs` generates its test
key with a fixed `SecretKey::from_slice(&[7u8; 32])` instead of
`rand::rngs::OsRng` because the p256/rsa rand_core versions differ. The
`Cargo.toml` comment now documents both trait families. Local scoped
`cargo check -p impresario-clients -p impresario-apple-auth --tests --jobs 1`
passed as a hint only; CI was the gate. No device was involved in these
dependency changes.

## apple-codesign object features drop ruzstd advisory (2026-12-20)

The vendored `apple-codesign` crate declared `object` 0.36.7 with
`features = ["write"]` but left default features on, so `object`'s default
`read` and `compression` features pulled `ruzstd` 0.7.3 (RUSTSEC-2026-0344)
and `twox-hash`. `apple-codesign` uses only the object write-side Mach-O types
(`macho_builder.rs`, `macho.rs` `BuildVersionCommand`/`U32`/`bytes_of`) and
parses Mach-O with `goblin`, so `vendor/apple-codesign/Cargo.toml` now sets
`default-features = false` while keeping `features = ["write"]` (I-244,
`vendor/apple-codesign/PATCHES.md`). `Cargo.lock` drops `ruzstd` and
`twox-hash` (21 lines; no other workspace crate depended on ruzstd), and
`.cargo/audit.toml` removes the RUSTSEC-2026-0344 entry (4 -> 3 accepted
advisories: crypto-bigint 0.5.5 via apple-codesign/p256 0.13,
curve25519-dalek 4.1.3 via libadb/spake2, and rsa 0.9.10 via
apple-codesign/idevice/libadb plus the direct Tizen pin). Local scoped hint:
`cargo check -p apple-codesign --locked --jobs 1` finished and
`cargo tree --workspace --locked -i ruzstd` reports no package; CI's workspace
tests and Rust advisories job are the gate. PR #107 CI `50652821592` passed all
jobs plus the aggregate, Dependency review `50652821661` and Rust advisories
`50652821573`; merged as `708a7eb`, with master CI `50654169314` and CodeQL
`50654169292` passing. No device was involved.

## apple-codesign p256 and p384 0.14 migration (2026-12-20)

The workspace `p384` and vendored `apple-codesign` `p256` moved to 0.14.0
(I-245), removing `elliptic-curve 0.13.8` and `crypto-bigint 0.5.5`
(RUSTSEC-2026-0387) from `Cargo.lock`. `Cargo.toml` pins `p384 = "=0.14.0"`,
and `crates/impresario-clients/src/tizen_sign.rs` imports p384's pkcs8 0.11
and signature 3 traits under explicit aliases like p256; RSA remains on
`rsa` 0.9's signature 2 / pkcs8 0.10 family and the emitted ECDSA signature is
still raw `r||s`. `vendor/apple-codesign/Cargo.toml` moves `p256` to 0.14.0
and drops the direct `elliptic-curve` dependency; `src/cryptography.rs`
replaces the generic elliptic-curve 0.13 `InMemoryEcdsaKey<C>` wrapper with a
concrete `p256::SecretKey` wrapper, parses EC PKCS#8 through
`p256::SecretKey::from_sec1_der`, and re-emits p256's PKCS#8 bytes as a
`pkcs8` 0.10 `SecretDocument` so `x509-certificate` 0.24 signing-key-pair
interop and the test-vector DER output are unchanged. `Cargo.lock` drops 11
packages with no additions (base16ct 0.2.0, crypto-bigint 0.5.5, ecdsa 0.16.9,
elliptic-curve 0.13.8, ff 0.13.1, group 0.13.0, p256 0.13.2, p384 0.13.1,
primeorder 0.13.6, rfc6979 0.4.0, sec1 0.7.3), and `.cargo/audit.toml`
removes RUSTSEC-2026-0387 (3 -> 2 accepted advisories: curve25519-dalek 4.1.3
and rsa 0.9.10). Local scoped hints: `cargo test -p impresario-clients
--locked --jobs 1 ecdsa_p256_and_p384_profiles_sign_and_verify` passed, and
`apple_codesign_ecdsa_p256_key_roundtrip` in
`crates/impresario-apple-device/src/sign.rs` pins the exact secp256r1 PKCS#8
roundtrip, public key and `InMemorySigningKeyPair` roundtrip in workspace CI;
`cargo fmt --all -- --check` is clean. CI's workspace tests and Rust
advisories job are the gate. PR #108 CI `50655284023` passed all jobs plus the
aggregate, Dependency review `50655283994` and Rust advisories `50655284178`;
merged as `ecaf1fa`, with master CI `50656698644` and CodeQL `50656698672`
passing. No device was involved.

## rustls 0.23.49 stays on the ring provider (2026-12-20)

`rustls` moves from 0.23.46 to 0.23.49 (I-246, SEC-R3), picking up the 0.23.47
security fixes and clearing the rustls ignore from `.github/dependabot.yml`.
rustls 0.23.48 deprecated `rustls::crypto::ring::default_provider()` in favour
of aws-lc-rs (ring has no post-quantum key exchange) and 0.23.49 deprecated the
implicit-provider builders. The workspace deliberately stays on ring:
`libadb`, `russh` (ring avoids its aws-lc default's NASM requirement on
Windows, I-99) and reqwest 0.12 already compile ring, while aws-lc-rs would add
a CMake/C native build to every Rust target (the Windows host lacks CMake, and
CI's Windows/Linux jobs and the macOS universal release would all need it)
for the workspace's HTTPS calls. `init_tls()` in
`crates/impresario-apple-auth/src/lib.rs` keeps installing the ring provider
under `#[allow(deprecated)]` with the revisit conditions recorded beside it and
in `Cargo.toml`. `Cargo.lock` changes only the `rustls` version/checksum
(0.23.46 -> 0.23.49); no advisory count changes (`.cargo/audit.toml` stays at
2 entries: curve25519-dalek 4.1.3 and rsa 0.9.10). Local scoped hint:
`cargo check -p impresario-apple-auth --locked --jobs 1` and
`cargo clippy -p impresario-apple-auth --all-targets --locked --jobs 1 --
-D warnings` passed; CI's clippy and workspace tests are the gate. PR #109 CI
`50656883946` passed all jobs plus the aggregate, Dependency review
`50656883859` and Rust advisories `50656883888`; merged as `b6c7a25`, with
master CI `50658011487` and CodeQL `50658011380` passing. No device was
involved.

## Flutter bridge host UI hint (2026-12-19)

`/api/status` (`status.bridge_endpoint`) and `/healthz` now report the resolved
Flutter Layer B bridge endpoint (`host:port`) when one was configured or
forwarded for the attachment; `null`/absent means Layer A only.
`FlutterLayerB::endpoint()` exposes the endpoint with a unit test, and the SPA
shows the active acquisition layer and resolved endpoint in the device card and
Session tab. The mock inspector gained a `flutter` scenario and
`tests/flutter-bridge.spec.mjs` covers Layer B (`layer: "b"`,
`bridge_endpoint: "127.0.0.1:7312"`) and the default Layer A session showing no
bridge hint; the default status shape is unchanged, so the Linux visual
baselines are unaffected. Host/mock evidence only: SPA `npm run check` and
`npm run build`; inspector-ui `npm run check` (110 `byId` refs / 123 ids,
asset contract PASS); inspector-ui `npm test` ran 20 tests (18 passed locally
on Windows, 2 Linux-only visual skipped); `cargo fmt --all -- --check` passed.
PR #104 CI `50496181508` passed all jobs plus the aggregate and merged as
`72ade0d`; master CI `50498073262` and CodeQL `50498073263` passed. No
physical-device acceptance is claimed.

## VS Code minimum and API types moved to 1.150 (2026-12-19)

The VS Code extension now declares `engines.vscode: ^1.150.0` and pins
`@types/vscode` 1.150.0 (I-242), clearing the `@types/vscode`/`engines.vscode`
part of SEC-R3; the dependabot ignore remains because the two move together.
No extension code changed. Local `npm run check` (strict `tsc --noEmit` + ESLint)
and `npm audit --audit-level=high` passed in `editors/vscode`; the editor CI job
(which rebuilds the WASM service, runs the corpus/extension-host tests and
packages the VSIX) is the verification gate. yaml-edit, rustls and setup-swift
remain open in SEC-R3.

## MCP keyboard-hide input (2026-12-19)

`impresario mcp` now exposes `inspector_hide_keyboard` (no arguments), which
posts `POST /api/input {"kind":"keyboard"}` through the attached inspector and
returns the normal revision/view envelope. This closes the MCP-side gap that
previously required a `.scene` `keyboard hide` run via `impresario_run`; it is
not the back key and platform behavior/wire errors are unchanged. The catalog
is 43 tools (21 workspace/run/resident + 22 `inspector_*`); the local AI
inspector-act toolset has 7 tools. Covered offline by the MCP definitions count
test and a new `tests/mcp_stdio.rs` fake-inspector test that asserts the tool
is listed and sends exactly `{"kind":"keyboard"}`. No physical device was
contacted; device keyboard-hide acceptance remains deferred (AI-D5).

## Dependabot rescan (2026-12-16)

Dependabot's rescan of `master` now reports two open moderate alerts instead of
one: `rsa` #31 (`Cargo.lock`, SEC-R4, unchanged) and the new `semver` #36
(ReDoS GHSA-rfgr-cjwv-66j6, `editors/vscode/package-lock.json`, 7.8.5). Unlike
the earlier editor advisories, a fix is published: `npm view semver version`
reports 7.8.6 and local `npm audit` says `npm audit fix` is available. The
editor's blocking `npm audit --audit-level=high` gate still passes, so this is
a tracked follow-up (override `semver` to 7.8.6, then re-run the editor job),
not an inspector or release blocker.

**2026-12-17 update:** PR #87 (`70aa19c`) added the semver 7.8.6 override and
cleared alert #36 (the full editor `npm audit --audit-level=high` gate is
clean). Its post-merge CodeQL run `49998694241` opened alert #41
(`js/unvalidated-dynamic-method-call` in `tests/inspector-ui/mock-server.mjs`);
PR #88 (`5a263cf`) replaced the scenario map call with literal branches, master
CI `50003548743` and CodeQL `50003548554` passed, and alert #41 is `fixed`
(open CodeQL alerts: 0). The only open Dependabot alert is `rsa` #31 (SEC-R4).

## sha2 0.11 migration (2026-12-13)

#48 bumped the workspace `sha2` to 0.11.1 and merged as `716d585` after CI
`49096829834` passed all jobs plus the aggregate. `tizen_sign` now takes SHA-2
from `rsa` 0.9's re-export because its PKCS#1 v1.5 `SigningKey`/`VerifyingKey`
types are generic over digest 0.10; the Tizen golden vectors still pin the
signatures. The inspector's scene revision formats the digest by hand because
digest 0.11 no longer implements `LowerHex`. The lock still carries `sha2`
0.10.9 and `rsa` 0.9.10 transitively through `apple-codesign`, `idevice` and
`libadb`, so migrating our direct RSA code to 0.10 remains separate work.

## CodeQL leaves pull requests (2026-12-14)

Every PR showed a passing `Code scanning results / CodeQL` check warning
`1 configuration not found` for `/language:rust`. The JavaScript/TypeScript and
Actions analyses create the check and finalize it in about three seconds; the
Rust analysis uploads about ten minutes later and the check never recomputes
(github/codeql-action#4308). Master and the PR merge ref had identical
`analysis_key`, category and environment. Deferring all uploads to a final
publish job cut the window to about two seconds (run `49242097893`), but the
check still completed between deliveries. A single atomic SARIF upload would
change the per-language `environment` metadata, and default setup would drop the
repository's `paths-ignore`.

PR #63 removes the `pull_request` trigger (I-231). At head `a08e8d6` the only
runs were Dependency review `49244611302`, CI `49244610868` (all jobs plus the
aggregate) and the advisory audit `49244610877` — no CodeQL workflow. CodeQL
still runs on `master` pushes, the weekly schedule and manual dispatch with
`cancel-in-progress: false`, keeping the three configurations current; it
remains a Security-tab signal, not a merge gate.

## Security audit triage (2026-12-14)

The 44 open security findings were triaged after the dependency queue merged:
35 CodeQL alerts and 9 Dependabot alerts. Of the CodeQL alerts, 19 were fixed
in PR #64 and 16 were false positives and were dismissed with per-alert
rationales. At triage time the 9 Dependabot alerts were upstream-blocked
(SEC-R2 minimatch/glob, SEC-R4 `apple-codesign` zip/rsa, SEC-R5
`curve25519-dalek`); PR #70 later closed 8 of them (see below).

Dismissed (Security -> Code scanning -> Closed): 6
`rust/hard-coded-cryptographic-value` (three test-fixture passwords and three
zero-initialized buffers filled from the keyring/RNG), 8
`rust/cleartext-logging` (certificate/profile metadata, status flags and error
text; no secret is logged at any of the eight sites), 1
`rust/weak-sensitive-data-hashing` (SHA-256 is the protocol-defined SRP-6a
input, not password storage) and 1 `rust/log-injection` (test-only panic
message).

PR #64 (merged as `3845d8b`) fixed the 19 real alerts:
`js/incomplete-sanitization` at `editors/vscode/src/extension.ts:1176` now uses
host-shell quoting in `src/shell.ts` with Node unit tests, `apple-xcode.yml`
declares `permissions: contents: read`, and the 15 unpinned third-party action
refs in `ci.yml`, `release.yml` and `dependency-audit.yml` are pinned to commit
SHAs with version comments. CI run `49255078017` passed all jobs plus the
aggregate and Apple Xcode `49255077931` passed both jobs. The master CodeQL run
`49258773470` at `3845d8b` closed the 19 fixed alerts and left open CodeQL at
0: 20 alerts are fixed overall (alert 14 predates this pass) and 16 are
dismissed. The 9 Dependabot alerts remained at triage time.

## Dependabot alert remediation (2026-12-14)

PR #70 (squash-merged as `92ed35d`) closed 8 of the 9 open Dependabot alerts.
Dependabot re-scanned `master` and left only `rsa` #31 (`Cargo.lock`,
GHSA-c38w-74pg-36hr, medium); #20/#21/#22 (zip), #32 (rsa manifest), #5/#7
(glob) and #9/#12 (minimatch) closed at 18:29:57-18:29:58Z.

- zip #20 (critical), #21 (high), #22 (medium): `vendor/apple-codesign` is the
  published apple-codesign 0.29.0 with `zip` optional and pinned to `=9.9.0`,
  `dep:zip` on `notarize` and `ZipError` gated on notarize (I-233; the user
  approved the recorded MPL-2.0 exception). `Cargo.lock` has only zip 9.9.0 and
  no zip edge from apple-codesign; the six zip RUSTSEC entries left
  `.cargo/audit.toml` (now 4 entries / 4 IDs).
- rsa #32: the unused direct `rsa` dependency was removed from
  `crates/impresario-apple-auth/Cargo.toml`.
- glob #5/#7/#9/#12 (dev-only): npm overrides in `editors/vscode/package.json`
  force mocha's glob to ^14.0.6 and mocha/vsce minimatch to ^11.0.13 (I-234);
  `npm audit` reports 0. The full `npm audit --audit-level=high` now blocks in
  the main CI editor job, and the separate advisory editor job was removed
  (I-235; closes SEC-R2).
- Remaining: rsa #31 via apple-codesign, idevice, libadb and the Tizen/Apple
  signing code (rsa 0.9.10; RUSTSEC-2023-0071 allowlisted under SEC-R4).

Evidence: PR #70 CI run `49358369647` (all jobs plus the aggregate; the first
Android attempt failed resolving the Kotlin Gradle plugin and the rerun passed),
dependency audit run `49358369175`, dependency review `49358369171`; master CI
`49360877523` and CodeQL `49360877471` at `92ed35d`. No local Rust result is
claimed; the scoped local checks were hints only.

Follow-up version PRs merged on 2026-12-14: #71 (`48a1b62`) moved
`android-actions/setup-android` from 3.2.2 to 4.0.4 (commit-pinned `be39fa8`,
Node 24) and #72 (`982a65d`) moved `roxmltree` 0.21.2 to 0.21.3. Both passed
CI plus the aggregate (`49366088734`, `49368485204`), dependency audit
(`49366088809`, `49368485159`) and dependency review (`49366088819`,
`49368485467`); master CI `49370754505` and CodeQL `49370754677` passed at
`982a65d`. #73 (`md-5` 0.10.6 -> 0.11.0) was rebased onto `982a65d`, passed
CI plus the aggregate (`49371185773`), dependency audit (`49371185686`) and
dependency review (`49371185659`), and merged as `cbb74bb`. The lock keeps
md-5 0.10.6 for the Apple stack while the workspace pin uses 0.11.0. No
Dependabot PRs remain open.

Alert #31 was re-checked on 2026-12-14: `rsa` 0.9.10, medium, runtime,
`Cargo.lock`, GHSA-c38w-74pg-36hr / CVE-2023-49092 (RUSTSEC-2023-0071,
"Marvin Attack: potential key recovery through timing sidechannels"), first
patched in rsa 0.10.0. The lock carries rsa 0.9.10 through apple-codesign
0.29.0 (still latest, requires `^0.9.7`), idevice 0.1.68 (still latest,
requires `^0.9`) and libadb 0.6.0 (libadb 0.9.0 still requires `^0.9`), plus
the direct `=0.9.10` pin used by `impresario-apple-device` (provisioning and
key/certificate handling) and `impresario-clients` (Tizen SDB auth and
signing). The advisory requires a network-observable RSA private-key timing
oracle; rsa 0.9 is used here for signing/key handling with no RSA decryption
oracle exposed. Clearing the alert needs the breaking rsa 0.10 migration and
upstream releases (SEC-R4), not a lockfile bump; `rsa` stays ignored in
`.github/dependabot.yml` until then.

## Security and dependency automation (2026-12-11)

I-224 adds the checks that fit this repository: CodeQL for Rust
(`security-extended`), JavaScript/TypeScript and Actions
(`security-and-quality`); PR dependency review that fails newly introduced
HIGH/CRITICAL advisories; weekly grouped Dependabot with a limit of two open PRs
per ecosystem; and a weekly/manual advisory audit. Direct pushes to `master`
remain normal and CodeQL findings are a Security-tab signal, not a merge gate.

Verified in GitHub Actions (no local CodeQL run; Docker is unavailable on this
host):

| Check | Evidence | Result |
|---|---|---|
| Main CI at `725a926` | run `48260044195` | all 10 jobs plus the aggregate gate green |
| Main CI at `5ec1ebd` | run `48263430360` | all jobs green after one Android rerun (transient Kotlin plugin resolution) |
| CodeQL at `725a926` / `5ec1ebd` | runs `48260044191` / `48263430350` | Rust, JavaScript/TypeScript and Actions all green |
| Apple Xcode at `5ec1ebd` | run `48263430456` | both jobs green |
| Dependency review | runs `48264897739`, `48263949163`, `48263660354` | green on Dependabot PRs |
| Advisory audit | dispatch `48277674333` | editor job green; Rust job failed on the tracked baseline |

Current posture: production editor dependencies pass
`npm audit --omit=dev --audit-level=high` in the main CI editor job. At
`5ec1ebd`, the Rust lockfile had 33 `cargo audit` entries / 24 unique RUSTSEC
IDs and the editor dev tooling had 14 entries (10 moderate, 3 high, 1 critical);
both are tracked as
SEC-R1/SEC-R2 and are advisory, not aggregate-gate blockers. Automated security
fixes were off at that point and were enabled later (see below). Dependabot's
first run opened 16 PRs and flooded Actions; the limit is now two per ecosystem
and push triggers are limited to `master`. Upload-artifact v7 (`#19`), the Gradle group
(`#20`), the npm group (`#22`) and the reduced cargo group (`#23`) merged after
fully green checks; `#22`/`#23` ran CI `48774882127`/`48775186057` and CodeQL
`48774882168`/`48775186140` green, and `#23` carries the `rpassword` advisory
fix. yaml-edit, rustls and setup-swift v3 are held back with documented reasons
in SEC-R3; `@types/vscode`/`engines.vscode` moved together to 1.150.0 on
2026-12-19 (I-242).

## Rust advisory triage and PR-first workflow (2026-12-11)

SEC-R1 was triaged instead of left permanently red. At `83e3343` the audit
reported 15 entries / 15 unique IDs, down from 30/21 at `6116b51` and 33/24 at
`5ec1ebd`; a follow-up bump of the vendored `rustls-rustcrypto` to
`0.1.0-pre.0` removed the five `rustls-webpki` 0.102.8 entries and moved the
Apple TLS backend to webpki 0.103.16. The 10 remaining entries are all
inherited from `apple-codesign` 0.29.0 (latest upstream) and
`curve25519-dalek` 4.1.3; they are listed per ID in `.cargo/audit.toml` with
reachability notes and re-checked whenever the dependency graph changes. The
audit now runs on PRs, weekly and manually, passes on the known set and fails
on any advisory outside the allowlist. SEC-R4/SEC-R5 track the residual.

`master` is now protected and PR-first: changes go through a branch and a PR,
the `all checks` aggregate plus `Dependency review` and
`Rust advisories (cargo audit)` are required, and direct pushes (including
admin) are blocked. Dependency review, CodeQL and the advisory audit run on
every PR. Dependabot security updates and GitHub private vulnerability
reporting were enabled on 2026-12-11; grouped version updates moved to
temporary daily burst mode the same day (see below), and `.github/SECURITY.md`
now provides the reporting policy.

Evidence: CI `48785564631` at `83e3343` passed all 10 jobs plus the aggregate
gate; CodeQL `48785564781` passed Rust, JavaScript/TypeScript and Actions. The
pre-fix audit `48785582659` reported exactly 15 entries / 15 IDs. No local
Rust build or CodeQL run is claimed.

Follow-up (same day): six security/dependency PRs merged through the protected
gate (#24 `f16a9ef`, #26 `dea6d0c`, #27 `4a203a9`, #28 `adedcd7`, #29
`ea1e702`, #25 `343c276`). The Rust audit passed on every PR head, for example
`48803378702` on #25. Dependabot alerts fell from 31 to 9: the five Rust
alerts are the SEC-R4/SEC-R5 upstream blockers (`apple-codesign` zip 2.6.1 and
rsa 0.9.10, `curve25519-dalek` 4.1.3) and the four npm dev alerts are SEC-R2.
Version updates run in temporary burst mode (daily 15:30 UTC, 10 PRs per
ecosystem) until that backlog drains.

Two CI fixes came out of the gating: `buf-setup-action` now receives
`github.token` because two `proto` failures were anonymous GitHub API rate
limits, and CodeQL only cancels PR runs so default-branch analyses finish.
The cancelled Rust analyses had surfaced as a code-scanning configuration
error; the latest analyses on `master` report no error.

## Historical priority log (2026-11-04) - archived

Historical development log kept for evidence. Current priorities and open gaps
are the top summary, `AGENTS.md` "Next"/"Current state", `REMAINING-TASKS.md`
and the newer dated sections above.

The breaking 1.0.0 pre-release is merged to `master` and its final code CI is
green (see the 1.0.0 section below). The 2026-10-29 TV hardware window closed
the LG/Tizen native install, launch, CDP and player-probe checks (HD-3/HD-4/
HD-7; see the hardware log below). The TASK-3 Phase 2 actor/group/audience/
stage-resolution slice is closed by I-162: the implementation was already on
`master`; focused core tests, the two-device mock E2E, the golden corpus and
the DSL/CLI/DEVICES/ERRORS documentation now cover it. CI run `41614462116` at
`97e5bff` passed all five jobs (Rust, Android, editor, Apple, Windows). A
follow-up editor slice (I-163/I-164) passes `groups:` into LSP/WASM diagnostics,
adds actor/group/audience/`For`/`Except` completion, and adds actor/group
hover plus stage implementation/audience hover; CI run `41629361789` at
`ed16a23` passed all five jobs (Rust, Android, editor, Apple, Windows). The
stage code-lens slice (implementation count and audience coverage) passed CI
run `41635032282` at `62cb329`, again all five jobs. The actor-aware stage
completion/coverage-quick-fix slice is committed at `3612faa`; CI run
`41638545622` passed all five jobs. The editor probe slice adds `Check:`
completion (statuses, platform-filtered DRM providers/properties and typed
values), probe-matrix hover (evidence class, expected confidence and reachable
sources) and detailed `IMP-DSL-013` provider/property/`source~` diagnostics; it
is committed at `adc0986`, with the test-expectation follow-up `18f723c`, and
CI run `41784834960` at `640d645` passed all five jobs (Rust, Android, editor,
Apple, Windows). I-167 records the slice. On 2026-11-04 the Apple TV deeper
media-probe portion of HD-1 was closed on `master` at `640d645` with the
Windows CLI from CI and the Apple Xcode artifact `41794616426`; the follow-up
coverage test and evidence docs are at `c999958`, green in `CI` `41811761100`
and `Apple Xcode` `41811761234`; I-168 and the Apple hardware log record the
evidence. The docs-only follow-up `10ab84f` is green in `CI` `41815172834`;
`Apple Xcode` is path-filtered to `agents/apple/**`, so it does not run for
docs-only commits. The resident-runner slice (I-169) is committed at `c15caa0`:
`schedule` and `watch` edit the global/workspace YAML losslessly, `service`
runs the per-user loop with pause/resume and autostart hooks, and
schedule/watch fires use the existing supervised job path. Core tests pin
validation, cron and DST; master tests pin schedule/watch editing and the
stopped-service surface; service unit tests pin backoff and retention. CI run
`41861343850` at `c15caa0` completed successfully with every job step
passing. The notification-routing follow-up (I-170) classifies
watcher/schedule outcomes, deduplicates identical failures inside
`throttle.same_failure_window`, emits one recovery event, and applies schedule
`notify.on` filters; it is committed at `3abf545`, and `CI` run `42015082751`
plus `Apple Xcode` run `42015082773` at `8ee6180` are green.
The notification-delivery follow-up (I-171) adds the layered
`notifications:` section (quiet hours, per-channel moving-window rate limits
persisted in `service/state.json`, and webhook URL endpoints), native OS toasts
through `notify-rust`, webhook POSTs through `ureq`, keychain-backed webhook
secrets with a headless environment override, `notify_delivery` event
recording, and the `notify list|open|secret` CLI. Core/CLI unit and integration
tests cover parsing, quiet-hour boundaries, rate-limit exhaustion/reset,
payload shape and a local webhook server; `CI` run `42256893964` at `c6d899d`
passed all five jobs. The resident-client follow-up (I-172) adds the
`service_status`, `schedules_list|add|remove|run_now` and
`watchers_list|start|stop|dumps` MCP tools plus the
`impresario://docs/scheduling` resource; `tests/mcp_stdio.rs` covers the joined
state, schedule editing, watcher controls, dump listing and a mock-agent
manual run, and `docs/SCHEDULING.md` is the embedded reference. The TUI
Resident screen (I-173) renders the same join read-only, refreshes every two
seconds while open and adds the Resident entry to the workspace menu and the
`/resident` slash command; CI evidence for I-173 is green in run `42418357707`
at `75e0c16`. The scheduler follow-up (I-174) resumes same-workspace state,
anchors the first recurring fire, honours missed fires configured while the
service was off, labels schedule/watcher jobs and filters dumps by
`on_failure.dump`. The watcher follow-up (I-175) re-reads the layered config on
every active iteration and makes `priority: low` yield to queued same-device
jobs; CI run `42452449971` at `8b1e39c` passed all five jobs. The no-gap lease
follow-up (I-176) implements D-39; CI run `42453321870` at `39b4ed6` passed all
five jobs. The heartbeat/version follow-up (I-177) adds a 500 ms heartbeat and
an exact runner-version handshake: status reports stale heartbeats and
restart-required runners, and `service start` restarts an old runner on upgrade;
CI run `42456577134` at `482e21c` passed all five jobs. The normal-report
retention follow-up (I-178) applies each watcher's `retention` limits to the
normal run reports of its iterations through a per-workspace index, pruning
dumps and reports as one newest-first pool; CI run `42471143488` at
`6332b31` passed every job in the granular workflow (I-179). The failure-policy
follow-up (I-181) makes only infrastructure-class failures advance watcher
backoff; test, unverifiable and successful iterations reset it, and
`treat_unreachable_as: test` keeps unreachable failures out of the backoff; CI
run `42479050266` at `9a293f6` passed all eight jobs. The resource-hygiene
follow-up (I-182) adds a fake-time runtime seam to the watcher loop, a 24 h
soak (1440 simulated iterations) proving bounded state, index and report
growth, and a repeated real mock-agent transport soak; CI run `42569938142`
at `85e3866` passed all eight jobs. The autostart follow-up (I-183) enables
the Linux systemd user unit with a persistent `default.target.wants` symlink,
adds the XDG fallback and runs the real Linux install/uninstall path in CI;
run `42637037358` at `1b25a77` passed all eight jobs.
The theatre coverage follow-up (I-184) adds a read-only stages × platforms
matrix to the TUI, fed by effective stage audiences in `tests --json`; it
flags configured devices whose platform has no implementation and is covered
by a unit test plus a render test. CI run `42649954267` at `9b94bb9` passed
all eight jobs. The MCP parity follow-up (I-185) adds `tags_list`,
`jobs_list`/`jobs_get` and the embedded `impresario://docs/probes` resource;
`tests/mcp_stdio.rs` covers tagged plays/acts/theatres/stages, active/all job
listing and the resource. The run-view probe evidence follow-up (I-186) carries
redacted `probe`, `reason` and `observed.*` details on `StepFinished`, renders
them under the step in the TUI run view and gives `unverifiable` its own `?`
state. The TUI probe support screen (I-187) is a read-only plan-time matrix built
from `impresario_core::probe::support`: one row per configured device with the
`showing`/`player`/`drm` reachability, strongest evidence class, property and
provider counts and each source's availability/reason. It never starts a live
session or contacts a device, refreshes on entry and `r`, and is covered by a
unit test plus a render test. CI run `42666377892` at `f4fd667` passed all eight
jobs for I-185/I-186; the first attempt failed only the pre-existing flaky
connector `fixture_suite_raw_backend` scroll timeout, and the failed-job rerun
passed. CI run `42671247165` attempt 4 at `40806c0` passed all eight jobs for
I-187; attempts 1-3 were cut short by the GitHub Actions outage rather than code
failures. The actor/group editor follow-up (I-188) adds `impresario group
add|set|remove|list` (alias `groups`) and an in-TUI Groups screen. Edits use
`yaml_edit` in place (a missing `groups:` block is appended) against the global
or workspace devices file so comments and ordering survive, then validate the
prospective merged layers: invalid names or
members, unknown actors and cross-layer cycles are rejected before writing.
`group list --json` and the screen report the winning layer, members, expanded
devices/platforms and per-group errors; the screen supports add (`a`), edit
(`Enter`/`e`), remove (`x`/Delete with confirmation) and reload (`r`), and runs
mutations through the CLI child process. Covered by `tests/definitions_cli.rs`
and TUI unit/render tests. CI run `42689682052` at `a8cfacd` passed all eight
jobs for I-188; the earlier attempts exposed only a private-method visibility
error and an unquoted `@group` member in an appended `groups:` block. The
actor/group rename follow-up (I-189) lets prepare-rename and rename run from
any actor or `@group` reference in a play: the workspace edit changes every DSL
reference plus the device `name:` value, group keys and group membership
references in the loaded global and workspace devices-config layers. It edits
`yaml_edit` node ranges so comments and ordering survive, re-parses the
prospective merged layers, and rejects invalid names, collisions, undeclared
or derived-only actors and cross-layer cycles. Covered by language unit tests
and an LSP rename test that checks both the play and the devices file. The
standalone extension now keeps the devices/apps path and text on the same file
when it falls back to the global config, so a rename edit can never target a
missing workspace file. CI run `42777506246` at `454308d` passed all eight
jobs for I-189; the earlier attempts exposed only a missing lock-file edge, a
leading-comment parse failure and two redundant casts. The optional tray icon is decided against (I-180).
Section 10 parity is complete: the live `impresario probe` command, the
`impresario_probe_inspect` MCP tool and the `evidence.json` bundle are
implemented (I-190), including report schema 3 and the HTML evidence table.
They are covered by mock-agent CLI/MCP tests; physical-device runs of the new
command remain deferred with the other hardware items. CI run `42811762496`
at `4be1243` passed all eight jobs. The first attempt at `81a9b77` failed
clippy and cargo test only because the inspect test helper `report` shadowed
the local `RunReport` binding (`babd025` renamed it to `probe_report`); the
docs-only `74e86e7` attempt then exposed a same-second newest-run flake in
`tests/mcp_stdio.rs`, fixed in `4be1243` by naming the run explicitly. Watcher
failure-dump bundles are now readable over MCP too (I-191):
`impresario_artifacts_list` and `impresario_artifact_get` take `watcher` plus
`dump` (both required, never combined with `run_id`) and confine every read to
`reports/watch/<watcher>/<dump>`; `tests/mcp_stdio.rs` lists and reads a
`dump.json` bundle and rejects partial or mixed selectors, with a resolver unit
test for traversal. Newest-run selection now skips non-timestamped directories
so the reserved `watch/` tree is never read as a run. CI run `42862609579` at
`fdb263d` passed all eight jobs. The embedded web console (I-192) adds
`impresario web`: a dedicated loopback port (default `127.0.0.1:7810`) serving a
single-page browser UI compiled into the binary, with guided start-up, runs,
tests, coverage, probe, groups, devices, apps, config, resident, docs and API
screens. It is a CLI client like the TUI: reads use the shared library
functions or CLI JSON, mutations spawn the executable under a curated action
allowlist, `probe --json` shares `inspect::outcome_json`, user paths are
canonicalized and confined (including symlink targets), and Host/Origin/
content-type checks block rebinding and CSRF. `impresario://docs/web` exposes
`docs/WEB.md` to MCP agents. Unit tests cover HTTP parsing, routing, the
allowlist, security checks and path confinement; `tests/web_cli.rs` drives the
real binary on `--port 0` against a `MockAgent`. CI run `42896141002` at
`68af918` passed all eight jobs after the first attempt exposed only two
compile errors. The interface was redesigned light-first (I-193) without
changing the I-192 contract: a warm off-white canvas, white cards, a teal
accent, inline SVG navigation and a new favicon; the topbar theme toggle
persists an optional dark theme in `localStorage` under `impresario.theme` and
defaults to light regardless of the OS. Runs now uses a full-width jobs table
with separate selected-job and reports cards, Probe uses a compact grid, and
responsive/reduced-motion rules cover narrow screens. Assets remain embedded
and CSP-compatible with no inline scripts or styles. Headless Edge previews at
1440×1100 and 390×844 covered every screen in light and dark;
`tests/web_cli.rs` now guards the theme contract. CI run `42969857112` at
`7455401` passed all eight jobs. LSP code actions
(including the stage-coverage quick fixes) and actor/group rename are in place.
The Element Inspector (`INSPECTOR.md`) is implemented and CI-green: run
`45356788456` at `d18c387` passed all eight jobs, and Apple Xcode run
`45356788584` generated the Swift wire and built tvOS/iOS unsigned. It adds the
`impresario inspector` Web UI/API on port 7311, the shared
`impresario-locator` grammar/matcher/synthesis crate,
`impresario-inspector-core`, additive unary `Inspector` RPCs plus the
`INSPECTOR` capability, byte-preserving scene preview/commit/undo and 20
`inspector_*` MCP tools. Web/webOS/Tizen acquisition is live over the
connector; Android acquisition is additive unary `Inspector` RPCs in the
UiAutomator agent; Apple acquisition runs in `AgentCore` behind the same
`AgentService`. The connector run path now executes canonical locator cells:
it resolves them against the same viewport snapshot and shared
`impresario-locator` matcher as the inspector, then rewrites to a unique CSS
handle (INS-R4; the raw suite is CI-verified and the chromiumoxide entry is feature-gated). Scene commits
re-resolve the written locator cell against the live snapshot and open scenes
are watched by SHA-256, with external edits delivered as SSE scene events
(INS-R6). File-lease run/inspector coordination is enforced (INS-R2): the
inspector keeps a separate lease and `inspector.run_conflict` downgrades it to
read-only, detaches it or refuses the run. Flutter Layer A detection landed on
2026-11-26 (the manifest `flutterEmbedding` marker, opt-in raw `framework`, and
a `FLUTTER_SEMANTICS_OFF` degradation when a detected tree has no usable
semantics; the SPA shows a banner for that reason). The opt-in Dart package
that supplies the Layer B in-app side landed on 2026-11-27
(`sdk/flutter/impresario_flutter`), and the Rust host adapter landed on
2026-11-29 (INS-6.2): it resolves an endpoint before launch, tries the
loopback bridge first, normalizes through the shared converter and falls back
to Layer A with backoff. Android forwards the bridge port automatically;
iOS/desktop use `IMPRESARIO_FLUTTER_BRIDGE`; web stays Layer A and the
connector now activates the semantics placeholder. CI run `46194818512` at
`7763eab` passed all nine jobs. Android on-device Layer B acceptance passed on the A51 on 2026-12-02; iOS/web pending.
Native Android/Apple locator
execution is implemented (INS-R4): the master resolves canonical cells against
the executor's inspector snapshot with the shared matcher and rewrites them to
the additive `NODE_REF`, which the agents resolve from their current/previous
capture revisions; the web path pushes changes through the INS-R3 binding.
Android hardware acceptance passed three consecutive 16-step runs
(`20261124-094207-f9bd`, `20261124-094224-7b37`, `20261124-094242-8168`) on the
Galaxy A51; tvOS hardware execution is pending profile renewal (the tvOS
profiles expired 2026-11-23 and the TV rejects `host.app` with `0xe8008015`, so
renewal needs an interactive `impresario account login`). CI run `45356788456`
at `d18c387` passed all eight jobs, including the new `proto` job and the
Windows release build. CI run `45336056795` at `ce00739` passed all eight
jobs, including the Windows release build and
`push_watch_reports_page_changes` against real Chromium. CI run `45235215047`
at `8cbea3c` passed all eight jobs, including the Windows release build and
`verification_reports_verified_warning_and_unavailable`,
`verification_warns_when_a_locator_is_ambiguous` and
`scene_watch_reports_external_changes_once`. CI run `45122513397` at `cabd15d`
passed all eight jobs, including the raw locator suite and the Windows release
build. INS-R12 closes the anti-breakage debt: CI adds a ninth `proto` job
(`buf lint`, plus `buf breaking` against the previous commit in a detached
worktree patched with the current config because the historical `buf.yaml`
is not valid v2), `crates/impresario-master/tests/handshake_matrix.rs` pins
the old/new executor matrix (a `1.0.0` executor without `INSPECTOR` still
passes, a future `1.x` with an unknown capability is tolerated, and a `0.x`
major mismatch is a `PROTOCOL` device error with exit 3), the connector gates
2,000-node p95 run-path locator resolution at 100 ms, and locator cells now
complete and hover through the shared `impresario-locator` vocabulary in the
pure service, the LSP and the VS Code/WASM corpus.
The inspector scene UI was reworked on 2026-12-08 into a direct, dialog-free
flow (layout superseded by the 2026-12-14 redesign below): the scene dock sat
at the right bottom, the scene picker searched by name/path and created scenes
inline, and a three-step composer added the selected element to a new or
existing row and auto-resolved column, with ranked/stability-badged locator
candidates and live match counts. Missing columns offered an add action,
several matching columns required an explicit choice, and replacing an occupied
cell required an inline confirmation. Row rename/remove and undo shared the
same preview → commit → verify path; no browser `prompt()`/`confirm()` remained.
A headless-Chrome smoke test against an in-memory mock API (14 checks,
including zero dialogs and zero console/runtime errors) passed locally; it was
replaced on 2026-12-16 by the committed Playwright suite. The TypeScript +
Preact + Vite migration completed on 2026-12-17 (I-240; INS-R14 / RD-6, PR #89).
The inspector UI was redesigned on 2026-12-14 as an enterprise workspace
(`INSPECTOR.md` §2): app bar, connection/remote rail, live stage, tabbed
inspector (Elements, Locators, Scenes, Session), details tabs, command palette,
shortcuts dialog, dark/light themes, responsive drawer and status bar; server
internals moved to the Session tab. `INSPECTOR.md` is now the single inspector
source of truth (`TASK-INSPECTOR.md` and `INSPECTOR-NOTES.md` retired; the
inspector section of `REMAINING-TASKS.md` migrated). Verified locally only:
`node --check`, the ID cross-check (110 refs / 115 ids, no missing/duplicates),
an asset-contract pin check, a 16-check headless-Chrome mock smoke and
dark/light captures in the ignored `target/inspector-smoke/`; the smoke was
replaced on 2026-12-16 by the committed Playwright suite (4 base specs in the
`inspector UI` CI job; the accessibility spec followed in #83). CI run
`49482297437` at `d39f001` passed all jobs
and the aggregate gate; dependency review `49482297489` and Rust advisories
`49482297737` passed; PR #76 merged as `9d5a288` on 2026-12-15. No device run
yet; RD-7 remains.

Agent-snapshot conversion is hardened (2026-11-24): `snapshot_from_proto` now
treats every executor payload as untrusted. It skips id-0, duplicate, cyclic,
missing-parent and over-depth nodes into `Snapshot.degraded[]` with `nodes[i]`
paths, enforces 5,000 nodes, depth 80, 4,096-character text and identifiers,
16,384-character `raw`, 1,024-character messages and 256 degraded entries,
clamps non-finite geometry and strips control characters while preserving
RTL/bidi text. The converter accepts children before parents and keeps a
parent-closed node cap. Ten unit tests plus a 128-case proptest
(`arbitrary_agent_payloads_are_total_and_well_formed`) cover malformed trees,
the limits, sanitization, JSON round-trip and compact rendering. CI run
`45392866814` at `df13adb` passed all eight jobs.
INS-R7/R8 are implemented in code (2026-11-25). The connector frame suite
(`frames.html` → `frames-inner.html` → `frames-deep.html`) asserts nested
parenting, top-level bounds, `raw.frame`, offscreen pruning, visibility,
locator click/type/focus, JS key dispatch into a focused frame control, the
focused snapshot and a coordinate tap through both frames; it runs on the raw
backend and, feature-gated, on chromiumoxide, with
`--allow-file-access-from-files` for `file://` frames. The SPA asset tests pin
the D-pad markup and its key bindings, `InspectorNodeTest` covers
`testIdFromResourceId`, and a converter test pins the focus model for all seven
platforms. CI run `45776126562` at `4dd3464` passed all eight jobs,
including `frame_suite_raw_backend` against real Chromium on Linux, the 74
default connector unit tests and all eight default integration tests; with
`chromiumoxide-backend` the connector has 79 unit and eleven integration tests,
whose locator/frame entries are feature-gated. Locally only formatting,
`git diff --check` and Node parses of both embedded ES5 scripts ran.
On 2026-11-15 the Android inspector passed on the Galaxy A51 and the Android TV:
the phone returned a 1080x2400 screenshot and accepted tap/type/back
(`echo:android-wifi-check`), scroll only moved when the scrollable node ref was
supplied (rows 0-12 to 17-29), and detach/reattach preserved the form; the TV
returned a 1920x1080 screenshot, scrolled its list, and recorded D-pad focus
(`Alpha` -> `Bravo`, `key=DPAD_DOWN`) and `Select` (`clicked=Alpha`).
On 2026-11-16 the same path was validated against a real release Flutter app
(`com.dooticketseg.app.staging`, version 0.1.0) on an Android 15 `ALI-NX1` at
`192.168.93.112`: Layer A semantics were visible (29 nodes at home, including
the bottom navigation and event sections), the screenshot was the native
1200x2652 PNG, tapping `Login` opened the form, and typing `flutter-user` into
the username box left `value: "flutter-user"` on a focused `text_box`. The
login form later passed the keyboard-hide acceptance as well: `keyboard` reduced
the IME screenshot from 173,401 to 120,161 bytes with the typed value intact,
and the Login submit button remained reachable after the hide.
Flutter detection landed on 2026-11-26. The Android driver reads the
`flutterEmbedding` marker from the installed app manifest (the release build
needs no instrumentation), so the staging build is classified without a
rebuild. `PackageManager.GET_META_DATA` is required: without it the metadata
bundle is null and the app silently reports `native`. Opt-in raw nodes now carry
`framework: "flutter" | "native"`, and a detected Flutter tree with no
addressable semantics emits a `FLUTTER_SEMANTICS_OFF` entry in `degraded[]`; the
SPA renders a `flutter-banner` for that reason and nothing for native apps or a
Flutter app that exposes semantics. Doo Staging exposes usable semantics (16
nodes on the welcome screen, 29 on the login form), so it correctly carries no
degradation and the banner is not shown there; the banner path is pinned by
asset tests. The downloaded CI Windows artifact from run `45813887017` at
`d3235ec` served `flutter-banner` and the `FLUTTER_SEMANTICS_OFF` logic and
reported `framework=flutter` for all 29 Doo Staging nodes with no degradation.
Those remaining Flutter gaps are limited to what needs app code: the installed
Doo Staging build does not ship `ImpresarioTag`/identifier testids, and its
release build has no VM service for widget-inspector enrichment. The opt-in
package now supplies the app-side pieces (`sdk/flutter/impresario_flutter`):
`Impresario.ensureSemantics()`, `ImpresarioTag`, viewport-pruned snapshots,
`ext.impresario.snapshot` and an optional loopback bridge. It requires Flutter
3.38/Dart 3.10; older versions use Layer A identifiers or the QA-only label
fallback. The package has an example, unit/widget tests and a `flutter` CI job
on Flutter 3.47.5; CI run `46049803499` at `feb54ce` passed all nine jobs. The
Rust host adapter (INS-6.2) now consumes the package bridge with Layer A
fallback, and the Flutter web connector activates the semantics placeholder
and reads `flt-semantics-identifier`; CI run `46194818512` at `7763eab` passed
all nine jobs. Widget enrichment (INS-6.3) is implemented in the package behind
`include_widgets`: the inspector poll opts in, nodes carry
`widget_type`/`widget_key`/`source_location`, the converter sanitizes them and
the Web UI/MCP expose them. It is debug/profile-only (source locations are
debug-only); the A51 harness returned `ElevatedButton` with its source location
on 2026-12-02. CI run `46198518421` at
`ecc817f` passed all nine jobs and the aggregate gate. Visual fallback
(INS-6.4) is implemented template-only: a screenshot rectangle becomes a
fragile normalized `region=` locator through `/api/visual/region` and MCP
`inspector_region_locator`, with no OCR or template hash; CI run `46589883191`
at `1441737` passed all nine jobs and the aggregate gate.

On 2026-12-01 the inspector was re-validated on the Galaxy A51 (`android-phone`,
192.168.93.76:38891) and the LG webOS TV (192.168.93.172). Android Layer A
returned 18 nodes in 42 ms and a 1080x2400 PNG (95,880 bytes); `testid`
suggest/verify passed, a ref tap focused the Text entry and typed
`hello android`, and detach/reattach passed. LG returned 28 nodes in 159 ms and
a 1920x1080 PNG (115,146 bytes), `id=stub_title` verified unique+visible, D-pad
focus/select worked, `region=0.0333,0.0407,0.3349,0.0556` reported fragile with
a tree available, and detach/reattach passed. T2-R3 check/install/uninstall/
check passed on both, with installed-signature evidence unsupported as designed;
the INS-R8 helper APKs, D-pad focus and `resource-id`→`testid` mapping passed on
the native stub, while Compose `testTagsAsResourceId` was not exercised.
On 2026-12-02 Flutter Layer B and visual acceptance passed on the A51 with the
disposable `impresario-layerb` harness (`com.example.impresario_layerb`): 11
nodes, `testid=counter.increment` suggested at 100 and verified unique+visible,
tap-by-ref `e6` changed `Count: 0` to `1`, enrichment reported `ElevatedButton`
and `main.dart:44:22`, `visual.open` reached the `ExcludeSemantics` page with no
leaked text, `region=0.0243,0.0923,0.7292,0.6927` was fragile with
`tree_available:true`, the screenshot was 1080x2400 (73,936 bytes), and
detach/reattach returned on Layer B. A cold `--app impresario-layerb` launch
also passed. That run exposed an Android-agent bug: a Layer B-only attachment
never captured Layer A, so the pixel ratio stayed at 1 and taps used logical
values as pixels; `d930736` falls back to `displayMetrics.density` with JVM
tests, and CI run `46879084323` passed all nine jobs and the aggregate gate.
The Honor `.55` device remains limited by PowerGenie and a UiAutomation
app-launch crash and was not used for the final acceptance; iOS/web Layer B
was untested at that point (iOS Layer B passed 2026-12-23 and Flutter web
Layer A host-browser acceptance passed 2026-12-18; see the current summary).

Roles are limited to what the app's `Semantics` declares
(bottom-nav labels arrive `generic`). That Honor device
force-stops the instrumented agent every 60-90 seconds even with notifications,
the deviceidle whitelist, the active standby bucket, background appops and
`hsm_powermanager 0`; short bursts or a reattach are required. Android's
`uiautomator dump` is killed (`exit 137`) on the Flutter tree; Impresario's own
capture succeeds. The Apple TV inspector returned 30 nodes and a 1920x1080 PNG,
passed D-pad focus/Select and `scroll down` (rows 0-8 to 4-15), and passed
detach/reattach; `type` still fails because `XCUIDriver.inspectorType` taps the
field, which tvOS rejects, while the run path already uses focus + Select.
On 2026-11-15 the iPhone inspector passed over Wi-Fi on the `c3c0b74` Windows
artifact (CI `43644830430`, Apple Xcode `43644830416`) against `iPhone13,2`,
iOS 18.7.8 build 22H352 at `192.168.93.14`. `impresario inspector` attached to
the launched `com.impresario.stub` app (`attached: true`, 32 nodes, `rev: 1`)
without a manual `POST /api/attach`; the compact snapshot carried 32 nodes;
`/api/screenshot` returned the native 1170x2532 @3x PNG (106,986 bytes, scale
100); `/api/events` emitted `hello` plus a full snapshot at 331-441 ms. Tapping
`Text entry` navigated to the text scene, typing `wifi-check` produced
`echo:wifi-check`, the iOS back button returned Home, `Scroller` scrolled to
`row 14`+, and detach/reattach cleared then restored the attachment at `rev: 8`
with Home reloaded. Attach is I-194; the bulk snapshot, iOS back button, long
press and matching app icons are I-195; main-thread dispatch is I-197 and
attribute batching is I-198.
The embedded 10-act suite then passed on the same iPhone over Wi-Fi:
`run 20261115-081127-e544` passed 10/10 acts and 107/107 steps with 0 failures
in 215,241 ms (3m35s), down from 489,606 ms (8m09s) in the pre-I-198 baseline
`20261114-212711-1aa1`. Per-act durations (ms): Home 7,245; Basic 16,629; Text
17,295; Scroll 30,764; Selection 16,201; Flags 13,427; Keys 19,157; Info 9,465;
LongPress 11,408; Media 12,076 (act sum 153,667). The suite was seeded from the
binary (I-196) and loaded with `--play ~/.impresario/stub-tests`; the run
paused only for a stale device-side XCUITest runner, which a reboot cleared.
The iPhone suite was re-run with the `523d45d` build and a fresh iOS signing
set `ios-523d45d` (identity `23F84E161C06E86D31F3FCD2935EE45`; refreshed again on
2026-11-16 to expiry 2026-11-23): `run 20261115-115058-403e` passed 10/10 acts and
107/107 steps in 207,419 ms. Per-act durations (ms): Home 7,240; Basic 16,782;
Text 17,819; Scroll 31,067; Selection 16,191; Flags 13,349; Keys 19,279; Info
9,504; LongPress 11,415; Media 11,982.
The tvOS half then passed on `RAMA (4)` (`AppleTV5,3`, tvOS 26.1,
`192.168.93.19`) with the same `523d45d` build and the real personalized tvOS
DDI (BuildManifest build 27A9269), initially supplied through
`IMPRESARIO_APPLE_DDI` because the stored `23J582` directory held zero-byte
placeholders (`DdiAssets::from_dir` now rejects them, I-202; CI `43716189535` at
`d90344f`): `run 20261115-114623-205f`
passed 10/10 acts and 111/111 steps in 218,469 ms (3m38s), including the Text
back-from-keyboard check and the Keys/Info/Media acts that timed out or failed
in the `20261115-105133-e0d2` baseline (6/10). Home-row click duration grew
with row distance but stayed bounded (ms): Basic 2,011; Text 3,551; Scroll
5,076; Selection 6,495; Flags 8,523; Keys 9,699; Info 11,675; Media 13,102,
against the 20 s per-act timeout. Per-act durations (ms): Home 5,533; Basic
10,763; Text 15,268; Scroll 24,151; Selection 15,662; Flags 14,694; Keys
23,775; Info 14,979; LongPress 8,371; Media 18,319. Both product sets carry the
I-200 runner icon: `runner.app` in `tvos-523d45d` and `ios-523d45d` contains
`Assets.car` and `CFBundleIcons` with `CFBundlePrimaryIcon` "App Icon", copied
from the host before signing; the device owner confirmed the top-hat icon on
both the iPhone and the Apple TV Home screens on 2026-11-15.
The first-attach guidance was exercised with the `f617b15` Windows artifact:
`device wizard` on a scratch iOS definition printed
`pair-usb --save 192.0.2.2`, the `pair-host --save 192.0.2.2` alternative,
Developer Mode and the certificate trust step, and `doctor` printed the same
address-keyed fix for an unreachable iOS device. CI `43699810759` at `f617b15`
is green across all eight jobs.
The remaining deferred hardware items are HD-2's
optional API-key path, HD-5 USB, HD-6 non-Windows Chromium and the HD-8
four-device rerun, plus the local-network prompt. Paused playback is verified
on all four targets: phone `run 20261116-110113-0a92`, TV
`run 20261116-110200-b506`, tvOS `run 20261116-115221-d1a6` and iPhone
`run 20261116-115340-3b80` each paused at a stable position with `rate=0`,
`duration>1s` and `muted`, then resumed at `rate=1` (14/14 steps). A
post-change regression then passed the full 10-act suite on both Apple targets
with the same `ee1aa83` products: tvOS `run 20261116-120735-0d83` (10/10,
111/111, 3m36s) and iPhone `run 20261116-121116-48f2` (10/10, 107/107, 3m23s),
so the added Pause row did not disturb the Media layout. The Apple
stub gained a `Pause` control, and the agent host plus UI-test runner now set
`isIdleTimerDisabled` while serving so long plays do not sleep or lock the
device (best-effort; the foreground app owns the final idle-timer state). The
tvOS `default` and iOS `ios-523d45d` signing sets were both re-provisioned with
the stub on 2026-11-16 (all profiles expire 2026-11-23); the refreshed iPhone
set passed a Home rerun (`run 20261116-095617-51bb`, 11/11 steps) after one
transient AFC prepare error. The tvOS narrative below remains the detailed P0
record.
On 2026-11-16 the Android acceptance loop was re-gated end to end. The
`98a978f` run (`CI 43824162511`, all eight jobs green; APKs built by the Android
job) still failed the phone Text act: every echo/clear check passed, but the
final `back` only dismissed the on-screen IME, leaving the scene in place
(`run 20261116-073401-f967`, 9/10 acts, 107 steps, 1m57s). The TV exposed the
same defect in Text and a cascading Scroll failure, plus a separate Media
failure in which `stub_media_status` was absent because the phone-sized media
stack pushed it below a 1080p TV's 540 dp screen (`run 20261116-073537-b24c`,
7/10, 111 steps, 2m17s). `ActionType.BACK` now dismisses an open IME before
pressing BACK (I-206), the media fixture uses a compact TV profile (I-207), and
the accessibility-first activation from I-205 is unchanged. CI `43825869219` at
`9ec8196` passed all eight jobs, including the Android JVM tests and APKs.
`device check --refresh` then uninstalled and reinstalled
`com.impresario.agent`, `com.impresario.agent.test` and `com.impresario.stub`
over the native ADB transport on both devices before the final runs (I-204,
landed as `c0843f7` with CI `43818890994` green), and
both checks passed (`a51nsxx · Android 13 · 1080x2400 @2.625x` and `G03_4K_GB ·
Android 11 · 1920x1080 @2x`, both `UiAutomator2`).
The final Android 10-act suites passed with the `9ec8196` APKs: the Galaxy A51
phone completed 10/10 acts and 107/107 steps in 95,020 ms (1m35s, 12
screenshots) as `run 20261116-075901-c09c`, and the TCL Android TV completed
10/10 acts and 111/111 steps in 94,042 ms (1m34s, 12 screenshots) as
`run 20261116-075630-6923`. Phone per-act durations (ms): Home 3,150; Basic
7,090; Text 9,500; Scroll 19,800; Selection 5,630; Flags 5,620; Keys 6,210;
Info 4,300; LongPress 4,650; Media 8,180. TV per-act durations (ms): Home
3,850; Basic 6,160; Text 7,610; Scroll 8,000; Selection 7,840; Flags 5,080;
Keys 8,000; Info 4,560; LongPress 5,040; Media 8,800. The TV acceptance
workspace sets `scroll_max_attempts: 30` (the documented I-70 TV budget); the
first TV run with the default 10 failed `scrollto Row29` after 10 one-row D-pad
steps, and a Scroll-only rerun with 30 passed (`run 20261116-075550-68a3`,
12/12 steps, 29.6 s; `scrollto Row29` 2.02 s and `Row0` 1.54 s).
Android `keyboard hide` was also exercised directly through the inspector on
both devices with the `98a978f` agent. On the phone, typing `kb-check` left
`echo:kb-check` and a 127,567-byte screenshot with the IME up;
`POST /api/input {"kind":"keyboard"}` returned `ok`, the screenshot dropped to
53,466 bytes with the echo intact, and the following `back` reached Home. On
the TV, `tv-kb-check` produced the same result (63,572 -> 28,258 bytes) and the
following `back` reached Home, confirming the leanback IME is visible to the
`TYPE_INPUT_METHOD` probe and dismissible. Both device APKs came from `98a978f`;
the inspector process was the `c0843f7` Windows binary. `keyboard hide` itself
landed as `1e08df4` (CI `43814827244`, all eight jobs green).
The Apple half was re-gated on the same date. The tvOS inspector on
`192.168.93.19` (products `tvos-1e08df4`, signing `default`, real DDI from
`target/device-setup/ddi-tvos-download`, `c0843f7` Windows binary) now accepts
typing: typing `tvos keyboard hide` produced the tvOS keyboard (72 nodes),
`keyboard` returned 15 nodes with the textbox focused and `echo:tvos keyboard
hide`, and the screenshot fell from 1,052,382 to 59,372 bytes with the raw
snapshot saved as `inspector-appletv-raw-1e08df4.json` (INS-R10/A-R3). The tvOS
10-act suite passed `run 20261116-064843-e86f` (10/10 acts, 111/111 steps,
217,438 ms), including the Text back-from-keyboard check, Keys, Info and Media.
The personalized tvOS DDI was then imported from
`target/device-setup/ddi-tvos-download` into the global store with
`impresario apple ddi import --build 23J582`; `apple ddi status` reports
`23J582: complete` and a doctor without `IMPRESARIO_APPLE_DDI` resolves
`DDI assets: ...\ddi\23J582` and prints `Apple doctor: ready.` After
`impresario apple restart` the post-reboot doctor reported `DDI: not mounted`,
and the full suite mounted the imported image and passed
`run 20261116-095124-369b` (10/10 acts, 111/111 steps, 230,404 ms, 12
screenshots) with no DDI override (T3-R4/A-R2).
The iPhone 10-act suite passed `run 20261116-073058-4eeb` with `ios-1e08df4`
and `ios-523d45d` (10/10 acts, 107/107 steps, 203,993 ms, 0 failed); its first
attempt stopped in prepare with `XCUITest run: unexpected response from device
(phase=prepare)`, and an immediate retry passed without a reboot.
The Flutter device at `192.168.93.112` then completed its keyboard-hide
acceptance. An initial `device check` failed with
`INSTALL_FAILED_UPDATE_INCOMPATIBLE`; `device check --refresh android-flutter`
uninstalled all three packages and passed (`ALI-NX1`, Android 15, 1200x2652
@3.25x, `UiAutomator2`). On the login form the inspector tapped `Login`, typed
`flutter-kb` into the username box and `POST /api/input {"kind":"keyboard"}`
returned `ok`: the screenshot fell from 173,401 to 120,161 bytes while the value
stayed `flutter-kb`. A second round typed the password, checked the terms box
and hid the keyboard again (121,363 bytes), then tapped Login and reached the
`Invalid format` validation state (144,390 bytes), proving submit was reachable
after the hide. The Honor OEM power manager can still force-stop the agent
every 60-90 seconds during long sessions.
The Android playback-probe matrix also moved from fixtures to hardware on
2026-11-16. An isolated probe play (`media-probe`) navigated the stub to its
media screen and asserted `Showing` video coverage/decoded, `Player` state,
position, duration and muted, and poster coverage. The Galaxy A51 phone passed
`run 20261116-102116-0599` (8/8 steps; video coverage 98.94%, `decoded=true`,
position 3.38 s, duration 4.021 s, muted, poster 99.17%) and the TCL TV passed
`run 20261116-102211-2f1f` (8/8; coverage 99.74%, position 1.637 s, same
duration/muted, poster 99.40%). A 2 s settle after `MediaStatus` was required
because the hook's first authoritative position sample is below 1 s; a probe
stops on an authoritative contradiction. Android USB and DRM remain deferred.

On 2026-12-08 the Tizen key-dispatch slice (I-222) closed on hardware. CI run
`48000241441` at `b0876ca` passed all nine jobs, including the Windows release
build; the downloaded Windows CLI was used for the rest of the day. On the real
STC TV app (`aMu5lvXNXE.JawwyTV`, Samsung Tizen 9.0 at `192.168.93.17`, DUID
`P7CIFS3MU3C26`), `device check` reported Tizen 9.0, the DUID and 905 apps. A
fresh `0 was_kill` + `0 debug` attach returned in 1.1 s. With the 20 s Tizen key
budget, `ok` from the profile screen moved to Home and focused `Watch Now`
(13.1 s), `ok` started the player (13.2 s), `pause` paused at 1:47 (11.3 s), and
`play` resumed (21.1 s) before the app's JS thread wedged. The real player showed
`Episode 1 R15 Drama 2026`, duration 39:15 and a real `<video>` element;
position advanced from 0:01 to 1:47 and stayed frozen after pause. The app lost
its login session once after a restart and was re-authenticated manually on the
TV before the formal play. The Tizen-only play `stc-tv-tizen.play` then passed
`run 20261208-070117-f879` (11/11 steps, 1m17s): the player mounted at 0:00 with
authoritative `html_media` state `Loading`, `Playing` after the stream started,
`DRM-enabled` with authoritative `eme_hook drm_enabled=true` plus system-level
`media_keys=true`, and `Paused` after the hardware pause key. The passing report
is `ai/workspace/reports/20261208-070117-f879/`; the report, probe summary,
loading screenshot and console log are also in
`target/device-setup/hardware-evidence-20261208/stc-tv/tizen/`.

Two Tizen caveats remain. The app's initial Home focus can land on the hero
carousel when OK is sent before the cold-start feed settles, and `text:Watch Now`
resolves the inner text node rather than the button; the play now waits 20 s and
uses `click => WatchNow` with `role=button[name="Watch Now"]`. Separately,
`0 debug` hangs while the app is already running and replies in ~1.7 s after
`0 was_kill`; the original attach/run used kill-before-launch, and `04aa928`
now makes prepare stop the app before `0 debug`. CI `48019351280` passed all
10 job rows, and the re-run with the app pre-launched, `20261208-083542-f176`,
passed 11/11 steps in 1m23s with prepare completing in ~4 s. `app check stc-tv`
was blocked at that point by the missing `samsung` signing profile
(`IMP-SIGN-002`; profile created and `app install stub`/`app check stub`
validated 2026-12-27, see the 2026-12-27 section), and install/uninstall of the
STC TV `.wgt` remain unavailable. No LG command was run during this validation.

## 1.0.0 pre-release validation (2026-11-02)

The breaking 1.0.0 reset is merged to `master` at `303c4a0` (fast-forward
from `refactor/pre-release-1.0.0`). Final `CI` run `41598571858` at `303c4a0`
passed all five jobs (Rust `fmt --check`, clippy with `-D warnings`, workspace
tests; Android JVM tests and APK build; editor; Apple Swift package; Windows
release binaries). The earlier asset-only run `41592964975` at `9256ebe` also
passed all five jobs; `303c4a0` adds the Android screen-swipe direction
correction and its tests on top of `5ed68f7`. The webOS fresh-install and
Android TV runs below used the `e15b5d9` artifacts; the Android launcher icon
was later scaled in `5b27873` and refined again in `9256ebe` (resources only).
The earlier local/remote web, Tizen and Apple runs used the `9e6ee4b`
artifact; the only later code changes are the webOS install-wait fix, the
Android icon scale and the Android screen-swipe direction fix.

- Local web: `run 20261102-084218-98bd` passed 17/17 steps in 2.68 s.
- Remote web: `run 20261102-084225-e87a` passed 17/17 steps in 6.30 s against
  `192.168.93.66:9222`, with the fixture served from
  `http://192.168.93.11:8000/index.html`.
- Tizen TV: `run 20261102-084244-477b` passed 106/106 steps in 33.1 s,
  including the new 700 ms long press, focus/status checks and native remote
  keys.
- Apple TV: `run 20261102-084322-7f1a` passed 104/104 steps in 3m22s against
  the rebuilt `88dc852` product set, including the same long-press checks.
- Android TV: `run 20261102-110017-7459` on `G03_4K_GB` (`192.168.93.84`,
  Android 11) passed 118/118 steps in 1m51s through the native ADB transport,
  with no `adb` binary. It covered the long press, D-pad focus, text entry,
  selection, flags, native key log, numpad/media keys and media screen. The
  `e15b5d9` Android APKs were re-signed with the host debug key so `-r` could
  replace the already-installed agent without uninstalling it through external
  `adb`; the code and resources are the CI artifacts. `aapt2 dump badging`
  confirms both expose version 1.0.0, the adaptive/legacy launcher icons and
  `drawable-xhdpi-v4/ic_banner.png`. After the 2026-11-03 fresh install,
  `run 20261103-065133-f053` (3/3 steps in 32.8 s) captured the TCL Google TV
  Apps row; both the Agent and Stub tiles show the smaller foreground with a
  black surround. The banner content is 175x130 on an opaque black 320x180
  image. The Skyworth/STC Appwatch unit at .135 still removes
  `com.impresario.stub`; the other phones remain unauthorized.
- Android phone: after the host ADB key was lost, `device pair` regenerated
  `.impresario/keys/adbkey` and authorized the Galaxy A51 (`a51nsxx`, Android
  13, `192.168.93.76`). Its wireless connect port is 46699, so the run used a
  host 5555 bridge (test-only; the 1.0.0 schema hardcodes ADB 5555) and a
  debug-only fixed `agent_port` sidecar plus host relay; no `adb` binary was
  used. The regenerated debug keystore required removing the old debug-signed
  packages before installing the icon build. The final assets use a 73x191
  foreground bbox at `(179,120,252,311)` (44% of the 432x432 canvas, 66% of
  the visible 72dp tile), an opaque black adaptive background, opaque-black
  legacy icons with the mark at 55% of the tile, and 175x130 banner content on
  an opaque black image. After the fresh install, `run 20261103-064807-e673`
  passed 9/9 steps in 26.7 s, covering unlock, stub launch, home-title check
  and launcher capture. `run 20261103-064847-4122` captured the clean app
  drawer (`screenshots/android_phone_76_remote/launcher-drawer.png`); both
  Impresario Agent and Impresario Stub show the smaller mark with black
  surround. The screen-level `swipe up` fallback now follows the DSL's
  finger-direction rule; the old mapping moved the finger down and opened
  quick settings. `ScreenSwipeTest` pins both the finger-direction swipe and
  the content-direction scroll fallback, and the instrumented driver test
  checks the scroller. The phone hardware re-check passed with the latest
  CI-built agent: `run 20261103-103808-5771` completed 5/5 steps in 15.1 s,
  and the no-selector `swipe up` moved the home screen to the app drawer
  instead of opening quick settings (`screenshots/phone/before.png` and
  `after.png`). The temporary host bridge, Python relays, debug CLI and the
  downloaded artifacts used only for that re-check were removed afterwards;
  the scratch play now uses the product's no-selector fallback, and no
  external tool is part of the product or CI gate.
- webOS: the real LG passphrase was saved with `device passphrase` and resolved
  by the final CLI. After `dev/remove`, the final CLI uploaded and installed
  `com.impresario.stub` 1.0.0 from a clean state and passed 106/106 steps in
  29.3 s (`20261102-102503-0dc9`), including long press, native keys and media.
  The install wait now keeps the subscription open for a terminal `installed`
  state (60 s acknowledgement grace) and gives `listApps` 90 s to refresh; the
  previous code closed the subscription on the ack and allowed only 30 s for
  `listApps`, aborting first installs. The
  `keyring` v1 store is Windows Credential Manager, macOS Keychain, or Linux
  Secret Service; Windows was exercised here, Linux compiles in CI (runtime
  needs a session Secret Service), and macOS was not run because this host has
  no Mac. Headless Linux fails explicitly and can use
  `IMPRESARIO_WEBOS_PASSPHRASE`.

Physical tvOS was the P0 blocker and its execution path is now proven. On
2026-10-26 the Apple TV `RAMA (4)` (`AppleTV5,3`, tvOS 26.1 build `23J582`,
UDID `a4d6ff71e98403878ba98fe85cb77e8d98d622e5`) was reached at
`10.102.93.222`. The unsigned `Apple Xcode` artifact from run `40286509471` at
`89d35e3` was signed locally with the user's free-team profiles and installed
over a pure-Rust RemotePairing -> RSD -> AFC -> InstallationProxy pipeline.
The personalized tvOS Developer Disk Image mounted, the UI test was started
over a direct outer-RSD `testmanagerd`/`dtservicehub` path, and
`AgentRunnerTests.testServe()` (pre-rename name) passed: Impresario Agent bound
`0.0.0.0:50062`, a real gRPC `Handshake` was accepted (session
`47123c1c-df6e-44b8-8efd-0043cdb3d001`, `AppleTV5,3`, tvOS 26.1, 1920x1080,
capabilities `2,3,5,7,8,9,10,11`) and `Shutdown` completed the test. The tvOS
`SystemAlerts` crash is fixed.

On 2026-10-27 the full stub play `20261027-063121-00d6` passed **105/105
steps** in 6m37s on the same device, covering Home, Basic, Text, Scroll,
Selection, Flags, Keys, Info, LongPress and Media (including
`Player => Video Playing`) with 13 screenshots. This is the P0
behaviour/visual evidence. It used the temporary long tvOS bundle ids. The
deeper media probes did not run in that long-id P0 play; they were exercised
separately on 2026-11-04 (I-168).

That pipeline and pure-Rust development provisioning now live in
`impresario-apple-device`; `AppleTransport` spawns no `xcodebuild`, `iproxy`,
`simctl`, `devicectl` or `ideviceinstaller`, and `impresario device check`
passed through it on the same Apple TV with the pre-rename bundle ids (I-152).
`impresario account login` plus `impresario apple signing provision` can now
register the device/App IDs, create the RSA certificate/PKCS#12 and download
profiles without Python, `openssl` or 2FA at run time (I-153). This is the
primary route for a free personal team. App-specific passwords cannot
authenticate the developer portal; an App Store Connect Team API key is an
optional unattended route for paid teams only.
The product rename is implemented. On 2026-10-28 the current short-id tvOS
product set was built by the Apple Xcode workflow and imported into the
machine-global `products/current`; the existing pair record and DDI were
consolidated into `~/.impresario/apple`. The free-team Apple ID session then
drove `signing provision --name default --platform tvos`: it registered the
device and App IDs, reused active certificate
`F71CFA59C1654F6F00B2AB7081FA8AA`, installed host/runner/nested profiles
expiring `2026-11-04`, and `--with-stub` added the optional stub profile. The
portal device was renamed `impresario`, and `apple doctor` reported `ready`
with the DDI mounted and all four bundles covered. A scratch workspace bound
app `agent` to `com.impresario.agent` with no package; `run
20261028-100103-b9ab` passed 2/2 steps in 35.4 s and wrote
`agent-host-shortid.png` with no stub selected or installed. The earlier
long-id no-stub run (`20261028-060832-b7cc`, 2/2, 59.6 s, `agent-host.png`)
remains valid evidence. The full short-ID 105-step stub play then passed:
`run 20261028-110828-b477` exercised all 10 stages / 105 steps in 5m51s with
13 screenshots and 0 failures; an earlier attempt hit a transient
clear-readback race at step 24 and the immediate rerun passed. A following
ordinary no-stub run re-passed (`20261028-112028-80fd`, 2/2, 34.9 s), so the
stub P0 teardown left the actual-app path working. On 2026-10-28 the Apple
Xcode run `40692354201` at `e919f22` rebuilt the unsigned tvOS apps with the
wide `logos/impresario-wide.png` icon (opaque black letterboxing, no
stretching); that product set was imported into `products/current`. A short
ordinary no-stub drawer run (`20261028-134722-2be7`, 2/2 steps, 36.3 s)
showed **2** Impresario apps in the tvOS drawer (host + XCUITest runner); a
stub-selected drawer run (`20261028-134812-0777`, 2/2 steps, 39.1 s) showed
**3** (host + stub + runner). The host and stub render the wide logo on black;
the runner keeps the default white XCUITest icon. The long-id run
`20261027-063121-00d6` remains the earlier 105-step evidence. The pairing
record used for the P0 evidence was created earlier by pymobiledevice3. On
2026-10-28 pure-Rust pairing creation was hardware-verified on the same Apple
TV: the manual-pairing client now performs the RPPairing handshake and a
pair-verify attempt before pair-setup, the TV displayed the code, and the
device-visible host name was exactly `impresario`. The free-team live login/2FA
and live provisioning/`updateDevice` are now verified;
the optional
paid-team API-key path remains unit/offline-tested only. Legacy `hsa` accounts
have a per-device SMS fallback with 4-digit-code retry, but it has not had a
separate live login check.

The TASK-3 Phase 2 actor/group/audience/stage-resolution slice was merged to
`master` from `wip/phase2-tvos-p0` on 2026-10-27 and is now closed by I-162.
The close-out is additive to the 1.0.0 device work: focused parser/validation/
formatter tests, a two-device mock E2E proving `Actors:`/groups and
`Perform For/Except`, golden-corpus files, a CLI `@group` selection test, and
the missing DSL/CLI/DEVICES/ERRORS documentation. No device schema, product
version, launcher asset or `Platforms:` act behavior changed. The same history
carries the physical-tvOS work.

## Environment constraints (historical snapshot, 2026-11-04)

Host remains Windows with no local Xcode; CI is the Rust gate and current
device/CI evidence is in the dated sections above. The constraints below are
the snapshot recorded on 2026-11-04.

- Host: Windows. No local Xcode. `Apple Xcode` compiles the unsigned Xcode
  targets on GitHub's hosted `macos-15` runner; it does not execute them.
  The latest code-bearing `master` commit `c999958` is green in `CI` `41811761100`;
  `Apple Xcode` `41811761234` is green at the same commit; the P0 evidence tag
  `p0-tvos-evidence` is green in `40470108389`/`40470108408`. The `impresario-apple-unsigned` artifact
  contains the unsigned tvOS/iOS `.app` bundles. The 105-step P0 evidence run
  used `40460826743` at `d3b60c8`; its tvOS bundles were downloaded and signed
  here.
  The signed copies were produced locally. Apple simulator testing was rejected by the
  user on 2026-10-25 and the simulator workflow/scripts were removed (I-148
  withdrawn), so no simulator execution is claimed. The Apple **agent
  package** is built and unit-tested by the `CI` Linux Swift job: `swift build`
  and `swift test` cover `AgentCore`/`AgentService`, including the full wire
  protocol over loopback gRPC. Both halves are documented in `docs/DEVICES.md` §3; the
  physical-device checklist is in `agents/apple/README.md`.
- Physical Apple TV execution no longer needs a local Mac for the UI test and
  install path used in the evidence run: a Windows Rust host performed the
  RemotePairing tunnel, AFC upload, installation and direct-RSD XCUITest
  startup. The 105-step P0 play exercised `XCUIRemote` focus, scrolling, text
  input and media playback. Development provisioning is now pure Rust too; the
  live free-team login/2FA and short-id provisioning completed on 2026-10-28;
  the short-id ordinary host/no-stub run and the full short-id 105-step stub
  play passed. The long-id profiles expire on 2026-11-02; the short-id profiles
  expire on 2026-11-04. The tvOS local-network prompt remains a one-time
  manual grant if it appears; D-14 is hardware-verified by the NIO gRPC runs,
  and D-18 remains an unused fallback. The 2026-11-04 Apple TV runs exercised
  the deeper media probes; decoder/DRM stayed honestly unverifiable.
- Android SDK is present (`%LOCALAPPDATA%\Android\Sdk`), JDK 24, Gradle wrapper
  distributions cached. The Android acceptance runs on a real Android TV over
  adb (`docs/DEVICES.md` §2.5). The API 36.1 x86_64 AVD was retired after a
  host emulator graphics bug (I-57); its setup stays recorded
  (`docs/DEVICES.md` §2.3) in case another host can run it.
  - Gradle needs `-Djava.net.preferIPv6Addresses=true` here (IPv4 egress to the
    plugin repositories times out; pre-recorded in `agents/android/gradle.properties`).
  - `avdmanager` needed `SKIP_JDK_VERSION_CHECK=1` under JDK 24.

## Components

| Component | State | Verification |
|---|---|---|
| `proto/impresario/v1` + `crates/impresario-proto` | done | codegen verified via `cargo build` (vendored protoc fallback exercised) |
| `impresario-core` config (`config.rs`) and apps (`apps.rs`) | done | unit tests: minimal device schema (`name?`, exact `type`, `ip`), unknown-key rejection (including `connection`/`auth`/`options`/`labels`), derived names, ranges, duplicate devices and apps, app platform entries, global + workspace merging; the real workspace tests consume the merged layers |
| `impresario device` / `app` | done (TASK-2 phases 1B + 3; wizard/discovery/pairing I-124) | global-by-default definitions with `--workspace` scope, append-preserving edits (I-103), list/show/check/edit/rename/remove/import/export; `tests/definitions_cli.rs` covers both layers, duplicate/bad fields, app check failures and the minimal `--type/--ip` device add. Phase 3 adds `device discover`, `device pair`, the interactive `device wizard` (scope/type/name/ip/check/preview, back/cancel with no writes), Android phone/TV role detection, and scripted wizard tests (including physical tvOS). The wizard's post-IP webOS passphrase and Tizen profile create/import/keep steps landed 2026-11-27 (I-216). `app check` keeps the definition-only validation and, with `--device`, adds the installed state and the strongest signature evidence available; `app install`/`app uninstall` reuse the runner paths (T2-R3, I-217). Hardware acceptance of those shortcuts is pending. The wizard does not probe tvOS while writing the definition, and points at `impresario device check` after the machine-global Apple setup. `device check` itself passed on the physical Apple TV through the pure-Rust transport (I-152) |
| `impresario-core` scanner/parser/AST | done | core library suite; negative matrix (`tests/negative_cases.rs`) plus dedicated theatrical fixtures for 030..050; table-form scenes, `.theatre` stages and `Examples:` tables only; `Pieces:` scenes and inline play `Stage:` blocks are rejected; proptest never-panics suite (3 generators + nasty corpus); `insta` snapshots of the example ASTs, theatre AST and a multi-error file |
| `impresario-core` semantic validation | done | unit tests: 008/009/012/013/014/017/019/020/021 with device awareness, plus theatrical resolution (031/032/034/036/037/040/041) and workspace lints 042..050 (unused scene/piece/stage/theatre/var/example column, duplicate `Var:`, Act platform coverage, required parameter never supplied) |
| `impresario-core` workspace loader | done | unit tests incl. duplicate scenes 006 |
| `impresario workspace new --example` / `validate` / `parse` / `device list` | done | CLI unit tests + integration test against the committed `examples/` workspace (`tests/parse_json.rs`: JSON stdout snapshot, exit codes); `workspace new` writes the split device/app example and refuses to overwrite without `--force` (I-102/I-103; `init` is gone); `validate` now resolves `App:` headers against the merged apps layer and shows the app count |
| `impresario device check` (alias `devices check`) | done | `tests/devices_check.rs`: DeviceInfo line + summary via the real binary, name selection, unknown name → 2, rejected handshake → 3, missing configs → 2; mock rows assert handshake/shutdown with no `Session` stream. Non-interactive; it does not take an app (it probes the device, not an app) |
| `impresario doctor` | done (TASK-2 Phase 3, resilience I-132) | per-platform report (`ready`/`degraded`/`unavailable`/`planned`) with what is needed, what was found, the chosen rung and the exact fix; configured devices are probed and reported individually; managed browser and host-key status are included. `--json` emits the stable machine shape; it never downloads or installs; exit is nonzero only on `unavailable`/configured-device failure (unsupported platforms without a device stay `planned`). A broken workspace config or devices file no longer aborts the command: `config_errors` and `device_errors` are reported, every remaining platform/tool probe still runs, and the command then exits 2. Live with `adb` absent from `PATH`: Android, Android TV and web `ready`, exit 0 (`target/phase3-doctor.json`). Unit tests cover status formatting, JSON shape and exit semantics; `tests/doctor_cli.rs` regression-tests a malformed config plus devices file and asserts the probes/JSON survive |
| `impresario tools` (managed Chromium) | done (TASK-2 Phase 3, I-123) | `tools list`, `tools install chromium`, `tools remove chromium`; install requires interactive consent or `--yes`, downloads only the pinned Chrome for Testing 155.0.8059.84 archive for the current platform, verifies its SHA-256 before extraction (the pinned size is shown for consent), stages under `~/.impresario/tools/chromium/<version>/<platform>`, and grants the two Windows AppContainer RX ACEs needed by the sandbox. `doctor` only reports. Verified with a managed headless run without `--no-sandbox` and a full 9/9 web E2E; Windows-only ACL path live-tested, other platforms pinned then; all five platforms later validated by T3-R9 CI matrix run `52589408844` (I-264; gap 16 closed) |
| `impresario run` (planner/executor) | done | planner: 20 unit tests (compilation, selectors, timeouts, secrets, bounds); executor: `tests/run_mock.rs` (16 scenarios against `MockAgent`: pass/fail exit codes, timeout+cancel by id, dropped-stream reconnect, retries/flaky with LAUNCH→RESTART, fail-fast across devices, parallel vs serial timing, `app_reset` never/per_act/per_play, tag/act selection, screenshot files, capability gaps, secret redaction, Ctrl-C → 130); CLI: `tests/run_cli.rs` (default reporters, html base64, no secret in any artifact, missing workspace → 2) |
| `impresario lsp` | done (spec 13; full editor surface Phase 5) | in-process client over a real duplex stream with real `Content-Length` framing (`tests/common/lsp.rs`): `tests/lsp_diagnostics.rs` (open/change/close, overlay precedence over disk, the 150 ms debounce coalescing a burst, the UTF-16 vs UTF-8 offset difference after a surrogate pair, config-file diagnostics, device warnings switched by `didChangeConfiguration` in all three settings shapes, unsaved files outside the configured directories), `tests/lsp_features.rs` (completion contexts incl. device-filtered keys, hover selector tables, definitions, document symbols), `tests/lsp_editor.rs` (references, prepare-rename/rename, workspace symbols, folding, semantic tokens, signature help, code actions, document/range/on-type formatting, inlay hints, code lenses), `tests/lsp_corpus.rs` (the shared corpus and feature probes over JSON-RPC), `tests/lsp_watch.rs` (external edits, a `scenes` directory created after start, editor noise never triggers an analysis), `tests/lsp_cli.rs` (the real binary exits 0 when stdin closes); plus LSP unit tests. Every feature routes through the shared `impresario-language` service; `docs/LSP.md` is updated. |
| `impresario-language` + standalone VS Code extension | done (TASK-2 Phase 5, I-134...I-137) | The pure `impresario-language` crate is the single editor service (index, diagnostics, text, completion, navigation, formatting, actions). The LSP and the standalone WASM front end both call it; the extension host suite passed on VS Code 1.143.1/Windows. Standalone uses `impresario-language-wasm` (raw JSON ABI, no wasm-bindgen) with `impresario.mode: auto\|lsp\|standalone`; its watcher is debounced (150 ms) and its text cache re-reads only changed files. The shared `fixtures/lang-corpus/` runs in all three front ends. `npm run test:unit` covers corpus parity plus a 1,170-file benchmark (observed under 100 ms initial / under 60 ms re-analysis on this host); `npm run test:host` covers activation, diagnostics, completion, hover, definition, formatting (document/range/on-type), symbols and code actions. `npm run package` produced a 10-file VSIX containing the extension bundles, WASM, grammar, snippets, language configuration, manifest and README. No runtime network access. |
| `impresario mock-agent` | done (test aid, decision I-77; not in the spec CLI list) | serves the scripted `MockAgent` on loopback (default 50071, `--port 0` prints the free port); `MockAgentBuilder::bind` unit path plus `tests/mock_cli.rs`: the real binary is spawned and the debug-only test sidecar points a `web` device at its printed address, so the spawned `impresario run` exits 0 with `report.json` |
| `impresario config` / `workspace` + `impresario-core::settings` | done (TASK-2 phase 1A) | `settings.rs` is the single schema (scope, type, default, docs) and resolves the workspace layer over the global layer; `home.rs` resolves `~/.impresario` (or `IMPRESARIO_HOME`) and `workspace.rs` resolves the root from the flag, environment, marker, global `workspace` key or cwd. `config list|get|set|unset|edit|path|explain` and `workspace current|list|add|remove|use|new` are wired with `--global`/`--workspace`, `--explain`, JSON output and atomic writes; `set`/`unset`/`edit` re-parse the whole file and refuse to make it invalid, and `edit` restores the old bytes and offers to reopen. `tests/config_cli.rs` (6 tests) covers lossless set/unset, refusals with `IMP-CFG-*`, precedence/explain/JSON, registry operations and the editor restore path; `docs/CONFIG.md` is generated from the schema and guarded by `tests/config_doc.rs`; I-100 (flag placement) and I-101 (yaml-edit list workaround) record the two deviations. The LSP and MCP now load the same layered settings |
| `impresario mcp` | done (dev/agent aid, decision I-80; not in the spec CLI list) | dual-era MCP server on stdio: modern stateless revision (2026-07-28 — per-request `_meta`, `server/discover`, `resultType`) plus the legacy `initialize` handshake (2025-11-25…2024-11-05, unknown → counter-offer); 43 tools (21 workspace/run/resident tools plus 22 `inspector_*` tools — workspace info/tags/validate, devices list/check, probe inspect, run, report/artifacts/jobs, resident status/schedules/watchers, inspector input including `inspector_hide_keyboard` - screenshots as image content, artifact paths confined by `safe_join`, watcher failure dumps readable by `watcher`+`dump`, device-touching tools serialized by a process-wide lock) and `impresario://` resources (DSL/PARITY/DEVICES/MCP/SCHEDULING/PROBES docs, workspace info); `tests/mcp_stdio.rs` spawns the real binary (legacy handshake run + artifact read, modern discover + protocol errors + diagnostics, failed run → screenshot image, watcher dump bundle list/read and selector rejection); 11 unit tests (dispatcher/eras/join/kinds/artifact resolvers); stdout is protocol-only while serving; **plus a scripted live smoke outside the test harness** (Python stdio client, both eras, real binary in the phone workspace, no device contact): the legacy handshake session listed the 8 tools + 5 resources, returned `workspace_info`/`devices_list`, listed the newest **real** run's artifacts (report.json, junit.xml, device screenshot) and returned the screenshot as an image block, then read the report; the modern `server/discover` session answered tools/report calls with `resultType: complete` and the unknown-tool error `-32602`; both exited 0 on stdin close; the hardware smoke followed the same day (see the MCP E2E row) |
| `impresario` TUI, jobs/daemon, profiles and test explorer | done (TASK-2 Phase 4, I-125…I-133) | With no arguments the binary starts the ratatui TUI only when stdin **and** stdout are terminals, `CI` is unset/empty/`0`/`false`, and neither `--no-tui` nor `--plain` is set; otherwise it prints the plain dashboard. Screens: landing (colorful `IMPRESARIO` wordmark, remembered workspaces, Add current/Doctor/Quit), workspace menu, overview/home, runs, tests, coverage, probe, groups, devices, apps, config (Landing/Menu replace the old F2-F7 tabs; Esc walks back); slash commands `/run /jobs /devices /apps /config /tests /coverage /probe /groups /open /doctor /fmt /validate /plan /help /quit`; Tab completion, Ctrl-R history (`~/.impresario/history`), run view keys `b` background, `x` stop, `f` log tail, `t` device filter, `/` filter, `?` help; `~/.impresario/state.json`; the first-run scaffold overlay appears after entering a workspace; a no-subcommand start self-installs to `~/.impresario/bin` and the user PATH (Windows HKCU + broadcast, Unix profile files), opt out with `IMPRESARIO_NO_PATH_INSTALL` or any `IMPRESARIO_HOME`; panic hook + `Drop` restore the terminal. The TUI is a client of the CLI (children run with `--no-tui --plain --no-color`; `/run` always detaches). Jobs: attached runs and a per-user daemon over `interprocess` local sockets (named pipe/UDS, token-authenticated, idle exit), `jobs [--all]`, `attach`, `logs`, `stop`, `rm`, `report`, `wait`; device lease files with `--on-busy wait\|fail\|queue`; orphaned jobs become `interrupted`; detached submissions release the caller's stdout pipes. Profiles live under global `profiles:`; the test explorer provides `tests list/new/show/where/open/grep/rename`, `--json`, templates, and `run --dry-run` act × device matrices with skipped reasons. The Coverage screen derives a read-only stage × platform matrix from the same JSON and flags configured devices with no implementation. The Probe screen derives the read-only plan-time probe support matrix (showing/player/drm, strongest class, properties, providers and per-source health/reasons) for the configured devices from `impresario_core::probe::support` and never contacts a device. The Groups screen lists the effective actor groups with their winning layer, members, expanded devices/platforms and errors, and its add/edit/remove modal runs the validated `impresario group` CLI as a child process. The run view renders redacted probe evidence (`probe`/`reason`/`observed.*`) under each step and gives `unverifiable` a distinct `?` state. Verification: `tests/tui_pty.rs` (3 real-binary ConPTY tests: first-run scaffold, slash completion + help, run view with `MockAgent` → `b` detach → close → `attach` → `report --json`), `src/tui/snapshots.rs` (11 `TestBackend`/`insta` frames: landing wide/narrow, workspace menu, home wide/narrow, tests wide/narrow, help/filter, first-run, followed run, small terminal, plus the coverage matrix, probe support, groups and definition-forms content tests), `tests/jobs_cli.rs` (6: detach/wait/logs/attach/stop/rm, leases/queue, Windows pipe release, recovery, daemon idle), `tests/tests_cli.rs` (3) and `tests/profile_cli.rs` (3). Live web detach → attach → report in `run 20261021-073144-2763` (9/9 steps, Chrome for Testing through the managed Chromium). Final live acceptance: detached four-device run `20261021-080459-ec51` passed 4 devices / 4 plays / 6 acts / 189 steps (local Chrome, Android phone, Android TV, LG webOS), was attached to completion and reported; the separate LG-only diagnosis run `20261021-080418-843e` passed 2/2, and the connector fixture suite passes after the collection-root fix. The Windows Terminal/PowerShell 7, PowerShell 5.1/conhost and cmd.exe checklist was executed (commands and results in `docs/CLI.md`). Devices/apps/config then gained dedicated add/edit/remove forms that run the validated CLI child commands (I-215); the home screen still does not probe reachability or run `doctor` automatically. |
| `impresario-clients` (transports, AgentClient) | web-family + native adb + native webOS/Tizen + pure-Rust Apple + mock done (no host tool for any device path) | `agent_client` (handshake/deadline/cancel/in-flight id/out-of-band screenshot), `convert`, `log` and `testing::MockAgent` unit-tested; `ConnectorTransport` verified via loopback mock agents; `AdbTransport` is native (I-121) and starts no `adb` binary: it dials the on-device agent over the network first (the configured device IP and dynamically allocated agent port) with a direct native `tcp:` forward fallback, sync-installs the three APKs in order, starts `am instrument` on a dynamically allocated agent port and streams host logcat/screencap (I-62/I-121); `AppleTransport` drives physical iOS/tvOS devices through `impresario-apple-device`: it loads the machine-global pair/signing/product/DDI stores, signs and installs the agent host and UI-test runner with AFC/InstallationProxy, installs the fixture stub only when explicitly opted in (an implicit stub target with no package), mounts the personalized DDI, and starts the UI test over the direct outer-RSD `testmanagerd`/`dtservicehub` path. An actual app package installs from its own signed `package` and needs no stub profile; teardown removes the runner and any session stub, leaving the host installed. `probe`/`doctor` inspect configured iOS/tvOS devices by name without mounting or installing. No `xcodebuild`, `iproxy`, `simctl`, `devicectl` or `ideviceinstaller` is spawned. The host comes from the device IP; pairing is looked up by UDID, then host, then this machine's host identifier (`--save <device-ip>` keys an IP-defined device directly, I-199), the UDID is learned from the RSD tunnel, and the dynamically allocated agent port is passed to the test bundle as `IMPRESARIO_AGENT_PORT`. Simulator UDIDs are rejected with `DEVICE_UNAVAILABLE`. A USB-only iPhone/iPad is bootstrapped once with the pure-Rust `impresario apple pair-usb` (usbmuxd, lockdown trust and a RemotePairing pair-setup, no pymobiledevice3) and then driven over Wi-Fi. The clean-state seam (`reset_app_data` + the app platform's signed `package`) reinstalls over the live control tunnel (I-84). Unit tests cover host/port parsing, simulator rejection, the reset no-op/unavailable cases, signing/product stores, IPA inspection and agent-port launch environment. Integration: `impresario device check` passed on the physical Apple TV, and the 105-step stub play `20261027-063121-00d6` passed with the long tvOS ids (I-150/I-152), and the short-id bundles passed the host/no-stub run and the full 105-step stub play (`20261028-110828-b477`). Phase 6 adds native `WebOsTransport` (SSH/SFTP/luna, pinned/TOFU host keys, luna install/launch/list, inspector forwarding) and `TizenTransport` (SDB AUTH/framing, capability/DUID, sync push, verified install, debug launch, `tcp:` forwarding), both with in-process replay servers; the LG/Tizen live paths were hardware-verified on 2026-10-29. |
| `impresario package` / `impresario sign tizen` + `tizen_sign` / `webos_package` | done (fixture-verified; Tizen hardware-verified 2026-10-29) | Deterministic webOS `.ipk` (`ar` + fixed-metadata gzip/ustar; appinfo/control/packageinfo; symlink refusal) and Tizen `.wgt` (sorted ZIP, fixed timestamps). Tizen profile import validates PKCS#12, key/certificate match, expiry and DUID SANs; the native `sign tizen profile create` flow obtains a Samsung-issued author/distributor profile through the browser login without Tizen Studio. Passwords use keychain service `impresario.tizen` (env overrides for headless); profile replacement now restores the old keychain entries if staging or the directory swap fails. RSA and P-256/P-384 ECDSA XML-DSig use SHA-512, exclusive C14N, fixed `#prop` digests and percent-encoded references. `sign tizen package` caches by package SHA-256/profile import/DUID, validates before reuse/install; Tizen 7.0+ re-signs, older firmware installs the original. Tests: 81 `impresario-clients` unit tests including deterministic packages, RSA/ECDSA round trips, tamper rejection, fake-SSH and fake-SDB replays. On 2026-10-29 the Samsung TV installed and launched the fixture with a Samsung-issued profile (`20261029-082529-96bd`, 105/105 steps); the LG TV updated its IPK 1.0.2 -> 1.0.3 (`20261029-082618-7cc3`, 105/105). Tizen package IDs are limited to 10 characters (see `docs/DEVICES.md` §1.4). |
| Playback probes (`Showing`, `Player`, DRM) | done on fixture/replay evidence (2026-10-25); `Player` hardware-verified on LG/Tizen 2026-10-29; Apple TV deeper probes hardware-exercised 2026-11-04; Android phone/TV probes hardware-verified 2026-11-16; Apple decoder/DRM still unverifiable | One authoritative model and verdict implementation in `impresario-core::probe`; tri-state `pass`/`fail`/`unverifiable`; `--unverifiable fail\|warn` and `unverifiable_policy`; DSL parsing/planning for showing options, statuses, providers and typed assertions; `Probe` wire command plus `PROBE_*` capabilities and handshake `probe_sources`; master canonicalization so executor verdicts are advisory. Web connector collects DOM/HTMLMedia/EME/AVPlay/screenshot coverage and optional `window.__impresarioHook`; Android collects accessibility/screenshot/MediaSession/`media.drm` plus the debug hook logcat marker; Apple collects XCUITest evidence plus the Swift loopback hook and never invents AVPlayer state. Reports/JUnit/console/HTML carry `unverifiable`. Web fixture tests `media_probes_collect_showing_player_and_drm_evidence`, `web_app_hook_supplies_authoritative_player_evidence` and `tizen_avplay_parser_and_source_health`; Android `ProbeTest` (7 tests) covers the collector and the stub APK builds, Swift `ProbeCollectorTests` pass. The `Player => Video Playing` probe passed on both TVs in the 2026-10-29 runs; the Tizen collector now ignores an unused AVPlay `NONE` state so it cannot contradict HTML media. On 2026-11-04 the Apple TV runs passed `Showing` coverage/decoded and `Player` position/duration/muted/resolution; decoder and DRM stayed unverifiable because the Apple collector/stub exposes no evidence. Android playback probes passed on the phone and TV on 2026-11-16 (`Showing` coverage/decoded and `Player` Playing with position/duration/muted), while USB remains unexercised (HD-5/HD-8); on iOS the transport, inspector and the stub's `Player => Video Playing` check passed on hardware on 2026-11-15, while hook/decoder evidence remains tvOS-only. |
| `impresario-connector` (raw CDP + es5 helper + page resolution + `launch:headless`) | done | `fixtures_suite.rs` (spec 10.3 acceptance): 1 end-to-end session on `fixtures/web/index.html` covering handshake/capabilities/device info, click/type/append/clear/longpress/select/focus/keypress/back, hidden/disabled/obscured/count/text/xpath checks, auto-wait, scroll/scrollto (window + `scroll.html` container), shadow contenteditable, app restart + helper re-injection, in-band + out-of-band screenshots (PNG header parsed), console log stream, cancel by id (CANCELLED + PROTOCOL for unknown), multi-session + shutdown + SessionClosed, TV D-pad session, `launch:headless` + `app launch`/`app restart`, auth (token metadata/body) and error mapping — all against real headless Chrome; plus the media/probe, optional-hook, Tizen-AVPlay, INS-R4 locator and INS-R7 frame fixtures (eight integration tests without the feature, eleven with it - the locator, frame and INS-R3 push suites have raw entries, with chromiumoxide locator/frame/fixture entries feature-gated); 74 unit tests (keys, script ES5 lint plus the INS-R3 observer/binding and INS-R7 frame checks, pages HTTP framing, png coverage including the uniform-region negative case, focus, launch, probe, source health, locator wire adapter/ambiguity/count/hidden, change-signal/opt-in); the raw locator and frame suites and all 74 unit tests run in CI; `cargo test -p impresario-connector` is the gate |
| `impresario-connector` (chromiumoxide backend) | done (feature `chromiumoxide-backend`) | the same fixture suite passes with `cdp_backend=chromiumoxide` (pre-INS-R4 evidence); INS-R4 adds a matching locator entry point and INS-R7 a matching frame entry point, which run only when the feature is enabled (default CI runs the raw entries): `cargo test -p impresario-connector --features chromiumoxide-backend`; 79 unit tests are gated in with the feature (the default 74 plus the five chromiumoxide-specific tests); `cargo clippy -p impresario-connector --all-targets --features chromiumoxide-backend -- -D warnings` remains the feature gate |
| Element Inspector (`impresario inspector`, `impresario-locator`, `impresario-inspector-core`) | implemented; **web-family, Android and Apple acquisition; CI green; Android, tvOS and iPhone Wi-Fi acceptance done; Flutter Layer A + keyboard-hide acceptance and Flutter detection/`FLUTTER_SEMANTICS_OFF` banner done (2026-11-26); web/webOS/Tizen runner locator execution done; subscribable MCP view resource done; post-commit locator verification and scene file watching done; web push binding done; file-lease run coordination done; same-origin web iframe traversal CI-verified (INS-R7); Android/Compose helper packaging, `testTag`, TV focus model and remote D-pad done in code (INS-R8); anti-breakage gates done (`buf breaking`, run-path latency, handshake matrix, locator completion/hover); Flutter widget enrichment and visual fallback done in-package (INS-6.3/6.4; debug/profile; no OCR/template hash), with Android harness acceptance 2026-12-02 and iOS Flutter Layer B QA-harness acceptance 2026-12-23, Android WebView/Apple WKWebView devtools DOM bridging and tvOS native-locator hardware acceptance (blocked on Apple profile renewal) documented** | `impresario inspector` serves an embedded SPA + JSON/SSE API on port 7311 (loopback default, token required off-loopback) and holds one connector session through the additive unary `Inspector` RPCs. `impresario-locator` implements the canonical grammar, matcher, printer and ranked synthesis; `impresario-inspector-core` implements normalized snapshots, delta diff/apply (with reorder), geometry pruning/focus retention, selection fingerprints, compact view, scene column resolution and a mock harness. The connector injects an ES5 viewport-pruning script and serves `Snapshot`/`Input`; the master adds scene preview/commit/undo through `impresario_core::scene_edit` (byte-preserving, SHA-256 revisions, atomic writes) and 22 `inspector_*` MCP tools (including `inspector_hide_keyboard`); while attached, the view is listed and readable as the MCP resource `impresario://inspector/{device}/view`, and `resources/subscribe` emits `notifications/resources/updated` on revision changes. Web changes push through an in-page `MutationObserver`/`Runtime.addBinding` channel (INS-R3; opt-in per session, with polling fallback), while Android/Apple refresh at `inspector.fps`. Same-origin iframes are part of that viewport (INS-R7): the ES5 script walks nested frames, hangs their nodes under the owning `<iframe>`, maps frame-local geometry into top-level coordinates, records `raw.frame` paths and caches the deep active element; locators, checks, focus, JS key dispatch, hide-keyboard and coordinate taps all cross frame boundaries, and visibility intersects an element's top-level rect with its frame clip. Cross-origin frames stay opaque. INS-R8 makes the Android side Compose-ready: Gradle packages the three APKs in CI, `testIdFromResourceId` maps `resource-id` to `testId` only when the app opts into `testTagsAsResourceId` (JVM-tested), and the SPA ships a TV D-pad plus arrow/Enter/Back keyboard bindings. INS-R2 adds file-lease coordination: the inspector holds `jobs/leases/inspector.<device>.json` while runs keep `<device>.json`; `inspector.run_conflict=readonly` (default) keeps inspection live but rejects input with `LEASE_READONLY`, `exclusive` detaches the inspector and `block_run` refuses the run; mode/owner is surfaced in `/api/status`, `/healthz`, `/api/devices`, `inspector status` and the SPA banner. CI run `45338868848` at `c6ae5b0` passed all eight jobs with the lease code and its tests. CI run `45776126562` at `4dd3464` passed all eight jobs with INS-R7/R8, including `frame_suite_raw_backend` against real Chromium on Linux, the 74 default connector unit tests and the Android JVM/APK job. Scene commits re-resolve the written locator cell against the live snapshot (`verification` in the response) and open scene files are polled by SHA-256; external edits arrive as SSE `update` events with `kind: "scene"`, which the SPA reloads when idle or reports over a pending preview. `impresario inspector bench` measures the hardware-free core pipeline. The connector run path executes canonical `LOCATOR` cells by resolving them against an inspector snapshot with the shared matcher and rewriting to a unique CSS handle; `fixtures/web/locators.html` covers role/name, id, testid, shadow DOM, ambiguity, `index`, `Count`, `Hidden`, ordinary checks and present/missing probes; the raw suite passed CI and the chromiumoxide entry point is gated behind the feature (INS-R4). **Verified:** CI run `43267372004` at `e9838c8` passed all jobs (rustfmt, clippy `-D warnings`, workspace tests, Windows release build, editor, Android, Apple); no local Rust build/test ran. CI run `45122513397` at `cabd15d` passed all eight jobs again, including the INS-R4 raw locator suite and the Windows release build. CI run `45227377733` at `dcf1f9e` passed all eight jobs with the INS-R5 MCP view resource, its subscription watcher and the fake-inspector integration test. CI run `45229626731` at `d8d27e3` passed all eight jobs again after the watcher-handoff fix and its racing-resubscribe test. CI run `45336056795` at `ce00739` passed all eight jobs with the INS-R3 in-page push binding, including `push_watch_reports_page_changes` against real Chromium and `inspector_push_is_opt_in`. Android/Apple acquisition, inspector app launch, the bulk snapshot, iOS back button, long press, main-thread dispatch and attribute batching are covered by CI `43644830430` / Apple Xcode `43644830416` at `c3c0b74`; the physical iPhone Wi-Fi run is recorded in the priority section (I-194/I-195/I-197/I-198). Android phone/TV inspector input (including `keyboard hide`), tvOS typing/`keyboard hide` and real-app Flutter Layer A plus keyboard-hide acceptance are recorded in the priority section (2026-11-15/16). Agent snapshots are treated as untrusted input (2026-11-24): `snapshot_from_proto` skips malformed/duplicate/cyclic/missing-parent/over-depth nodes into `degraded[]` with `nodes[i]` paths, enforces 5,000 nodes, depth 80, text/identifier/`raw`/message limits and a 256-entry degraded cap, clamps non-finite geometry, strips control characters and preserves RTL/bidi; ten unit tests and a 128-case proptest cover conversion, validation, JSON round-trip and compact rendering, with CI run `45392866814` at `df13adb` green. Flutter detection and the `FLUTTER_SEMANTICS_OFF` SPA banner landed 2026-11-26 (`d3235ec`): CI run `45813887017` passed all eight jobs, and the downloaded Windows artifact reported `framework=flutter` for all 29 Doo Staging nodes (no degradation; its semantics are on) while serving the banner markup and logic. INS-6.4 adds the template-only visual fallback (I-221): `POST /api/visual/region` and MCP `inspector_region_locator` normalize a screenshot rectangle into a fragile `region=` locator, the Web UI auto-enables Region only when no visible tree exists (or `NOT_INSPECTABLE`/`FLUTTER_SEMANTICS_OFF`) and shows a black/uniform-frame note that points to TASK-3, and the Flutter example includes an `ExcludeSemantics` target plus tests. The locator grammar has no template hash or OCR, so neither is claimed; local JS/format/Dart checks passed and CI run `46589883191` at `1441737` passed all nine jobs and the aggregate gate, with Android on-device acceptance passed on 2026-12-02. **Not implemented:** web Layer B is unavailable (`dart:io` is a no-op) and Flutter web Layer A host-browser acceptance passed 2026-12-18, a shared device session/resident scheduler (the file leases coordinate conflicts but each process connects independently), and the Apple WKWebView devtools DOM bridge (Apple `webView` nodes are detected and keep the native accessibility subtree with `WEBVIEW_UNAVAILABLE`; Android WebView content is now bridged over CDP per I-263/INS-R7). Native Android/Apple execution of canonical locator cells is implemented (INS-R4): the master resolves the cell against the executor's inspector snapshot and rewrites it to an additive `NODE_REF`; Android is hardware-accepted, while tvOS hardware execution awaits profile renewal. Scene authoring is a dialog-free flow in the Scenes tab of the 2026-12-14 tabbed inspector redesign (searchable picker, three-step composer, inline replacement confirmation, rename/remove, undo); the committed Playwright suite, ID cross-check and JS syntax check pass against the mock API, and the TypeScript + Preact + Vite SPA migration completed on 2026-12-17 (I-240; INS-R14 / RD-6, PR #89) with the Vite-built embedded assets and CI typecheck/build/stale-asset gate. The 2026-12-16 accessibility audit (RD-8) adds `tests/accessibility.spec.mjs`: axe WCAG 2.1 A/AA scans are clean in both themes across the four panels, scene table, palette and shortcuts, with focus traps, tablist/tree keyboard navigation and RTL-safe values; automated only, no screen-reader pass (PR #83). The RD-9 visual baselines (PR #85) commit 14 Linux CI-generated PNGs for the four panels in both themes, the overlays and the narrow stacked layout; non-Linux local runs skip them. CI run `49482297437` at `d39f001` passed all jobs and the aggregate gate; dependency review `49482297489` and Rust advisories `49482297737` passed; PR #76 merged as `9d5a288`. Design, status and backlog: `INSPECTOR.md`. |
| Android agent (Kotlin: `:agent` app, `:agent-instrumentation`, `:agent-core`, `:driver-uiautomator`) | done — verified on a real Android TV | `agents/android/tools/run-tv-suite.ps1` acceptance on the TCL TV over Wi-Fi (`docs/DEVICES.md` §2.5): driver class **26/26 in 160 s** and wire class **2/2 in 100 s**, each in its own fresh `am instrument` process (vendor freeze timer, I-68), zero `doFreeze` on impresario packages in either window; the wire class drives the published proto over real gRPC (full action/check matrix + cancel + shutdown), and the TV semantics are I-64..I-73 (D-pad, leanback IME/hint handling, `longpress` key hold, `scrollto` budget, `background`); the touch phone path is verified live too (Galaxy A51, Android 13, Wi-Fi — `docs/DEVICES.md` §2.7, `run 20261018-103702-ee29`), including the I-75 `scrollto` end-of-container fix; app-data reset hardening landed 2026-10-19 (I-82: `clear_data` honored on `LAUNCH`, `pm clear` output verified, a refused clear degrades to a WARN + force-stop cold start — the Realme RMX3997 ROM denies shell `CLEAR_APP_USER_DATA`; live MCP re-run `20261019-064750-dca4` passed); the 2026-11-16 10-act suites passed on the Galaxy A51 phone (10/10 acts, 107/107 steps, `run 20261116-075901-c09c`) and the Android TV (10/10, 111/111, `run 20261116-075630-6923`) after I-205..I-207, and `keyboard hide` was validated on both. |
| `impresario-apple-auth` + `impresario account` | implemented; live free-team login/2FA verified 2026-10-28; API-key provisioning unverified | Vendored MIT `isideload` auth/anisette/dev/util subset; `impresario account login`, `status` and `logout` are dispatched before workspace resolution. The wizard prompts for the Apple ID and password with `rpassword` (password zeroized, never written/logged), performs GrandSlam auth, supports trusted-device, SMS and legacy `hsa` 4-digit SMS 2FA (SMS-first by default, select number, resend, back, cancel; voice-only numbers are not offered for SMS) and team selection. The email/team/token/`spd` session and anisette state are AES-256-GCM files under `~/.impresario/apple/`; the 32-byte key lives in the OS keyring under `impresario.apple`/`session-key`, and `status --online` rebuilds the developer token from `spd` + anisette. The auth crate also has an App Store Connect API-key client that signs a short-lived ES256 JWT and calls the devices, bundle IDs, certificates and profiles endpoints. Offline tests cover the store, redacted diagnostics, 2FA method/NMS number selection/fallback, SMS challenge validation, token refresh, JWT signature/claims and API error classification; the live free-team Apple ID login/2FA completed on 2026-10-28; no paid-team API key was used (I-151/HD-2). |
| Impresario Agent for Apple (Swift: `AgentCore`, `ImpresarioWire`, `AgentService` + the `agents/apple/Xcode` targets) | done in code; Swift package tested on Linux; 105-step physical tvOS stub play (long and short ids) and actual host/no-stub runs (long and short ids) passed; iPhone Wi-Fi inspector and 107-step suite passed | `swift build` + `swift test` green through WSL (Ubuntu 22.04, Swift 6.4.1; `docs/DEVICES.md` §3.1): **173 tests, 0 failures** in one bundle — 32 `AgentService` (loopback suites against a real grpc-swift server on an ephemeral port with the generated client: handshake/device info/capabilities including probe sources, the whole action + check matrix over the wire, cancel, heartbeats, `SessionClosed`, token auth, `StreamLogs`, second-session rejection; plus the protocol conversion and element-type map) and 141 `AgentCore` (selector parsing incl. predicates, the 6.2 key table, the 6.3 D-pad navigator, ordered dispatcher, command executor on a fake driver incl. deadlines/cancel/hidden/`clear_data` WARN, PNG builder, state/log bus, and the probe collector). Shutdown ordering is I-90 (found with `SWIFTNIO_STRICT=1`, which crashes on any task scheduled after a loop stopped), TV semantics I-86/I-87, clean state I-84. The Xcode deliverables (`project.yml`, host apps, stub fixture, UI-test bundle + ObjC shim) are compiled unsigned by `Apple Xcode`. On 2026-10-26 the pre-rename bundles were signed and installed on the physical Apple TV `RAMA (4)` (`AppleTV5,3`, tvOS 26.1 `23J582`) over a pure-Rust RemotePairing/RSD/AFC pipeline; the personalized DDI was mounted, the UI test started over the direct-RSD path, and `AgentRunnerTests/testServe()` passed with a real gRPC `Handshake` and `Shutdown` (I-150). The product rename is implemented: targets `ImpresarioAgent-iOS/-tvOS`, `ImpresarioAgentTests-iOS/-tvOS`, `ImpresarioStub-iOS/-tvOS`; bundle ids `com.impresario.agent`, `com.impresario.agent.tests`, `com.impresario.stub`. On 2026-10-27 the full stub play `20261027-063121-00d6` passed 105/105 steps on `RAMA (4)` (tvOS 26.1 `23J582`) with the long tvOS ids, covering `XCUIRemote` focus, text, scroll, selection, long-press and media (`Player => Video Playing`); 13 screenshots were recorded. On 2026-10-28 the real `ImpresarioAgent` host passed the ordinary actual-app path with no stub installed (`20261028-060832-b7cc`, 2/2 steps, 59.6 s, `agent-host.png`) using the same long-id set. The renamed short-id bundles are signed/installed with the `default` set (profiles expire 2026-11-04); the ordinary host/no-stub run passed (`20261028-100103-b9ab`, 2/2, 35.4 s, `agent-host-shortid.png`), and the full short-id 105-step stub play passed (`20261028-110828-b477`, 105/105, 5m51s, I-156). On 2026-11-04 the deeper media probes ran on the same TV: core `20261104-093812-6688` passed 11/11 (`Showing` coverage+decoded, `Player` playing/position/duration/muted/resolution, poster coverage), positive control `20261104-094544-4063` correctly failed bare `Showing => Broken` on the uniform empty slot, and `20261104-094934-4728` passed `not Showing => Broken` while recording decoder/DRM as unverifiable (I-168). Paused playback, the local-network prompt and iOS hook/decoder evidence remain unverified (HD-1; `agents/apple/README.md`, `docs/DEVICES.md` §3.3); a fresh personalized DDI mount was closed on 2026-11-16 (`run 20261116-095124-369b`). The iPhone Wi-Fi inspector and 107-step suite evidence is in the priority section |
| Live E2E (master CLI → connector → headless Chrome) | verified | `impresario run` on a scratch workspace (local `web` device, `file:///…/fixtures/web/index.html`): connector auto-spawned on an ephemeral loopback port, play passed 8/8 steps in 3.1 s, exit 0; `report.json`/`junit.xml`/PNG screenshot written (image shows the driven fixture page) |
| Live E2E (master CLI → Android agent → TCL Android TV) | verified | `impresario run` on the scratch TV workspace over Wi-Fi: agent auto-installed + started, network dial + handshake + session, full smoke play green — `run 20261018-094855-ddb9: passed (1m46s, exit 0)`, 1 device, 1 play, 2 acts, 89 steps, 0 failed (Act 1 scenario tour 1m02s incl. D-pad `scrollto` row 29/0, text entry, selection, key log; Act 2 app-control lifecycle 19.5s incl. `background`/`launch`, `restart`, `terminate`); agent process ≈ 100 s < the ~223 s freeze budget (I-68). First attempt hung silently before the play — fixed as I-74 (lazy `StreamLogs` headers vs a tonic client that awaits the open); re-verified after I-75: `run 20261018-104405-4f10` (1m42s, 89 steps, 0 failed); the 10-act suite passed after I-206/I-207 as `run 20261116-075630-6923` (10/10 acts, 111/111 steps, 94,042 ms, 12 screenshots) |
| Live E2E (master CLI → Android agent → Android phone) | verified | `impresario run` on the scratch phone workspace over Wi-Fi (Galaxy A51, Android 13, device `pocket_phone`, `docs/DEVICES.md` §2.7): agent + stub auto-installed, network dial + handshake + session, full touch smoke play green — `run 20261018-103702-ee29: passed (1m53s, exit 0)`, 1 device, 1 play, 2 acts, 86 steps, 0 failed (Act 1 scenario tour 1m19s incl. touch `scroll`/`swipe up`/`swipe down`/`scrollto` both ways, text entry with `key backspace` echo checks, selection, `key back`/`key home`, device info `tv=false`; Act 2 app-control lifecycle 16.3s). The first attempts exposed the I-75 `scrollto` bug (end-of-container signal); the 10-act stub suite later re-passed after I-205/I-206 as `run 20261116-075901-c09c` (10/10 acts, 107/107 steps, 95,020 ms, 12 screenshots) |
| Live E2E via MCP (MCP server → Android agent → Realme phone) | verified | the whole loop through `impresario mcp` alone — a small-agent smoke with no CLI and no hand-run adb (the server's own prepare installed the APKs and started the agent): `devices_check` reported RMX3997 / Android 16 / UiAutomator2 / 720×1604, then `run` of the bare play name `mobile_smoke.play` passed — `run 20261019-061207-92f9: passed (1m43s, exit 0)`, 2 acts, 86 steps, 0 failed (touch `scroll`/`swipe`/`scrollto` both ways, text entry with echo checks, selection, `back`/`home`, device info `tv=false`; lifecycle `background`/`launch`, `restart`, `terminate`); the screenshot and report came back through `impresario_artifact_get`/`impresario_report_get` and stdout stayed protocol-only all session. The first attempt exposed the bare-play-name + refusal-detail gap fixed the same day (I-80) |
| Live E2E (Phase 3 no-tool runs: web + phone + TV) | verified | After the native ADB and managed-browser changes, the converted workspaces were rerun with `PATH` reduced to `C:\Windows\System32;C:\Windows` (`Get-Command adb` empty) and `IMPRESARIO_HOME=target\phase3-home`. Headless Chrome via managed Chromium `run 20261020-154341-d767` passed 9/9 steps in 2.42 s; Realme RMX3997 `run 20261020-153947-986f` passed 2 acts/86 steps (1m43s); Smart TV Pro `run 20261020-154152-216d` passed 2 acts/89 steps (1m34s). The wizard wrote live phone/TV/web definitions, and a fresh Impresario key paired through the Android pairing-code screen and then passed `device check`. `impresario doctor --json` exited 0 with `android`, `androidtv` and `web` all `ready`, managed Chromium found without PATH, and `adb on PATH` reported as not present/not needed. Logs and doctor output are under `target\phase3-*.json/txt` on this host (not committed). |
| Live E2E (Phase 2 theatrical DSL, converted workspaces: web + phone + TV) | verified | The three Phase-1 scratch workspaces were converted on 2026-10-20 to the canonical table/theatre/`Perform:` forms (the migration command has since been removed). All three then validated with **0 warnings** and were `fmt --check`-clean. The phone scene needed one cleanup: four TV-only pieces (`KeysRow`, `Alpha`, `Bravo`, `KeyLog`) that the shared scene declared but the touch play never used were removed to clear `IMP-DSL-043`; this did not touch the generated theatre and the final run used the cleaned workspace. Real runs: headless Chrome `run 20261020-133846-23c0` passed 9/9 steps in 1.87 s; Realme RMX3997 `run 20261020-134217-2dfe` passed 2 acts/86 steps in 1m35s; Smart TV Pro `run 20261020-133548-61d9` passed 2 acts/89 steps in 1m38s. All reports are schema v2 with stage spans and JUnit `stage_sources` pointing into the generated theatres. Workspaces/logs are under `%TEMP%\impresario-phase2-e2e` on this host (not committed). The TV agent APK had been installed only for secondary user 10, fixed by reinstalling all three APKs with `install --user 0` (`docs/DEVICES.md` §2.6) |
| Reporters (console/junit/json/html) | done | `tests/reporters.rs` insta snapshots (console plain + color, junit.xml, report.json (the executor writes schema v3; v2 reports still deserialize), report.html with base64 embed and missing-file fallback); Act example display names, stage source spans, secret-key masking and the probe evidence table are covered |
| `impresario fmt` | done | `impresario_core::fmt` (idempotence property test, comments/blanks, Unicode-width table alignment, absent cells) has unit tests; committed `examples/` are canonical and `fmt --check`-clean. The pre-1.0 `migrate` command and module were removed; old `Pieces:`/inline-`Stage:` files are rejected |
| `impresario run --arg` / theatrical runtime | done | planner tests cover `--arg` precedence (CLI > Examples > default), unknown/malformed arguments (IMP-DSL-032), nested stage expansion, cycles/depth and report display data; MCP `args` maps to the same code path |
| Resident runner (`impresario service`, schedules, watchers) | implemented; CI green (I-169..I-183) | Per-user foreground/detached runner with pid lock, state/events/log under `~/.impresario/service/`, pause/resume, 10 MiB log rotation and Windows/macOS/Linux autostart hooks. On Linux (I-183) install writes the `systemd --user` unit and its `default.target.wants` enablement symlink, or an XDG autostart entry when `$XDG_RUNTIME_DIR/systemd` is absent; switching backends removes the other hook and uninstall removes all of them. `schedule` and `watch` list/show/add/edit/rm/enable/disable/start/stop/pause/resume/status/dumps/run-now/next; YAML edits preserve comments and validate the complete prospective file. Core tests cover the config model, `once`/`daily`/`weekly`/`interval`/cron, America/New_York spring-forward and fall-back, and layer merging; `tests/resident_cli.rs` covers add/disable/remove, `--when`, next-fire output, invalid names and stopped service status; `tests/resident_autostart.rs` runs the Linux systemd and XDG install/uninstall paths through the real CLI; master unit tests cover backoff clamping, retention, outcome classification, infrastructure-streak transitions, failure signatures, throttle windows, all four autostart payloads and the I-182 fake-time soak (24 h, 1440 iterations, bounded state/index/reports); `tests/run_mock.rs` adds a repeated real mock-agent transport soak. CI run `42637037358` at `1b25a77` passed all eight jobs. Notification routing records `watch_notify`, `watch_notify_suppressed` and `schedule_notify` events; schedule `notify.on`, dedup/throttle and one recovery event are wired. Notification delivery (I-171) adds the layered `notifications:` config, quiet hours, persisted per-channel rate limits, OS toasts, webhook POSTs, keychain-backed bearer secrets, `notify_delivery` events and `notify list|open|secret`; `CI` run `42256893964` at `c6d899d` passed every job. The MCP resident tools (I-172) join the same state and expose `service_status`, schedule list/add/remove/run-now, watcher list/start/stop/dumps and the scheduling resource; their tests are written and CI run `42411809934` at `b855fc6` passed all five jobs. The TUI Resident screen (I-173) renders the same join read-only with a two-second refresh, workspace-menu and `/resident` access and `j`/`k`/`g`/`G` scrolling; its render test pins the service, schedule, watcher and dump sections, and the menu snapshot covers the new row, with CI evidence green in `CI` run `42418357707` at `75e0c16`. The scheduler follow-up (I-174) resumes same-workspace state, anchors the first recurring fire, honours missed fires configured while the service was off, labels schedule/watcher jobs and filters dumps by `on_failure.dump`; CI run `42419472476` at `920235a` passed all five jobs. The watcher follow-up (I-175) reloads pacing/run/backoff/notifications each active iteration and makes `priority: low` yield to queued same-device jobs; CI run `42452449971` at `8b1e39c` passed all five jobs. The D-39 follow-up (I-176) adds explicit `gap`/`no_gap` watcher leases: no-gap keeps the device lease across iterations, releases it on stop/pause/disable/mode change and shows the mode in every watcher view; CI run `42453321870` at `39b4ed6` passed all five jobs. The heartbeat/version follow-up (I-177) writes `heartbeat_at` every 500 ms and the runner version to `service/state.json`, reports `heartbeat_stale`/`restart_required` in `service status`, the MCP status tool and the TUI Resident screen, and makes `service start` restart a runner from a different binary version; CI run `42456577134` at `482e21c` passed all five jobs. The normal-report retention follow-up (I-178) applies each watcher's retention limits to the normal run reports of its iterations through a per-workspace index and prunes dumps plus indexed reports as one newest-first pool at most once per minute; CI run `42471143488` at `6332b31` passed every job. The failure-policy follow-up (I-181) makes only infrastructure-class failures advance watcher backoff, resets it on test/unverifiable/success and honours `treat_unreachable_as: test`; profile errors keep the conservative failure-streak backoff; CI run `42479050266` at `9a293f6` passed all eight jobs. The optional tray icon is decided against (I-180). CI run `41861343850` at `c15caa0` completed successfully; the I-170 follow-up is green in `CI` run `42015082751` and `Apple Xcode` run `42015082773` at `8ee6180`; the I-171 follow-up is green in `CI` run `42256893964` at `c6d899d`; the I-172 follow-up is green in `CI` run `42411809934` at `b855fc6`; the I-173 follow-up is green in `CI` run `42418357707` at `75e0c16`; the I-174 follow-up is green in `CI` run `42419472476` at `920235a`; the I-175 follow-up is green in `CI` run `42452449971` at `8b1e39c`; the I-176 follow-up is green in `CI` run `42453321870` at `39b4ed6`. |
| Docs (`docs/*.md`, examples, fixtures) + `README.md` | done (DSL, PROBES, PROTOCOL, DECISIONS, DEVICES, STATUS, ERRORS, LSP, MCP, WEB, CLI, SCHEDULING, PARITY, CONFIG, SIGNING, SPIKES, THIRD_PARTY, README) | DSL.md covers syntax, semantics, selectors and the `Showing`/`Player` probe grammar; PROBES.md covers the evidence model, verdict policy, per-platform reachability, fallback rungs, fixtures and the in-app SDK contract; PROTOCOL.md documents the wire contract as implemented (sequences, 7.2 rules, error-code table, endpoint resolution, I-74 lazy log stream); PARITY.md is generated from the planner's support tables and guarded by `tests/parity_doc.rs` (`IMPRESARIO_PARITY_BLESS=1` rewrites); CONFIG.md is generated from `settings::docs_table()` and guarded by `tests/config_doc.rs`; DECISIONS.md holds I-01..I-199 (I-91..I-98: the phase-0 spikes; I-99: webOS; I-100: `--workspace` placement; I-101: the yaml-edit list workaround; I-102: `init` replaced by `workspace new`, superseding I-11; I-103..I-108: the device/app split, app binding, diagnostics and deferred wizard; I-109: the TV stub gap; I-110..I-119: theatrical DSL, formatter, Examples/`--arg`, report v2, workspace scans, LSP, qualified references/interpolation scope, lints 060/061 (originally 049/050) and reporter behavior; I-120: Phase 2 live acceptance and spacing verification; I-121..I-124: native Android/libadb and live pairing, the Windows key-store workaround, managed Chromium, wizard/discovery/pair and doctor; I-125..I-130: the TUI-as-CLI-client architecture, jobs/daemon/leases, profiles, the ConPTY harness, test-explorer semantics and Phase 4 acceptance; I-131: the landing-first wizard navigation and PATH self-install; I-132: doctor's broken-config/device resilience; I-133: Phase 4 close-out and the deferred device-verification debt; I-146: remote CI and the 2026-10-25 hardware window; I-147: Tizen hardware protocol corrections; I-148: the withdrawn Apple simulator test gate; I-157: the 2026-10-29 LG/Tizen native hardware close-out, Samsung profile creation and Tizen package-ID limit; I-158: the pre-release 1.0.0 reset with the minimal device schema, no migration, dynamic ports and the full non-IR key set; I-161: the Android screen-level swipe-direction fix; I-162: the TASK-3 Phase 2 actor/group/audience/stage-resolution close-out; I-163..I-167: LSP actor/group diagnostics, completion and hover, stage implementation/audience lenses, actor-aware stage completion with coverage quick-fixes, and `Check:` probe completion, probe-matrix hover and detailed `IMP-DSL-013` diagnostics; I-168: Apple TV deeper media-probe hardware evidence and uniform-region semantics; I-169: resident runner, scheduler and watcher slice; I-170: resident notification routing and duplicate-failure throttling; I-171: resident notification delivery, quiet hours, rate limits and webhook secrets; I-172: resident MCP tools and the scheduling resource; I-173: the TUI Resident screen; I-174: resident scheduler persistence, missed fires, job labels and filtered dumps; I-175: live watcher reload and low-priority yielding; I-176: watcher no-gap lifetime leases (D-39); I-177: resident heartbeat and version handshake; I-178: watcher normal-report retention; I-179: granular CI jobs and the retry-safe Android Gradle bootstrap; I-180: the optional tray icon is not implemented; I-181: watcher backoff follows infrastructure failures only; I-182: fake-time watcher soak and bounded resource hygiene; I-183: Linux autostart enablement and the XDG fallback; I-184: the TUI theatre coverage matrix; I-185: MCP tags, background jobs and the probe reference; I-186: probe evidence in the run view; I-187: the TUI probe support screen; I-188: the actor/group CLI and TUI editor; I-189: actor/group rename in the devices config and DSL files; I-190: live probe inspection, report schema 3 and the evidence bundle; I-191: dump-bundle reads over MCP; I-192: the embedded web console; I-193: the light-first web console redesign; I-194..I-198: iPhone inspector app launch, stub parity (back button, long press, icons, bulk snapshot), suite seeding, main-thread dispatch and attribute batching; I-199: pure-Rust USB pairing and address-keyed pairing records); SPIKES.md carries the S-1..S-8 evidence and verdicts, updated with the Phase 3 S-1 and Phase 4 S-5 outcomes; THIRD_PARTY.md records every dependency/reference/managed-payload license, including the Phase 4 TUI/job crates; DEVICES.md records per-platform setup and hardware evidence, including the Phase 3 native ADB, pairing, wizard and managed-browser sections (§3 covers the Apple package and the Xcode commands); LSP.md documents the language server; MCP.md documents the stdio MCP server (tools, resources, per-client wiring, I-80, resident tools in I-172); SCHEDULING.md documents schedules, watchers, dumps, notifications and the resident clients; CLI.md documents the TUI, jobs/daemon, profiles, the resident runner, test explorer and the manual three-Windows-shell checklist; README.md's quick start is executed by `tests/mock_cli.rs` (workspace create/validate/run against `mock-agent`) |
| CI workflows | green on GitHub Actions | The public repository `https://github.com/Mohamed-Kilany/impresario` runs two workflows. `CI` now exposes each stage as a separate job (I-179): `rustfmt` (`cargo fmt --all -- --check`), `clippy (ubuntu-latest)` (`cargo clippy --workspace --all-targets --locked -- -D warnings`), `cargo test (ubuntu-latest)` (`cargo test --workspace --locked --jobs 1` with dev/test debug info disabled; the runner ships Chrome, so the connector fixture suite runs; the link settings avoid the hosted runner's lld SIGBUS on large parallel test links), proto (`buf lint` plus `buf breaking` against a detached worktree at the previous commit patched with the current `buf.yaml`; `buf` 1.47.2), Windows release CLI (`windows-latest`, `cargo build --locked -p impresario-master -p impresario-connector --release`, uploaded as `impresario-windows-x64`), editor (TypeScript, WASM corpus and VS Code host), Android (`gradle --no-daemon test` plus `assembleDebug`, JDK 17 + SDK, IPv4 preference, a retry-safe Gradle 9.6.0 download from the official host with Huawei/Tencent mirrors and SHA-256 verification, then a three-attempt test retry), and the Apple Swift package (`setup-swift` 6.2 + `zlib1g-dev`, `swift package resolve`/`build`/`test`; `swift-log` is exact-pinned to 1.9.1 so the Xcode 16.4 and Linux Swift 6.2 gates agree). A final `all checks` gate (`if: always()`, `needs` every job) is the single aggregate status. The previous five-job workflow was green in run `42256893964` at `c6d899d`; the granular workflow is green in run `42471143488` at `6332b31` (all eight jobs, including the aggregate `all checks` gate). `Apple Xcode` run `42015082773` at `8ee6180` built the renamed unsigned tvOS and iOS stub/UI-test targets with `xcodebuild`; its `impresario-apple-unsigned` artifact contains the `.app` bundles and `.xctestrun` files. Earlier downloads had **zero** cross-platform `Info-*.plist` files and no top-level `_CodeSignature`/`embedded.mobileprovision` on the tvOS bundles. The macOS runner cannot reach the LAN Apple TV, so CI proves compilation only; the physical install/agent/handshake and 105-step play evidence is separate (I-150...I-153). The short-id `master` artifact now has provisioned profiles and passing host/no-stub and 105-step stub hardware runs (`docs/DEVICES.md` §3.3). Workflow YAMLs are also parse-checked by `tests/ci_workflow.rs` |

## TASK-2 phase status

| Phase | State | Evidence |
|---|---|---|
| 0 | settled (S-1..S-8) | Verdicts and ladder rungs in `docs/SPIKES.md`; licenses in `docs/THIRD_PARTY.md`. Go: Android (S-1), Apple (S-2), webOS (S-3), Tizen (S-4), CLI/TUI/config (S-5), signing (S-6/S-7), WASM editor (S-8). Hardware validation is scoped per spike. |
| 1A | done | `home.rs`, layered `settings.rs`, workspace resolution, `config`/`workspace` commands, generated `docs/CONFIG.md`; full Rust gate green (commit `61751f8`). |
| 1B | done (wizard closed by Phase 3) | Split device/app models and merged layers, endpoint/auth/options derivation, `device`/`app` commands, plan/exec/transport/MCP/LSP app awareness, examples updated. The 1.0.0 reset reduces the public device schema to optional name, exact type and IP; transport, ports, pairing and signing are derived at plan time. The interactive wizard and discovery/pairing are implemented in Phase 3 (I-124, gap 9 closed); installed/signature `app check` remains later work. |
| 2 | done (live E2E verified 2026-10-20) | Table-form scenes, `.theatre` stages, `Perform:` / nested expansion, `Actors:`/groups, exact `Audience:` resolution, `Perform For/Except` (I-162), Act parameters, `Examples:` one-row-per-execution, `${param.*}`/`${example.*}`, `--arg` precedence, formatter, lints 043 and 053..061, report schema v2, stage source locations in console/HTML/JUnit, qualified `Theatre.Stage` references and LSP theatre/formatting support. The pre-release parser accepts only these canonical forms; `Pieces:` and inline play `Stage:` blocks are rejected and the migration command is removed. The live web + phone + TV E2E ran green on converted workspaces (run IDs in the Live E2E row and gap 11 closure). |
| 3 | done (live Android/web verified 2026-10-20) | Native Android transport on `libadb` 0.6.0 with USB/TCP/mDNS discovery, wireless pairing, shell v2/exec streams, sync APK install, instrumentation output, forwarding fallback, logcat, screencap, `pm clear`/force-stop, `getprop` and native forwarding - no `adb` process (I-121). Managed Chromium download/verification with consent and Windows sandbox ACLs (I-123), `doctor` human/JSON output, and the device wizard/discover/pair surface (I-124). Live acceptance: web/phone/TV E2E and a fresh-key pairing with `adb` absent from `PATH`; `doctor --json` exit 0 with Android, Android TV and web `ready` (`target/phase3-doctor.json`). The 1.0.0 schema exposes only type and IP; agent and connector listeners are allocated dynamically. The wizard's post-IP webOS passphrase save and Tizen profile create/import/keep steps landed 2026-11-27 (I-216) without adding device fields. USB data and non-Windows Chromium archives remain unverified (gaps 10, 15, 16). |
| 4 | done (live acceptance 2026-10-21; landing/PATH/doctor pass 2026-10-22) | TUI, job store/supervisor, device leases, `--on-busy`, profiles, test explorer and file operations shipped as described in the component row and `docs/CLI.md`; decisions I-125…I-133. The Rust gates are green (`fmt --check`, `clippy --workspace --all-targets -- -D warnings`, `test --workspace`). W-CLI §3.6 evidence: 3 real-binary ConPTY tests (first-run, slash completion + help, run-view detach → close → reattach → report), 11 `TestBackend` frame snapshots, plus the live detached web run `20261021-073144-2763` and the final four-device detached run `20261021-080459-ec51` (4 devices / 4 plays / 6 acts / 189 steps). Live acceptance is complete: the four-device detached run was followed to completion and reported, the LG-only diagnosis run plus connector suite passed, and the Windows Terminal/PowerShell 7, PowerShell 5.1/conhost and cmd.exe rows were executed (see `docs/CLI.md`). The TUI editor/home forms for devices, apps and config shipped 2026-11-26 (I-215); gap 19 now covers only derived/typed config rows and the read-only Home/Coverage behavior. Hardware re-verification is deferred as technical debt HD-1…HD-8 (I-133) and is not a Phase 4 blocker. |
| 5 | done (2026-10-23) | W-EDITOR parity gate: the pure `impresario-language` service is shared by `impresario lsp` and the standalone WASM/VS Code front end. `.play`, `.scene` and `.theatre` are covered by diagnostics, completion, hover, definition/references/rename, symbols, folding, semantic tokens, signature help, code actions, document/range/on-type formatting, inlay hints and code lenses. The three-front-end corpus (`impresario-language`, `lsp_corpus`, Node/WASM) is green; the extension host suite passes; strict TypeScript, ESLint, esbuild, `vsce` packaging and the 1,000+ file benchmark pass. `docs/LSP.md` and the extension README are updated. Decisions I-134…I-137 record the architecture and packaging. |
| 6 | done (fixture/replay 2026-10-23; native LG/Tizen install/launch/CDP hardware-verified 2026-10-29) | S-3/S-4 rung 1 shipped: pure-Rust `WebOsTransport` and `TizenTransport`, deterministic `.ipk`/`.wgt` packaging, Tizen profile import/creation and RSA/ECDSA re-signing, native `device check`/`doctor` probes, planner package resolution, and `impresario package`/`sign tizen`. Replay coverage uses an in-process russh SSH server and SDB fake device; signing has deterministic, round-trip, tamper and ECDSA tests. On 2026-10-25 the Tizen TV completed native SDB `device check` (handshake without an AUTH challenge, capabilities, DUID, app list); the sync upload and `0 vd_appinstall` were accepted, but a self-signed package was rejected at certificate validation; on 2026-10-29 a native Samsung-issued profile closed that gap: the Tizen TV installed and launched the 105-step stub (`20261029-082529-96bd`), and the LG TV authenticated over SSH, installed/updated the IPK and passed the same play (`20261029-082618-7cc3`). Both used the connector over the forwarded TV inspector, so HD-3/HD-4/HD-7 are hardware-verified; the Apple TV deeper media-probe portion of HD-1 is recorded separately (I-168), while Android USB, non-Windows Chromium and the four-device matrix remain deferred. Hardware runbooks are in `docs/DEVICES.md` §1.3/§1.4. Decisions I-138…I-147 and I-157. |

## TASK-3 playback probe status

Recorded 2026-10-25; updated 2026-11-04 with the Apple TV deeper-probe hardware
evidence and 2026-11-10 with the live inspection command (mock-driven). Most
rows are fixture/replay evidence; TV player-state is
hardware-verified on LG/Tizen, and the Apple TV hook/position/resolution and
`Showing` coverage paths are now hardware-exercised. Apple decoder/DRM claims
stay honestly UNVERIFIABLE because the platform/stub exposes no evidence;
`UNVERIFIABLE` remains a real outcome on every platform.

| Area | State | Evidence / limits |
|---|---|---|
| Core model and policy | done | `impresario-core::probe` owns evidence classes/confidence, claims/assertions, the support matrix and `unverifiable_policy` (default `fail`). Unit tests cover conflicting evidence, missing evidence, negation and typed comparisons. |
| DSL and planner | done | `Check: [not] Showing => Piece [with coverage>=N%, decoded, source~"…"]` and `Check: Player => Piece … [with …]`; plan-time `IMP-DSL-013` for unsupported combinations; `source~` is web-only. Parser/planner tests cover canonicalization and rejection. |
| Wire and handshake | done | One `Probe` command with `kind`; `ProbeResult` evidence/verdicts; `PROBE_SHOWING/PLAYER/DRM`; `ProbeSourceInfo` advertised by mock, connector, Android and Apple. `UNVERIFIABLE` error code maps to the policy. |
| Master evaluation | done | `canonicalize_probe` validates evidence and recomputes verdict/confidence/reason with the core functions; executor verdicts cannot drift the result. Reports/JUnit/console/HTML render `unverifiable`. |
| Live inspection | done (mock-driven); run-path probes hardware-exercised on Android | `impresario probe showing`, `player` and `drm` run a synthetic one-step plan through the executor and write `report.json` (schema 3) plus `evidence.json`; `impresario_probe_inspect` exposes the same result over MCP and `impresario_artifact_get` reads the bundle as an `evidence` artifact. CLI/MCP tests use the mock agent; the Android phone/TV probe checks ran through the run path on 2026-11-16, and no separate live `probe` CLI run is claimed (I-190). |
| Web / webOS / Tizen collector | done on fixtures; player-state probe hardware-verified on LG/Tizen 2026-10-29 | DOM, `HTMLMediaElement`, EME hook, Tizen AVPlay, screenshot coverage and optional app hook. Local web fixture covers showing/player/DRM/image/missing-piece; a synthetic AVPlay page covers the Tizen parser and Tizen-only source health. The 105-step LG/Tizen hardware runs drove the collector through the forwarded TV inspector and passed `Player => Video Playing`; an unused Tizen AVPlay `NONE` state is ignored so it cannot contradict HTML media. Web `Showing`/decoder/DRM/position probes remain fixture-only; the Android probe path is hardware-verified on the phone and TV (2026-11-16), and the Apple TV coverage/position path is recorded under the Apple collector row. |
| Android collector | done; hardware-verified on phone and TV 2026-11-16 | A11y tree, screenshot coverage, `dumpsys media_session`, conservative `dumpsys media.drm`, `logcat` app hook. Stub APK builds with local H.264/AAC video and decoded PNG. Phone `run 20261116-102116-0599` and TV `run 20261116-102211-2f1f` passed 8/8 steps: video coverage 98.94%/99.74% with hook `decoded=true`, `Player` `Playing` with position 3.38 s/1.637 s, duration 4.021 s and `muted=true`, poster coverage 99.17%/99.40%. USB remains deferred (HD-5/HD-8). |
| Apple collector | package tested; physical tvOS hook/media probes exercised; decoder/DRM honestly unverifiable | `ProbeCollectorTests` pass under WSL. The 105-step P0 play `20261027-063121-00d6` drove the stub and its media screen on `RAMA (4)` (long ids), including the UI check `Player => Video Playing` and `media-playing.png` (I-150), but did not exercise the loopback hook. On 2026-11-04, with `master` `640d645` (CI `41784834960`) and the Apple Xcode artifact `41794616426`, the extended core run `20261104-093812-6688` passed 11/11 including `Showing => Video with coverage>=50%, decoded`, `Player => Video Playing` with position/duration/muted/width/height/resolution assertions, and `Showing => Poster with coverage>=50%`; `media-core.png` is a 1920x1080 capture. The positive control `20261104-094544-4063` failed `Showing => Broken` with `showing=present=fail` because the empty slot is uniform; `20261104-094934-4728` then passed `not Showing => Broken` and recorded `decoder=hardware` as `state=Playing=pass, property.decoder=unverifiable` and `DRM-disabled` as `drm.enabled=false=unverifiable`. The hook supplies player/position/resolution facts; it does not provide an Apple decoder observation (`ProbeCollector` maps `decoder` to nil), and the stub does not report DRM, so no hardware decoder/FairPlay claim is made. The follow-up coverage test and evidence docs at `c999958` are green in `CI` `41811761100` and `Apple Xcode` `41811761234`, including the new uniform-region connector test. Paused playback is now verified on both Apple targets (2026-11-16); the one-time local-network prompt and iOS hook/decoder evidence remain unverified (HD-1). The iPhone transport and stub playback check passed over Wi-Fi on 2026-11-15. On 2026-11-16 the personalized tvOS DDI was imported into `23J582`, the TV was restarted, and `run 20261116-095124-369b` mounted it and passed 111/111 steps without `IMPRESARIO_APPLE_DDI`. |
| In-app SDKs | web, Android and Swift implemented | Same optional JSON contract; debug-only, no playback effect. Web reads `window.__impresarioHook`, Android logs an `IMPRESARIO_HOOK` line read by the driver, Swift POSTs to `127.0.0.1:47831`. Missing hook only lowers achievable confidence. |
| Fixtures and docs | done | `fixtures/web/media.html` (video + audio-only + image), `hook.html`, `tizen-avplay.html`, `sample.webm`, `sample.png`; Android `MediaActivity` + assets; Apple `MediaViewController` + local video/audio/image and public BipBop HLS. `docs/PROBES.md` is the reference; fixtures are local/offline except the explicitly public HLS sample. |

The probe feature adds no new external runtime tool. D-19 still forbids
`ares-*`, `ssh`, `sdb`, `tizen`, `openssl`, `ar`, `tar`, `gzip` and host `adb`
at runtime; packaging uses in-process crates and Android uses `libadb`.

## Deferred hardware verification (technical debt)

Recorded 2026-10-22 with I-133 and extended for Phase 6 (I-145), the TASK-3
probes and the 2026-10-25 hardware window (I-146/I-147). The items below are the remaining device/platform verification
work; HD-3/HD-4/HD-6/HD-7 are now closed, while HD-1/HD-2/HD-5/HD-8 remain
deferred and are not code-gate blockers. "Evidence today"
describes what actually ran on this host. The LG/Tizen runbooks in
`docs/DEVICES.md` retain their hardware logs; the Apple hook receiver and
deeper playback paths now have 2026-11-04 Apple TV hardware evidence (HD-1),
with decoder/DRM honestly unverifiable.

| ID | Technical debt | Evidence today | Planned |
|---|---|---|---|
| HD-1 | Apple iOS/tvOS Xcode deliverable and real-device path | The full 105-step stub play `20261027-063121-00d6` passed on `RAMA (4)` (`AppleTV5,3`, tvOS 26.1 `23J582`, UDID `a4d6ff71e98403878ba98fe85cb77e8d98d622e5`) with the long tvOS ids: Home, Basic, Text, Scroll, Selection, Flags, Keys, Info, LongPress and Media (`Player => Video Playing`), 13 screenshots. The same device previously proved startup/serve, `device check`, DDI mount and direct-RSD XCUITest (I-150/I-152). On 2026-10-28 the ordinary actual-agent path also passed without the stub (`20261028-060832-b7cc`: real `ImpresarioAgent` host, 2/2 steps, 59.6 s, `agent-host.png`), again with the long ids. The short-id `master` bundles now have profiles (expiry 2026-11-04) and passed the ordinary host/no-stub run (`20261028-100103-b9ab`, 2/2), the full 105-step stub play (`20261028-110828-b477`, 105/105, 5m51s, 13 screenshots), and a post-P0 ordinary no-stub re-run (`20261028-112028-80fd`, 2/2, 34.9 s). The deeper Apple TV media probes were then hardware-exercised on 2026-11-04: extended core `20261104-093812-6688` passed 11/11 (`Showing` coverage+decoded, `Player` playing/position/duration/muted/resolution, poster coverage); the positive control `20261104-094544-4063` correctly failed bare `Showing => Broken` on the uniform empty slot, and `20261104-094934-4728` passed `not Showing => Broken` while recording `decoder=hardware` and `DRM-disabled` as unverifiable (Apple has no decoder observation and the stub reports no DRM). Paused playback is now verified on both Apple targets (2026-11-16): tvOS `run 20261116-115221-d1a6` paused at 1.664 s and iPhone `run 20261116-115340-3b80` at 3.927 s, each with `rate=0`, `duration>1s`, `muted`, identical positions 2 s apart, then resumed at `rate=1` (14/14 steps). The local-network prompt remains unverified. The 2026-11-04 DDI was already mounted and the local asset check used zero-byte placeholders, so that run did not claim a fresh or personalized DDI; the gap was closed on 2026-11-16 when the personalized DDI was imported into `23J582`, the TV was restarted, and `run 20261116-095124-369b` mounted it and passed 111/111 steps without an override. iPhone hardware is now verified: on 2026-11-15 the Wi-Fi inspector and the full 10-act suite (`20261115-081127-e544`, 107/107 steps, 0 failed) ran on an `iPhone13,2` at iOS 18.7.8 build 22H352 with the cable unplugged. | Apple TV deeper media probes and paused playback are recorded; exercise the local-network prompt |
| HD-2 | Apple D-19, signing and account | `impresario-apple-device` owns pairing verification, RSD tunnels, DDI, signing, AFC/InstallationProxy and direct-RSD XCUITest. Development provisioning is now pure Rust too: the primary free-team route is `impresario account login` (trusted-device, SMS, or legacy `hsa` 4-digit SMS) feeding `impresario apple signing provision`; paid teams may instead use an optional App Store Connect Team API key. Provisioning registers the device/App IDs, creates/reuses the RSA identity, downloads and validates profiles, and installs the signing set (I-153). App-specific passwords cannot authenticate the developer portal, so the unattended route is an API key, not an app password. Live free-team Apple ID login/2FA, `updateDevice` and short-id provisioning are verified (2026-10-28; short-id profiles expire 2026-11-04); the optional paid-team API-key path remains unexercised. Pure-Rust pairing creation is now hardware-verified on the Apple TV (2026-10-28: the manual-pairing client performs the RPPairing handshake and pair-verify attempt before pair-setup, and the TV displayed `impresario`); the P0 pair record itself came from pymobiledevice3. On 2026-11-15 `impresario apple pair-usb` created an iPhone record from scratch in pure Rust (`iPhone13,2`, iOS 18.7.8 build 22H352, fresh key `7163a184…`), and `device check iphone` plus the Wi-Fi inspector and the 107-step suite then passed with the cable unplugged (I-199). DDI personalization/download is still user-supplied. No plaintext Apple ID password or API private key is stored by Impresario. | Exercise the paid-team API-key path; DDI personalization/download remains user-supplied |
| HD-3 | webOS TV transport and install | **Closed 2026-10-29.** The full native SSH/SFTP/luna transport, deterministic IPK packaging and install/launch/forward path ran on the LG TV at `192.168.93.116` (SSH 9922, key server 9991). The Developer Mode passphrase is now saved per device name in the OS credential store (`impresario device passphrase <name>`); the 2026-10-29 run used the session-only `IMPRESARIO_WEBOS_PASSPHRASE` override. This TV rejects SFTP writes, so the SSH `cat > /media/developer/temp/...` fallback is the live upload path. `com.impresario.stub` 1.0.1 -> 1.0.2 passed 105/105 steps (`20261029-065359-d11c`, 26.5 s) and 1.0.2 -> 1.0.3 passed 105/105 (`20261029-082618-7cc3`, 27.1 s), including install verification, launch, SSH-forwarded CDP and the `Player => Video Playing` probe. The earlier 2026-10-21 four-device run used the connector/web path, not this native transport. | Closed; runbook `docs/DEVICES.md` §1.3 retained for re-verification |
| HD-4 | Tizen TV transport, install and signing | **Closed 2026-10-29.** The native SDB transport, version-gated re-signing, verified app-list install and forwarding are implemented and replay-tested. On 2026-10-25 the Samsung TV completed `device check` over SDB: the handshake finished without an AUTH challenge, then capabilities, DUID `P7CIFS3MU3C26`, 864 apps, Tizen 9.0, staging `/home/owner/share/tmp/sdk_tools`, and the signing-required warning. A self-signed profile reached certificate validation and was rejected with `[118, -12] Invalid certificate chain with certificate in signature`. On 2026-10-29 the native `impresario sign tizen profile create` flow obtained a Samsung-issued author/distributor profile for DUID `P7CIFS3MU3C26` through the browser login (no Tizen Studio); the TV installed and launched package `impresario` / app `impresario.stub` and passed 105/105 steps (`20261029-082529-96bd`, 30.8 s), including `0 debug`, forwarded CDP and the `Player => Video Playing` probe. Tizen package IDs are limited to 10 characters; longer IDs fail with `[118, -4] Load archive info fail`. | Closed; runbook `docs/DEVICES.md` §1.4 retained for re-verification |
| HD-5 | Android USB data and playback probes | **Removed 2026-12-30 (I-265).** Android USB (`nusb`, native ADB USB transport, `usb://` and serial targets, discovery/wizard/doctor/web USB surfaces) was removed completely rather than hardware-tested; Android devices use TCP/wireless debugging only, while Apple `impresario apple pair-usb` remains. Hookless player/DRM probes (I-266) were validated on production STC TV on `androidtv` (`state=Playing` and `drm.enabled=true` corroborated) and `appletv` (clear-trailer `state=Playing` corroborated; protected-DRM positive inference blocked by the signed-out login); mobile Android phone/iOS validation is deferred as `T3-R11`. | Closed by removal 2026-12-30 (I-265) |
| HD-6 | Managed Chromium outside Windows x64 | **Validated 2026-12-29 (I-264).** Five archives are pinned with version, size and SHA-256. T3-R9 adds the `launch:headless` local web endpoint, safe internal-symlink extraction on Unix, `scripts/validate-managed-chromium.sh` and the manual five-platform CI matrix; run `52589408844` at `7d2e71d` passed all five jobs (`linux64`, `linux-arm64`, `mac-arm64`, `mac-x64`, `win64`) with 16/16 checks each covering download, extraction, headless launch, smoke/media/hook/missing probes, removal and post-remove no-download behavior. The `win64` artifact lacked `SUMMARY.md` because of the pre-fix Python Unicode encoding bug; PR #168 (`7f00cfd`) fixes it and a post-fix Windows matrix summary run is pending. | Closed; runbook `docs/DEVICES.md` §4.2 retained for re-verification |
| HD-7 | Real-TV CDP and web launch | **Closed 2026-10-29.** The connector is verified against headless Chrome. On both TVs the native transport launched the app, forwarded the inspector port, and handed the connector a working WebSocket: LG through SSH `direct-tcpip`, Tizen through `0 debug` plus an SDB `tcp:` forward. The shared 105-step play passed on both (`20261029-082618-7cc3`, 27.1 s; `20261029-082529-96bd`, 30.8 s), including D-pad keys, text entry, screenshots and the `Player => Video Playing` probe. The Tizen forward now retries transient sdbd handshake drops. | Closed; runbooks §1.3/§1.4 retained for re-verification |
| HD-8 | Fresh re-run of the Phase 4 device matrix | The four-device run `20261021-080459-ec51` and LG-only run `20261021-080418-843e` passed on 2026-10-21 and remain the acceptance evidence. LG and Tizen TVs are now individually hardware-verified through the native transports: LG 105/105 (`20261029-082618-7cc3`), Tizen 105/105 (`20261029-082529-96bd`), both including the `Player => Video Playing` probe. The Apple TV has a working agent path (I-150/I-152) and its full short-id 105-step stub play passed (`20261028-110828-b477`). No single run has yet exercised all four device classes together with the native transports and media probes; that fresh matrix remains the open item. | Phase 6/7 regression window after Phase 7; runbook `docs/DEVICES.md` §4.3 |

These are scheduling items, not silent stubs: the corresponding docs and code
still state the limits, and no command reports success for an unverified path.

### Hardware access log (2026-10-29)

- **Samsung Tizen TV** at `192.168.93.37:26101` (`UA55CU8500UXSA`, Tizen 9.0,
  DUID `P7CIFS3MU3C26`). The native SDB transport completed `device check`
  without an AUTH challenge, then read capabilities, staging
  `/home/owner/share/tmp/sdk_tools` and the app list. On 2026-10-29
  `impresario sign tizen profile create` obtained a Samsung-issued,
  DUID-bound author/distributor profile through the browser login, with no
  Tizen Studio or external signing tool. The TV installed package `impresario`
  / app `impresario.stub`, launched it with `0 debug`, served CDP through the
  SDB `tcp:` forward, and passed the shared 105-step stub play
  (`20261029-082529-96bd`, 30.8 s, 10 stages, 0 failures), including the
  `Player => Video Playing` probe. Tizen package IDs are limited to 10
  characters; 11+ characters fail with `[118, -4] Load archive info fail`.
- **LG webOS TV** at `192.168.93.116`. TCP 9922 (SSH) and 9991 (key server)
  are reachable. The Developer Mode passphrase is saved per device name in the
  OS credential store (`impresario device passphrase <name>`); the 2026-10-29
  run used the session-only `IMPRESARIO_WEBOS_PASSPHRASE` override. The native SSH transport
  authenticated, installed `com.impresario.stub` 1.0.2 and updated it to
  1.0.3, launched it, forwarded the inspector over SSH, and passed the shared
  105-step play (`20261029-082618-7cc3`, 27.1 s), including the
  `Player => Video Playing` probe. SFTP writes are rejected by this TV, so
  the transport used the SSH `cat > /media/developer/temp/...` fallback.
  `device check` still prints a luna `deviceInfo query failed` warning but
  returns the app list. The connector uses `127.0.0.1:50151` because
  `multipassd` owns the default 50051.
- **Apple TV** now at `192.168.93.19` (the 2026-10-27 P0 run; the 2026-10-26
  run used `10.102.93.222`). AirPlay `/info` identifies `AppleTV5,3` (Apple TV HD),
  the TV's own name `RAMA (4)`, device ID `B6:FD:1D:0C:99:3C`, build `23J582`;
  the developer record reports tvOS 26.1 and UDID
  `a4d6ff71e98403878ba98fe85cb77e8d98d622e5`. TCP 7000, 62078 and 49152 are
  reachable. The personalized DDI is mounted and the direct-RSD XCUITest path
  passed `testServe()` with a real handshake and shutdown (I-150). On
  2026-10-27 the full 105-step stub play passed with the long ids
  (`20261027-063121-00d6`). The ordinary actual-agent/no-stub path passed on
  2026-10-28 with the long ids (`20261028-060832-b7cc`, 2/2 steps, 59.6 s,
  `agent-host.png`) and again with the short ids and fresh `default` profiles
  (`20261028-100103-b9ab`, 2/2 steps, 35.4 s, `agent-host-shortid.png`). The
  portal device record is `impresario`; the device-visible pairing name was
  verified as exactly `impresario` during the 2026-10-28 pure-Rust re-pair.
  The full short-id 105-step stub play passed
  (`20261028-110828-b477`, 105/105, 5m51s, 13 screenshots); an earlier attempt
  hit a transient clear-readback race and the rerun passed. The 2026-11-04
  media runs added hardware evidence for the hook/position/resolution path,
  `Showing` coverage and the empty-slot control; decoder/DRM remain
  unverifiable and the local-network prompt is still unverified. The 2026-11-04
  DDI was already mounted and zero-byte local placeholders satisfied the asset
  check, so that run claimed no fresh mount; on 2026-11-16 the personalized DDI
  was imported into `23J582` and a post-restart suite mounted it and passed
  without an override (`run 20261116-095124-369b`).
- The Apple TV agent UI-test start/handshake above is a hardware acceptance of
  that path (I-150), and the 105-step P0 play is a hardware UI/behaviour
  acceptance. The 2026-10-29 LG/Tizen runs add native install/launch/CDP and
  `Player => Video Playing` probe acceptance on both TVs. The deeper media
  probes and paused playback are now recorded on both Apple targets; HD-1 still
  covers the local-network prompt and iOS hook/decoder evidence (the fresh DDI
  mount closed on 2026-11-16), while HD-2/HD-5/HD-8 remain open (the iPhone
  transport and inspector/suite evidence is in the priority section).

## Known gaps and risks

The numbered notes below preserve dated closure records and earlier
hosted-runner constraints; many are closed or historical. Current open gaps are
summarized at the top of this document, in `REMAINING-TASKS.md` and in
`INSPECTOR.md` §8.

Items 8, 9 and 11 were closed on 2026-10-20; they stay in place, clearly
marked, so the numbers used elsewhere remain stable.

1. Apple agent: the Swift **package** (`AgentCore`/`ImpresarioWire`/`AgentService`)
   is built and unit-tested on this host through WSL (see above). The
   `Apple Xcode` job compiles the host/stub/UI-test targets unsigned, but
   executes nothing. Simulator testing was rejected by the user; the physical
   Apple TV is now available. `testServe()`, the real `XCUIDriver`, `XCUIRemote`
   focus, scrolling, text input and media playback ran in the 105-step P0 play
   (`20261027-063121-00d6`, long ids), and the real host ran without the stub
   on 2026-10-28 with the long ids (`20261028-060832-b7cc`, 2/2) and the short
   ids (`20261028-100103-b9ab`, 2/2), followed by the full short-id 105-step
   stub play (`20261028-110828-b477`, 105/105). The Apple TV deeper media probes
   ran on 2026-11-04 (core `20261104-093812-6688`, empty-slot control
   `20261104-094544-4063`, unverifiable run `20261104-094934-4728`), and paused
   playback passed on tvOS and iPhone on 2026-11-16; iOS hardware and the fresh
   DDI mount are also verified, so only the one-time local-network prompt and
   iOS hook/decoder evidence remain unverified (`agents/apple/README.md`,
   `docs/DEVICES.md` §3.3) and HD-1. The earlier 2026-12-21 blocker
   (stored Apple session rejected with developer error 1100, tvOS/iOS profiles
   expired `2026-12-20T10:12:56Z`) was cleared later the same day: the
   interactive `account login --force` succeeded when GSA was reachable, the
   session verified (`account status --online`), both signing sets were
   renewed through `2026-12-28`, and Apple TV passed `device check`,
   device-first inspector attach and the live browser-shell pass 10/10. The
   iPhone remained unreachable, so iOS/SpringBoard hardware validation is the
   remaining Apple gap (see the renewal section and `INSPECTOR.md` §8.1).
2. Phase 0 spike 2 (NIO gRPC in XCUITest): **verified on hardware** on
   2026-10-26/27 through the direct outer-RSD XCUITest path; `testServe()`
   served NIO gRPC and the 105-step play drove it. D-18 remains an unused
   fallback.
3. `impresario-connector` is verified against headless Chrome (installed on
   this machine) via the fixture suite (I-47). The attach path now waits for the
   page to leave `loading` and for the actual scroll event (fixing the
   under-load `fixture_suite_raw_backend` race). Tizen/webOS CDP and the
   `launch` path are hardware-verified on the LG/Tizen TVs (2026-10-29); the
   Android/iOS and non-Windows Chromium paths remain fixture-only.
4. Tizen and webOS hardware became reachable again on 2026-10-25. Phase 6
   ships the native `TizenTransport`/`WebOsTransport`, deterministic packaging
   and Tizen signing, all covered by in-process fake SDB/SSH servers and
   generated certificates (I-138...I-142). The 2026-10-29 hardware window
   closed the native paths: the Tizen TV installed and launched the fixture
   with a Samsung-issued, DUID-bound profile (`20261029-082529-96bd`, 105/105),
   and the LG TV authenticated over SSH, installed/updated the IPK and passed
   the same play (`20261029-082618-7cc3`, 105/105); both used forwarded CDP and
   the `Player => Video Playing` probe. HD-3/HD-4/HD-7 are closed. Tizen
   package IDs are limited to 10 characters (`[118, -4] Load archive info fail`
   above that), and this LG TV requires the SSH `cat` upload fallback because
   its SFTP server rejects writes. The connector CDP layer is hardware-verified
   on LG/Tizen; Android/iOS and non-Windows Chromium paths remain fixture-only.
5. The `cargo-fuzz` target (`fuzz/fuzz_targets/parse.rs`) needs a nightly
   toolchain and `cargo-fuzz`, which are not installed here; it is shipped
   unverified. The stable-toolchain proptest suite
   (`crates/impresario-core/tests/parser_fuzz.rs`) covers the same
   never-panics property on every `cargo test`.
6. TV sessions run against a vendor that freezes long-lived background
   processes: the agent must stay under ~223 s per process (I-68), so the
   acceptance runner gives each test class its own process and the master
   E2E play is kept short (verified: the 89-step smoke play ran 1m46 s, ≈ 100 s of agent lifetime); a frozen agent needs a force-stop (the runner's
   stalls/retries exist exactly for this).
7. **CI remote compilation - closed 2026-10-25 (physical execution P0).**
   The public GitHub repository runs `CI` and `Apple Xcode`. The Apple job was
   green at `b96c7fd` (run `40294832377`); the proposed simulator workflow was
   withdrawn at user direction (I-148), and a GitHub-hosted runner cannot reach
   the LAN Apple TV. Physical tvOS is the active P0 path (I-149), and its
   pure-Rust execution path is now proven from this Windows host (I-150/I-152),
   and the full 105-step play passed with the long ids on 2026-10-27; the
   actual host/no-stub path passed on 2026-10-28 with both the long and short
   ids, and the full short-id 105-step stub play passed (`20261028-110828-b477`,
   105/105; HD-1/I-156). The compile/test gates are now **GitHub CI only**:
   `CI` runs `cargo fmt --check`,
   clippy, workspace tests, Android, editor, the Linux Swift package, and a
   Windows release CLI build uploaded as `impresario-windows-x64`. The host is
   not relied on for the gate: its disk was exhausted and the CPU crashed
   repeatedly (I-155), so CI remains authoritative. Local cargo builds/tests
   are stopped; GitHub Actions runs the fmt/clippy/test gate. Hardware
   execution still happens on this host.
8. **Stub spacing on TV — closed 2026-10-20 (I-120).** The phone keeps the
   I-81-verified 10 dp rhythm and Android TV selects 6 dp (I-109), as shown by
   the phone `stub_home.png` from run `20261020-134217-2dfe` and a fresh TV home
   capture at `%TEMP%\impresario-phase2-e2e\tv-home.png` from the same build.
   The TV is visibly tighter without crowding, and the phone layout is
   unchanged. The previous hardware blocker is gone.
9. **Phase 1B wizard/discovery deferral - closed 2026-10-20 (I-124).**
   `device discover`, `device pair` and the interactive `device wizard` now
   exist; the wizard has defaults, immediate validation, back/cancel without
   writes, YAML/scope preview and non-interactive flag forms. The 1.0.0 flow
   asks only for exact type, optional name and IP; the post-IP TV setup added
   2026-11-27 (I-216) asks for credential/profile state but still writes only
   those fields. Live sessions wrote phone,
   TV and web definitions, and a fresh-key Android pairing passed `device
   check`. The ratatui device screen is part of the Phase 4 TUI, not this CLI
   wizard. The remaining installed-state part of gap 9 is closed as T2-R3
   (I-217): `app install`/`app uninstall` reuse the runner paths,
   `app check --device` adds installed-state and explicit signature evidence,
   and definition-only `app check` is unchanged. Commit `e08dcb0` + `68fd846`,
   CI run `46020952833` passed all eight jobs; no phone or TV was reachable, so
   the shortcuts still need hardware acceptance.
10. D-19 is **applied to Android, web, webOS, Tizen and Apple as of
    2026-10-27**. Android no longer starts `adb` (I-121); web uses the managed
    Chromium lookup (I-123); webOS uses native SSH/SFTP/luna, deterministic IPK
    packaging and native install (I-138/I-139); Tizen uses native SDB, WGT
    packaging and RSA/ECDSA signing (I-140...I-142). `AppleTransport` uses
    `impresario-apple-device` for pairing/RSD, DDI, re-signing,
    AFC/InstallationProxy and direct-RSD XCUITest, and pure-Rust Apple ID
    provisioning for certificates/profiles (I-150...I-153, I-156). It spawns no
    `xcodebuild`, `iproxy`, `simctl`, `devicectl`, `ideviceinstaller`,
    `openssl` or Python. `doctor` reports `adb on PATH` as not present/not
    needed.
11. **Phase 2 live acceptance (web + phone + TV) — closed 2026-10-20.** The
    three Phase-1 workspaces were converted to table scenes, theatres and
    `Perform:` plays, validated with 0 warnings, formatted, and run against
    headless Chrome (`20261020-133846-23c0`, 9/9 steps), the Realme RMX3997
    phone (`20261020-134217-2dfe`, 86/86 steps) and the Smart TV Pro
    (`20261020-133548-61d9`, 89/89 steps). Report schema v2 stage spans and
    JUnit `stage_sources` point into the generated theatres. See the Live E2E
    row for the TV user-profile quirk.
12. The old `Pieces:` scene syntax and inline-`Stage:` play syntax were
    removed before 1.0.0. The parser rejects them with `IMP-DSL-005`; there is
    no compatibility mode or migration command.
13. Interpolation is implemented for quoted strings only (Actions, Perform
    arguments and parameter defaults); durations, timeouts, counts, selectors
    and platform lists are literal (I-117). TASK-2 asks for an exact set and
    this one is deliberate; an attempt to use `${...}` elsewhere fails that
    position's normal grammar rather than silently doing nothing.
14. **Phase 2 LSP scope - closed 2026-10-23 (Phase 5).** The LSP and the
    standalone extension now share `impresario-language` and cover code
    actions/quick-fixes, find references, prepare-rename/rename, range and
    on-type formatting, inlay hints, code lenses, semantic tokens, signature
    help and workspace symbols for all three file kinds. The parity gate runs
    the same corpus in the Rust service, the LSP and the Node/WASM extension;
    the extension-host suite passes in standalone mode. `vsce` packaged the
    extension (10 files: bundles, WASM, grammar, snippets, language config,\n    manifest and README) and
    the archive contents were inspected; the host suite runs the development
    extension rather than installing that VSIX, so "install from VSIX" is not
    separately claimed. Hardware is not involved in Phase 5; HD-5/HD-6/HD-8
    remain scheduled as before.

15. Android **USB data** is implemented over `libadb`/`nusb` but was not
    hardware-verified on this host: USB discovery saw no device exposing the
    ADB interface (the phone was reachable over wireless debugging only), so
    the live runs used TCP. Windows USB also needs a WinUSB-compatible driver,
    as `doctor` says. Two USB limits are deliberate: host-side logcat is
    skipped because USB ADB carries one session, and the forward fallback
    refuses to start while instrumentation is running; both return explicit
    guidance instead of silently degrading.
16. **Managed Chromium is validated on all five pinned platforms — closed
    2026-12-29 (I-264).** T3-R9 CI matrix run `52589408844` at `7d2e71d`
    passed 16/16 checks on Windows x64, Linux x64/arm64 and macOS arm64/x64
    (download, pinned SHA-256, extraction, headless launch, probes, removal and
    no-browser/no-download). The earlier Windows x64 live-verified path remains
    recorded above. The Windows AppContainer ACL grant is Windows-only; Unix
    extraction accepts validated internal relative symlinks for the macOS app
    bundle. The `win64` job passed every check in that run but its `SUMMARY.md`
    was absent because of the Python encoding bug fixed by PR #168 (`7f00cfd`);
    a post-fix Windows matrix run has not been dispatched, so fixed summary
    output remains unverified. No managed download is attempted by `doctor` or a
    run without an installed copy.
17. **Phase 4 live multi-device acceptance — closed 2026-10-21.** The
    four-device detached run `20261021-080459-ec51` passed with local Chrome,
    the Android phone, the Android TV and the LG webOS TV: 4 devices, 4 plays,
    6 acts, 189 steps, exit 0, 1m51s. The viewer attached to it after
    detaching and `report.json` was read after completion. The LG-only
    diagnosis run `20261021-080418-843e` passed 2/2; after the connector
    collection-root fix (`elements()` now includes the collection root) the
    connector fixture suite passed 2/2. The prior four-device run remains the
    Phase 4 acceptance evidence; the separate LG run documents the diagnosis.
18. **The manual three-Windows-shell checklist — closed 2026-10-22.**
    `docs/CLI.md` records the executed Windows Terminal/PowerShell 7,
    PowerShell 5.1/conhost and cmd.exe rows: landing/menu navigation, help,
    completion, Ctrl-R, dry-run, real detach/attach, resize, Ctrl-Q and
    terminal restoration, plus the plain/no-TUI rows and JSON parsing. The
    PS 5.1 JSON row needs parentheses (or an assignment) because PowerShell
    5.1's `ConvertFrom-Json` emits the array as one pipeline object; the exact
    working command is recorded there. `impresario completions cmd` exits 2
    with the supported-shell list. The real-binary ConPTY suite remains the
    automated equivalent.
19. **TUI editor/home scope: forms shipped; narrow partials remain (TASK-2
    §3.2).** The Devices, Apps and Config screens now have dedicated
    add/edit/remove forms like Groups. Each save runs the validated child
    command (`device add|edit|remove`, `app add|edit|remove`, `config
    set|unset`) with the selected row's layer scope, so validation and
    comment-preserving YAML edits have one implementation (I-215). Adds target
    the workspace layer; edits and removes target the winning layer (a
    built-in default is written to the workspace), and global-only settings
    always use `--global`. `o` still opens the owning file
    in `$VISUAL`/`$EDITOR`. Remaining partials: derived `typed` Config rows
    (`project`, `plays_dir`, `config.path`) and keys unknown to the settings
    schema stay file-only, and Home and Coverage remain read-only. The landing
    screen lists remembered workspaces (current first) with
    Add current/Doctor/Quit; Home shows the workspace/config paths, counts,
    active/recent jobs and in-app completion notifications, and the global home
    path appears in the first-run overlay; it deliberately does not probe
    device reachability or run `doctor` on every tick. Use `/doctor`,
    `/run --dry-run` or the CLI `device check` for live state. Coverage derives
    its matrix from `tests --json` and leaves audience/actor edits in the files.
    The web console (I-192) provides a guided browser browse/edit flow for the
    same definitions and settings. No silent stub: these surfaces either act or
    say what they do not do.
20. **TV setup wizard steps - closed 2026-11-27 (I-216).** After the IP step
    the wizard runs the platform setup before the connection check: webOS
    reports the saved credential-store state on a terminal and always asks
    whether to save or replace the six-character Developer Mode passphrase
    (hidden input; piped input warns and does not query the store); Tizen lists
    the imported profiles, marks the machine-global `IMPRESARIO_TIZEN_PROFILE`
    selection (default `samsung`), and offers native create (Samsung browser
    login), PKCS#12 import, or keep. Failures return to the Tizen setup menu,
    `b`/`q` write nothing, and neither path adds a secret or profile field to
    the device file. The explicit `device passphrase` and `sign tizen profile`
    commands remain supported. Commit `858e24e`, CI run `46005477703` passed
    all eight jobs; the browser/keychain success paths are not CI-tested and
    no TV hardware was available, so live webOS/Tizen setup remains to be
    exercised on hardware.
21. **The resident runner implements TASK.md §8 — closed 2026-11-09
    (I-169..I-183).**
    The process model, schedule/watch YAML editing, local-time schedule
    arithmetic (including DST), once/missed handling, gap and no-gap watcher
    leases, backoff, retention, dumps and event logs are implemented (I-169).
    Notification outcome routing, identical-failure deduplication/throttling,
    one recovery event and schedule `notify.on` channels are implemented
    (I-170); the routing slice is committed at `3abf545` and green in `CI` run
    `42015082751` and `Apple Xcode` run `42015082773` at `8ee6180`.
    Notification delivery (I-171) adds the layered `notifications:` config,
    quiet hours, persisted per-channel moving-window rate limits, native OS
    toasts, `ureq` webhook POSTs, keychain-backed webhook bearer secrets,
    `notify_delivery` events and the `notify list|open|secret` CLI. The feature
    tests pass in `CI` run `42256893964` at `c6d899d`. The scheduler follow-up
    (I-174) resumes same-workspace state, anchors the first recurring fire,
    applies `on_missed` to fires that elapsed while the service was off, labels
    schedule/watcher jobs and filters failure dumps by `on_failure.dump`; CI
    run `42419472476` at `920235a` passed all five jobs. The watcher follow-up
    (I-175) re-reads the layered config on every active iteration (pacing, run
    selection, backoff and notification channels change without a restart) and
    makes a `priority: low` watcher yield between iterations while another live
    job is queued for the same devices; CI run `42452449971` at `8b1e39c`
    passed all five jobs. The D-39 follow-up (I-176) makes the watcher lease
    mode explicit (`gap` by default, `no_gap` to hold the device for the
    watcher lifetime), releases a held lease on stop/pause/disable/mode change
    and shows it in every watcher view; CI run `42453321870` at `39b4ed6`
    passed all five jobs. The heartbeat/version follow-up (I-177) stamps
    `heartbeat_at` every 500 ms and `runner_version` in the state file, reports
    stale heartbeats and restart-required runners through the CLI, MCP and TUI,
    and makes `service start` restart a runner left by a different binary
    version; CI run `42456577134` at `482e21c` passed all five jobs. The
    normal-report retention follow-up (I-178) applies each watcher's retention
    limits to the normal run reports of its iterations through a per-workspace
    index, pruning dumps and reports as one newest-first pool; CI run
    `42471143488` at `6332b31` passed every job. The failure-policy follow-up
    (I-181) makes only infrastructure-class failures advance
    `device_health.backoff`; test, unverifiable and successful iterations reset
    the streak, `treat_unreachable_as: test` reclassifies unreachable failures
    as test-class, and profile errors keep the existing conservative backoff;
    CI run `42479050266` at `9a293f6` passed all eight jobs. The resource
    hygiene follow-up (I-182) adds a fake-time runtime seam to the watcher
    loop and a 24 h soak (1440 simulated iterations at a 60 s gap) that proves
    bounded resident state, report-index and on-disk retention, an empty
    running set and one event per iteration; a separate repeated mock-agent
    transport soak covers handshake/session/shutdown churn; CI run
    `42569938142` at `85e3866` passed all eight jobs. The autostart follow-up
    (I-183) enables the Linux systemd unit through a `default.target.wants`
    symlink, adds the XDG fallback and tests the real Linux install/uninstall
    path on the Ubuntu job; CI run `42637037358` at `1b25a77` passed all eight
    jobs. The optional tray icon is decided against (I-180). The resident
    MCP tools are implemented (I-172; CI run
    `42411809934` at `b855fc6` passed all five jobs), and the TUI Resident
    screen (I-173) is implemented and green in `CI` run `42418357707` at
    `75e0c16`. The macOS plist and Windows Startup hook payloads are
    content-tested, but no macOS runner or graphical-session logon test exists,
    so autostart outside Windows remains unverified end-to-end.
