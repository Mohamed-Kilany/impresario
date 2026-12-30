import XCTest
@testable import AgentCore

final class NowPlayingUIHeuristicsTests: XCTestCase {
    func testControlLabelsImplyPlaybackState() {
        let pause = NowPlayingUIHeuristics.snapshot(controls: [(label: "Pause", identifier: "")])
        XCTAssertEqual(pause?.suggestedState, "Playing")
        XCTAssertEqual(pause?.playPauseLabel, "Pause")
        XCTAssertEqual(pause?.hasControls, true)

        let play = NowPlayingUIHeuristics.snapshot(controls: [(label: "Play", identifier: "")])
        XCTAssertEqual(play?.suggestedState, "Paused")

        let resume = NowPlayingUIHeuristics.snapshot(controls: [(label: "Resume", identifier: "")])
        XCTAssertEqual(resume?.suggestedState, "Paused")

        let ambiguous = NowPlayingUIHeuristics.snapshot(controls: [(label: "Play/Pause", identifier: "playPause")])
        XCTAssertNil(ambiguous)

        let playNext = NowPlayingUIHeuristics.snapshot(controls: [(label: "Play next", identifier: "")])
        XCTAssertNil(playNext)
    }

    func testIdentifiersFallBackWhenLabelIsEmpty() {
        let pause = NowPlayingUIHeuristics.snapshot(controls: [(label: "", identifier: "player_pause_button")])
        XCTAssertEqual(pause?.suggestedState, "Playing")
        let play = NowPlayingUIHeuristics.snapshot(controls: [(label: "", identifier: "btn_play")])
        XCTAssertEqual(play?.suggestedState, "Paused")
        let toggle = NowPlayingUIHeuristics.snapshot(controls: [(label: "", identifier: "play_pause_button")])
        XCTAssertNil(toggle)
        let stcPause = NowPlayingUIHeuristics.snapshot(
            controls: [(label: "", identifier: "jawwy.PlayPauseButton.pauseButton")]
        )
        XCTAssertEqual(stcPause?.suggestedState, "Playing")
        let stcPlay = NowPlayingUIHeuristics.snapshot(
            controls: [(label: "", identifier: "jawwy.PlayPauseButton.playButton")]
        )
        XCTAssertEqual(stcPlay?.suggestedState, "Paused")
        let bareToggle = NowPlayingUIHeuristics.snapshot(controls: [(label: "", identifier: "playPause")])
        XCTAssertNil(bareToggle)
    }

    func testTimeValuesParseElapsedAndDuration() {
        XCTAssertEqual(NowPlayingUIHeuristics.parseTimes(in: "1:23 of 45:10"), [83, 2710])
        XCTAssertEqual(NowPlayingUIHeuristics.parseTimes(in: "1:02:03"), [3723])
        XCTAssertEqual(NowPlayingUIHeuristics.parseTimes(in: "-0:30"), [])
        XCTAssertEqual(NowPlayingUIHeuristics.parseTimes(in: "03:00 AM - 03:00 AM"), [])

        let slider = NowPlayingUIHeuristics.snapshot(
            controls: [],
            texts: [],
            sliders: ["1:23 of 45:10"]
        )
        XCTAssertEqual(slider?.elapsedSeconds, 83)
        XCTAssertEqual(slider?.durationSeconds, 2710)
        XCTAssertEqual(slider?.hasControls, true)

        let labels = NowPlayingUIHeuristics.snapshot(
            controls: [],
            texts: ["0:12", "1:00"],
            sliders: []
        )
        XCTAssertEqual(labels?.elapsedSeconds, 12)
        XCTAssertEqual(labels?.durationSeconds, 60)

        let duplicate = NowPlayingUIHeuristics.snapshot(
            controls: [],
            texts: ["0:12"],
            sliders: ["0:12"]
        )
        XCTAssertEqual(duplicate?.elapsedSeconds, 12)
        XCTAssertNil(duplicate?.durationSeconds)
    }
}
