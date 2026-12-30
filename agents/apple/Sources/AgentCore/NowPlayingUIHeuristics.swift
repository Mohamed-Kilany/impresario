import Foundation

/// Pure heuristics over accessibility labels/values of a player's UI.
///
/// The signal is HEURISTIC: app controls are app-defined and localized. It is
/// only used to corroborate system signals (audio session, protected-region
/// screenshot analysis) and never overrides an authoritative hook.
public enum NowPlayingUIHeuristics {
    private static let timeRegex = try! NSRegularExpression(
        pattern: "(?<![-\\d:])(?:(\\d{1,2}):)?(\\d{1,2}):(\\d{2})(?![\\d:])(?!\\s*[aApP]\\.?[mM]\\b)"
    )

    /// Parses elapsed/duration style times (`m:ss`, `h:mm:ss`) in order.
    public static func parseTimes(in text: String) -> [Double] {
        let raw = text as NSString
        let matches = timeRegex.matches(in: text, range: NSRange(location: 0, length: raw.length))
        return matches.compactMap { match in
            let hours: Double
            if match.range(at: 1).location != NSNotFound {
                hours = Double(raw.substring(with: match.range(at: 1))) ?? 0
            } else {
                hours = 0
            }
            guard let minutes = Double(raw.substring(with: match.range(at: 2))),
                  let seconds = Double(raw.substring(with: match.range(at: 3)))
            else { return nil }
            return hours * 3600 + minutes * 60 + seconds
        }
    }

    /// Builds a snapshot from accessibility control labels/identifiers, text
    /// labels and slider values. Returns `nil` when nothing player-like exists.
    public static func snapshot(
        controls: [(label: String, identifier: String)],
        texts: [String] = [],
        sliders: [String] = []
    ) -> NowPlayingUISnapshot? {
        var suggested: String?
        var playPauseLabel: String?
        for control in controls {
            guard let state = stateFromControl(label: control.label, identifier: control.identifier) else {
                continue
            }
            suggested = state
            playPauseLabel = control.label.isEmpty ? control.identifier : control.label
            break
        }

        var elapsed: Double?
        var duration: Double?
        for value in sliders + texts {
            let parsed = parseTimes(in: value)
            if parsed.count >= 2 {
                elapsed = parsed[0]
                duration = parsed[1] >= parsed[0] ? parsed[1] : nil
                break
            }
            guard let first = parsed.first else { continue }
            if elapsed == nil {
                elapsed = first
            } else if duration == nil, let start = elapsed, first > start {
                duration = first
            }
        }

        let hasSliderText = sliders.contains { !$0.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty }
        let hasControls = suggested != nil || elapsed != nil || hasSliderText
        guard hasControls else { return nil }
        return NowPlayingUISnapshot(
            hasControls: true,
            suggestedState: suggested,
            elapsedSeconds: elapsed,
            durationSeconds: duration,
            playPauseLabel: playPauseLabel
        )
    }

    private static func stateFromControl(label: String, identifier: String) -> String? {
        if let fromLabel = stateFromLabel(label) { return fromLabel }
        return stateFromIdentifier(identifier)
    }

    private static func stateFromLabel(_ raw: String) -> String? {
        let lower = raw.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
        guard !lower.isEmpty else { return nil }
        let words = lower.split { !$0.isLetter && !$0.isNumber }.map(String.init)
        guard !words.isEmpty else { return nil }
        let hasPause = words.contains("pause")
        let hasPlay = words.contains("play")
        // A generic "Play/Pause" toggle label does not reveal the current state.
        if hasPause && hasPlay { return nil }
        if hasPause {
            if words.count <= 3 && !words.contains("paused") { return "Playing" }
            return nil
        }
        if words.contains("resume") && words.count <= 2 { return "Paused" }
        if hasPlay {
            let disallowed: Set<String> = [
                "next", "previous", "prev", "all", "trailer", "again", "more",
                "from", "start", "episode", "channel", "live",
            ]
            if words.count <= 2 && !words.contains(where: { disallowed.contains($0) }) {
                return "Paused"
            }
        }
        return nil
    }

    private static func stateFromIdentifier(_ raw: String) -> String? {
        let trimmed = raw.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty else { return nil }
        let lower = trimmed.lowercased()
        // Split camelCase and punctuation into words so identifiers such as
        // `jawwy.PlayPauseButton.pauseButton` expose their trailing state.
        var words: [String] = []
        var current = ""
        for scalar in trimmed.unicodeScalars {
            if CharacterSet.alphanumerics.contains(scalar) {
                if CharacterSet.uppercaseLetters.contains(scalar), !current.isEmpty {
                    words.append(current.lowercased())
                    current = ""
                }
                current.unicodeScalars.append(scalar)
            } else if !current.isEmpty {
                words.append(current.lowercased())
                current = ""
            }
        }
        if !current.isEmpty { words.append(current.lowercased()) }
        // A bare `playPause`/`play_pause` toggle does not reveal the current
        // state. A trailing `playButton`/`pauseButton` or `_play`/`_pause`
        // after a toggle container does.
        let stateTokens = words.filter { $0 == "play" || $0 == "pause" || $0 == "resume" }
        guard !stateTokens.isEmpty else {
            if lower.contains("playpause") || lower.contains("play_pause") || lower.contains("play-pause") {
                return nil
            }
            return nil
        }
        let last = stateTokens[stateTokens.count - 1]
        if stateTokens.count == 1 {
            if last == "pause" { return "Playing" }
            if last == "play" || last == "resume" { return "Paused" }
        }
        // More than one state token: only trust the trailing explicit state
        // when it is backed by a distinct trailing word (e.g. PlayPauseButton
        // + pauseButton). A plain play_pause toggle stays ambiguous.
        if stateTokens.count >= 3 {
            let previous = stateTokens[stateTokens.count - 2]
            if last == "pause" && previous == "pause" { return "Playing" }
            if last == "play" && previous == "pause" { return "Paused" }
            if last == "resume" { return "Paused" }
            if last == "play" && previous == "play" { return "Paused" }
        }
        if lower.contains("playpause") || lower.contains("play_pause") || lower.contains("play-pause") {
            return nil
        }
        if last == "pause" { return "Playing" }
        if last == "play" || last == "resume" { return "Paused" }
        return nil
    }
}
