import XCTest
@testable import AgentCore

/// iOS keyboard fallback and text clearing helpers (INS-R16, INS-R17).
final class AppleKeyboardInputTests: XCTestCase {
    func testTextFieldClearStateShortCircuitsEmptyAndPlaceholderValues() {
        XCTAssertEqual(
            textFieldClearState(value: "", placeholder: "11444XXXX"),
            TextFieldClearState(isEmpty: true, deleteCount: 0)
        )
        XCTAssertEqual(
            textFieldClearState(value: "11444XXXX", placeholder: "11444XXXX"),
            TextFieldClearState(isEmpty: true, deleteCount: 0)
        )
    }

    func testTextFieldClearStateCountsUTF16UnitsForUnicodeAndRTL() {
        XCTAssertEqual(
            textFieldClearState(value: "hello", placeholder: ""),
            TextFieldClearState(isEmpty: false, deleteCount: 5)
        )
        XCTAssertEqual(
            textFieldClearState(value: "مرحبا", placeholder: ""),
            TextFieldClearState(isEmpty: false, deleteCount: 5)
        )
        let family = "a👨‍👩‍👧‍👦"
        let plan = textFieldClearState(value: family, placeholder: "")
        XCTAssertFalse(plan.isEmpty)
        XCTAssertEqual(plan.deleteCount, family.utf16.count)
        XCTAssertGreaterThan(plan.deleteCount, family.count)
    }

    func testTextFieldClearStateTreatsSecureMaskedValueAsFilled() {
        // A secure field exposes one bullet per character instead of plaintext.
        XCTAssertEqual(
            textFieldClearState(value: "••••", placeholder: "Password"),
            TextFieldClearState(isEmpty: false, deleteCount: 4)
        )
        XCTAssertEqual(
            textFieldClearState(value: "Password", placeholder: "Password"),
            TextFieldClearState(isEmpty: true, deleteCount: 0)
        )
    }

    func testTextFieldClearStateClearsWhitespaceContent() {
        XCTAssertEqual(
            textFieldClearState(value: "  ", placeholder: ""),
            TextFieldClearState(isEmpty: false, deleteCount: 2)
        )
    }

    func testSafeDismissKeyAcceptsDoneAndHideKeyboardOnly() {
        XCTAssertTrue(AppleKeyboardDismiss.isSafeDismissKey(identifier: "Done", label: "تم"))
        XCTAssertTrue(AppleKeyboardDismiss.isSafeDismissKey(identifier: "", label: "done"))
        XCTAssertTrue(AppleKeyboardDismiss.isSafeDismissKey(identifier: "hide keyboard", label: ""))
        XCTAssertTrue(AppleKeyboardDismiss.isSafeDismissKey(identifier: "", label: "Hide Keyboard"))
        for name in ["Return", "Go", "Search", "Send", "Next", "Continue", "done-submit"] {
            XCTAssertFalse(
                AppleKeyboardDismiss.isSafeDismissKey(identifier: name, label: name),
                "\(name) must not be tapped blindly"
            )
        }
        XCTAssertFalse(AppleKeyboardDismiss.isSafeDismissKey(identifier: "", label: ""))
    }
}
