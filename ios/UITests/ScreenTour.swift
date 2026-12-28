#if !ALL_GAMES
import XCTest

/// Goes through every screen and keeps a picture of each, for people to look at.
///
/// It runs only when `SHOTS` names a folder for the pictures.
final class ScreenTour: AppTest {
    override func setUp() async throws {
        try await super.setUp()
        continueAfterFailure = true
        try XCTSkipIf(ProcessInfo.processInfo.environment["SHOTS"] == nil, "no folder for pictures")
    }

    private func both(_ name: String) {
        sleep(1)
        shot(name)
        XCUIDevice.shared.orientation = .landscapeLeft
        sleep(2)
        shot(name + "-wide")
        XCUIDevice.shared.orientation = .portrait
        sleep(2)
    }

    private func library() {
        app.buttons["Library"].firstMatch.tap()
    }

    func testLibraryPageAndTable() {
        launch()
        XCTAssert(app.buttons["Try a game"].waitForExistence(timeout: 30))
        sleep(3)
        both("01-library")
        open("Dodgem")
        both("02-page")
        seat(2, "Person")
        play()
        touch(open)
        both("03-table-picked")
        touch(open)
        app.buttons["More"].tap()
        sleep(1)
        shot("04-more")
        app.buttons["Moves so far"].tap()
        sleep(1)
        shot("05-moves")
        app.buttons["move 0"].tap()
        sleep(1)
        shot("06-recall")
        app.buttons["Back to the game"].tap()
        library()
        // Ends the search, which hides the other games and the buttons at the top.
        app.buttons.matching(NSPredicate(format: "label ==[c] 'close'")).firstMatch.tapIfThere()
        // A wide screen has no such button.
        app.buttons["Clear text"].firstMatch.tapIfThere()
        sleep(1)
        shot("07-continue")
        app.buttons["Settings"].tap()
        sleep(1)
        shot("08-settings")
        app.swipeUp()
        sleep(1)
        shot("09-credits")
    }

    func testTheEndAndSecrets() {
        launch()
        open("Chomp")
        seat(2, "Person")
        play()
        for _ in 0..<60 {
            if app.buttons["Play again"].exists { break }
            touch(open)
        }
        both("10-end")
        library()
        app.searchFields["Search games"].tap()
        app.buttons["Clear text"].firstMatch.tapIfThere()
        app.searchFields["Search games"].tap()
        app.typeText("Banqi")
        app.buttons.matching(NSPredicate(format: "label BEGINSWITH 'Banqi,'")).firstMatch.tap()
        seat(2, "Person")
        app.buttons["Play"].tap()
        sleep(3)
        shot("11-pass")
        app.buttons.matching(NSPredicate(format: "label BEGINSWITH 'I am'")).firstMatch.tap()
        both("12-secret-board")
    }

    func testManyPlayersChoicesAndLongNames() throws {
        let hands = (1...6).map { "(place \"Disc\($0)\" \"Hand\($0)\" count:3)" }.joined(separator: " ")
        let many = """
            (game "The Extraordinarily Long-Winded Parlour Game of the Six Neighbouring Houses"
                (players 6)
                (equipment {(board (square 19)) (piece "Disc" Each) (hand Each)})
                (rules (start {\(hands)})
                    (play (move (from (sites Hand Mover)) (to (sites Empty))))
                    (end (if (no Moves Next) (result Mover Win)))))
            """
        let choices = """
            (game "Many Choices" (players 2)
                (equipment {(board (square 3)) (piece "Disc" Each)})
                (rules
                    (play (or {
                        (move Vote "Draw")
                        (move Vote "Play on")
                        (move Vote "Adjourn until tomorrow")
                        (move Vote "Swap the colours")
                        (move Vote "Count the pieces")
                        (move Add (to (sites Empty)))
                        (move Pass)}))
                    (end (if (is Full) (result Mover Win)))))
            """
        launch(["-resetData", "-openFile", try write("Six.lud", many)])
        XCTAssert(app.buttons["Play"].waitForExistence(timeout: 30))
        sleep(1)
        shot("13-own-page")
        app.buttons["Play"].tap()
        sleep(3)
        touch(open)
        both("14-six-players")
        app.terminate()
        launch(["-resetData", "-openFile", try write("Choices.lud", choices)])
        XCTAssert(app.buttons["Play"].waitForExistence(timeout: 30))
        seat(2, "Person")
        app.buttons["Play"].tap()
        sleep(3)
        both("15-choices")
    }

    func testBigBoardAndMistakes() throws {
        let big = """
            (game "Large Field" (players 2)
                (equipment {(board (square 37)) (piece "Disc" P1) (piece "Cross" P2)})
                (rules (start {(place "Disc1" (sites Bottom)) (place "Cross2" (sites Top))})
                    (play (move Add (to (sites Empty))))
                    (end (if (is Full) (result Mover Win)))))
            """
        launch(["-resetData", "-openFile", try write("Large.lud", big)])
        XCTAssert(app.buttons["Play"].waitForExistence(timeout: 30))
        seat(2, "Person")
        app.buttons["Play"].tap()
        sleep(3)
        shot("16-big")
        app.pinch(withScale: 3, velocity: 2)
        sleep(1)
        shot("17-big-zoomed")
        app.swipeLeft()
        sleep(1)
        shot("18-big-moved")
        XCTAssertEqual(status.label, "Player 1 to move", "zooming and moving made a move")
        app.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.4)).doubleTap()
        sleep(1)
        shot("19-big-whole")
        app.terminate()
        let bad = "(game \"Bad\" (players 2)\n  (equipment {(bored (square 3))})\n  (rules (play (move Add (to)))))"
        launch(["-resetData", "-openFile", try write("Bad.lud", bad)])
        app.buttons["Play"].tap()
        sleep(3)
        shot("20-mistake")
    }

    /// Opens each game that `GAMES` names, separated by `:`, plays two touches and keeps a picture.
    func testNamedGames() throws {
        let names = (ProcessInfo.processInfo.environment["GAMES"] ?? "")
            .split(separator: ":").map(String.init)
        try XCTSkipIf(names.isEmpty, "no games named")
        launch()
        for name in names {
            open(name)
            app.buttons.matching(NSPredicate(format: "label IN {'A friend', 'Friends'}")).firstMatch
                .tapIfThere()
            app.buttons["Play"].tap()
            let pass = app.buttons.matching(NSPredicate(format: "label BEGINSWITH 'I am'")).firstMatch
            if !status.waitForExistence(timeout: 5) { pass.tapIfThere() }
            guard status.waitForExistence(timeout: 30) else {
                shot("game-\(name)-failed")
                app.buttons["close page"].tapIfThere()
                sleep(2)
                continue
            }
            for _ in 0..<2 where open.waitForExistence(timeout: 2) { touch(open) }
            both("game-\(name)")
            library()
        }
    }
}
#endif
