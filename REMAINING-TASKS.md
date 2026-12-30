# Remaining tasks

Last audited: 2026-12-30. Sources: `TASK.md`, `TASK-1.md`, `TASK-2.md`,
`TASK-3.md`, `INSPECTOR.md`, `docs/STATUS.md`, `docs/DECISIONS.md`.

This file tracks **open non-inspector work** by ID. Inspector design, backlog
and evidence live in `INSPECTOR.md` (§7-§11); open non-inspector items are
below. Completed records and full dated evidence are in `docs/STATUS.md` and
`docs/DECISIONS.md`; compact completed ID records remain here only where other
documents or code comments cite them.

Status legend: `todo`, `in progress`, `blocked`, `deferred` (needs hardware,
credentials, a clean host or an owner decision), `done`.

## 1. Device state (last known, 2026-12-30)

Evidence for each row is in `docs/STATUS.md` dated sections and
`INSPECTOR.md` §8.1 (all hardware validation used downloaded CI artifacts, not
local builds).

| Device | Platform | Last known state |
|---|---|---|
| `android-phone` (`10.85.185.196:38721`) | Android phone, Realme RMX3997, Android 16 | CI CLI/connector and APK artifacts from manual run `52565053010` at PR #166 head `89bfde3`; `device check --refresh` exit 0 over native ADB; INS-R7 WebView bridge validated 2026-12-29 (stub `WebView` scenario: 6 `context=WEBVIEW` DOM nodes under the native WebView node, locator verify `testid=webview-heading` and `context=WEBVIEW`, tap-by-ref `webview-taps=1`, type-by-ref `ins-r7`, ref-less type `ins-r7-nr`, native Back/re-entry re-bridged, detach 200 released cached forward; degradation paths unit-tested only). Evidence `target/device-setup/ins-r7-20261229/evidence/` (ignored). Pairing was done with the native `impresario device pair` flow and the connect port found via mDNS `_adb-tls-connect._tcp`; pairing code not stored, wireless-debugging endpoint is dynamic |
| `androidtv` (`192.168.93.22`) | Android TV, G03_4K_GB, Android 11 | Inspector/notifications/Settings/activate passes 2026-12-20/21; STC TV `com.intigral.jawwytv`. On 2026-12-30 production `stc tv` validated hookless probes with CI artifact `067b150` (`device check --refresh` exit 0): `probe player` `state=Playing` (run `20261230-082425-aa87`) and `probe drm` `drm.enabled=true` (run `20261230-082441-1a50`) both corroborated from hookless SYSTEM sources (`audio_playback` + `surfaceflinger`; `media_drm` + `media_codec` + `surfaceflinger`), stub never targeted; temporary agent/stub packages uninstalled; Android USB removed (I-265). Evidence `target/device-setup/hookless-20261230/evidence/android/` (ignored) |
| `samsung-tv` (`192.168.93.17`) | Tizen TV, Tizen 9.0 | STC TV `aMu5lvXNXE.JawwyTV`; live browser-shell 10/10 on 2026-12-21. On 2026-12-27 the guided Samsung account login created signing profile `samsung` (DUID `P7CIFS3MU3C26`, author/distributor valid through `2027-12-27T11:15:26Z`/`:27Z`); `device check` passed with profile coverage, `app install stub` re-signed/installed `impresario.stub` and `app check stub` passed (exit 0), and real cross-app re-attach closed `INS-R15`: `stc-tv` 99 nodes rev 16 real STC TV Home (`role=heading[name="My profile"]` resolve unique `e96` rev 17 before CDP degradation/`NO_SCREENSHOT`), `stub` 28 nodes rev 22 heading verify unique/visible/stable `e5` + 1920x1080 PNG 116,162 bytes, detach 200; preinstalled YouTube/Browser/Netflix and numeric ids still reject `0 debug` (not claimed); Tizen uninstall and authenticated STC TV login not claimed; package IDs max 10 chars |
| `lg-webos` (`192.168.93.35`) | LG webOS TV (OpenSSH 6.1) | PR #126 legacy SSH fallback; `stub` attach/locator/browser-shell 10/10 on 2026-12-21; real second-app content switch validated 2026-12-27 with the real installed developer app `com.intigral.webtv` (`stc-tv`): `/api/app stc-tv` 409 designed, `/api/attach` 200 settling 64 nodes rev 14 with real `STC stg` page target and 1920x1080 login-screen PNG (1,731,099 bytes), `role=button[name="Explore"]` unique/visible/stable `e31`, live browser-shell 11/11, return `/api/attach stub` 200 at 28 nodes rev 15 and detach 200; `dev/listApps` shows only `com.impresario.stub` and `com.intigral.webtv` inspectable (built-in `browser` still 0 CDP page targets and is not claimed); LG webOS gap in `INS-R15` closed |
| `appletv` (`192.168.93.19`) | Apple TV, AppleTV6,2, tvOS 26.6.1 (`23L781`) | Session verified 2026-12-21; `default` tvOS profiles renewed 2026-12-27 with installed 1.0.0 (identity `14737F87C0645B68831D9AA806AAAADF` reused, expire `2027-01-03T09:05:40Z`-`:42Z`) and renewed again 2026-12-29 with CI artifact `52466999972` (`tvos-3e3a9d1`) through `2027-01-05T08:19:09Z`-`:12Z` including `com.impresario.stub`; `device check` passed 2026-12-24, 2026-12-27 and 2026-12-30; device-first inspector attach (29 nodes rev 1) and live browser-shell pass 10/10 with `testid=ic_logo`. On 2026-12-30 production STC TV `net.gadm.tv` with CI artifact `067b150` (`tvos-067b150`) passed `device check` and hookless `run` `20261230-085723-dfc1` on a guest clear trailer: `state=Playing` corroborated (`audio_session` SYSTEM + `now_playing_ui` + screenshot heuristics, no hook), while `drm.enabled=true` stayed unverifiable on the visible picture. STC TV is signed out at login; guest content has no protected playback and no credentials were available, so positive protected-surface inference was not device-exercised on Apple TV. Evidence `target/device-setup/hookless-20261230/evidence/apple/` (ignored) |
| `iphone` (`192.168.93.21`) | iPhone13,2, iOS 27.3.1 (`24C101`) | updated from iOS 18.7.8 on 2026-12-22; `24C101` DDI assets imported from generic `27B52` assets (`apple doctor` ready). Validated 2026-12-22 with master CI `521ac48` Windows artifact + `ios-060d1d9` products (`ios-523d45d` profiles expire `2026-12-31T12:05Z`): production `stc tv` (`net.gadm.tv`, not BETA, no stub) and newly installed Netflix (`com.netflix.Netflix`) passed device-first no-`--app` attach (Settings, notifications designed 503, Home, STC TV profile/Home/Search/type, Netflix real welcome screen, app ops, live browser-shell 10/10, clean detach), `/api/attach` reattach/switching between `stc-tv` and `netflix` with new session IDs plus device-first reattach, and fresh `--app netflix`/`--app stc-tv` starts (both first attempt, clean detach); Netflix was not signed in (no credentials), so authenticated browsing/streaming is not claimed. Evidence: `target/device-setup/live-20261222b/evidence/ios-osupdate/` (plus earlier iOS 18.7.8 evidence `target/device-setup/live-20261222/evidence/ios-521ac48/`). 2026-12-23: disposable CI Flutter 3.47.5 QA harness Layer B acceptance passed with the CI `591b500` Windows artifact, signing `ios-523d45d` and `ios-858c86e` products (locator, tap-by-ref 0->1, visual fallback/region, 1170x2532 PNG screenshot, detach/reattach; `INS-R1` closed); harness uninstalled and `device check` passed. No local-network prompt appeared because `com.impresario.stub` permission was already granted (`T3-R3` still deferred), and no FairPlay material or streaming credentials were available (`T3-R5`/`T3-R6` still deferred). Evidence: `target/device-setup/live-20261223/evidence/ios-layerb/`; iPhone `.21` unavailable (ping failed) on 2026-12-24 and 2026-12-27 |
| `android-flutter` (`192.168.93.55:38103`) | Android 15, Honor ALI-NX1, release Doo Staging | Flutter Layer A detection/acceptance passed; no VM service/debug build; OEM PowerGenie freezes the agent; not used for final acceptance |

## 2. TASK-2 partials

| ID | Remaining item | Source | Device-feasible now | Status |
|---|---|---|---|---|
| T2-R4 | Clean-VM "one archive, no adb/Xcode/ares/sdb/tizen on PATH" acceptance (including the native installers `impresario-setup-windows-x64.exe`, `impresario-setup-macos-universal.pkg`, `impresario-setup-linux-x64.deb`, `install.sh`, opt-in logon autostart and taskbar/start-menu/Applications access; I-255/I-256) | TASK-2 Definition of done 1 | No (needs clean VM) | deferred |

Completed TASK-2 partial IDs (evidence in `docs/STATUS.md`/`docs/DECISIONS.md`):
- **T2-R1** (2026-11-26, I-215): TUI add/edit/remove forms for devices, apps and config; derived/typed rows remain file-only. The TUI was removed in I-255; the web console provides the equivalent editors.
- **T2-R2** (2026-11-27, I-216): wizard post-IP webOS passphrase save/replace and Tizen profile list/create/import/keep; browser/keychain success paths not CI-tested. Guided Tizen `profile create` (Samsung browser login, callback omitted email so `--email` supplied, profile `samsung` for DUID `P7CIFS3MU3C26` valid through `2027-12-27T11:15:26Z`/`:27Z`) was validated live on 2026-12-27, followed by `app install stub`/`app check stub` and real cross-app inspector re-attach; see `docs/STATUS.md` 2026-12-27.
- **T2-R3** (2026-11-27, I-217; hardware-accepted 2026-12-01 on `android-phone` and LG webOS): `app check/install/uninstall --device` shortcuts; signature verification reported unsupported as designed.
- **T2-R5** (2026-12-08): Tizen prepare sends `0 was_kill` before `0 debug`; hardware re-validated 11/11 (`20261208-083542-f176`).

## 3. TASK-3 probes and hardware acceptance

| ID | Remaining item | Source | Device-feasible now | Status |
|---|---|---|---|---|
| T3-R3 | One-time iOS local-network prompt | HD-1 | Yes, but needs a permission reset and an on-phone tap | deferred - 2026-12-23 Flutter Layer B QA harness reached the LAN bridge without a prompt because `com.impresario.stub` already had local-network permission from earlier runs; a permission reset and on-phone tap are still needed |
| T3-R5 | FairPlay/DRM test asset and certificate | HD-1 / TASK-3 DRM | No (credentials/content) | deferred - 2026-12-23 no FairPlay test asset, certificate or license server available; D-40 excludes them and no DRM/decoded protected-video claim is made |
| T3-R6 | Netflix-class streaming journey with a user account | TASK-3 Definition of done 3 | No (account/content) | deferred - 2026-12-22 iPhone pass used production `stc tv` for app/inspector checks and opened its Live TV EPG/player overlay; after the iOS 27.3.1 update Netflix (`com.netflix.Netflix`) is installed and launches to its real welcome/Sign In screen, but no credentials/account were available so no authenticated Netflix browsing/streaming or decoded-frame/paused playback journey is claimed; 2026-12-23 checks again had no STC TV/Netflix credentials and no FairPlay material, so no authenticated streaming/DRM run was attempted |
| T3-R7 | HD-8: one four-device matrix with native transports and media probes | HD-8 | All device classes have passes, but Apple product sets are one-platform-per-process and no single four-device run exists | blocked (split runs possible) |
| T3-R10 | HD-2: paid-team App Store Connect API-key provisioning | HD-2 | No (paid key) | deferred |
| T3-R11 | Mobile hookless probe validation (Android phone / iOS iPhone) | HD-1 / HD-5 / user decision | Android phone and iOS/iPhone are deliberately out of scope until the user says those devices are available; hookless player/DRM validation is limited to production STC TV on `androidtv` and `appletv` | deferred by decision (2026-12-30) |

Completed TASK-3 IDs (evidence in `docs/STATUS.md`):
- **T3-R1** (2026-11-16): Android phone/TV playback probes (`Showing` coverage/decoded, `Player` position/duration/muted), 8/8 steps each.
- **T3-R2** (2026-11-16): paused playback verified on Android phone/TV and tvOS/iPhone, 14/14 steps each.
- **T3-R4** (2026-11-16): fresh personalized DDI mount on tvOS `23J582` without `IMPRESARIO_APPLE_DDI` override, 111/111 steps.
- **T3-R8** (2026-12-30, I-265/I-266): Android USB was removed completely rather than hardware-tested (HD-5 closed by removal): no `nusb`, no `usb://`/USB discovery/wizard/doctor/web surface, TCP/wireless debugging only; Apple `impresario apple pair-usb` is unchanged. Hookless player/DRM probes (I-266) were validated on production STC TV on `androidtv` (`state=Playing` and `drm.enabled=true` corroborated from SYSTEM sources) and `appletv` (clear-trailer `state=Playing` corroborated; protected-DRM positive inference blocked by the signed-out login); mobile hookless validation (Android phone/iOS) is intentionally deferred as T3-R11. Evidence in `docs/STATUS.md` 2026-12-30.
- **T3-R9** (2026-12-29, I-264): five-platform `validate_managed_chromium` CI matrix run `52589408844` at `7d2e71d` passed 16/16 checks on `linux64`, `linux-arm64`, `mac-arm64`, `mac-x64` and `win64`; evidence under ignored `target/device-setup/t3-r9-20261229/evidence/`. The `win64` artifact lacks `SUMMARY.md` due to the pre-fix Python encoding issue; PR #168 (`7f00cfd`) fixes the script and a post-fix Windows matrix summary run remains pending.

## 4. Apple operational tasks

No open Apple operational task. Completed IDs (evidence in `docs/STATUS.md`;
ignored evidence under `target/device-setup/live-20261221b/evidence/apple-renewal-20261221/`,
`target/device-setup/live-20261222/evidence/ios-521ac48/` and
`target/device-setup/live-20261222b/evidence/ios-osupdate/`):
- **A-R1** (2026-11-16): refreshed tvOS/iOS profiles at that time and re-ran the iPhone Home pass (those profiles later expired and were renewed again on 2026-12-21).
- **A-R2** (2026-11-16): imported the personalized tvOS DDI into the `23J582` store.
- **A-R3** (2026-11-16): tvOS inspector acceptance (also INS-R10).
- **A-R4** (2026-12-21): renewed the stored Apple ID session (interactive `account login --force`, trusted-device 2FA after SMS refusal, exit 0; `account status --online` verified, token expires `2027-12-21T12:44:43Z`) and the expired signing profiles with the PR #130 CI artifact: `default` tvOS profiles for Apple TV (`1145997adadd761e5d0f48a33f8666e24c4d9491`, expire `2026-12-28T12:45:43Z`-`:45Z`) and `ios-523d45d` profiles for iPhone (`00008101-0016506A0CD0001E`, with stub, expire `2026-12-28T12:46:25Z`-`:28Z`), both identities reused. Apple TV then passed `device check`, device-first inspector attach (29 nodes rev 1) and live browser-shell 10/10; the iPhone was unreachable at that time. Profiles were renewed again on 2026-12-24 through `2026-12-31T12:04Z`-`12:05Z`; on 2026-12-27 the installed 1.0.0 binary renewed the `default` tvOS set through `2027-01-03T09:05:40Z`-`:42Z` (identity `14737F87C0645B68831D9AA806AAAADF` reused), while `ios-523d45d` remains valid through `2026-12-31T12:05:44Z`-`:47Z`. Evidence: `target/device-setup/live-20261227/evidence/` (ignored).
- **A-R5** (2026-12-22): re-paired the iPhone (UDID `00008101-0016506A0CD0001E`) over USB at `192.168.93.21` (`pairing\192.168.93.21.plist`) and imported Apple Xcode run `50809330439` (`aa5eb77`) iOS products as `ios-aa5eb77`; `device check`/`apple doctor` passed. Validated the iOS/SpringBoard inspector checks on production `stc tv` (`net.gadm.tv`, not BETA, no stub) with master CI `521ac48` Windows artifact and `ios-aa5eb77` (app-based and device-first attach/Home/Settings/notifications refusal/app ops/locators/live browser-shell 10/10/clean detach); `netflix` (`com.netflix.Netflix`) was not installed at that point so Netflix testing was not claimed. Evidence: ignored `target/device-setup/live-20261222/evidence/ios-521ac48/` (`SUMMARY.md`).
- **A-R6** (2026-12-22): after the iPhone updated to iOS 27.3.1 (`24C101`), imported the missing `24C101` DDI assets from the existing generic `27B52` assets (`apple ddi import 'C:\Users\user\.impresario\apple\ddi\27B52' --build 24C101 --plain`; `24C101: complete`, `apple doctor` ready) and validated production `stc tv` (`net.gadm.tv`) plus newly installed Netflix (`com.netflix.Netflix`) with master CI `521ac48` Windows artifact and `ios-060d1d9` products: device-first no-`--app` attach/Home/Settings/notifications refusal/app ops/search/type/live browser-shell 10/10, `/api/attach` reattach/switching between `stc-tv` and `netflix` (new session IDs), device-first reattach, fresh `--app netflix`/`--app stc-tv` starts, and clean detach. Netflix was not signed in (no credentials), so authenticated Netflix browsing/streaming was not claimed. Evidence: ignored `target/device-setup/live-20261222b/evidence/ios-osupdate/` (`SUMMARY.md`).

## 5. Flutter and standalone local agent stack (`ai/`)

Flutter status and limits are maintained in `docs/FLUTTER.md` and
`INSPECTOR.md` §8 (`INS-R1`): Layer A/B, widget enrichment and visual fallback
are implemented; Android Layer B and Flutter web Layer A host-browser passes
exist; iOS Layer B acceptance passed 2026-12-23 on the iPhone with a
disposable CI Flutter 3.47.5 QA harness (temporary branch, harness removed;
the release Doo build was not rebuilt), and web has no Layer B bridge
(`dart:io` unavailable). The Android
Flutter detection fix (`PackageManager.GET_META_DATA` for `flutterEmbedding`),
Doo Staging layer-A evidence and the Honor PowerGenie freeze workaround are
recorded in the dated `docs/STATUS.md` records.

A self-contained CPU-only agent stack lives in gitignored `ai/` (only its
ignore rule is tracked). The `AI-R1`..`AI-R10` setup tasks are complete: it
bundles a 2B model, llama.cpp, Python and `impresario.exe` 1.0.0, partitions
the live 43 MCP tools into five toolsets (12 authoring, 9 automation, 9
inspector-read, 7 inspector-act, 6 scenes), passes its honest-evidence gate
(18/18 cases), and runs doctor/start/stop/chat/inspector scripts offline.
Device evidence for the local stack remains deferred:

| ID | Item | Status |
|---|---|---|
| AI-D1 | Android phone/TV `devices_check` and 10-act stub runs through the local stack | deferred (the Android hardware runs themselves passed separately 2026-11-16) |
| AI-D2 | iPhone/tvOS separate runs and Apple device regression through the local stack | deferred |
| AI-D3 | Wi-Fi acceptance on all four targets through the local stack | deferred |
| AI-D4 | Local-stack Flutter inspector acceptance (original `.112` device; later Flutter runs are separate) | deferred |
| AI-D5 | Physical-device acceptance of the new MCP `inspector_hide_keyboard` tool and `.scene` `keyboard hide` through `impresario_run` | deferred - inspector HTTP keyboard-hide was exercised on Android/TV/tvOS on 2026-11-16, and on the iPhone production `stc tv` search screen on 2026-12-22 returned honest 422 `NOT_INTERACTABLE` (outside tap did not dismiss the keyboard; no-keyboard state returned 200), but the MCP tool (added 2026-12-19) and run-path scene action are offline/API-tested only so far |
| AI-D6 | `impresario_devices_check` / `inspector_attach` evidence from the local stack | deferred |

## 6. Security and dependency automation

No open items as of 2026-12-28. `.cargo/audit.toml` has an empty
`ignore = []` baseline (I-262); the `dependency-audit.yml` / Rust advisories
job runs on PRs, weekly and manually and fails on any advisory.

Closed security records kept for references:
- **SEC-R1** - Rust advisory baseline triaged from 33 entries/24 IDs to the 2 allowlisted advisories; the `dependency-audit.yml` / Rust advisories job runs on PRs, weekly and manually. See `.cargo/audit.toml` and I-224/I-225/I-233/I-244/I-245.
- **SEC-R2** - editor dev-tooling advisories closed via npm overrides (I-234) and semver override PR #87 (`70aa19c`, 2026-12-17); the full `npm audit --audit-level=high` gate runs in the main `editor` CI job and SEC-R2 is complete (I-235).
- **SEC-R3** - blocked dependency migrations completed: `rustls` 0.23.49 on the *ring* provider (I-246; ignore removed), `yaml-edit` `=0.3.6` CST API (I-243; ignore removed), `@types/vscode`/`engines.vscode` moved together to 1.150.0 (I-242; ignore kept because the two must move together), and setup-swift v3 is no longer used: CI installs Swift 6.2.1 directly with the swift.org key/signature check and the stale Dependabot ignore was removed (I-259).
- **SEC-R4** - `rsa` 0.9.10 (RUSTSEC-2023-0071, Dependabot #31, GHSA-c38w-74pg-36hr / CVE-2023-49092) removed by moving the workspace, vendored `apple-codesign`/`idevice` and newly vendored `libadb` 0.6.0 to `rsa =0.10.0` (I-262, PR #162); the `rsa` Dependabot ignore and the RUSTSEC-2023-0071 allowlist entry were removed. Earlier related closures: zip 2.6.1 (I-233), ruzstd 0.7.3 (I-244), crypto-bigint 0.5.5 (I-245).
- **SEC-R5** - `curve25519-dalek` 4.1.3 (RUSTSEC-2026-0620) removed by moving `libadb` pairing, vendored `apple-codesign`'s `spake2` 0.5.0-pre.0 and vendored `idevice`'s `ed25519-dalek`/`x25519-dalek` 3 to `curve25519-dalek` 5.1.1 (I-262, PR #162); the RUSTSEC-2026-0620 allowlist entry was removed.

## 7. History

The old `REMAINING-TASKS.md` session log (2026-11-15 through 2026-12-20) and
the Flutter device findings were removed from this active tracker on
2026-12-21. Their evidence and dates are retained in `docs/STATUS.md` dated
sections, `INSPECTOR.md` §11, and git history. Add new verification evidence to
`docs/STATUS.md`/`INSPECTOR.md`, not here.
