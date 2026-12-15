import Foundation

/// What the tvOS driver should do before synthesizing text into an editable.
///
/// tvOS puts a text field with system history behind a "Previously-Used
/// Emails" chooser. The field is already `hasKeyboardFocus` while the chooser
/// owns `hasFocus`, so handing it to `XCUIElement.typeText` opens the chooser
/// and records a fatal XCTest failure ("Neither element nor any descendant
/// has keyboard focus"). The driver reads the live keyboard and chooser state
/// and follows one of these steps (issue #66 follow-up).
public enum TvTextEntryStep: Equatable, Sendable {
    /// A keyboard session is up; type now.
    case typeNow
    /// No keyboard or chooser: Select on the focused field opens one.
    case pressSelect
    /// The history chooser is up: choose its "Enter New..." cell first.
    case chooseEnterNew
    /// The field is not D-pad focused and nothing else can be done.
    case unavailable(String)
}

/// Live tvOS text-entry state, read before synthesizing text.
public struct TvTextEntryState: Equatable, Sendable {
    public var keyboardVisible: Bool
    public var historyChooserVisible: Bool
    public var fieldFocused: Bool

    public init(
        keyboardVisible: Bool,
        historyChooserVisible: Bool,
        fieldFocused: Bool
    ) {
        self.keyboardVisible = keyboardVisible
        self.historyChooserVisible = historyChooserVisible
        self.fieldFocused = fieldFocused
    }
}

/// Chooses the next step. Keyboard first, then the chooser, then Select on the
/// focused field, and a clean failure otherwise. The order matters: the login
/// field reports `hasKeyboardFocus` before any keyboard is open, so keyboard
/// focus alone is not evidence of a session. Conversely, the chooser can be
/// up while the field still reports keyboard focus, so it must be handled
/// before any typing.
public func tvTextEntryStep(_ state: TvTextEntryState) -> TvTextEntryStep {
    if state.keyboardVisible {
        return .typeNow
    }
    if state.historyChooserVisible {
        return .chooseEnterNew
    }
    if state.fieldFocused {
        return .pressSelect
    }
    return .unavailable("the text field does not have D-pad focus; focus it first")
}
