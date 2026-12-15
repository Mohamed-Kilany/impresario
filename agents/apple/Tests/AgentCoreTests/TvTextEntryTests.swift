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
            fieldFocused: false
        ))
        XCTAssertEqual(step, .typeNow)
    }

    func testHistoryChooserIsHandledBeforeTyping() {
        let step = tvTextEntryStep(TvTextEntryState(
            keyboardVisible: false,
            historyChooserVisible: true,
            fieldFocused: true
        ))
        XCTAssertEqual(step, .chooseEnterNew)
    }

    func testFocusedFieldWithoutAKeyboardPressesSelect() {
        let step = tvTextEntryStep(TvTextEntryState(
            keyboardVisible: false,
            historyChooserVisible: false,
            fieldFocused: true
        ))
        XCTAssertEqual(step, .pressSelect)
    }

    func testUnfocusedFieldFailsWithoutSynthesizingText() {
        let step = tvTextEntryStep(TvTextEntryState(
            keyboardVisible: false,
            historyChooserVisible: false,
            fieldFocused: false
        ))
        guard case .unavailable(let message) = step else {
            XCTFail("expected a clean unavailable step, got \(step)")
            return
        }
        XCTAssertTrue(message.contains("D-pad"), message)
    }
}
