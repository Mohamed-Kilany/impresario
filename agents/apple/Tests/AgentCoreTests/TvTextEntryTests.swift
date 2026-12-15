import XCTest
@testable import AgentCore

/// tvOS text entry must distinguish a real keyboard from the system
/// "Previously-Used Emails" chooser. The login field reports
/// `hasKeyboardFocus` before any keyboard is open, so the chooser decision
/// cannot be based on the field alone (issue #66 follow-up).
final class TvTextEntryTests: XCTestCase {
    func testKeyboardWinsEvenIfAChooserIsStillVisible() {
        let step = tvTextEntryStep(TvTextEntryState(
            keyboardVisible: true,
            historyChooserVisible: true,
            fieldFocused: false,
            sessionProven: false,
            fieldKeyboardFocused: false
        ))
        XCTAssertEqual(step, .typeNow)
    }

    func testHistoryChooserIsHandledBeforeTyping() {
        let step = tvTextEntryStep(TvTextEntryState(
            keyboardVisible: false,
            historyChooserVisible: true,
            fieldFocused: true,
            sessionProven: false,
            fieldKeyboardFocused: true
        ))
        XCTAssertEqual(step, .chooseEnterNew)
    }

    func testDpadFocusedFieldWithoutAKeyboardPressesSelect() {
        // The login screen at rest: the field owns D-pad focus and already
        // reports keyboard focus, but no keyboard exists. Select opens the
        // history chooser; typing here was the fatal #66 follow-up.
        let step = tvTextEntryStep(TvTextEntryState(
            keyboardVisible: false,
            historyChooserVisible: false,
            fieldFocused: true,
            sessionProven: false,
            fieldKeyboardFocused: true
        ))
        XCTAssertEqual(step, .pressSelect)
    }

    func testProvenSessionWithAnInvisibleKeyboardTypes() {
        // A #66 Add-profile session whose Keyboard overlay tvOS does not
        // expose: the previous successful type proved the session.
        let step = tvTextEntryStep(TvTextEntryState(
            keyboardVisible: false,
            historyChooserVisible: false,
            fieldFocused: false,
            sessionProven: true,
            fieldKeyboardFocused: true
        ))
        XCTAssertEqual(step, .typeNow)
    }

    func testKeyboardFocusAloneDoesNotProveASession() {
        // The login field advertises keyboard focus before any keyboard, and
        // typing into it is what opened the chooser fatally. Without a proven
        // session the driver must fail cleanly instead.
        let step = tvTextEntryStep(TvTextEntryState(
            keyboardVisible: false,
            historyChooserVisible: false,
            fieldFocused: false,
            sessionProven: false,
            fieldKeyboardFocused: true
        ))
        guard case .unavailable(let message) = step else {
            XCTFail("expected a clean unavailable step, got \(step)")
            return
        }
        XCTAssertTrue(message.contains("focus"), message)
    }

    func testUnfocusedFieldFailsWithoutSynthesizingText() {
        let step = tvTextEntryStep(TvTextEntryState(
            keyboardVisible: false,
            historyChooserVisible: false,
            fieldFocused: false,
            sessionProven: false,
            fieldKeyboardFocused: false
        ))
        guard case .unavailable = step else {
            XCTFail("expected a clean unavailable step, got \(step)")
            return
        }
    }
}
