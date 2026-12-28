#if !ALL_GAMES
import XCTest

private let fixtures = URL(filePath: #filePath)
    .deletingLastPathComponent().appending(path: "../../fixtures").standardizedFileURL

/// The win and the draw of the demonstration, by real touches on the board.
final class DemonstrationByTouchTests: AppTest {
    private struct Turn: Decodable {
        var kind: String
        var index: Int?
        var legal: [Legal]?
        struct Legal: Decodable { var to: Int }
    }

    /// The names of the places of a trace of Four Stones, in the order they were played.
    private func moves(_ name: String) throws -> [String] {
        let url = fixtures.appending(path: "traces/own/\(name).jsonl")
        return try String(contentsOf: url, encoding: .utf8).split(separator: "\n").compactMap {
            let turn = try JSONDecoder().decode(Turn.self, from: Data($0.utf8))
            guard turn.kind == "turn", let legal = turn.legal, let index = turn.index else {
                return nil
            }
            let site = legal[index].to
            // A move to nowhere is the pass of a player who cannot move.
            if site < 0 { return "Pass" }
            return String(UnicodeScalar(UInt8(65 + site % 4))) + "\(site / 4 + 1)"
        }
    }

    func testAWinAndADraw() throws {
        let game = fixtures.appending(path: "games/Four Stones.lud").path
        for (trace, ending) in [("Four Stones 1", "Player 2 wins"), ("Four Stones 2", "Draw")] {
            launch(["-resetData", "-openFile", game])
            XCTAssert(app.staticTexts["Four Stones"].waitForExistence(timeout: 30))
            seat(2, "Person")
            play()
            for name in try moves(trace) {
                touch(name == "Pass" ? app.buttons["Pass"] : spot("\(name), empty"))
            }
            waitForStatus(ending)
            shot(trace)
            app.terminate()
        }
    }
}

/// What a player finds and does around a game.
final class PlayerTests: AppTest {
    func testTryAGame() {
        launch()
        let button = app.buttons["Try a game"]
        XCTAssert(button.waitForExistence(timeout: 30))
        button.tap()
        XCTAssert(status.waitForExistence(timeout: 30))
        XCTAssert(open.waitForExistence(timeout: 10))
    }

    /// The settings say how undo works, what stays on the device, and whose work Ludii is.
    func testCreditsAndWhatStaysOnTheDevice() {
        launch()
        openSettings()
        for words in [
            "Undo takes back your last move. Against the computer, its reply goes too.",
            "Nothing leaves this device.", "Ludii is an initiative by Cameron Browne 2017-2023",
            "The authors of Ludii have not made or endorsed this app.",
            "Attribution-NonCommercial-NoDerivatives 4.0 licence",
        ] {
            let text = app.descendants(matching: .any)
                .matching(NSPredicate(format: "label CONTAINS %@", words)).firstMatch
            for _ in 0..<5 where !text.exists { app.swipeUp() }
            XCTAssert(text.waitForExistence(timeout: 5), "the settings do not say: \(words)")
        }
        app.buttons["Done"].tap()
        open("Dodgem")
        let author = app.descendants(matching: .any).matching(
            NSPredicate(format: "label CONTAINS 'Colin Vout'")).firstMatch
        for _ in 0..<20 where !author.exists { app.swipeUp() }
        XCTAssert(author.exists, "the author of Dodgem is not named")
    }

    /// The text of a game is pasted in place of a file.
    func testPastingAGame() {
        launch()
        let paste = app.buttons["Paste a game"]
        XCTAssert(paste.waitForExistence(timeout: 30))
        paste.tap()
        let field = app.textViews["Game text"]
        XCTAssert(field.waitForExistence(timeout: 5))
        XCTAssertFalse(app.buttons["Open"].isEnabled)
        field.tap()
        // Quotes have to arrive as they are typed, or the text is not a game.
        field.typeText(ownGame)
        app.buttons["Open"].tap()
        XCTAssert(app.staticTexts["Corner Race"].waitForExistence(timeout: 30))
        seat(2, "Person")
        play()
        touch(spot("B2, empty"))
        waitForStatus("Player 2 to move")
    }

    /// In a game with secrets the board is not there while the device changes hands.
    func testPassingTheDevice() {
        launch()
        open("Iterated Prisoners Dilemma")
        seat(2, "Person")
        app.buttons["Play"].tap()
        let first = app.buttons["I am Player 1"]
        XCTAssert(first.waitForExistence(timeout: 30))
        XCTAssertEqual(spots.count, 0)
        XCTAssertFalse(status.exists)
        first.tap()
        XCTAssert(status.waitForExistence(timeout: 10))
        XCTAssert(spots.firstMatch.waitForExistence(timeout: 10))
        let choice = app.buttons.matching(
            NSPredicate(format: "identifier BEGINSWITH 'choice '")).firstMatch
        if choice.exists { choice.tap() } else { touch(open) }
        XCTAssert(app.buttons["I am Player 2"].waitForExistence(timeout: 10))
        XCTAssertEqual(spots.count, 0)
    }

    func testTouchingAPickedPieceAgainLetsItGo() {
        launch()
        open("Dodgem")
        seat(2, "Person")
        play()
        XCTAssert(open.waitForExistence(timeout: 10))
        let pieces = spots.allElementsBoundByIndex.filter { $0.value as? String == "can be chosen" }
        let piece = spot(pieces[0].label)
        touch(piece)
        let picked = spots.matching(NSPredicate(format: "selected == true"))
        XCTAssert(picked.firstMatch.waitForExistence(timeout: 5))
        touch(piece)
        XCTAssert(picked.firstMatch.waitForNonExistence(timeout: 5))
        XCTAssertEqual(status.label, "Player 1 to move")
        XCTAssertFalse(app.buttons["Undo"].isEnabled)
    }

    /// Markup and addresses in a file are words to show and nothing else.
    func testAHostileFileIsShownAsText() throws {
        let hostile = """
            (game "<script>alert(1)</script>" (players 2)
                (equipment {(board (square 3)) (piece "Disc" Each)})
                (rules (play (move Add (to (sites Empty)))) (end (if (is Full) (result Mover Win)))))
            (metadata (info {
                (description "[press](javascript:alert(1)) <img src=x onerror=alert(1)>")
                (rules "![](file:///etc/passwd) **bold**")
                (source "javascript:alert(1)")
                (source "tel:123 and file:///etc/hosts")
            }))
            """
        launch(["-resetData", "-openFile", try write("Hostile.lud", hostile)])
        XCTAssert(app.staticTexts["<script>alert(1)</script>"].waitForExistence(timeout: 30))
        for text in ["[press](javascript:alert(1))", "**bold**", "javascript:alert(1)"] {
            let shown = app.staticTexts.matching(NSPredicate(format: "label CONTAINS %@", text))
            for _ in 0..<10 where !shown.firstMatch.exists { app.swipeUp() }
            XCTAssert(shown.firstMatch.exists, "\(text) is not shown as it is")
        }
        XCTAssertEqual(app.links.count, 0)
        XCTAssertFalse(app.descendants(matching: .any).matching(identifier: "failure").firstMatch.exists)
        play()
    }

    /// A file that the system hands over, as the Files app and the share sheet do.
    func testAFileHandedOverByTheSystem() throws {
        let file = try write("Handed.lud", ownGame)
        launch()
        XCTAssert(app.searchFields["Search games"].waitForExistence(timeout: 30))
        XCUIDevice.shared.system.open(URL(filePath: file))
        let springboard = XCUIApplication(bundleIdentifier: "com.apple.springboard")
        springboard.buttons["Open"].firstMatch.tapIfThere()
        XCTAssert(app.staticTexts["Corner Race"].waitForExistence(timeout: 20))
    }

    func testStoppingAGameThatIsSetUp() throws {
        let endless = """
            (game "Endless Setup" (players 2)
                (equipment {(board (square 3)) (piece "Disc" Each)})
                (rules (play (forEach Value min:0 max:100000 (forEach Value min:0 max:100000
                        (move Add (to (sites Empty) if:False)))))
                    (end (if (is Full) (result Mover Win)))))
            """
        launch(["-resetData", "-openFile", try write("Endless.lud", endless)])
        let playButton = app.buttons["Play"]
        XCTAssert(playButton.waitForExistence(timeout: 30))
        playButton.tap()
        let cancel = app.buttons["Cancel"]
        XCTAssert(cancel.waitForExistence(timeout: 5))
        cancel.tap()
        XCTAssert(playButton.waitForExistence(timeout: 3))
        XCTAssertFalse(app.descendants(matching: .any).matching(identifier: "failure").firstMatch.exists)
    }

    /// A file that takes for ever to read is closed, and the next game is there at once.
    func testClosingAFileThatIsStillRead() throws {
        let line = String(repeating: "x ", count: 1000)
        let endless = "(game \"Endless Text\" (\"D0\"))"
            + (0..<400).map { "(define \"D\($0)\" { (\"D\($0 + 1)\") \(line)})" }.joined()
        launch(["-resetData", "-openFile", try write("Endless.lud", endless)])
        let close = app.buttons["close page"]
        XCTAssert(close.waitForExistence(timeout: 30))
        sleep(1)
        close.tap()
        open("Dodgem")
        XCTAssert(app.buttons["Just watch"].waitForExistence(timeout: 10), "the game is not read")
    }

    /// The computer is at work when the app goes away, and begins again when it comes back.
    func testLeavingTheAppAndRestartingWhileTheComputerThinks() {
        launch(["-resetData", "-thinkSeconds", "8"])
        open("Dodgem")
        play()
        touch(open)
        touch(open)
        waitForStatus("Player 2 to move")
        let thinking = app.activityIndicators.firstMatch
        XCTAssert(thinking.waitForExistence(timeout: 5))
        XCUIDevice.shared.press(.home)
        XCTAssert(app.wait(for: .runningBackground, timeout: 10))
        // Longer than the computer takes.
        sleep(12)
        app.activate()
        XCTAssert(app.wait(for: .runningForeground, timeout: 10))
        XCTAssert(thinking.waitForExistence(timeout: 3))
        XCTAssertEqual(status.label, "Player 2 to move")

        app.buttons["More"].tap()
        app.buttons["Restart"].tap()
        XCTAssert(app.staticTexts["The moves so far will be lost."].waitForExistence(timeout: 5))
        app.buttons["Restart"].firstMatch.tap()
        waitForStatus("Your move", timeout: 3)
        XCTAssertFalse(app.buttons["Undo"].isEnabled)
    }
}

/// What a player who does not see well, or not at all, needs of the screens.
final class AccessibilityTests: AppTest {
    /// The system's own check of what is on the screen, and the size of what can be pressed.
    private func audit(_ screen: String) throws {
        // A sheet or a page that is still sliding in would be judged half drawn.
        sleep(2)
        shot("audit-\(screen)")
        let window = app.windows.firstMatch.frame
        // What lies under the button at the foot of a page cannot be seen.
        let play = app.buttons["Play"]
        let foot = screen == "page" && play.exists ? play.frame.minY - 12 : window.maxY
        let bars = app.navigationBars.allElementsBoundByIndex.map(\.frame)
        func inABar(_ frame: CGRect) -> Bool {
            bars.contains { $0.contains(CGPoint(x: frame.midX, y: frame.midY)) }
        }
        // Text sizes are tried by the test below: this kind of check also faults the headers and
        // buttons that the system draws itself. Colours are checked by sum in `ColourTests`: the
        // contrast check of the simulator faults near black on the pale ground of the library.
        try app.performAccessibilityAudit(for: .all.subtracting([.dynamicType, .contrast])) {
            issue in
            // The system draws its search field and its navigation bars, and an issue that
            // names no element cannot be looked into.
            let ignored = issue.element.map {
                $0.label == "Search games" || inABar($0.frame) || $0.frame.maxY > foot
            } ?? true
            print("AUDIT \(screen): \(ignored ? "ignored " : "")\(issue.compactDescription) "
                + "\(issue.element?.label ?? "-")")
            return ignored
        }
        // Every button of the app's own is large enough for a finger. The system draws those of a
        // navigation bar, and says they are smaller than what they answer to.
        for button in app.buttons.allElementsBoundByIndex where button.isHittable {
            let frame = button.frame
            guard window.contains(frame), !inABar(frame), !button.identifier.hasPrefix("spot ")
            else { continue }
            if frame.height < 43.5 || frame.width < 43.5 {
                print("SMALL \(screen): \(button.label) \(frame.width) x \(frame.height)")
                XCTFail("\(button.label) on the \(screen) is \(frame.width) by \(frame.height)")
            }
        }
    }

    func testTheScreensPassTheAudit() throws {
        continueAfterFailure = true
        launch()
        XCTAssert(app.searchFields["Search games"].waitForExistence(timeout: 30))
        try audit("library")
        openSettings()
        try audit("settings")
        app.buttons["Done"].tap()
        open("Dodgem")
        try audit("page")
        seat(2, "Person")
        play()
        XCTAssert(open.waitForExistence(timeout: 10))
        try audit("table")
    }

    /// The largest text of the system, and the dark.
    func testAGameWithTheLargestTextInTheDark() {
        launch([
            "-resetData", "-appearance", "dark", "-UIPreferredContentSizeCategoryName",
            "UICTContentSizeCategoryAccessibilityXXXL",
        ])
        XCTAssert(app.searchFields["Search games"].waitForExistence(timeout: 30))
        shot("large-library")
        openSettings()
        shot("large-settings")
        app.buttons["Done"].tap()
        open("Dodgem")
        shot("large-page")
        seat(2, "Person")
        play()
        touch(open)
        touch(open)
        waitForStatus("Player 2 to move")
        shot("large-table")
        let window = app.windows.firstMatch.frame
        for element in [status, app.buttons["Undo"], app.buttons["More"]] {
            XCTAssert(element.isHittable && window.contains(element.frame), "\(element.label)")
        }
        for place in spots.allElementsBoundByIndex {
            XCTAssert(window.contains(place.frame), "\(place.label) is off the screen")
        }
    }
}
#endif
