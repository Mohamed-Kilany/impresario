import Foundation

/// How an iOS/tvOS text field's live value should be cleared before a
/// whole-field rewrite (I-87).
///
/// `XCUITest` has no `clearText` API. A field's snapshot value can be the
/// placeholder when the field is empty, and a secure field reports a masked
/// value (one bullet per character) rather than plaintext. The delete count
/// uses UTF-16 code units, like WebDriverAgent's `fb_visualLength`/`length`
/// sequence: it is a conservative upper bound for composed characters and
/// emoji, and extra deletes on an already-empty field are ignored.
public struct TextFieldClearState: Equatable, Sendable {
    public let isEmpty: Bool
    public let deleteCount: Int

    public init(isEmpty: Bool, deleteCount: Int) {
        self.isEmpty = isEmpty
        self.deleteCount = deleteCount
    }
}

public func textFieldClearState(value: String, placeholder: String) -> TextFieldClearState {
    let effective = !placeholder.isEmpty && value == placeholder ? "" : value
    guard !effective.isEmpty else {
        return TextFieldClearState(isEmpty: true, deleteCount: 0)
    }
    return TextFieldClearState(isEmpty: false, deleteCount: max(1, effective.utf16.count))
}

/// Explicit keyboard keys that may be tapped as a fallback dismissal when an
/// outside tap does not close the iOS keyboard (I-203, INS-R17).
///
/// Only keys that mean "dismiss" are accepted. Return/Go/Search/Send/Next are
/// deliberately excluded: apps commonly use them to submit a form, so sending
/// one blindly is destructive. iOS exposes the Done key with the stable
/// accessibility identifier `Done` even on localized (for example Arabic)
/// keyboards; `Hide keyboard` is the iPad dismissal key.
public enum AppleKeyboardDismiss {
    public static let safeIdentifiers = ["Done", "Hide keyboard"]
    public static let safeLabels = ["Done", "Hide keyboard"]

    public static func isSafeDismissKey(identifier: String, label: String) -> Bool {
        let normalizedIdentifier = identifier
            .trimmingCharacters(in: .whitespacesAndNewlines)
            .lowercased()
        let normalizedLabel = label
            .trimmingCharacters(in: .whitespacesAndNewlines)
            .lowercased()
        return safeIdentifiers.contains(where: { $0.lowercased() == normalizedIdentifier })
            || safeLabels.contains(where: { $0.lowercased() == normalizedLabel })
    }
}
