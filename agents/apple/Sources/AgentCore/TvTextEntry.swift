import Foundation

/// What the tvOS driver should do before synthesizing text into an editable.
///
/// tvOS puts a text field with system history behind a "Previously-Used
/// Emails" chooser. The login field is reported as `hasKeyboardFocus` even
/// before any keyboard exists, so handing it to `XCUIElement.typeText`
/// opens the chooser and records a fatal XCTest failure ("Neither element nor
/// any descendant has keyboard focus"). The driver reads the live keyboard and
/// chooser state and follows one of these steps (issue #66 follow-up).
public enum TvTextEntryStep: Equatable, Sendable {
    /// A keyboard session is up; type now.
    case typeNow
    /// The field owns D-pad focus: Select opens the keyboard or chooser.
    case pressSelect
    /// The history chooser is up: choose its "Enter New..." cell first.
    case chooseEnterNew
    /// The field is not focused and nothing else can be done.
    case unavailable(String)
}

/// Live tvOS text-entry state, read before synthesizing text.
///
/// The driver derives these flags from element types, focus traits and tree
/// structure as well as the English system labels, so the decision works on a
/// localized (for example Arabic) Apple TV where "Previously-Used Emails" and
/// "Enter New..." are translated.
public struct TvTextEntryState: Equatable, Sendable {
    /// A full-screen keyboard session is on screen (`XCUIApplication.keyboards`
    /// or the tvOS `Keyboard` overlay).
    public var keyboardVisible: Bool
    /// The system "Previously-Used Emails" chooser is on screen.
    public var historyChooserVisible: Bool
    /// The target field owns D-pad focus (`hasFocus`). Select on it opens the
    /// editing session, which may be the history chooser.
    public var fieldFocused: Bool
    /// A cell owns D-pad focus. The history chooser is such a list; an app
    /// list is too. Typing is never safe while a cell is focused, even if a
    /// covered field still advertises keyboard focus.
    public var listFocused: Bool
    /// A previous text entry in this session succeeded (`typedIntoField`).
    /// Only then does the keyboard-focus trait prove a live session: the login
    /// field advertises that trait before any keyboard exists.
    public var sessionProven: Bool
    /// Some editable reports `hasKeyboardFocus`.
    public var fieldKeyboardFocused: Bool

    public init(
        keyboardVisible: Bool,
        historyChooserVisible: Bool,
        fieldFocused: Bool,
        listFocused: Bool,
        sessionProven: Bool,
        fieldKeyboardFocused: Bool
    ) {
        self.keyboardVisible = keyboardVisible
        self.historyChooserVisible = historyChooserVisible
        self.fieldFocused = fieldFocused
        self.listFocused = listFocused
        self.sessionProven = sessionProven
        self.fieldKeyboardFocused = fieldKeyboardFocused
    }
}

/// Chooses the next step. Keyboard first, then the chooser, then Select on the
/// D-pad focused field, and only then the keyboard-focus trait of a session
/// that already typed successfully. The order matters: the login field
/// reports keyboard focus before any keyboard is open, so keyboard focus alone
/// is not evidence of a session while the field still owns D-pad focus.
/// Conversely, the chooser can be up while the field still reports keyboard
/// focus, so it must be handled before any typing. A focused cell always
/// blocks typing: that is either the chooser or another list, and handing a
/// covered field to `typeText` is the fatal #66 failure.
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
    if state.listFocused {
        return .unavailable("a tvOS list owns focus; select the text field again")
    }
    if state.sessionProven, state.fieldKeyboardFocused {
        return .typeNow
    }
    return .unavailable("the text field does not have focus; focus it first")
}
