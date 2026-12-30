import AgentCore
import AVFoundation
import CoreGraphics
import Foundation
import ImageIO
import UIKit
import XCTest
// Xcode 26 splits the UI-automation classes into their own framework; XCTest
// re-exports them on older SDKs (docs/DECISIONS.md I-89).
#if canImport(XCUIAutomation)
import XCUIAutomation
#endif

/// The XCUITest implementation of `UIDriver` (spec 12.2/12.3) — the only part
/// of the Apple agent that touches the app under test.
///
/// `AgentCore` calls drivers from Swift-concurrency tasks, so every entry point
/// funnels through one serial dispatch queue: XCUITest queries must not run
/// concurrently, and the queue also keeps the out-of-band `CaptureScreenshot`
/// from interleaving with a running command. The queue is *not* the main queue:
/// `testServe()` is async, and blocking the main thread while waiting for the
/// app under test can deadlock XCTest's own machinery.
///
/// App lifecycle and interaction calls are the exception. XCUITest asserts
/// that `XCUIApplication.launch/terminate/activate`, element taps, presses and
/// drags, picker-wheel adjustments and device/remote button presses run on the
/// main thread; they are dispatched there, and the driver queue waits for the
/// result. The main thread is inside XCTest's own test invocation while the
/// async `testServe()` awaits, so the main-thread XCTest context these calls
/// record against is active.
final class XCUIDriver: NSObject, UIDriver, DriverExtras, InspectorDriver {
    /// Launch argument that asks the app under test to disable animations
    /// (`animations_disabled`, spec 12.3). Apple has no API that switches
    /// another app's animations off, so the app under test must honour this
    /// flag; the stub app does.
    static let animationsDisabledArgument = "-impresario-animations-disabled"

    private let queue = DispatchQueue(label: "com.impresario.agent.xcuidriver")
    private var appId = ""
    private var animationsDisabled = false
    private var hasLaunched = false
    private var app: XCUIApplication?
    /// The OS surface itself (SpringBoard on iOS, PineBoard on tvOS). An empty
    /// `appId` means the inspector is device-first: selectors, snapshots and
    /// inputs target this proxy, so the home screen, Settings and system dialogs
    /// are inspectable in the same session (I-228).
    private var systemApp: XCUIApplication?
    /// The bundle the last inspector capture actually targeted. A device-first
    /// session keeps `appId` empty but may snapshot an app the user opened by
    /// navigation, so node handles resolve against this bundle (I-230). Empty
    /// means the OS surface.
    private var captureBundleId = ""
    /// Proxies used only for the foreground probe; keeping them alive avoids
    /// recreating a proxy on every polled frame (I-230).
    private var captureProxies: [String: XCUIApplication] = [:]
    /// Set after a successful tvOS type: tvOS owns D-pad focus while its
    /// keyboard session is up. `XCUIApplication.keyboards` is the preferred
    /// probe, but the full-screen tvOS keyboard is not guaranteed to appear in
    /// the app's accessibility tree, so remember that we opened a session.
    /// iOS derives keyboard visibility from live `app.keyboards` evidence
    /// instead; a sticky flag outlived keyboards that auto-dismissed.
    private var typedIntoField = false
    /// When a tvOS Select was last sent through the remote. Text-entry
    /// preparation uses this to wait out the chooser/keyboard animation.
    private var lastSelectAt: Date?
    /// The inspector registry of the last capture: node id → the attributes
    /// needed to find the live element again. The capture itself walks one
    /// `XCUIElementSnapshot` (a single accessibility IPC) instead of querying
    /// every attribute of every live element, which takes minutes on a real
    /// device. Guarded by the driver queue.
    private var inspectorHandles: [UInt64: InspectorHandle] = [:]
    /// The current and previous capture registries, addressed by `NODE_REF`.
    /// A run resolves a `LOCATOR` against one revision and then sends
    /// `NODE_REF`; the standalone inspector may capture once in between, and
    /// the previous revision must still resolve. Anything older answers
    /// `STALE_ELEMENT`, which the master re-resolves (INS-R4). Guarded by the
    /// driver queue.
    private var inspectorHistory = InspectorRevisionCache<InspectorHandle>()
    /// The editable field last tapped through the inspector. iOS does not
    /// always expose `hasKeyboardFocus` after the keyboard opens, so a no-ref
    /// `type`/`clear` can fall back to this field's live identity (#150).
    private var lastInspectorEditable: InspectorHandle?
    /// `deviceInfo()` takes a screenshot; the screen does not change during a
    /// run, so cache it (every inspector snapshot asks for it).
    private var cachedDeviceInfo: AgentDeviceInfo?
    /// The app window frame, read once for visibility tests. Every
    /// `isVisible` used to query `app.windows` again (I-198).
    private var cachedWindowFrame: CGRect?

    /// An ancestor's accessibility identity, kept with a node handle so an
    /// unlabeled descendant can be resolved through its parent wrapper (the
    /// STC TV login field is a bare `text_box` under a test-id wrapper).
    private struct InspectorIdentity {
        var identifier: String
        var label: String
        var title: String
        var type: XCUIElement.ElementType
        var frame: CGRect
    }

    /// What the inspector keeps about a node so a later input can resolve the
    /// element with one query.
    private struct InspectorHandle {
        var identifier: String
        var label: String
        var title: String
        var type: XCUIElement.ElementType
        var frame = CGRect.zero
        var ancestor: InspectorIdentity? = nil
    }

    // ------------------------------------------------------------------
    // plumbing
    // ------------------------------------------------------------------

    /// Serialises `body` on the driver queue (all public methods do this).
    private func onQueue<T>(_ body: () throws -> T) rethrows -> T {
        try queue.sync(execute: body)
    }

    /// Runs an XCUITest lifecycle call where XCTest requires it. `onQueue`
    /// holds the driver serialisation while this waits, so queries cannot
    /// interleave with a launch or termination.
    private func onMain<T>(_ body: () throws -> T) rethrows -> T {
        if Thread.isMainThread {
            return try body()
        }
        return try DispatchQueue.main.sync(execute: body)
    }

    private func message(_ error: NSString?) -> String {
        error.map { $0 as String } ?? "unknown XCTest failure"
    }

    private func xcElement(_ ref: ElementRef) throws -> XCUIElement {
        guard let element = ref.handle as? XCUIElement else {
            throw AgentError.internalError("the element handle does not belong to this driver")
        }
        return element
    }

    /// The proxy for the current target: the app under test, or the OS surface
    /// when the inspector attached device-first.
    private func application() throws -> XCUIApplication {
        if appId.isEmpty {
            return systemApplication()
        }
        if let app {
            return app
        }
        let app = XCUIApplication(bundleIdentifier: appId)
        if animationsDisabled {
            app.launchArguments.append(Self.animationsDisabledArgument)
        }
        self.app = app
        return app
    }

    private func application(for bundleId: String) throws -> XCUIApplication {
        let wanted = bundleId.isEmpty ? appId : bundleId
        guard !wanted.isEmpty else {
            throw AgentError.protocolError("no app under test (app_id) was named")
        }
        if wanted == Self.systemBundleId {
            return systemApplication()
        }
        if wanted == appId, let app {
            return app
        }
        let app = XCUIApplication(bundleIdentifier: wanted)
        if animationsDisabled {
            app.launchArguments.append(Self.animationsDisabledArgument)
        }
        if wanted == appId {
            self.app = app
        }
        return app
    }

    private func systemApplication() -> XCUIApplication {
        if let systemApp {
            return systemApp
        }
        let app = XCUIApplication(bundleIdentifier: Self.systemBundleId)
        systemApp = app
        return app
    }

    /// The cached proxy used only to ask whether a configured app is frontmost.
    private func captureProxy(for bundleId: String) -> XCUIApplication {
        if let proxy = captureProxies[bundleId] {
            return proxy
        }
        let proxy = XCUIApplication(bundleIdentifier: bundleId)
        captureProxies[bundleId] = proxy
        return proxy
    }

    /// The proxy a captured node id belongs to. A device-first capture may have
    /// followed an app opened by navigation, so this cannot just call
    /// `application()`, which still targets the OS surface (I-230).
    private func capturedApplication() throws -> XCUIApplication {
        if captureBundleId.isEmpty {
            return try application()
        }
        if captureBundleId == Self.systemBundleId {
            return systemApplication()
        }
        return try application(for: captureBundleId)
    }

    /// The app the inspector should snapshot: the named session app when there
    /// is one, else the frontmost configured app, else the OS surface. Apple
    /// exposes no public "frontmost bundle" call, but `XCUIApplication.state`
    /// is a public per-process signal that a configured bundle is
    /// `runningForeground` (the AX active-apps route WDA uses is private).
    private func captureTarget(
        _ candidates: [String]
    ) throws -> (app: XCUIApplication, bundleId: String) {
        if !appId.isEmpty {
            return (try application(), appId)
        }
        if !captureBundleId.isEmpty,
           captureBundleId != Self.systemBundleId,
           captureProxy(for: captureBundleId).state == .runningForeground {
            return (captureProxy(for: captureBundleId), captureBundleId)
        }
        var probe = candidates.filter { !$0.isEmpty && $0 != Self.systemBundleId }
        // TV Settings is a real app the user can open from Home; follow it too
        // even when it is not in `impresario.apps.config`.
        if !probe.contains(Self.settingsBundleId) {
            probe.append(Self.settingsBundleId)
        }
        for bundleId in probe {
            let proxy = captureProxy(for: bundleId)
            if proxy.state == .runningForeground {
                return (proxy, bundleId)
            }
        }
        return (systemApplication(), "")
    }

    /// The system application of the platform: the home screen and the owner
    /// of system dialogs. WDA reaches it the same way; we make it the default
    /// target instead of an alert-handling afterthought (I-228).
    private static var systemBundleId: String {
        #if os(tvOS)
        return "com.apple.PineBoard"
        #else
        return "com.apple.springboard"
        #endif
    }

    /// The platform Settings app. tvOS ships `com.apple.TVSettings`, iOS
    /// `com.apple.Preferences` (Apple's published bundle ids).
    private static var settingsBundleId: String {
        #if os(tvOS)
        return "com.apple.TVSettings"
        #else
        return "com.apple.Preferences"
        #endif
    }

    /// Retarget the snapshot/input plane after an in-session app switch or a
    /// move to the OS surface (I-228). Cached window metrics and inspector
    /// handles belong to the previous screen and must not leak across it, even
    /// when the bundle is unchanged (Home while already on SpringBoard).
    /// The caller holds the driver queue.
    private func switchTarget(to bundleId: String) {
        let next = bundleId == Self.systemBundleId ? "" : bundleId
        if next != appId {
            appId = next
            // Keep a live proxy for a named app: `targetCrashed` needs it, and
            // the OS surface has no proxy of its own.
            if next.isEmpty {
                app = nil
            } else {
                app = XCUIApplication(bundleIdentifier: next)
            }
        }
        captureBundleId = next
        cachedWindowFrame = nil
        typedIntoField = false
        lastSelectAt = nil
        inspectorHandles = [:]
        inspectorHistory.reset()
        lastInspectorEditable = nil
    }

    // ------------------------------------------------------------------
    // selectors
    // ------------------------------------------------------------------

    /// Every match for `spec`, in XCUITest document order (spec 5.3); index
    /// selection happens in `AgentCore`.
    private func matches(_ spec: SelectorSpec) throws -> [XCUIElement] {
        let app = try application()
        let query: XCUIElementQuery
        switch spec.strategy {
        case .accessibilityId:
            query = app.descendants(matching: .any).matching(identifier: spec.value)
        case .label:
            query = app.descendants(matching: .any)
                .matching(NSPredicate(format: "label == %@", spec.value))
        case .labelContains:
            query = app.descendants(matching: .any)
                .matching(NSPredicate(format: "label CONTAINS %@", spec.value))
        case .predicate:
            query = app.descendants(matching: .any).matching(try predicate(from: spec.value))
        case .iosType:
            query = app.descendants(matching: try elementType(spec.value))
        case .nodeRef:
            return try nodeRefMatches(spec)
        }
        return query.allElementsBoundByIndex
    }

    /// Resolve an executor-internal `NODE_REF` against the capture registry.
    /// Node id `0` is the master's explicit miss (a probe that matched
    /// nothing). An evicted revision or a pruned id answers `STALE_ELEMENT`;
    /// a node whose live element is gone yields no matches, which the
    /// dispatcher reports as `ELEMENT_NOT_FOUND` / `CHECK_FAILED`.
    private func nodeRefMatches(_ spec: SelectorSpec) throws -> [XCUIElement] {
        guard let handle = try inspectorHistory.resolve(
            revision: spec.snapshotRev,
            nodeID: spec.nodeID
        ) else {
            return []
        }
        guard let element = inspectorElement(handle) else {
            return []
        }
        return [element]
    }

    /// Builds a play-provided predicate without letting invalid syntax crash
    /// the test bundle (spec 5.3: a bad format is `INVALID_SELECTOR`).
    private func predicate(from format: String) throws -> NSPredicate {
        var error: NSString?
        guard let predicate = IMPXCUShim.predicate(format: format, error: &error) else {
            throw AgentError.invalidSelector("invalid predicate '\(format)': \(message(error))")
        }
        return predicate
    }

    private func elementType(_ raw: String) throws -> XCUIElement.ElementType {
        guard let type = AgentElementType(rawValue: raw) else {
            throw AgentError.invalidSelector("unknown iOS element type '\(raw)'")
        }
        return XCUIElement.ElementType(agentType: type)
    }

    // ------------------------------------------------------------------
    // UIDriver
    // ------------------------------------------------------------------

    func find(_ s: SelectorSpec, timeout: TimeInterval) throws -> [ElementRef] {
        if s.strategy == .nodeRef {
            // A revision names a fixed capture; polling cannot make an
            // evicted revision reappear. Resolve once and answer immediately
            // (mirrors the Android driver).
            return try onQueue { try matches(s).map { ElementRef($0) } }
        }
        return try onQueue {
            let deadline = Date().addingTimeInterval(max(0, timeout))
            while true {
                let found = try matches(s)
                if !found.isEmpty || Date() >= deadline {
                    return found.map { ElementRef($0) }
                }
                Thread.sleep(forTimeInterval: 0.05)
            }
        }
    }

    func count(_ s: SelectorSpec) throws -> Int {
        try onQueue { try matches(s).count }
    }

    func tap(_ e: ElementRef) throws {
        try onQueue {
            let element = try xcElement(e)
            // The caller (waitClickable, select) already established that the
            // element exists and is hittable. Re-reading both here cost two
            // more XCUITest round trips per click (I-198); the shim still
            // reports a stale or covered element honestly.
            // XCUITest asserts that a tap runs on the main thread; keep the
            // driver queue held while dispatching there so a query cannot
            // interleave with the interaction.
            let (ok, error): (Bool, NSString?) = onMain {
                var error: NSString?
                let ok = IMPXCUShim.tap(element, error: &error)
                return (ok, error)
            }
            guard ok else {
                throw AgentError.notInteractable("the tap failed: \(message(error))")
            }
        }
    }

    func press(_ e: ElementRef, duration: TimeInterval) throws {
        try onQueue {
            let element = try xcElement(e)
            let (ok, error): (Bool, NSString?) = onMain {
                var error: NSString?
                let ok = IMPXCUShim.press(element, forDuration: duration, error: &error)
                return (ok, error)
            }
            guard ok else {
                throw AgentError.notInteractable("the press failed: \(message(error))")
            }
        }
    }

    func text(_ e: ElementRef) -> String {
        attributes(e)?.text ?? ""
    }

    func typeText(_ e: ElementRef, _ t: String) throws {
        try onQueue {
            let element = try xcElement(e)
            #if os(tvOS)
            // A tvOS field with system history is "Keyboard Focused" before a
            // keyboard exists; typeText itself would then open the
            // "Previously-Used Emails" chooser and fail testServe. Prepare the
            // keyboard/chooser first and type into the resolved field.
            let target = try prepareTvTextEntry(element)
            #else
            let target = element
            #endif
            // XCUIElement.typeText asserts that it runs on the main thread.
            // Keep the driver queue held while dispatching there so a query
            // cannot interleave with the keyboard session. The executor has
            // already waited for an editable, hittable field and tapped it,
            // so a repeated `ensureEditable` only added four round trips.
            try onMain {
                var error: NSString?
                guard IMPXCUShim.type(t, into: target, error: &error) else {
                    throw AgentError.notInteractable("typing failed: \(message(error))")
                }
                typedIntoField = true
            }
        }
    }

    func deleteAll(_ e: ElementRef, currentText: String) throws {
        try onQueue {
            guard !currentText.isEmpty else { return }
            let element = try xcElement(e)
            #if os(tvOS)
            // The chooser can be up before a whole-field rewrite; prepare it
            // even when the caller already pressed Select.
            let target = try prepareTvTextEntry(element)
            try onMain {
                // XCUITest has no "clear" API: press delete once per character.
                // The executor rewrites the whole field (I-87) and passes the
                // text it already read (I-198), so this is the deterministic
                // path without a second value read.
                let deletes = String(
                    repeating: XCUIKeyboardKey.delete.rawValue,
                    count: currentText.count
                )
                var error: NSString?
                guard IMPXCUShim.type(deletes, into: target, error: &error) else {
                    throw AgentError.notInteractable("clearing the field failed: \(message(error))")
                }
                typedIntoField = true
            }
            #else
            try clearText(of: element, fallback: currentText)
            #endif
        }
    }

    #if !os(tvOS)
    /// iOS whole-field clear loop: iOS can expose a masked secure value, a
    /// keyboard placeholder as the value, or a field whose caret was not at
    /// the end. Send a UTF-16-counted delete sequence, then drain any
    /// remainder in a bounded number of passes; fail cleanly instead of
    /// typing the rewrite on top of stale content. Also backs the explicit
    /// inspector `clear` action (empty type text, #153).
    private func clearText(of target: XCUIElement, fallback: String) throws {
        let maxPasses = 3
        for _ in 0..<maxPasses {
            if let state = liveFieldClearState(of: target) {
                if state.isEmpty { return }
                try sendDeletes(state.deleteCount, to: target)
            } else if !fallback.isEmpty {
                let fallbackState = textFieldClearState(value: fallback, placeholder: "")
                if fallbackState.isEmpty { return }
                try sendDeletes(fallbackState.deleteCount, to: target)
            } else {
                throw AgentError.notInteractable(
                    "clearing the field failed: could not read the field value"
                )
            }
            if waitForFieldCleared(target, fallback: fallback, timeout: 0.6) {
                return
            }
        }
        let final: TextFieldClearState
        if let live = liveFieldClearState(of: target) {
            final = live
        } else if fallback.isEmpty {
            throw AgentError.notInteractable(
                "clearing the field failed: could not read the field value"
            )
        } else {
            final = textFieldClearState(value: fallback, placeholder: "")
        }
        guard final.isEmpty else {
            throw AgentError.notInteractable(
                "clearing the field did not empty it after \(maxPasses) passes"
            )
        }
    }

    private func sendDeletes(_ count: Int, to target: XCUIElement) throws {
        let deletes = String(
            repeating: XCUIKeyboardKey.delete.rawValue,
            count: max(1, count)
        )
        try onMain {
            var error: NSString?
            guard IMPXCUShim.type(deletes, into: target, error: &error) else {
                throw AgentError.notInteractable(
                    "clearing the field failed: \(message(error))"
                )
            }
        }
    }
    #else
    /// tvOS clear: the keyboard or history chooser must already be prepared.
    private func clearTVText(of target: XCUIElement, fallback: String) throws {
        let state = liveFieldClearState(of: target)
            ?? textFieldClearState(value: fallback, placeholder: "")
        guard !state.isEmpty else { return }
        try onMain {
            let deletes = String(
                repeating: XCUIKeyboardKey.delete.rawValue,
                count: max(1, state.deleteCount)
            )
            var error: NSString?
            guard IMPXCUShim.type(deletes, into: target, error: &error) else {
                throw AgentError.notInteractable(
                    "clearing the field failed: \(message(error))"
                )
            }
            typedIntoField = true
        }
    }
    #endif

    /// One live field value read. `nil` means the snapshot itself failed.
    private func liveFieldClearState(of element: XCUIElement) -> TextFieldClearState? {
        guard let snapshot = try? element.snapshot() else { return nil }
        let value = (snapshot.value as? String) ?? ""
        let placeholder = snapshot.placeholderValue ?? ""
        return textFieldClearState(value: value, placeholder: placeholder)
    }

    private func waitForFieldCleared(
        _ element: XCUIElement,
        fallback: String,
        timeout: TimeInterval
    ) -> Bool {
        let deadline = Date().addingTimeInterval(timeout)
        repeat {
            let state = liveFieldClearState(of: element)
                ?? (fallback.isEmpty
                    ? nil
                    : textFieldClearState(value: fallback, placeholder: ""))
            if state?.isEmpty == true {
                return true
            }
            if Date() >= deadline {
                return false
            }
            Thread.sleep(forTimeInterval: 0.1)
        } while true
    }

    /// Batch attribute read (I-198): one `XCUIElement.snapshot()` carries the
    /// frame, enabled/focus flags, value, placeholder and label. `isHittable`
    /// is not in Apple's snapshot and stays a separate read on the click path.
    func attributes(_ e: ElementRef) -> ElementAttributes? {
        onQueue {
            guard let element = try? xcElement(e),
                  let snapshot = try? element.snapshot() else {
                return ElementAttributes.missing
            }
            let frame = snapshot.frame
            let visible: Bool
            if let window = windowFrame() {
                visible = !frame.isEmpty && window.intersects(frame)
            } else {
                visible = false
            }
            let value = (snapshot.value as? String) ?? ""
            let placeholder = snapshot.placeholderValue ?? ""
            let text = (!value.isEmpty && value != placeholder) ? value : snapshot.label
            return ElementAttributes(
                exists: true,
                visible: visible,
                enabled: snapshot.isEnabled,
                focused: snapshot.hasFocus,
                frame: frame,
                text: text
            )
        }
    }

    private func windowFrame() -> CGRect? {
        if let cachedWindowFrame {
            return cachedWindowFrame
        }
        guard
            // The window belongs to the capture target, which a device-first
            // inspector session may have followed into an app (I-230).
            let app = try? capturedApplication(),
            let window = app.windows.allElementsBoundByIndex.first
        else {
            return nil
        }
        let frame = window.frame
        guard !frame.isEmpty else {
            return nil
        }
        cachedWindowFrame = frame
        return frame
    }

    func isVisible(_ e: ElementRef) -> Bool {
        attributes(e)?.visible ?? false
    }

    func isEnabled(_ e: ElementRef) -> Bool {
        attributes(e)?.enabled ?? false
    }

    func isHittable(_ e: ElementRef) -> Bool {
        onQueue {
            guard let element = try? xcElement(e), element.exists else {
                return false
            }
            return element.isHittable
        }
    }

    func hasFocus(_ e: ElementRef) -> Bool {
        attributes(e)?.focused ?? false
    }

    func frame(_ e: ElementRef) -> CGRect {
        attributes(e)?.frame ?? .zero
    }

    func focusedFrame() -> CGRect? {
        focusedIdentity()?.frame
    }

    /// One snapshot answers both "where is focus" and "which element is it".
    /// The focus navigator uses the identity to avoid a separate `hasFocus`
    /// query for every D-pad step (I-201).
    func focusedIdentity() -> FocusIdentity? {
        onQueue {
            // The focus engine is tvOS's D-pad focus (`hasFocus`); iOS does
            // not support focus traversal, and keyboard focus uses the
            // separate `hasKeyboardFocus` trait.
            guard let app = try? application() else {
                return nil
            }
            let focused = app.descendants(matching: .any)
                .matching(NSPredicate(format: "hasFocus == true"))
                .allElementsBoundByIndex
            for element in focused {
                guard let snapshot = try? element.snapshot(), !snapshot.frame.isEmpty else {
                    continue
                }
                return FocusIdentity(
                    identifier: snapshot.identifier,
                    label: snapshot.label,
                    frame: snapshot.frame
                )
            }
            return nil
        }
    }

    func elementIdentity(_ e: ElementRef) -> FocusIdentity? {
        onQueue {
            guard let element = try? xcElement(e),
                  let snapshot = try? element.snapshot() else {
                return nil
            }
            return FocusIdentity(
                identifier: snapshot.identifier,
                label: snapshot.label,
                frame: snapshot.frame
            )
        }
    }

    func remote(_ b: RemoteButton, `repeat` count: Int, interval: TimeInterval) throws {
        #if os(tvOS)
        onQueue {
            let button: XCUIRemote.Button
            switch b {
            case .up: button = .up
            case .down: button = .down
            case .left: button = .left
            case .right: button = .right
            case .select: button = .select
            case .menu:
                button = .menu
                // Menu dismisses the tvOS keyboard before it reaches the app.
                typedIntoField = false
            case .home:
                button = .home
                typedIntoField = false
            case .playPause: button = .playPause
            case .pageUp: button = .pageUp
            case .pageDown: button = .pageDown
            }
            for index in 0..<max(1, count) {
                onMain { XCUIRemote.shared.press(button) }
                if interval > 0 && index + 1 < count {
                    Thread.sleep(forTimeInterval: interval)
                }
            }
        }
        #else
        throw AgentError.unsupportedAction(
            "remote buttons are tvos-only; use click/type on ios (docs/PARITY.md)"
        )
        #endif
    }

    func pressHome() throws {
        onQueue { pressHomeLocked() }
    }

    /// Press Home and retarget to the OS surface. The caller holds the queue;
    /// Home is an OS transition, so subsequent queries (and the inspector
    /// capture) target SpringBoard/PineBoard, not the backgrounded app (I-228).
    private func pressHomeLocked() {
        onMain { XCUIDevice.shared.press(.home) }
        typedIntoField = false
        hasLaunched = false
        switchTarget(to: "")
    }

    /// `app background`: send the current app home and make the OS surface the
    /// snapshot target so a device-first inspector follows the screen (I-228).
    func background() -> Bool {
        onQueue {
            pressHomeLocked()
            return true
        }
    }

    /// `system settings`: launch the platform Settings bundle and retarget the
    /// snapshot plane to it. Returns false when the OS refuses the launch
    /// (the executor then answers `UNSUPPORTED_ACTION`).
    func openSettings() -> Bool {
        onQueue {
            guard let target = try? application(for: Self.settingsBundleId) else {
                return false
            }
            let (ok, _): (Bool, NSString?) = onMain {
                var error: NSString?
                let launched = IMPXCUShim.launch(target, error: &error)
                return (launched, error)
            }
            guard ok else { return false }
            hasLaunched = true
            typedIntoField = false
            cachedWindowFrame = nil
            switchTarget(to: Self.settingsBundleId)
            return true
        }
    }

    func scroll(_ c: ElementRef?, _ d: Direction, steps: Int) throws {
        try onQueue {
            let target = try container(c)
            // `scroll <dir>` reveals content in `dir`, so the finger moves the
            // other way (spec 5.6).
            for _ in 0..<max(1, steps) {
                try drag(target, finger: d.opposite)
            }
        }
    }

    func swipe(_ e: ElementRef?, _ d: Direction) throws {
        try onQueue {
            // `swipe <dir>` moves the finger in `dir` (spec 5.6).
            try drag(try container(e), finger: d)
        }
    }

    func screenshotPNG() throws -> Data {
        try onQueue {
            // tvOS 26.1's `pngRepresentation` renders repeated text down the
            // frame. Encode the screenshot image through UIKit instead, after
            // giving focus/layout animations a settled frame.
            Thread.sleep(forTimeInterval: 0.5)
            let image = XCUIScreen.main.screenshot().image
            guard let png = image.pngData(), !png.isEmpty, Png.dimensions(png) != nil else {
                throw AgentError.internalError("the screenshot did not produce a PNG")
            }
            return png
        }
    }

    func launch(_ bundleId: String) throws {
        try onQueue {
            let app = try application(for: bundleId)
            let (ok, error): (Bool, NSString?) = onMain {
                var error: NSString?
                let ok = IMPXCUShim.launch(app, error: &error)
                return (ok, error)
            }
            guard ok else {
                throw AgentError.appCrashed(
                    "the app under test (\(bundleId)) did not launch: \(message(error))"
                )
            }
            hasLaunched = true
            typedIntoField = false
            cachedWindowFrame = nil
            switchTarget(to: bundleId)
        }
    }

    func terminate(_ bundleId: String) throws {
        try onQueue {
            let app = try application(for: bundleId)
            let (ok, error): (Bool, NSString?) = onMain {
                var error: NSString?
                let ok = IMPXCUShim.terminate(app, error: &error)
                return (ok, error)
            }
            guard ok else {
                throw AgentError.internalError(
                    "terminating the app under test (\(bundleId)) failed: \(message(error))"
                )
            }
            typedIntoField = false
            if !appId.isEmpty && bundleId == appId {
                hasLaunched = false
                switchTarget(to: "")
            }
        }
    }

    func activate(_ bundleId: String) throws {
        try onQueue {
            let app = try application(for: bundleId)
            let (ok, error): (Bool, NSString?) = onMain {
                var error: NSString?
                let ok = IMPXCUShim.activate(app, error: &error)
                return (ok, error)
            }
            guard ok else {
                throw AgentError.internalError(
                    "activating the app under test (\(bundleId)) failed: \(message(error))"
                )
            }
            hasLaunched = true
            typedIntoField = false
            cachedWindowFrame = nil
            switchTarget(to: bundleId)
        }
    }

    func deviceInfo() -> AgentDeviceInfo {
        onQueue {
            if let cachedDeviceInfo { return cachedDeviceInfo }
            let image = XCUIScreen.main.screenshot().image
            let scale = Double(image.scale)
            let width = Int((Double(image.size.width) * scale).rounded())
            let height = Int((Double(image.size.height) * scale).rounded())
            let info = AgentDeviceInfo(
                model: Self.machineModel(),
                osName: Self.osName,
                osVersion: Self.osVersionText,
                screenWidthPx: max(0, width),
                screenHeightPx: max(0, height),
                pixelRatio: max(0, scale),
                runtime: Self.runtime
            )
            cachedDeviceInfo = info
            return info
        }
    }

    // ------------------------------------------------------------------
    // DriverExtras
    // ------------------------------------------------------------------

    func prepare(appId: String, animationsDisabled: Bool) {
        HookReceiver.shared.start()
        onQueue {
            if self.appId != appId {
                self.appId = appId
                self.app = nil
                self.hasLaunched = false
                self.cachedWindowFrame = nil
                self.inspectorHandles = [:]
                self.inspectorHistory.reset()
                self.lastInspectorEditable = nil
            }
            self.animationsDisabled = animationsDisabled
        }
    }

    func targetCrashed(appId: String) -> Bool {
        onQueue {
            guard hasLaunched, !self.appId.isEmpty else {
                return false
            }
            let wanted = appId.isEmpty ? self.appId : appId
            guard wanted == self.appId, let app else {
                return false
            }
            return app.state == .notRunning
        }
    }

    func keyboardVisible() -> Bool {
        onQueue { keyboardVisibleLocked() }
    }

    /// Caller holds the driver queue.
    private func keyboardVisibleLocked() -> Bool {
        #if os(tvOS)
        // A completed type proves the keyboard session exists even when
        // `app.keyboards` cannot see tvOS's full-screen keyboard.
        if typedIntoField {
            return true
        }
        guard let app = try? capturedApplication() else {
            return false
        }
        return tvKeyboardVisible(in: app)
        #else
        // Derive iOS visibility from the live tree. The old sticky flag made
        // an auto-dismissed keyboard look visible and let hideKeyboard tap the
        // screen again after the keyboard was already gone.
        guard let app = try? capturedApplication() else {
            return false
        }
        let keyboard = app.keyboards.firstMatch
        return keyboard.exists && !keyboard.frame.isEmpty
        #endif
    }

    func longPressSelect(duration: TimeInterval) throws -> Bool {
        #if os(tvOS)
        onQueue {
            onMain { XCUIRemote.shared.press(.select, forDuration: duration) }
            return true
        }
        #else
        return false
        #endif
    }

    func pressBack() throws -> Bool {
        #if os(tvOS)
        // tvOS `back` is the menu button (KeyTable), not a navigation bar.
        return false
        #else
        return try onQueue {
            let app = try application()
            // UIKit's default identifier for the navigation-bar back button
            // (spec 12.3 `back`), then any leading bar button, then the
            // interactive-pop edge swipe.
            let bar = app.navigationBars.firstMatch
            var back = bar.buttons["BackButton"]
            if !back.exists {
                back = bar.buttons.firstMatch
            }
            if back.exists && back.isHittable {
                let (ok, error): (Bool, NSString?) = onMain {
                    var error: NSString?
                    let ok = IMPXCUShim.tap(back, error: &error)
                    return (ok, error)
                }
                guard ok else {
                    throw AgentError.notInteractable("the back button did not tap: \(message(error))")
                }
                return true
            }
            let (dragged, _): (Bool, NSString?) = onMain {
                var error: NSString?
                let ok = IMPXCUShim.drag(
                    app,
                    from: CGVector(dx: 0.005, dy: 0.5),
                    to: CGVector(dx: 0.7, dy: 0.5),
                    error: &error
                )
                return (ok, error)
            }
            return dragged
        }
        #endif
    }

    func hideKeyboard() throws -> Bool {
        try onQueue {
            try hideKeyboardLocked()
            return true
        }
    }

    /// Caller holds the driver queue. Android's analogue observes the IME
    /// window; iOS has no such public hook, so it first taps outside the
    /// field. If the app ignores that, only an explicit, non-submitting
    /// dismissal key (`Done`/`Hide keyboard`) is tapped before failing
    /// honestly; Return/Go/Search/Send are never sent blindly (I-203).
    private func hideKeyboardLocked() throws {
        if !keyboardVisibleLocked() {
            typedIntoField = false
            return
        }
        #if os(tvOS)
        // tvOS's full-screen keyboard consumes Menu; the same button is the
        // documented dismissal gesture.
        onMain { XCUIRemote.shared.press(.menu) }
        typedIntoField = false
        Thread.sleep(forTimeInterval: 0.4)
        if keyboardVisibleLocked() {
            throw AgentError.notInteractable(
                "the on-screen keyboard did not dismiss after the Menu press"
            )
        }
        #else
        let app = try capturedApplication()
        let frame = app.frame
        guard frame.width > 1, frame.height > 1 else {
            throw AgentError.notInteractable("the app has no visible extent")
        }
        // Top center: above the keyboard and clear of ordinary form fields.
        let point = CGPoint(
            x: frame.midX,
            y: frame.minY + max(24, frame.height * 0.06)
        )
        try tapScreen(point)
        typedIntoField = false
        if waitForKeyboardHidden(1.0) { return }
        // The outside tap is the documented first attempt; an app that
        // ignores it may still honor its own keyboard dismissal key. This is
        // deliberately restricted to Done/Hide keyboard so a form is never
        // submitted as a side effect of hiding the keyboard.
        let tappedKey = tapSafeKeyboardDismissKey(in: app)
        if tappedKey, waitForKeyboardHidden(1.5) { return }
        guard keyboardVisibleLocked() else { return }
        if tappedKey {
            throw AgentError.notInteractable(
                "the on-screen keyboard did not dismiss after the outside tap or the keyboard Done key"
            )
        }
        throw AgentError.notInteractable(
            "the on-screen keyboard did not dismiss after the outside tap"
        )
        #endif
    }

    #if !os(tvOS)
    private func waitForKeyboardHidden(_ timeout: TimeInterval) -> Bool {
        let deadline = Date().addingTimeInterval(timeout)
        while true {
            if !keyboardVisibleLocked() { return true }
            if Date() >= deadline { return false }
            Thread.sleep(forTimeInterval: 0.1)
        }
    }

    /// Taps at most one explicit dismissal key inside the live keyboard.
    /// Both the query predicate and the safety check use the shared allowlist
    /// (Done / Hide keyboard); a Return/Go/Search/Send key is never tapped.
    private func tapSafeKeyboardDismissKey(in app: XCUIApplication) -> Bool {
        let keyboard = app.keyboards.firstMatch
        guard keyboard.exists else { return false }
        let predicate = NSPredicate(
            format: "identifier ==[c] %@ OR label ==[c] %@ OR identifier ==[c] %@ OR label ==[c] %@",
            "Done", "Done", "Hide keyboard", "Hide keyboard"
        )
        let candidates = keyboard.descendants(matching: .any)
            .matching(predicate)
            .allElementsBoundByIndex
        for candidate in candidates {
            guard candidate.exists else { continue }
            let type = candidate.elementType
            guard type == .key || type == .button else { continue }
            guard AppleKeyboardDismiss.isSafeDismissKey(
                identifier: candidate.identifier,
                label: candidate.label
            ) else { continue }
            let frame = candidate.frame
            guard !frame.isEmpty else { continue }
            // Tap the captured frame by guarded coordinate instead of
            // querying `isHittable` / tapping the live element: an invalid
            // activation point used to abort the XCTest runner (#153).
            if (try? tapScreen(CGPoint(x: frame.midX, y: frame.midY))) != nil {
                return true
            }
        }
        return false
    }
    #endif

    func selectValue(_ e: ElementRef, _ value: String) throws -> Bool {
        try onQueue {
            let element = try xcElement(e)
            guard element.exists, element.elementType == .pickerWheel else {
                return false
            }
            let (ok, error): (Bool, NSString?) = onMain {
                var error: NSString?
                let ok = IMPXCUShim.adjustPickerWheel(element, to: value, error: &error)
                return (ok, error)
            }
            guard ok else {
                throw AgentError.notInteractable(
                    "the picker wheel did not accept '\(value)': \(message(error))"
                )
            }
            return true
        }
    }

    // Player/DRM snapshots are supplied only by the optional in-app hook
    // (D-41). XCUITest has no public API that reads another app's AVPlayer or
    // FairPlay session, so returning nil is the honest answer here; the probe
    // then reports UNVERIFIABLE instead of faking Playing.
    func mediaSnapshot() -> MediaSnapshot? {
        HookReceiver.shared.snapshot()?.media
    }

    func drmSnapshot() -> DrmSnapshot? {
        HookReceiver.shared.snapshot()?.drm
    }

    /// Public AVAudioSession activity. The runner produces no audio of its
    /// own during a probe, so `isOtherAudioPlaying` means another app (the
    /// target while foregrounded) is playing audio. Muted playback is silent
    /// and therefore leaves this `false`; the collector never uses a `false`
    /// as standalone proof of pause.
    func audioSessionSnapshot() -> AudioSessionSnapshot? {
        let session = AVAudioSession.sharedInstance()
        return AudioSessionSnapshot(
            otherAudioPlaying: session.isOtherAudioPlaying,
            secondaryAudioShouldBeSilencedHint: session.secondaryAudioShouldBeSilencedHint
        )
    }

    /// Reads player controls/time labels from the target's accessibility
    /// tree in one bulk snapshot (same IPC path as the inspector). Only
    /// labels/identifiers/values are collected; parsing lives in
    /// `NowPlayingUIHeuristics` so it is unit-tested on SwiftPM.
    func nowPlayingUISnapshot() -> NowPlayingUISnapshot? {
        do {
            return try onQueue {
                let app = try application()
                var error: NSString?
                guard let root = IMPXCUShim.snapshot(app, error: &error) else { return nil }
                var controls: [(label: String, identifier: String)] = []
                var texts: [String] = []
                var sliders: [String] = []
                var visited = 0
                func walk(_ node: XCUIElementSnapshot, depth: Int) {
                    if visited >= 12_000 || depth > 80 { return }
                    visited += 1
                    let label = node.label
                    let identifier = node.identifier
                    let type = node.elementType
                    let lowerIdentifier = identifier.lowercased()
                    if type == .button
                        || lowerIdentifier.contains("play")
                        || lowerIdentifier.contains("pause")
                    {
                        controls.append((label: label, identifier: identifier))
                    }
                    if type == .slider, let value = node.value as? String {
                        sliders.append(value)
                    }
                    if label.contains(":") {
                        texts.append(label)
                    }
                    for child in node.children {
                        walk(child, depth: depth + 1)
                    }
                }
                walk(root, depth: 0)
                return NowPlayingUIHeuristics.snapshot(
                    controls: Array(controls.prefix(200)),
                    texts: Array(texts.prefix(200)),
                    sliders: Array(sliders.prefix(50))
                )
            }
        } catch {
            return nil
        }
    }

    func showingDecoded(_ e: ElementRef) -> Bool? {
        HookReceiver.shared.snapshot()?.showing?.decoded
    }

    func showingSource(_ e: ElementRef) -> String? {
        HookReceiver.shared.snapshot()?.showing?.source
    }

    /// Fraction of sampled pixels inside `rect` whose luminance differs from
    /// the region mean by more than a small threshold. This is the same
    /// system-class signal the Android driver uses; it is not an authoritative
    /// decoder counter. A uniformly painted frame therefore reports low
    /// coverage, and the probe stays honest rather than guessing.
    func regionCoverage(png: Data, rect: CGRect) -> Double? {
        regionLuminance(png: png, rect: rect)?.coverage
    }

    /// Luminance analysis of `rect` in `png`: coverage, the share of opaque
    /// pixels at or below the near-black threshold (used only as HEURISTIC
    /// protected-surface corroboration) and mean luminance.
    func regionLuminance(png: Data, rect: CGRect) -> RegionLuminance? {
        onQueue {
            guard !png.isEmpty, rect.width > 1, rect.height > 1 else { return nil }
            guard let source = CGImageSourceCreateWithData(png as CFData, nil),
                  let image = CGImageSourceCreateImageAtIndex(source, 0, nil)
            else { return nil }
            let width = image.width
            let height = image.height
            guard width > 0, height > 0 else { return nil }
            let screen = XCUIScreen.main.screenshot().image
            let pointWidth = max(1, screen.size.width)
            let scaleX = CGFloat(width) / pointWidth
            let pointHeight = max(1, screen.size.height)
            let scaleY = CGFloat(height) / pointHeight
            let left = max(0, min(width - 1, Int(rect.minX * scaleX)))
            let right = max(left + 1, min(width, Int(rect.maxX * scaleX)))
            // CoreGraphics bitmap rows start at the image's top row, while the
            // screenshot coordinate origin is top-left too; no y flip here.
            let top = max(0, min(height - 1, Int(rect.minY * scaleY)))
            let bottom = max(top + 1, min(height, Int(rect.maxY * scaleY)))

            let bytesPerRow = width * 4
            var pixels = [UInt8](repeating: 0, count: bytesPerRow * height)
            let space = CGColorSpaceCreateDeviceRGB()
            let info = CGBitmapInfo.byteOrder32Big.rawValue
                | CGImageAlphaInfo.premultipliedLast.rawValue
            guard let context = CGContext(
                data: &pixels,
                width: width,
                height: height,
                bitsPerComponent: 8,
                bytesPerRow: bytesPerRow,
                space: space,
                bitmapInfo: info
            ) else { return nil }
            context.draw(image, in: CGRect(x: 0, y: 0, width: width, height: height))

            let step = max(1, min(right - left, bottom - top) / 200)
            var luminance: [Double] = []
            var y = top
            while y < bottom {
                var x = left
                while x < right {
                    let offset = y * bytesPerRow + x * 4
                    let alpha = Double(pixels[offset + 3]) / 255.0
                    if alpha >= 0.03 {
                        let red = Double(pixels[offset])
                        let green = Double(pixels[offset + 1])
                        let blue = Double(pixels[offset + 2])
                        luminance.append(0.2126 * red + 0.7152 * green + 0.0722 * blue)
                    }
                    x += step
                }
                y += step
            }
            guard !luminance.isEmpty else {
                return RegionLuminance(coverage: 0, blackFraction: 0, meanLuminance: 0)
            }
            let mean = luminance.reduce(0, +) / Double(luminance.count)
            let painted = luminance.filter { abs($0 - mean) > 6.0 }.count
            let black = luminance.filter { $0 <= 16.0 }.count
            return RegionLuminance(
                coverage: Double(painted) * 100.0 / Double(luminance.count),
                blackFraction: Double(black) / Double(luminance.count),
                meanLuminance: mean
            )
        }
    }

    // ------------------------------------------------------------------
    // InspectorDriver (TASK-INSPECTOR)
    // ------------------------------------------------------------------

    private static let inspectorTraversalBudget = 20_000
    private static let inspectorNameLimit = 200
    private static let inspectorTextLimit = 1_000
    /// Bounded D-pad walk for inspector `type` on tvOS (no touch input).
    private static let inspectorFocusSteps = 12
    private static let inspectorFocusSettle: TimeInterval = 0.15
    /// Bounds for the tvOS "Previously-Used Emails" chooser (issue #66
    /// follow-up): 3 s for the session UI to animate in after Select, 0.8 s
    /// between D-pad presses (the tvOS focus engine drops faster presses),
    /// 12 s for the focus walk, and 5 s for the chooser to close after
    /// "Enter New..." is selected. The walk deadline keeps the preparation
    /// inside the master's 20 s input timeout.
    private static let tvSessionUISettle: TimeInterval = 3
    private static let tvKeyboardWait: TimeInterval = 5
    private static let tvChooserStepSettle: TimeInterval = 0.8
    private static let tvChooserWalkBudget: TimeInterval = 12
    /// A Select just sent to open a text-entry session may still be animating
    /// its chooser in; inside this window the driver waits instead of pressing
    /// Select twice and landing on a stored address.
    private static let tvRecentSelectWindow: TimeInterval = 1.5

    func capture(_ options: InspectorCaptureOptions) throws -> InspectorCapture {
        try onQueue {
            let target = try captureTarget(options.appIds)
            let app = target.app
            if !appId.isEmpty, app.state != .runningForeground {
                // The inspector attaches to an app, like the Android driver's
                // app window: bring it up when the transport only started the
                // test runner (and not the app under test). The device-first
                // OS target is never launched.
                _ = onMain {
                    var error: NSString?
                    return IMPXCUShim.activate(app, error: &error)
                }
            }
            if target.bundleId != captureBundleId {
                // A device-first capture followed the foreground app; cached
                // metrics and node ids belong to the previous target (I-230).
                captureBundleId = target.bundleId
                cachedWindowFrame = nil
                typedIntoField = false
                inspectorHandles = [:]
                inspectorHistory.reset()
                lastInspectorEditable = nil
            }
            // One bulk snapshot fetches the whole accessibility tree over a
            // single XCUITest IPC. Querying every attribute of every live
            // element (the obvious implementation) issues dozens of IPC calls
            // per node and does not finish a real-device tree inside the
            // master's 20 s snapshot timeout.
            var snapshotError: NSString?
            guard let root = IMPXCUShim.snapshot(app, error: &snapshotError) else {
                let target = captureBundleId.isEmpty
                    ? "the OS surface (\(Self.systemBundleId))"
                    : "app \(captureBundleId)"
                let detail = snapshotError.map { $0 as String }
                    ?? "the snapshot returned no element"
                throw AgentError.internalError(
                    "cannot snapshot \(target): \(detail)"
                )
            }
            let appFrame = root.frame
            let viewport = CGRect(origin: .zero, size: appFrame.size)

            var nodes: [InspectorNodeData] = []
            var handles: [UInt64: InspectorHandle] = [:]
            var truncated = false

            func walk(
                _ snapshot: XCUIElementSnapshot,
                parentId: UInt64,
                depth: Int,
                systemUi: Bool,
                ancestor: InspectorIdentity?
            ) {
                if nodes.count >= Self.inspectorTraversalBudget {
                    truncated = true
                    return
                }
                if depth > options.maxDepth { return }

                let type = snapshot.elementType
                let isSystemUi = systemUi || type == .statusBar
                if isSystemUi && !options.includeSystemUi { return }

                let id = UInt64(nodes.count + 1)
                let frame = snapshot.frame
                let role = Self.inspectorRole(type)
                let identifier = snapshot.identifier
                let label = snapshot.label
                let title = snapshot.title
                // Keep the nearest identified ancestor for unlabeled nodes
                // such as the STC TV login text box under a test-id wrapper.
                let ownIdentity = InspectorIdentity(
                    identifier: identifier,
                    label: label,
                    title: title,
                    type: type,
                    frame: frame
                )
                let childAncestor = (!identifier.isEmpty || !label.isEmpty || !title.isEmpty)
                    ? ownIdentity
                    : ancestor
                let placeholder = snapshot.placeholderValue ?? ""
                let rawValue = (snapshot.value as? String) ?? ""
                let secure = type == .secureTextField
                let value = secure ? "" : rawValue
                let input = Self.inspectorInputType(type)
                let name = label.isEmpty
                    ? (title.isEmpty ? identifier : title)
                    : label
                let text = input ? "" : label
                let nameCapped = Self.capText(name, Self.inspectorNameLimit)
                let textCapped = Self.capText(text, Self.inspectorTextLimit)
                let valueCapped = Self.capText(value, Self.inspectorTextLimit)
                let scrollable = Self.inspectorScrollable(type)

                nodes.append(
                    InspectorNodeData(
                        id: id,
                        parentId: parentId,
                        role: role,
                        name: nameCapped.text,
                        text: textCapped.text,
                        testId: identifier,
                        rawId: identifier,
                        bounds: InspectorRectData(
                            x: Double(frame.minX),
                            y: Double(frame.minY),
                            w: Double(frame.width),
                            h: Double(frame.height)
                        ),
                        focused: snapshot.hasFocus,
                        enabled: snapshot.isEnabled,
                        selected: snapshot.isSelected,
                        checked: Self.inspectorChecked(
                            type: type,
                            value: rawValue,
                            selected: snapshot.isSelected
                        ),
                        readonly: input && !snapshot.isEnabled,
                        hidden: false,
                        secure: secure,
                        systemUi: isSystemUi,
                        scrollable: scrollable,
                        scrollAxis: scrollable
                            ? (frame.height >= frame.width ? "vertical" : "horizontal")
                            : "",
                        raw: options.includeRaw
                            ? Self.inspectorRaw(
                                type: type,
                                identifier: identifier,
                                label: label,
                                value: rawValue,
                                placeholder: placeholder,
                                frame: frame
                            )
                            : "",
                        value: valueCapped.text,
                        label: label,
                        placeholder: placeholder,
                        title: title,
                        visibleFraction: Self.visibleFraction(frame, viewport),
                        depth: UInt32(clamping: depth),
                        textTruncated: nameCapped.truncated
                            || textCapped.truncated
                            || valueCapped.truncated
                    )
                )
                handles[id] = InspectorHandle(
                    identifier: identifier,
                    label: label,
                    title: title,
                    type: type,
                    frame: frame,
                    ancestor: ancestor
                )

                for child in snapshot.children {
                    walk(
                        child,
                        parentId: id,
                        depth: depth + 1,
                        systemUi: isSystemUi,
                        ancestor: childAncestor
                    )
                }
            }

            walk(root, parentId: 0, depth: 0, systemUi: false, ancestor: nil)

            let pruned = Self.pruneInspectorNodes(
                nodes,
                options: options,
                viewport: viewport
            )
            let keptIds = Set(pruned.nodes.map(\.id))
            inspectorHandles = handles.filter { keptIds.contains($0.key) }
            inspectorHistory.store(revision: options.revision, handles: inspectorHandles)

            var degraded: [String] = []
            if pruned.nodes.isEmpty {
                degraded.append("UNAVAILABLE: the app tree has no visible accessibility nodes")
            }
            if truncated {
                degraded.append(
                    "PARTIAL: the accessibility tree hit the traversal budget; some nodes may be missing"
                )
            }
            if pruned.capped {
                degraded.append("PARTIAL: max_nodes truncated the snapshot")
            }

            let png = options.includeScreenshot ? try screenshotPNGOnQueue() : nil
            return InspectorCapture(
                nodes: pruned.nodes,
                focusedId: pruned.focusedId,
                truncated: truncated || pruned.capped,
                degraded: degraded,
                screenshotPng: png
            )
        }
    }

    func screenshot(scalePercent: Int) throws -> Data? {
        onQueue {
            let image = XCUIScreen.main.screenshot().image
            let percent = min(100, max(1, scalePercent))
            if percent == 100 {
                return image.pngData()
            }
            let size = CGSize(
                width: max(1, image.size.width * CGFloat(percent) / 100),
                height: max(1, image.size.height * CGFloat(percent) / 100)
            )
            let format = UIGraphicsImageRendererFormat()
            format.scale = image.scale
            let renderer = UIGraphicsImageRenderer(size: size, format: format)
            return renderer.image { _ in
                image.draw(in: CGRect(origin: .zero, size: size))
            }.pngData()
        }
    }

    func inspectorInput(_ action: InspectorInputAction) throws {
        try onQueue {
            switch action {
            case .tap(let nodeId, let x, let y):
                try inspectorTap(nodeId: nodeId, x: x, y: y)
            case .scroll(let direction, let count, let nodeId, _, _):
                try inspectorScroll(direction: direction, count: count, nodeId: nodeId)
            case .key(let key):
                try inspectorKey(key)
            case .type(let nodeId, let text):
                try inspectorType(nodeId: nodeId, text: text)
            case .swipe(let x1, let y1, let x2, let y2, _):
                try inspectorSwipe(x1: x1, y1: y1, x2: x2, y2: y2)
            case .keyboard:
                try hideKeyboardLocked()
            }
        }
    }

    // MARK: inspector actions (queue-held)

    /// Resolve a captured node id back to a live element. Capture keeps only
    /// attributes (the bulk snapshot yields no element handles), so this is one
    /// query, run only for an input action or a `NODE_REF`.
    private func inspectorHandle(_ nodeId: UInt64) -> InspectorHandle? {
        inspectorHandles[nodeId] ?? inspectorHistory.latestHandle(for: nodeId)
    }

    private func inspectorElement(_ nodeId: UInt64) -> XCUIElement? {
        guard let handle = inspectorHandle(nodeId) else { return nil }
        return inspectorElement(handle)
    }

    private func inspectorElement(_ handle: InspectorHandle) -> XCUIElement? {
        guard let app = try? capturedApplication() else {
            return nil
        }
        if let direct = inspectorElement(
            identifier: handle.identifier,
            label: handle.label,
            title: handle.title,
            type: handle.type,
            frame: handle.frame,
            in: app
        ) {
            return direct
        }
        // Unlabeled editable fields have no identifier/label/title of their
        // own. Resolve them through the nearest identified ancestor first (the
        // STC TV login wrapper), then by exact captured frame; this is
        // additive and never guesses a different node type.
        guard Self.editableTypes.contains(handle.type) else { return nil }
        if let ancestor = handle.ancestor,
           let parent = inspectorElement(
               identifier: ancestor.identifier,
               label: ancestor.label,
               title: ancestor.title,
               type: ancestor.type,
               frame: ancestor.frame,
               in: app
           ) {
            let children = parent.descendants(matching: handle.type).allElementsBoundByIndex
            if let match = inspectorFrameMatch(children, handle.frame) {
                return match
            }
            if children.count == 1 {
                // The keyboard can move the field without changing which
                // editable sits under its wrapper.
                return children.first
            }
        }
        let candidates = app.descendants(matching: handle.type).allElementsBoundByIndex
        return inspectorFrameMatch(candidates, handle.frame)
    }

    private func inspectorElement(
        identifier: String,
        label: String,
        title: String,
        type: XCUIElement.ElementType,
        frame: CGRect,
        in app: XCUIApplication
    ) -> XCUIElement? {
        let query: XCUIElementQuery
        if !identifier.isEmpty {
            query = app.descendants(matching: .any).matching(identifier: identifier)
        } else if !label.isEmpty {
            query = app.descendants(matching: .any)
                .matching(NSPredicate(format: "label == %@", label))
        } else if !title.isEmpty {
            query = app.descendants(matching: .any)
                .matching(NSPredicate(format: "title == %@", title))
        } else {
            return nil
        }
        let candidates = query.allElementsBoundByIndex
        let sameType = candidates.filter { $0.elementType == type }
        if let match = inspectorFrameMatch(sameType, frame) {
            return match
        }
        return sameType.first ?? candidates.first
    }

    private func inspectorFrameMatch(
        _ candidates: [XCUIElement],
        _ frame: CGRect
    ) -> XCUIElement? {
        guard !frame.isEmpty, !candidates.isEmpty else { return nil }
        let tolerance: CGFloat = 2
        var best: (element: XCUIElement, distance: CGFloat)?
        for candidate in candidates {
            guard candidate.exists else { continue }
            let candidateFrame = candidate.frame
            guard !candidateFrame.isEmpty else { continue }
            let dx = abs(candidateFrame.minX - frame.minX)
            let dy = abs(candidateFrame.minY - frame.minY)
            let dw = abs(candidateFrame.width - frame.width)
            let dh = abs(candidateFrame.height - frame.height)
            guard dx <= tolerance, dy <= tolerance, dw <= tolerance, dh <= tolerance else {
                continue
            }
            let distance = dx + dy + dw + dh
            if let current = best {
                if distance < current.distance {
                    best = (candidate, distance)
                }
            } else {
                best = (candidate, distance)
            }
        }
        return best?.element
    }

    #if !os(tvOS)
    private func inspectorFramesMatch(_ lhs: CGRect, _ rhs: CGRect) -> Bool {
        guard !lhs.isEmpty, !rhs.isEmpty else { return false }
        let tolerance: CGFloat = 2
        return abs(lhs.minX - rhs.minX) <= tolerance
            && abs(lhs.minY - rhs.minY) <= tolerance
            && abs(lhs.width - rhs.width) <= tolerance
            && abs(lhs.height - rhs.height) <= tolerance
    }
    #endif

    private func inspectorTap(nodeId: UInt64, x: Double, y: Double) throws {
        #if os(tvOS)
        throw AgentError.unsupportedAction(
            "the inspector cannot tap on tvos (no touch input); use the key action"
        )
        #else
        if nodeId != 0 {
            guard let handle = inspectorHandle(nodeId) else {
                throw AgentError.elementNotFound("the inspector node no longer exists")
            }
            let frame = handle.frame
            guard !frame.isEmpty, frame.midX.isFinite, frame.midY.isFinite else {
                throw AgentError.notInteractable(
                    "the inspector node has no tappable captured frame"
                )
            }
            // Always tap the captured frame by coordinate. Live element taps
            // and `isHittable` queries on a stale or keyboard-shifted node
            // wedged the input path and could abort the test runner (#150,
            // #153). Coordinates outside the app are rejected by tapScreen.
            try tapScreen(CGPoint(x: frame.midX, y: frame.midY))
            if Self.editableTypes.contains(handle.type) {
                lastInspectorEditable = handle
            }
            return
        }
        try tapScreen(CGPoint(x: x, y: y))
        #endif
    }

    private func inspectorScroll(direction: Direction, count: Int, nodeId: UInt64) throws {
        let steps = max(1, count)
        #if os(tvOS)
        let button: RemoteButton
        switch direction {
        case .up: button = .up
        case .down: button = .down
        case .left: button = .left
        case .right: button = .right
        }
        for _ in 0..<steps {
            try pressRemote(button)
        }
        #else
        let scrollableTypes: Set<XCUIElement.ElementType> = [
            .scrollView, .table, .collectionView, .webView,
        ]
        let target: XCUIElement
        if let handle = inspectorHandle(nodeId),
           scrollableTypes.contains(handle.type),
           let element = inspectorElement(nodeId),
           element.exists
        {
            target = element
        } else {
            target = try container(nil)
        }
        // `scroll` names the content direction (DSL 5); the finger moves the
        // other way (mirrors the Android driver).
        let finger: Direction
        switch direction {
        case .up: finger = .down
        case .down: finger = .up
        case .left: finger = .right
        case .right: finger = .left
        }
        for _ in 0..<steps {
            try drag(target, finger: finger)
        }
        #endif
    }

    private func inspectorKey(_ key: RemoteKey) throws {
        let platform: PlatformKind
        #if os(tvOS)
        platform = .tvos
        #else
        platform = .ios
        #endif
        switch KeyTable.resolve(key, platform: platform) {
        case .remote(let button):
            try pressRemote(button)
        case .home:
            pressHomeLocked()
            typedIntoField = false
        case .unsupported(let message):
            throw AgentError.unsupportedAction(message)
        }
    }

    private func inspectorType(nodeId: UInt64, text: String) throws {
        let app = try capturedApplication()
        let element: XCUIElement
        #if os(tvOS)
        var sessionOpened = false
        #else
        var appKeyboardTarget = false
        #endif
        if nodeId != 0 {
            guard let handle = inspectorHandle(nodeId) else {
                throw AgentError.elementNotFound("the inspector node no longer exists")
            }
            // Reject a non-editable wrapper from its captured type before
            // any live XCUITest query; asking a generic wrapper for focus
            // used to run into the master's 20 s input timeout.
            guard Self.editableTypes.contains(handle.type) else {
                throw AgentError.notInteractable(
                    "the inspector node is not editable (element type \(handle.type.rawValue))"
                )
            }
            #if os(tvOS)
            guard let found = inspectorElement(handle), found.exists else {
                throw AgentError.elementNotFound("the inspector node no longer exists")
            }
            element = found
            try ensureEditable(element)
            // tvOS has no touch input: mirror the run path (spec 12.3, I-198).
            // Focus the field with the D-pad only when no session or history
            // chooser is on screen; the shared preparation below presses
            // Select and handles the chooser.
            if !typedIntoField,
               !tvKeyboardVisible(in: app),
               tvFocusedCell(in: app) == nil,
               !tvHistoryChooserVisible(in: app) {
                if (try? element.snapshot())?.hasFocus != true {
                    try inspectorFocus(element, handle.frame)
                }
            }
            #else
            // Stay off live element queries for the editable field itself.
            // Resolving the unlabeled STC TV login field through its wrapper
            // and tapping/typing through that proxy wedged the XCTest main
            // thread past the input budget (INS-R16). If the field already
            // owns keyboard focus, use it directly; otherwise tap its
            // captured frame by coordinate and resolve the same
            // keyboard-focused editable the no-ref path uses. Some iOS
            // fields never expose `hasKeyboardFocus`; fall back to the
            // captured field's live identity (#150).
            guard !handle.frame.isEmpty else {
                throw AgentError.elementNotFound("the inspector node no longer exists")
            }
            let focusedBefore = keyboardFocusedEditable(in: app)
            if let focused = focusedBefore,
               inspectorFramesMatch(focused.frame, handle.frame) {
                element = focused
            } else {
                try tapScreen(CGPoint(x: handle.frame.midX, y: handle.frame.midY))
                lastInspectorEditable = handle
                if let focused = waitForKeyboardFocusedEditable(in: app, timeout: 2.0) {
                    if let previous = focusedBefore,
                       inspectorFramesMatch(focused.frame, previous.frame),
                       !inspectorFramesMatch(focused.frame, handle.frame) {
                        throw AgentError.notInteractable(
                            "the inspector field did not take keyboard focus"
                        )
                    }
                    element = focused
                } else if let live = inspectorElement(handle), live.exists {
                    try ensureEditable(live)
                    element = live
                } else {
                    throw AgentError.notInteractable(
                        "the inspector field did not take keyboard focus"
                    )
                }
            }
            lastInspectorEditable = handle
            #endif
        } else {
            #if os(tvOS)
            // The tvOS focus engine reports the full-screen Keyboard overlay
            // as the `hasFocus` element while the text field that receives the
            // characters is only "Keyboard Focused". Handing the Keyboard to
            // typeText raises a fatal XCTest failure ("Neither element nor any
            // descendant has keyboard focus") and continueAfterFailure=false
            // then ends testServe (issue #66). Resolve the keyboard-focused
            // editable; a field with system history reports keyboard focus
            // before a keyboard is up, so press Select only through
            // prepareTvTextEntry below. When the history chooser already hides
            // the form, choose "Enter New..." and resolve the field it opens.
            if let focused = keyboardFocusedEditable(in: app) {
                element = focused
            } else if tvHistoryChooserVisible(in: app) {
                element = try tvOpenNewEntryAndResolve(in: app)
                sessionOpened = true
            } else {
                let dpad = app.descendants(matching: .any)
                    .matching(NSPredicate(format: "hasFocus == true"))
                    .firstMatch
                guard dpad.exists, Self.editableTypes.contains(dpad.elementType) else {
                    throw AgentError.notInteractable(
                        "no editable element has keyboard focus; select a text field first"
                    )
                }
                element = dpad
            }
            #else
            // iOS exposes keyboard focus as `hasKeyboardFocus`, but not all
            // fields report it after the keyboard opens. Fall back to the
            // field last focused through the inspector once it is proven to
            // still exist, so a tap followed by a no-ref type/clear works
            // (#150).
            if let focused = keyboardFocusedEditable(in: app) {
                element = focused
            } else if let handle = lastInspectorEditable,
                      let live = inspectorElement(handle),
                      live.exists {
                try ensureEditable(live)
                element = live
            } else if keyboardVisibleLocked() {
                // Numeric PIN/OTP screens can own a live keyboard without
                // exposing an editable accessibility element. `typeText` on
                // the application proxy targets the focused input (#150).
                element = app
                appKeyboardTarget = true
            } else {
                throw AgentError.notInteractable(
                    "no editable element has keyboard focus; focus a text field first"
                )
            }
            #endif
        }
        #if os(tvOS)
        let target = sessionOpened ? element : try prepareTvTextEntry(element)
        #else
        let target = element
        #endif
        if text.isEmpty {
            // Empty type text is the cross-platform `clear` action (#153).
            #if os(tvOS)
            try clearTVText(of: target, fallback: "")
            #else
            if appKeyboardTarget {
                throw AgentError.notInteractable(
                    "clearing the focused input is unavailable: no editable accessibility element is exposed"
                )
            }
            try clearText(of: target, fallback: "")
            #endif
            typedIntoField = true
            return
        }
        try onMain {
            var error: NSString?
            guard IMPXCUShim.type(text, into: target, error: &error) else {
                throw AgentError.notInteractable(
                    "inspector typing failed: \(message(error))"
                )
            }
        }
        typedIntoField = true
    }

    /// The editable element that currently owns keyboard focus. On tvOS the
    /// focus engine puts `hasFocus` on the full-screen Keyboard overlay, and
    /// on iOS `hasFocus` stayed false for focused fields; the text fields
    /// carry the keyboard-focus trait instead. `hasKeyboardFocus` is the KVC
    /// key XCTest exposes for it (the same probe WebDriverAgent uses).
    private func keyboardFocusedEditable(in app: XCUIApplication) -> XCUIElement? {
        let predicate = NSPredicate(format: "hasKeyboardFocus == true")
        for type in Self.editableTypeOrder {
            let candidate = app.descendants(matching: type)
                .matching(predicate)
                .firstMatch
            if candidate.exists {
                return candidate
            }
        }
        return nil
    }

    #if !os(tvOS)
    private func waitForKeyboardFocusedEditable(
        in app: XCUIApplication,
        timeout: TimeInterval
    ) -> XCUIElement? {
        let deadline = Date().addingTimeInterval(timeout)
        repeat {
            if let focused = keyboardFocusedEditable(in: app) {
                return focused
            }
            if Date() >= deadline { return nil }
            Thread.sleep(forTimeInterval: 0.15)
        } while true
    }
    #endif

    #if os(tvOS)

    /// True when the full-screen tvOS keyboard is in the app's accessibility
    /// tree. The element type is language-agnostic; the layout identifier is
    /// the same probe the #66 evidence shows (`UIKeyboardLayoutStar Preview`).
    /// The English label is only a last resort.
    private func tvKeyboardVisible(in app: XCUIApplication) -> Bool {
        let keyboard = app.keyboards.firstMatch
        if keyboard.exists, !keyboard.frame.isEmpty {
            return true
        }
        let layout = app.descendants(matching: .any).matching(
            NSPredicate(
                format: "identifier == %@",
                "UIKeyboardLayoutStar Preview"
            )
        ).firstMatch
        if layout.exists, !layout.frame.isEmpty {
            return true
        }
        let overlay = app.descendants(matching: .any).matching(
            NSPredicate(format: "label ==[c] 'Keyboard'")
        ).firstMatch
        return overlay.exists && !overlay.frame.isEmpty
    }

    /// The cell that owns D-pad focus, if any. The history chooser and an app
    /// list both focus a cell; the text-entry state machine's keyboard and
    /// field flags tell them apart.
    /// The predicate is the numeric form proven in the reporter's tvOS dump
    /// (`hasFocus == 1`); the boolean form matched no cell on tvOS 26.6.1 and
    /// caused the chooser to be missed. There is deliberately no snapshot
    /// fallback: walking every cell snapshot while the chooser covers the app
    /// was unbounded and wedged the input queue past the master's 20 s budget.
    private func tvFocusedCell(in app: XCUIApplication) -> XCUIElement? {
        let focused = app.descendants(matching: .any)
            .matching(NSPredicate(format: "hasFocus == 1"))
            .firstMatch
        guard focused.exists, focused.elementType == .cell,
              !focused.frame.isEmpty else {
            return nil
        }
        return focused
    }

    /// True when the history chooser is up after the driver pressed Select on
    /// a text field. tvOS keeps the field's `hasKeyboardFocus` trait and can
    /// leave its last snapshot reporting D-pad focus while the chooser covers
    /// it (verified on tvOS 26.6.1), so neither keyboard focus nor the old
    /// field handle can reject the chooser here. A cell owning D-pad focus is
    /// the structural signature; the English labels remain only a fast path.
    private func tvHistoryChooserAfterSelectLikely(in app: XCUIApplication) -> Bool {
        if tvHistoryChooserVisible(in: app) {
            return true
        }
        // Select on a text field opens only the keyboard or this chooser. In a
        // typing session the keyboard owns focus; a focused cell is the
        // chooser even if a keyboard container is still animating out.
        return tvFocusedCell(in: app) != nil
    }

    /// English-label fast path for the system "Previously-Used Emails"
    /// chooser. The structural check is a focused cell with no keyboard
    /// (`tvHistoryChooserAfterSelectLikely`); this label probe only shortens
    /// the common English case, so localized systems still work.
    private func tvHistoryChooserVisible(in app: XCUIApplication) -> Bool {
        let enterNew = app.staticTexts.matching(
            NSPredicate(format: "label BEGINSWITH[c] 'Enter New'")
        ).firstMatch
        guard enterNew.exists else { return false }
        let title = app.staticTexts.matching(
            NSPredicate(
                format: "label CONTAINS[c] 'Previously-Used Emails' "
                    + "OR label CONTAINS[c] 'Previously Used Emails'"
            )
        ).firstMatch
        return title.exists
    }

    /// Selects the chooser's "Enter New..." cell, never a stored address.
    /// The chooser opens with the first stored email focused and its last cell
    /// is the new-entry option in every locale. English labels are a fast
    /// path; otherwise the driver walks Down until the focused cell is the
    /// last cell, so no localized string is required. The bound is generous
    /// for a history list and keeps the input inside the master's 20 s budget.
    private func tvChooseEnterNew(in app: XCUIApplication) throws {
        let enterNew = NSPredicate(format: "label BEGINSWITH[c] 'Enter New'")
        // The chooser animates in with its first cell focused. Read the cell
        // list once and count the Downs instead of querying focus after every
        // press: tvOS needs about a second between D-pad presses to move the
        // focus ring, and per-step XCUITest queries pushed the walk past the
        // master's budget. The frame check still stops on the last cell, so no
        // stored address is selected and RTL needs no special case.
        var focused: XCUIElement?
        for _ in 0..<6 {
            focused = tvFocusedCell(in: app)
            if focused != nil { break }
            Thread.sleep(forTimeInterval: 0.2)
        }
        guard let start = focused else {
            throw AgentError.notInteractable(
                "the tvOS Previously-Used Emails chooser did not focus a cell"
            )
        }
        if start.label.lowercased().hasPrefix("enter new")
            || start.staticTexts.matching(enterNew).firstMatch.exists {
            try pressRemote(.select)
            return
        }
        let cells = tvChooserCells(in: app, focused: start)
        guard !cells.isEmpty, let last = cells.last else {
            throw AgentError.notInteractable(
                "the tvOS Previously-Used Emails chooser did not expose its cells"
            )
        }
        guard let index = cells.firstIndex(where: { tvSameCell($0, start) }) else {
            throw AgentError.notInteractable(
                "the tvOS Previously-Used Emails chooser did not resolve its "
                    + "focused cell"
            )
        }
        let deadline = Date().addingTimeInterval(Self.tvChooserWalkBudget)
        for _ in 0..<(cells.count - 1 - index) {
            guard Date() < deadline else { break }
            try pressRemote(.down)
            Thread.sleep(forTimeInterval: Self.tvChooserStepSettle)
        }
        // Only select after the last cell demonstrably owns focus; a stuck or
        // dropped press must fail cleanly instead of picking an address.
        var reached = false
        for _ in 0..<4 {
            if let final = tvFocusedCell(in: app), tvSameCell(final, last) {
                reached = true
                break
            }
            Thread.sleep(forTimeInterval: 0.25)
        }
        guard reached else {
            throw AgentError.notInteractable(
                "the tvOS Previously-Used Emails chooser did not reach its "
                    + "'Enter New' cell"
            )
        }
        try pressRemote(.select)
    }

    /// The chooser's cells, scoped to a table/collection view that actually
    /// contains the focused cell. The contains check rejects the app's
    /// full-screen image slider, and there is no global-cell fallback: a wrong
    /// list must fail cleanly rather than let the walk select a stored
    /// address by mistake.
    private func tvChooserCells(
        in app: XCUIApplication,
        focused: XCUIElement
    ) -> [XCUIElement] {
        let frame = focused.frame
        let containers = app.tables.allElementsBoundByIndex
            + app.collectionViews.allElementsBoundByIndex
        for list in containers
        where !list.frame.isEmpty && list.frame.contains(frame) {
            let cells = list.cells.allElementsBoundByIndex.filter {
                !$0.frame.isEmpty
            }
            if cells.contains(where: { tvSameCell($0, focused) }) {
                return cells
            }
        }
        return []
    }

    /// Whether two cells occupy the same spot. The frame comparison lets the
    /// chooser walk recognise its last cell without a localized label.
    private func tvSameCell(_ a: XCUIElement, _ b: XCUIElement) -> Bool {
        let first = a.frame
        let second = b.frame
        return abs(first.midX - second.midX) < 4
            && abs(first.midY - second.midY) < 4
    }

    /// State after Select: tvOS animates either the keyboard or the history
    /// chooser in, and a chooser that appears late must never be typed into.
    private enum TvTextEntryUI {
        case keyboard
        case chooser
        case none
    }

    /// Polls for the keyboard or the chooser after Select. The chooser is
    /// checked first: its cell owns focus, while a typing session's focus is
    /// the keyboard, and a keyboard container can linger during the chooser
    /// animation.
    private func tvWaitForTextEntryUI(in app: XCUIApplication) -> TvTextEntryUI {
        let deadline = Date().addingTimeInterval(Self.tvSessionUISettle)
        repeat {
            if tvHistoryChooserAfterSelectLikely(in: app) {
                return .chooser
            }
            if tvKeyboardVisible(in: app) {
                return .keyboard
            }
            Thread.sleep(forTimeInterval: 0.1)
        } while Date() < deadline
        return .none
    }

    /// Waits for the chooser to close after "Enter New..." is selected. The
    /// keyboard itself can stay invisible to `XCUIApplication.keyboards`, so
    /// the chooser leaving the screen is the signal that typing is safe.
    private func tvWaitForChooserDismissed(in app: XCUIApplication) -> Bool {
        let deadline = Date().addingTimeInterval(Self.tvKeyboardWait)
        repeat {
            if !tvHistoryChooserAfterSelectLikely(in: app) {
                return true
            }
            Thread.sleep(forTimeInterval: 0.1)
        } while Date() < deadline
        return false
    }

    /// Opens the "Enter New..." cell of the history chooser and returns the
    /// editable to type into. The field that was resolved before the chooser
    /// can be replaced while the form is rebuilt, so re-resolve the
    /// keyboard-focused editable after the chooser closes.
    private func tvOpenNewEntryKeyboard(
        in app: XCUIApplication,
        fallback: XCUIElement
    ) throws -> XCUIElement {
        try tvChooseEnterNew(in: app)
        guard tvWaitForChooserDismissed(in: app) else {
            throw AgentError.notInteractable(
                "the tvOS Previously-Used Emails chooser did not open a keyboard"
            )
        }
        return keyboardFocusedEditable(in: app) ?? fallback
    }

    /// Opens "Enter New..." when the chooser hides the form and resolves the
    /// field it reveals. The no-ref inspector path has no captured node yet,
    /// so the keyboard-focused editable is the only handle after the chooser.
    private func tvOpenNewEntryAndResolve(in app: XCUIApplication) throws -> XCUIElement {
        try tvChooseEnterNew(in: app)
        guard tvWaitForChooserDismissed(in: app) else {
            throw AgentError.notInteractable(
                "the tvOS Previously-Used Emails chooser did not open a keyboard"
            )
        }
        guard let focused = keyboardFocusedEditable(in: app) else {
            throw AgentError.notInteractable(
                "the tvOS Previously-Used Emails chooser did not reveal a "
                    + "text field; select the field again"
            )
        }
        return focused
    }

    /// Prepares tvOS text entry and returns the element to synthesize into.
    ///
    /// The login field reports `hasKeyboardFocus` before a keyboard exists,
    /// so the old check (`keyboardFocusedEditable` wins) skipped Select and
    /// called `typeText`, which opened the history chooser and killed
    /// testServe. The live keyboard/chooser state and `hasFocus` are
    /// authoritative; the keyboard-focus trait only decides when neither the
    /// keyboard nor D-pad focus is available (the #66 Add-profile session).
    private func prepareTvTextEntry(_ element: XCUIElement) throws -> XCUIElement {
        let app = try capturedApplication()
        // The run path's Select may still be animating the chooser in; a
        // second Select would land on a history entry. Wait for the session
        // UI first when the caller just pressed Select.
        if let pressed = lastSelectAt,
           Date().timeIntervalSince(pressed) < Self.tvRecentSelectWindow,
           !tvKeyboardVisible(in: app) {
            switch tvWaitForTextEntryUI(in: app) {
            case .keyboard:
                return element
            case .chooser:
                return try tvOpenNewEntryKeyboard(in: app, fallback: element)
            case .none:
                break
            }
        }
        let state = TvTextEntryState(
            keyboardVisible: tvKeyboardVisible(in: app),
            historyChooserVisible: tvHistoryChooserVisible(in: app),
            fieldFocused: (try? element.snapshot())?.hasFocus == true,
            listFocused: tvFocusedCell(in: app) != nil,
            sessionProven: typedIntoField,
            fieldKeyboardFocused: keyboardFocusedEditable(in: app) != nil
        )
        switch tvTextEntryStep(state) {
        case .typeNow:
            return element
        case .chooseEnterNew:
            return try tvOpenNewEntryKeyboard(in: app, fallback: element)
        case .pressSelect:
            try pressRemote(.select)
            switch tvWaitForTextEntryUI(in: app) {
            case .keyboard:
                return element
            case .chooser:
                return try tvOpenNewEntryKeyboard(in: app, fallback: element)
            case .none:
                if typedIntoField, keyboardFocusedEditable(in: app) != nil {
                    // A proven session whose keyboard tvOS did not expose
                    // survived the Select; the field is the right target.
                    return element
                }
                throw AgentError.notInteractable(
                    "the tvOS keyboard did not open; select the text field "
                        + "again"
                )
            }
        case .unavailable(let message):
            throw AgentError.notInteractable(message)
        }
    }

    /// Bounded D-pad walk toward a captured node. The executor owns the full
    /// FocusNavigator, but the inspector only has to reach the field the
    /// operator selected, so a geometric walk with a hard step budget is
    /// enough and fails loudly instead of tapping a screen that has no touch.
    /// The caller holds the driver queue, so focus is read inline rather than
    /// through `focusedIdentity()` (which would re-enter the serial queue).
    private func inspectorFocus(_ element: XCUIElement, _ target: CGRect) throws {
        let app = try capturedApplication()
        for _ in 0..<Self.inspectorFocusSteps {
            if (try? element.snapshot())?.hasFocus == true { return }
            let focused = app.descendants(matching: .any)
                .matching(NSPredicate(format: "hasFocus == true"))
                .allElementsBoundByIndex
            var currentFrame: CGRect?
            for candidate in focused {
                guard let snapshot = try? candidate.snapshot(),
                      !snapshot.frame.isEmpty
                else { continue }
                currentFrame = snapshot.frame
                break
            }
            guard let currentFrame else {
                throw AgentError.notInteractable(
                    "nothing has D-pad focus; focus the field with the key action first"
                )
            }
            let dx = target.midX - currentFrame.midX
            let dy = target.midY - currentFrame.midY
            let direction: RemoteButton
            if abs(dx) > abs(dy) {
                direction = dx > 0 ? .right : .left
            } else {
                direction = dy > 0 ? .down : .up
            }
            try pressRemote(direction)
            Thread.sleep(forTimeInterval: Self.inspectorFocusSettle)
        }
        guard (try? element.snapshot())?.hasFocus == true else {
            throw AgentError.notInteractable(
                "the inspector field did not take D-pad focus after "
                    + "\(Self.inspectorFocusSteps) steps"
            )
        }
    }
    #endif

    private func inspectorSwipe(x1: Double, y1: Double, x2: Double, y2: Double) throws {
        #if os(tvOS)
        throw AgentError.unsupportedAction(
            "the inspector cannot swipe on tvos (no touch input); use the key action"
        )
        #else
        let app = try capturedApplication()
        let frame = app.frame
        guard frame.width > 1, frame.height > 1 else {
            throw AgentError.notInteractable("the app has no visible extent")
        }
        guard x1.isFinite, y1.isFinite, x2.isFinite, y2.isFinite else {
            throw AgentError.notInteractable("the swipe coordinates are not finite")
        }
        guard x1 >= Double(frame.minX), x1 <= Double(frame.maxX),
              y1 >= Double(frame.minY), y1 <= Double(frame.maxY),
              x2 >= Double(frame.minX), x2 <= Double(frame.maxX),
              y2 >= Double(frame.minY), y2 <= Double(frame.maxY) else {
            throw AgentError.notInteractable("the swipe coordinates are outside the app bounds")
        }
        let start = app.coordinate(
            withNormalizedOffset: CGVector(
                dx: (x1 - Double(frame.minX)) / Double(frame.width),
                dy: (y1 - Double(frame.minY)) / Double(frame.height)
            )
        )
        let end = app.coordinate(
            withNormalizedOffset: CGVector(
                dx: (x2 - Double(frame.minX)) / Double(frame.width),
                dy: (y2 - Double(frame.minY)) / Double(frame.height)
            )
        )
        let (ok, error): (Bool, NSString?) = onMain {
            var error: NSString?
            let ok = IMPXCUShim.dragCoordinate(start, to: end, duration: 0.05, error: &error)
            return (ok, error)
        }
        guard ok else {
            throw AgentError.notInteractable("the swipe failed: \(message(error))")
        }
        #endif
    }

    private func tapScreen(_ point: CGPoint) throws {
        #if os(tvOS)
        throw AgentError.unsupportedAction("touch input is unavailable on tvos")
        #else
        guard point.x.isFinite, point.y.isFinite else {
            throw AgentError.notInteractable("the tap point is not finite")
        }
        let app = try capturedApplication()
        let frame = app.frame
        guard frame.width > 1, frame.height > 1 else {
            throw AgentError.notInteractable("the app has no visible extent")
        }
        guard point.x >= frame.minX, point.x <= frame.maxX,
              point.y >= frame.minY, point.y <= frame.maxY else {
            throw AgentError.notInteractable("the tap point is outside the app bounds")
        }
        let coordinate = app.coordinate(
            withNormalizedOffset: CGVector(
                dx: (point.x - frame.minX) / frame.width,
                dy: (point.y - frame.minY) / frame.height
            )
        )
        let (ok, error): (Bool, NSString?) = onMain {
            var error: NSString?
            let ok = IMPXCUShim.tapCoordinate(coordinate, error: &error)
            return (ok, error)
        }
        guard ok else {
            throw AgentError.notInteractable("the tap failed: \(message(error))")
        }
        #endif
    }

    private func pressRemote(_ button: RemoteButton) throws {
        #if os(tvOS)
        let mapped: XCUIRemote.Button
        switch button {
        case .up: mapped = .up
        case .down: mapped = .down
        case .left: mapped = .left
        case .right: mapped = .right
        case .select: mapped = .select
        case .menu: mapped = .menu
        case .home: mapped = .home
        case .playPause: mapped = .playPause
        case .pageUp: mapped = .pageUp
        case .pageDown: mapped = .pageDown
        }
        onMain { XCUIRemote.shared.press(mapped) }
        if button == .select {
            lastSelectAt = Date()
        }
        if button == .menu || button == .home {
            typedIntoField = false
            lastSelectAt = nil
        }
        #else
        _ = button
        throw AgentError.unsupportedAction("remote input is unavailable on ios")
        #endif
    }

    // MARK: inspector normalization

    private func screenshotPNGOnQueue() throws -> Data {
        // tvOS 26.1's `pngRepresentation` renders repeated text down the
        // frame; encode the screenshot image through UIKit instead.
        Thread.sleep(forTimeInterval: 0.5)
        let image = XCUIScreen.main.screenshot().image
        guard let png = image.pngData(), !png.isEmpty, Png.dimensions(png) != nil else {
            throw AgentError.internalError("the screenshot did not produce a PNG")
        }
        return png
    }

    private static func inspectorRole(_ type: XCUIElement.ElementType) -> String {
        switch type {
        case .button, .toolbarButton, .menuButton, .popUpButton, .disclosureTriangle:
            return "button"
        case .link:
            return "link"
        case .textField, .secureTextField, .textView, .searchField, .comboBox:
            return "textbox"
        case .checkBox:
            return "checkbox"
        case .radioButton:
            return "radio"
        case .switch, .toggle:
            return "switch"
        case .slider, .valueIndicator:
            return "slider"
        case .picker, .pickerWheel:
            return "combobox"
        case .table, .collectionView, .scrollView, .outline, .browser:
            return "list"
        case .tableRow, .outlineRow:
            return "row"
        case .cell:
            return "cell"
        case .image, .icon:
            return "image"
        case .staticText:
            return "text"
        case .alert:
            return "alert"
        case .sheet, .dialog, .popover:
            return "dialog"
        case .progressIndicator, .activityIndicator:
            return "progressbar"
        case .tab:
            return "tab"
        case .tabBar, .tabGroup:
            return "tablist"
        case .navigationBar:
            return "navigation"
        case .toolbar:
            return "toolbar"
        case .menu, .menuBar:
            return "menu"
        case .menuItem, .menuBarItem:
            return "menuitem"
        default:
            return "generic"
        }
    }

    private static func inspectorInputType(_ type: XCUIElement.ElementType) -> Bool {
        switch type {
        case .textField, .secureTextField, .textView, .searchField, .comboBox:
            return true
        default:
            return false
        }
    }

    private static func inspectorScrollable(_ type: XCUIElement.ElementType) -> Bool {
        switch type {
        case .scrollView, .table, .collectionView, .textView, .webView, .outline,
             .browser, .pickerWheel:
            return true
        default:
            return false
        }
    }

    private static func inspectorChecked(
        type: XCUIElement.ElementType,
        value: String,
        selected: Bool
    ) -> Bool? {
        switch type {
        case .switch, .toggle:
            let normalized = value.lowercased()
            if normalized == "1" || normalized == "on" { return true }
            if normalized == "0" || normalized == "off" { return false }
            return selected
        case .checkBox, .radioButton:
            return selected
        default:
            return nil
        }
    }

    private static func inspectorRaw(
        type: XCUIElement.ElementType,
        identifier: String,
        label: String,
        value: String,
        placeholder: String,
        frame: CGRect
    ) -> String {
        let object: [String: Any] = [
            "type": String(describing: type),
            "identifier": identifier,
            "label": label,
            "value": value,
            "placeholder": placeholder,
            "frame": [
                "x": Double(frame.minX),
                "y": Double(frame.minY),
                "w": Double(frame.width),
                "h": Double(frame.height),
            ],
        ]
        guard
            let data = try? JSONSerialization.data(withJSONObject: object, options: [.sortedKeys]),
            let text = String(data: data, encoding: .utf8)
        else {
            return ""
        }
        return text
    }

    private static func capText(_ value: String, _ limit: Int) -> (text: String, truncated: Bool) {
        if value.count > limit {
            return (String(value.prefix(limit)), true)
        }
        return (value, false)
    }

    private static func visibleFraction(_ rect: CGRect, _ viewport: CGRect) -> Double {
        let area = rect.width * rect.height
        guard area > 0 else { return 0 }
        let clipped = rect.intersection(viewport)
        guard !clipped.isNull, clipped.width > 0, clipped.height > 0 else { return 0 }
        return min(1, max(0, Double((clipped.width * clipped.height) / area)))
    }

    private static func clipInspectorRect(
        _ rect: InspectorRectData,
        _ viewport: CGRect
    ) -> InspectorRectData {
        let clipped = CGRect(
            x: rect.x,
            y: rect.y,
            width: rect.w,
            height: rect.h
        ).intersection(viewport)
        guard !clipped.isNull else {
            return InspectorRectData(x: rect.x, y: rect.y, w: 0, h: 0)
        }
        return InspectorRectData(
            x: Double(clipped.minX),
            y: Double(clipped.minY),
            w: Double(Swift.max(0, clipped.width)),
            h: Double(Swift.max(0, clipped.height))
        )
    }

    /// Viewport pruning mirrors the Android driver and the connector: keep the
    /// focused chain, drop off-screen/system nodes, then cap `max_nodes`.
    private static func pruneInspectorNodes(
        _ nodes: [InspectorNodeData],
        options: InspectorCaptureOptions,
        viewport: CGRect
    ) -> (nodes: [InspectorNodeData], focusedId: UInt64, capped: Bool) {
        if nodes.isEmpty { return ([], 0, false) }

        var byId: [UInt64: Int] = [:]
        for (index, node) in nodes.enumerated() { byId[node.id] = index }
        var keep = [Bool](repeating: false, count: nodes.count)

        for index in nodes.indices {
            let node = nodes[index]
            if node.systemUi && !options.includeSystemUi { continue }
            if Int(node.depth) > options.maxDepth { continue }
            if node.hidden && !node.focused { continue }
            let area = Double(node.bounds.w) * Double(node.bounds.h)
            if area <= 0 { continue }
            if node.focused {
                keep[index] = true
                continue
            }
            if node.visibleFraction > 0
                && (options.minVisibleFraction <= 0
                    || node.visibleFraction >= options.minVisibleFraction)
            {
                keep[index] = true
            }
        }

        for index in nodes.indices where keep[index] {
            var parent = nodes[index].parentId
            var guardCount = 0
            while parent != 0 && guardCount < 1_024 {
                guard let parentIndex = byId[parent] else { break }
                if keep[parentIndex] { break }
                keep[parentIndex] = true
                parent = nodes[parentIndex].parentId
                guardCount += 1
            }
        }

        var keptCount = keep.filter { $0 }.count
        var capped = false
        if keptCount > options.maxNodes {
            capped = true
            var priority = [Bool](repeating: false, count: nodes.count)
            for index in nodes.indices where nodes[index].focused {
                var current: Int? = index
                var guardCount = 0
                while let currentIndex = current, guardCount < 1_024, !priority[currentIndex] {
                    priority[currentIndex] = true
                    let parent = nodes[currentIndex].parentId
                    current = parent == 0 ? nil : byId[parent]
                    guardCount += 1
                }
            }
            for index in nodes.indices.reversed() where keptCount > options.maxNodes {
                if keep[index] && !priority[index] {
                    keep[index] = false
                    keptCount -= 1
                }
            }
            for index in nodes.indices.reversed() where keptCount > options.maxNodes {
                if keep[index] && !nodes[index].focused {
                    keep[index] = false
                    keptCount -= 1
                }
            }
        }

        var hiddenCounts: [UInt64: UInt32] = [:]
        for index in nodes.indices where !keep[index] {
            let parent = nodes[index].parentId
            if parent != 0, let parentIndex = byId[parent], keep[parentIndex] {
                hiddenCounts[parent, default: 0] += 1
            }
        }

        var kept: [InspectorNodeData] = []
        kept.reserveCapacity(keptCount)
        for index in nodes.indices where keep[index] {
            var node = nodes[index]
            node.childrenHiddenCount += hiddenCounts[node.id] ?? 0
            if node.parentId != 0 {
                let parentKept = byId[node.parentId].map { keep[$0] } ?? false
                if !parentKept {
                    node.parentId = 0
                }
            }
            node.viewportBounds = clipInspectorRect(node.bounds, viewport)
            kept.append(node)
        }
        let focusedId = kept.first(where: { $0.focused })?.id ?? 0
        return (kept, focusedId, capped)
    }

    // ------------------------------------------------------------------
    // helpers (queue-held)
    // ------------------------------------------------------------------

    private func ensureEditable(_ element: XCUIElement) throws {
        guard element.exists else {
            throw AgentError.elementNotFound("the element no longer exists")
        }
        guard Self.editableTypes.contains(element.elementType) else {
            throw AgentError.notInteractable(
                "the element is not editable (element type \(element.elementType.rawValue))"
            )
        }
        guard element.isEnabled else {
            throw AgentError.notInteractable("the element is not enabled")
        }
        #if !os(tvOS)
        // On tvOS the keyboard overlay covers the field, so hittability is not
        // a usable precondition there (spec 12.3 text entry).
        guard element.isHittable else {
            throw AgentError.notInteractable("the element is not hittable")
        }
        #endif
    }

    private static let editableTypes: Set<XCUIElement.ElementType> = [
        .textField, .secureTextField, .textView, .searchField, .comboBox,
    ]

    /// Ordered form of [`editableTypes`] for the keyboard-focus probe (iOS and
    /// tvOS); the first match wins, so keep the common field types first.
    private static let editableTypeOrder: [XCUIElement.ElementType] = [
        .textField, .secureTextField, .textView, .searchField, .comboBox,
    ]

    /// The scroll/swipe target: the given element, else the first scrollable of
    /// the app, else the app itself (spec 5.6 "the primary scrollable").
    private func container(_ ref: ElementRef?) throws -> XCUIElement {
        if let ref {
            return try xcElement(ref)
        }
        let app = try capturedApplication()
        for view in app.scrollViews.allElementsBoundByIndex where view.exists && view.frame.height > 1 {
            return view
        }
        return app
    }

    /// One drag across 80% of the target's visible extent (spec 5.6) with the
    /// finger moving in `finger`.
    private func drag(_ target: XCUIElement, finger direction: Direction) throws {
        guard target.exists else {
            throw AgentError.elementNotFound("the scroll target no longer exists")
        }
        let frame = target.frame
        guard frame.width > 1, frame.height > 1 else {
            throw AgentError.notInteractable("the scroll target has no visible extent")
        }
        let from: CGVector
        let to: CGVector
        switch direction {
        case .up: from = CGVector(dx: 0.5, dy: 0.9); to = CGVector(dx: 0.5, dy: 0.1)
        case .down: from = CGVector(dx: 0.5, dy: 0.1); to = CGVector(dx: 0.5, dy: 0.9)
        case .left: from = CGVector(dx: 0.9, dy: 0.5); to = CGVector(dx: 0.1, dy: 0.5)
        case .right: from = CGVector(dx: 0.1, dy: 0.5); to = CGVector(dx: 0.9, dy: 0.5)
        }
        let (ok, error): (Bool, NSString?) = onMain {
            var error: NSString?
            let ok = IMPXCUShim.drag(target, from: from, to: to, error: &error)
            return (ok, error)
        }
        guard ok else {
            throw AgentError.notInteractable("the swipe failed: \(message(error))")
        }
    }

    // ------------------------------------------------------------------
    // device facts
    // ------------------------------------------------------------------

    private static var osName: String {
        #if os(tvOS)
        return "tvOS"
        #else
        return "iOS"
        #endif
    }

    private static var runtime: String {
        #if targetEnvironment(simulator)
        return "simulator"
        #else
        return "device"
        #endif
    }

    private static var osVersionText: String {
        let version = ProcessInfo.processInfo.operatingSystemVersion
        if version.patchVersion == 0 {
            return "\(version.majorVersion).\(version.minorVersion)"
        }
        return "\(version.majorVersion).\(version.minorVersion).\(version.patchVersion)"
    }

    /// The hardware identifier (`hw.machine`), e.g. `iPhone14,7` or `AppleTV6,2`.
    private static func machineModel() -> String {
        var size = 0
        guard sysctlbyname("hw.machine", nil, &size, nil, 0) == 0, size > 0 else {
            return fallbackModel
        }
        var buffer = [CChar](repeating: 0, count: size)
        guard sysctlbyname("hw.machine", &buffer, &size, nil, 0) == 0 else {
            return fallbackModel
        }
        let machine = buffer.withUnsafeBufferPointer { pointer -> String in
            guard let base = pointer.baseAddress else {
                return ""
            }
            return String(cString: base)
        }
        return machine.isEmpty ? fallbackModel : machine
    }

    private static var fallbackModel: String {
        #if os(iOS)
        return UIDevice.current.model
        #else
        return "Apple TV"
        #endif
    }
}

extension Direction {
    /// The opposite direction (`scroll <d>` is the finger direction inverted).
    var opposite: Direction {
        switch self {
        case .up: return .down
        case .down: return .up
        case .left: return .right
        case .right: return .left
        }
    }
}

extension XCUIElement.ElementType {
    /// Maps the wire `type:` names (spec 5.3, `AgentCore.AgentElementType`)
    /// onto XCUITest's element types.
    init(agentType: AgentElementType) {
        switch agentType {
        case .any: self = .any
        case .other: self = .other
        case .application: self = .application
        case .group: self = .group
        case .window: self = .window
        case .sheet: self = .sheet
        case .drawer: self = .drawer
        case .alert: self = .alert
        case .dialog: self = .dialog
        case .button: self = .button
        case .radioButton: self = .radioButton
        case .radioGroup: self = .radioGroup
        case .checkBox: self = .checkBox
        case .disclosureTriangle: self = .disclosureTriangle
        case .popUpButton: self = .popUpButton
        case .comboBox: self = .comboBox
        case .menuButton: self = .menuButton
        case .toolbarButton: self = .toolbarButton
        case .popover: self = .popover
        case .keyboard: self = .keyboard
        case .key: self = .key
        case .navigationBar: self = .navigationBar
        case .tabBar: self = .tabBar
        case .tabGroup: self = .tabGroup
        case .toolbar: self = .toolbar
        case .statusBar: self = .statusBar
        case .table: self = .table
        case .tableRow: self = .tableRow
        case .tableColumn: self = .tableColumn
        case .outline: self = .outline
        case .outlineRow: self = .outlineRow
        case .browser: self = .browser
        case .collectionView: self = .collectionView
        case .cell: self = .cell
        case .slider: self = .slider
        case .pageIndicator: self = .pageIndicator
        case .progressIndicator: self = .progressIndicator
        case .activityIndicator: self = .activityIndicator
        case .segmentedControl: self = .segmentedControl
        case .picker: self = .picker
        case .pickerWheel: self = .pickerWheel
        case .switch: self = .switch
        case .toggle: self = .toggle
        case .link: self = .link
        case .image: self = .image
        case .icon: self = .icon
        case .searchField: self = .searchField
        case .scrollView: self = .scrollView
        case .scrollBar: self = .scrollBar
        case .staticText: self = .staticText
        case .textField: self = .textField
        case .secureTextField: self = .secureTextField
        case .datePicker: self = .datePicker
        case .textView: self = .textView
        case .menu: self = .menu
        case .menuItem: self = .menuItem
        case .menuBar: self = .menuBar
        case .menuBarItem: self = .menuBarItem
        case .map: self = .map
        case .webView: self = .webView
        case .incrementArrow: self = .incrementArrow
        case .decrementArrow: self = .decrementArrow
        case .timeline: self = .timeline
        case .ratingIndicator: self = .ratingIndicator
        case .valueIndicator: self = .valueIndicator
        case .splitter: self = .splitter
        case .tab: self = .tab
        case .touchBar: self = .touchBar
        case .statusItem: self = .statusItem
        }
    }
}
