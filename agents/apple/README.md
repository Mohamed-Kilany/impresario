# Impresario Agent for Apple (iOS / tvOS)

The Apple side of Impresario: **Impresario Agent** runs inside an XCUITest
bundle and drives iOS/tvOS apps over gRPC. The host pipeline is pure Rust:
pairing, RSD tunnels, signing, AFC upload, InstallationProxy, Developer Disk
Image mounting and XCUITest all live in `impresario-apple-device`. No
`xcodebuild`, `iproxy`, `simctl`, `devicectl`, `ideviceinstaller` or
libimobiledevice binary runs at runtime (D-19).

Spec: `TASK.md` §12. Verification: `docs/STATUS.md` and `docs/DEVICES.md` §3.3.

## Layout

```
agents/apple/
  Package.swift                 AgentCore + ImpresarioWire + AgentService
  Sources/AgentCore/            wire model, selectors, keys, focus, dispatcher
  Sources/ImpresarioWire/       committed protobuf/gRPC code
  Sources/AgentService/         proto <-> core bridge, grpc-swift server, Bonjour
  Tests/                        Swift tests (no device needed)
  Xcode/ImpresarioAgent/        UI-test host app
  Xcode/ImpresarioAgentTests/   XCUITest bundle: XCUIDriver, AgentEnvironment,
                                ImpresarioAgentTests/testServe, ObjC shim
  Xcode/ImpresarioStub/         fixture app under test
  Xcode/Shared/Assets.xcassets/ tvOS app icon (from logos/impresario-wide.png;
                                letterboxed on black, not stretched)
  project.yml                   XcodeGen spec (the .xcodeproj is generated)
```

The XCUITest process is an implementation detail. The installed product is
always **Impresario Agent** (`com.impresario.agent`); the `-Runner` and
`.xctrunner` names are Xcode artifacts.

Device-first sessions: when the inspector attaches without an app, the driver
targets the OS surface itself — `com.apple.springboard` on iOS and
`com.apple.PineBoard` on tvOS — so the home screen, system dialogs and Settings
are inspectable in the same session. `AppControl.app_id` retargets the driver
for a runtime app switch, and `app background` (the inspector's Home button)
returns to the OS surface. `system settings` launches `com.apple.Preferences`
on iOS and `com.apple.TVSettings` on tvOS; Notification Center has no reliable
XCUITest surface and is refused honestly (I-228).

## 1. Build and test

```bash
cd agents/apple
swift build
swift test          # AgentCoreTests + AgentServiceTests over loopback gRPC
```

Both run on Linux and macOS. `swift test` starts a real grpc-swift server and
exercises handshake, actions, checks, logs, screenshots and shutdown without an
Apple device.

Generate and build the Xcode deliverables (macOS only):

```bash
brew install xcodegen
xcodegen generate                       # writes ImpresarioAgent.xcodeproj

xcodebuild -project ImpresarioAgent.xcodeproj \
  -scheme ImpresarioAgentTests-tvOS -configuration Debug \
  -destination 'generic/platform=tvOS' -derivedDataPath build-tvos \
  CODE_SIGNING_ALLOWED=NO CODE_SIGNING_REQUIRED=NO \
  CODE_SIGN_IDENTITY= PROVISIONING_PROFILE_SPECIFIER= build-for-testing
xcodebuild -project ImpresarioAgent.xcodeproj \
  -scheme ImpresarioStub-tvOS -configuration Debug \
  -destination 'generic/platform=tvOS' -derivedDataPath build-tvos \
  CODE_SIGNING_ALLOWED=NO CODE_SIGNING_REQUIRED=NO \
  CODE_SIGN_IDENTITY= PROVISIONING_PROFILE_SPECIFIER= build
```

Use `-iOS` schemes and `generic/platform=iOS` for iPhone/iPad. The GitHub
`Apple Xcode` workflow builds both platforms unsigned; signing happens on the
machine that owns the development identity/profiles.

| Target | Bundle id | Artifact |
| --- | --- | --- |
| `ImpresarioAgent-iOS` / `-tvOS` | `com.impresario.agent` | host app |
| `ImpresarioAgentTests-iOS` / `-tvOS` | `com.impresario.agent.tests` | nested `.xctest` UI-test bundle |
| `ImpresarioAgentTests-iOS` / `-tvOS` | `com.impresario.agent.tests.xctrunner` | Xcode's outer `-Runner.app` |
| `ImpresarioStub-iOS` / `-tvOS` | `com.impresario.stub` | fixture app |

The outer runner and the nested test bundle are two different bundle ids and
both need signing material. A wildcard profile for
`com.impresario.agent.tests*` covers both.

`testServe` is the entry point. The agent platform is chosen at compile time;
the test bundle identifier is the same on iOS and tvOS.

## 2. One-time machine setup

Everything is machine-global under `~/.impresario/apple/` (or
`%USERPROFILE%\.impresario\apple\` on Windows). Projects never contain
pairing secrets, certificates or profiles.

### 2.1 Pair the device

Apple TV (pair code shown on screen):

```powershell
impresario apple pair --host <apple-tv-host>
```

iPhone/iPad over USB once (iOS 18-26; writes the Wi-Fi RemotePairing record):

```powershell
impresario apple pair-usb --save <device-ip>
```

iOS 27+ can instead pair from the device (Settings > Developer > Paired Macs)
while Impresario advertises itself:

```powershell
impresario apple pair-host --save <device-ip>
```

`--save <device-ip>` keys the record by the address an IP-defined device
looks it up by; without it the record is keyed by the device UDID and a store
with several records refuses to guess. Importing an existing pair plist is
still supported (`impresario apple import-pair <plist> --save <device-ip>`),
but no Python, pymobiledevice3 or ideviceinstaller is needed.

`impresario apple status` lists what the machine has without touching a device.

### 2.2 Import signing materials

Create a directory with a PKCS#12 identity and one profile + entitlements pair
per bundle id. Profiles may be wildcard; all bundles share one certificate.

```
signing-source/
  identity.p12
  host/     profile.mobileprovision  entitlements.plist  # com.impresario.agent
  stub/     profile.mobileprovision  entitlements.plist  # com.impresario.stub
  tests/    profile.mobileprovision  entitlements.plist  # com.impresario.agent.tests
  runner/   profile.mobileprovision  entitlements.plist  # com.impresario.agent.tests.xctrunner
```

One wildcard profile for `com.impresario.agent.tests*` can replace the two test
directories.

```powershell
impresario apple signing import .\signing-source --name default
```

The PKCS#12 password is read interactively and stored in the OS credential
store, never on disk. For a headless import only, set
`IMPRESARIO_APPLE_P12_PASSWORD`; unset it afterwards.

The profile's `Entitlements.application-identifier` names the bundle id, so the
directory names are arbitrary. Free Apple ID profiles expire after seven days
and must be regenerated; `impresario apple signing status --name default` shows
expiry. Validity can be checked without a device:

```powershell
impresario apple signing verify --name default --products current `
  --output $env:TEMP\signed-check
```

### 2.3 Import the unsigned agent build

```powershell
impresario apple products import `
  .\agents\apple\build-tvos\Build\Products\Debug-appletvos `
  --name current
```

The import requires exactly one host app, one stub and one `-Runner.app`, copies
them as `host.app`, `stub.app`, `runner.app`, and records the real bundle ids.
`impresario apple products status --name current` prints them.

### 2.4 Import a personalized DDI

The device reports the exact OS build. Supply the three files produced for that
build:

```
ddi-source/
  Image.dmg
  Image.dmg.trustcache
  BuildManifest.plist
```

```powershell
impresario apple ddi import .\ddi-source --build <build>
```

No DDI is downloaded and no external personalization tool runs.

### 2.5 Sign in to Apple once

The Apple ID session, used by future provisioning work, is machine-global and
encrypted. Password entry is interactive only; the password is never stored.

```powershell
impresario account login          # Apple ID + password + trusted-device/SMS code
impresario account status
impresario account logout
```

**Current status (updated 2026-12-22):** the interactive `account login
--force` renewal succeeded when GrandSlam was reachable (SMS refused by Apple,
trusted-device 2FA accepted; exit 0), and `account status --online` verified
the session (developer token expires `2027-12-21T12:44:43Z`). The `default`
tvOS profiles were renewed through `2026-12-28T12:45:43Z`-`:45Z` and the
`ios-523d45d` profiles through `2026-12-28T12:46:25Z`-`:28Z`, reusing both
identities. Apple TV `appletv` passed `device check`, device-first inspector
attach and the live browser-shell pass 10/10. On 2026-12-22 the iPhone was
re-paired over USB at `192.168.93.21` and passed iOS/SpringBoard validation
on production `stc tv` (`net.gadm.tv`, not BETA, no stub) with master CI
`521ac48` Windows artifact and Apple Xcode `aa5eb77` iOS products
(`ios-aa5eb77`): app-based attach/search/type/Settings/notifications refusal/
live-TV player overlay and device-first SpringBoard Home/STC TV attach, app
ops, locators and live browser-shell 10/10. The phone was then updated to iOS
27.3.1 (`24C101`); its DDI assets were imported from the existing generic
`27B52` set (`apple ddi import ... --build 24C101 --plain`), and production
`stc tv` plus newly installed Netflix (`com.netflix.Netflix`) passed
device-first no-`--app` attach, `/api/attach` switching between the two apps
(new session IDs), device-first reattach, fresh `--app netflix`/`--app
stc-tv` starts and live browser-shell 10/10 with `ios-060d1d9` products.
Netflix launches to its real welcome/Sign In screen but was not signed in (no
credentials), so authenticated browsing/streaming was not claimed. Free-team
profiles need renewal again by `2026-12-28` with `impresario apple signing
provision`; see `docs/STATUS.md`.

## 3. Configure a device and run

```yaml
devices:
  - name: rama
    type: tvOS
    ip: <apple-tv-host>
```

The `ip` is the LAN host used for RemotePairing and the RSD tunnel. Pairing is
looked up by host, the UDID is learned from the tunnel, and the agent port is
allocated dynamically. Select a non-default signing/product set with
environment variables:

| Variable | Default | Meaning |
| --- | --- | --- |
| `IMPRESARIO_APPLE_SIGNING` | `default` | signing set under `apple/signing/` |
| `IMPRESARIO_APPLE_PRODUCTS` | `current` | product set under `apple/products/` |
| `IMPRESARIO_APPLE_DDI` | detected build | explicit DDI directory |
| `IMPRESARIO_APPLE_START_TIMEOUT_SECS` | `120` | wait for the agent port |

Smoke-test the whole path (pairing, signing, install, DDI, XCUITest,
handshake):

```powershell
impresario device check rama --plain
```

Start the agent without a play:

```powershell
impresario apple session --host <apple-tv-host> `
  --udid <udid>
```

It prints `Agent endpoint: <host>:50062` and waits until a master sends
`Shutdown` (or Ctrl-C). A run uses the same pipeline through `AppleTransport`.

The app under test is optional during install. A signed `.app`/`.ipa` can be
installed with `impresario apple session --app ... --app-bundle-id ...`; normal
runs name the already-installed app in the play.

## 4. Clean state per test (I-84)

iOS/tvOS have no `pm clear`. With `clear_data = true`, the host uninstalls and
reinstalls the app under test over the live RemotePairing control tunnel before
the agent launches it. Set the app's signed package and id:

```yaml
apps:
  - name: fixture
    platforms:
      tvos:
        id: com.impresario.stub
        package: C:\build\ImpresarioStub.app
    options:
      clear_data: true
```

No `simctl`, `devicectl` or `ideviceinstaller` is used. If the package is not
configured, the agent cold-starts the app and logs that the clean reinstall was
unavailable. Simulators are rejected: the pure-Rust path cannot drive them and
D-19 forbids the host tools that could.

## 5. First-run local-network permission

The host app and the test bundle declare `NSLocalNetworkUsageDescription` and
`_impresario._tcp`. iOS may show a permission prompt on first run; accept it
once on the device and the permission is remembered. The agent cannot tap it
programmatically: `testServe()` is async and has no XCTest main context, so
every XCUI query (including `addUIInterruptionMonitor` and direct SpringBoard
polling) aborts the run with `Current context must not be nil` (I-194). The
device wizard and `impresario doctor` detect the blocked state and explain the
one-time tap. The agent binds `0.0.0.0`, publishes `_impresario._tcp` when
Bonjour is available, and prints its addresses in the device log.

## 6. Evidence and open work

* On 2026-10-26 the physical Apple TV `RAMA (4)` (`AppleTV5,3`, tvOS 26.1
  `23J582`, UDID `a4d6ff71e98403878ba98fe85cb77e8d98d622e5`,
  `10.102.93.222`) ran the full pure-Rust path: pair-verify, RSD, DDI mount,
  signing, AFC + InstallationProxy install, direct outer-RSD
  `testmanagerd`/`dtservicehub`, and an XCUITest agent session. A real gRPC
  `Handshake` and `Shutdown` completed (session
  `47123c1c-df6e-44b8-8efd-0043cdb3d001`, capabilities
  `2,3,5,7,8,9,10,11`).
* The same path was repeated through the productized `AppleTransport`
  (`impresario device check`) with the pre-rename old bundle ids.
* The short-id product rename (`com.impresario.agent` /
  `com.impresario.agent.tests` / `com.impresario.stub`) was signed and
  installed on 2026-10-28; the host/no-stub path passed (`20261028-100103-b9ab`,
  2/2) and the full 105-step stub play passed (`20261028-110828-b477`,
  105/105, 5m51s).
* On 2026-11-04 the deeper media probes ran on the same Apple TV: core
  `20261104-093812-6688` passed 11/11 (`Showing` coverage+decoded, `Player`
  playing/position/duration/muted/resolution, poster coverage); positive
  control `20261104-094544-4063` correctly failed bare `Showing => Broken` on
  the uniform empty slot; and `20261104-094934-4728` passed `not Showing =>
  Broken` while recording decoder/DRM as unverifiable (no Apple decoder
  observation and no stub DRM report). See `docs/DEVICES.md` §3.3.
* Verified on hardware since: the iOS transport, inspector and stub suite
  (2026-11-15); paused playback on tvOS and iPhone (2026-11-16); and a fresh
  personalized DDI mount (2026-11-16). Still unverified: local-network prompt
  handling, real FairPlay/DRM, and clean-state reinstall via
  `reset_app_data`.
* The P0 pair record came from an earlier pymobiledevice3 setup. On 2026-10-28
  the pure-Rust manual-pairing path re-paired `RAMA (4)`, displayed
  `impresario`, and saved the record under the device UDID; the later hardware
  runs reused that machine-global record.
* The free-team Apple ID login/2FA completed on 2026-10-28 (I-156); the
  optional paid-team API-key path remains unexercised. On 2026-12-21 the
  session and tvOS/iOS profiles were renewed again (trusted-device 2FA;
  profiles expire 2026-12-28), and Apple TV passed `device check` plus the
  live browser-shell pass; on 2026-12-22 the iPhone was re-paired at
  `192.168.93.21` and passed the production `stc tv` iOS/SpringBoard checks
  (see §2.5).

## 7. Troubleshooting

| Symptom | Cause / fix |
| --- | --- |
| `no pairing for Apple device …` | run `impresario apple pair` or `import-pair` for that host |
| `signing set 'default' is not usable` | import the `.p12`, profiles and entitlements; check expiry with `signing status` |
| `Apple product set 'current' is not usable` | import the unsigned Xcode output with `products import` |
| `Image.dmg` / `BuildManifest` missing | import the personalized DDI for the OS build RSD reports |
| `simulator` / `DEVICE_UNAVAILABLE` | the pure-Rust transport supports physical devices only |
| agent port already in use | the port is allocated dynamically; if a firewall blocks the ephemeral range, allow the host and Apple TV to reach each other |
| `UNSUPPORTED_ACTION … tvos-only / ios-only` | platform gap by design; see `docs/PARITY.md` |
| `clear_app_data` warns the reinstall is unavailable | give the app a signed `package` and `id` (see §4) |
| profile expired | generate new profiles for the current bundle ids with `impresario apple signing provision` (renew the session with `account login --force` first if needed) and use/import the signing set; free-team profiles last about 7 days |
| Apple ID login not stored | `impresario account status`; log in with trusted-device or SMS 2FA |
| login fails: `Failed to send initial login request` / TLS `UnexpectedEof` | GSA closed the connection (intermittent edge connectivity seen 2026-12-21; a login succeeded once GSA was reachable); retry `impresario account login --force` when reachable and do not delete/reset `anisette.bin` (sessions are pinned to that identity, PR #128) |
