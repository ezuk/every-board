#if !ALL_GAMES
import XCTest

/// What the tests do with the app, by the names a screen reader reads.
@MainActor class AppTest: XCTestCase {
    let app = XCUIApplication()

    override func setUp() async throws {
        continueAfterFailure = false
        XCUIDevice.shared.orientation = .portrait
    }

    /// `TOUR` adds launch arguments, such as `-appearance dark`.
    func launch(_ arguments: [String] = ["-resetData"]) {
        let more = ProcessInfo.processInfo.environment["TOUR"]?.split(separator: " ") ?? []
        app.launchArguments = arguments + more.map(String.init)
        app.launch()
    }

    /// Finds a game in the library, in place of what was searched for before.
    @discardableResult func find(_ name: String) -> XCUIElement {
        let field = app.searchFields["Search games"]
        XCTAssert(field.waitForExistence(timeout: 30))
        app.buttons["Clear text"].firstMatch.tapIfThere()
        takeKeys(field)
        // The end of the line puts the keyboard away.
        field.typeText(name + "\n")
        XCTAssertEqual(field.value as? String, name)
        let named = NSPredicate(format: "label BEGINSWITH %@", name + ",")
        let card = app.buttons.matching(named).firstMatch
        XCTAssert(card.waitForExistence(timeout: 10), "no game called \(name)")
        return card
    }

    /// Taps a field until it takes the keys: a busy machine can lose a tap.
    private func takeKeys(_ field: XCUIElement) {
        let focused = NSPredicate(format: "hasKeyboardFocus == true")
        for _ in 0..<3 {
            field.tap()
            let taken = XCTNSPredicateExpectation(predicate: focused, object: field)
            if XCTWaiter.wait(for: [taken], timeout: 5) == .completed { return }
        }
    }

    /// Opens the settings, from a library that is not being searched.
    func openSettings() {
        let settings = app.buttons["Settings"]
        XCTAssert(settings.waitForExistence(timeout: 30))
        settings.tap()
        XCTAssert(app.navigationBars["Settings"].waitForExistence(timeout: 5))
    }

    /// Finds a game in the library and opens its page.
    func open(_ name: String) {
        find(name).tap()
        XCTAssert(app.buttons["Play"].waitForExistence(timeout: 10))
    }

    /// Changes who makes the moves of a player on a game's page.
    func seat(_ player: Int, _ who: String) {
        let menu = app.buttons["Player \(player)"]
        if !menu.exists {
            let each = app.buttons["Choose for each player"]
            if each.waitForExistence(timeout: 5) {
                reveal(each)
                each.tap()
            }
        }
        reveal(menu)
        menu.tap()
        choose(who)
    }

    /// Taps an entry of the menu that is open. A button of the page may have the same name.
    func choose(_ name: String) {
        let entry = app.collectionViews.buttons[name].firstMatch
        if entry.waitForExistence(timeout: 2) {
            entry.tap()
        } else {
            app.buttons[name].firstMatch.tap()
        }
    }

    func reveal(_ element: XCUIElement) {
        for _ in 0..<30 {
            if element.exists && element.isHittable { return }
            app.swipeUp()
        }
    }

    func play() {
        app.buttons["Play"].tap()
        XCTAssert(status.waitForExistence(timeout: 30))
    }

    var status: XCUIElement { app.staticTexts["status"] }

    func waitForStatus(_ text: String, timeout: TimeInterval = 10) {
        let predicate = NSPredicate(format: "label == %@", text)
        let wait = XCTNSPredicateExpectation(predicate: predicate, object: status)
        XCTAssertEqual(
            XCTWaiter().wait(for: [wait], timeout: timeout), .completed,
            "the status is \(status.label), not \(text)")
    }

    /// The places of the board, as a screen reader goes through them.
    var spots: XCUIElementQuery {
        app.descendants(matching: .any).matching(
            NSPredicate(format: "identifier BEGINSWITH 'spot '"))
    }

    /// The first place that can be chosen.
    var open: XCUIElement {
        spots.matching(NSPredicate(format: "value BEGINSWITH 'can be chosen'")).firstMatch
    }

    func spot(_ label: String) -> XCUIElement {
        spots.matching(NSPredicate(format: "label == %@", label)).firstMatch
    }

    /// A real touch on the screen in the middle of an element.
    func touch(_ element: XCUIElement) {
        guard let middle = middle(of: element) else { return XCTFail("nothing to touch: \(element)") }
        middle.tap()
    }

    /// The middle of an element once it is on the screen. One that is covered can be found too, and
    /// can lie at infinity.
    func middle(of element: XCUIElement, timeout: TimeInterval = 10) -> XCUICoordinate? {
        let end = Date.now.addingTimeInterval(timeout)
        repeat {
            let left = max(end.timeIntervalSinceNow, 0)
            if element.waitForExistence(timeout: left), let frame = try? element.snapshot().frame,
                app.frame.contains(CGPoint(x: frame.midX, y: frame.midY)) {
                return app.coordinate(withNormalizedOffset: .zero)
                    .withOffset(CGVector(dx: frame.midX, dy: frame.midY))
            }
        } while Date.now < end
        return nil
    }

    /// Keeps a picture of the screen in the folder that `SHOTS` names, if it names one.
    func shot(_ name: String) {
        guard let folder = ProcessInfo.processInfo.environment["SHOTS"] else { return }
        let url = URL(filePath: folder).appending(path: "\(name).png")
        try? XCUIScreen.main.screenshot().pngRepresentation.write(to: url)
    }

    /// Writes a file that the app can open.
    func write(_ name: String, _ text: String) throws -> String {
        let folder = FileManager.default.temporaryDirectory.appending(path: UUID().uuidString)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        let url = folder.appending(path: name)
        try Data(text.utf8).write(to: url)
        return url.path
    }
}

extension XCUIElement {
    func tapIfThere() {
        if exists { tap() }
    }
}

/// A small game of placing, of a kind the engine plays.
let ownGame = """
    (game "Corner Race" (players 2)
        (equipment {(board (square 3)) (piece "Disc" P1) (piece "Cross" P2)})
        (rules (play (move Add (to (sites Empty)))) (end (if (is Full) (result Mover Win)))))
    """

final class PlayTests: AppTest {
    /// Chomp always ends, because every move eats at least one square.
    func testAWholeGameByTouch() {
        launch()
        open("Chomp")
        seat(2, "Person")
        play()
        for turn in 0..<60 {
            if app.buttons["Play again"].exists { break }
            XCTAssert(open.waitForExistence(timeout: 10), "nothing to do on turn \(turn)")
            touch(open)
        }
        XCTAssert(app.buttons["Play again"].waitForExistence(timeout: 5))
        XCTAssert(status.label.contains("wins"), status.label)
        app.buttons["Play again"].tap()
        XCTAssert(open.waitForExistence(timeout: 10))
    }

    func testOnlyWhatIsOnTheScreenIsTouched() {
        launch()
        XCTAssert(app.searchFields["Search games"].waitForExistence(timeout: 30))
        XCTAssertNil(middle(of: app.buttons["Undo"], timeout: 1))
        XCTAssertNotNil(middle(of: app.searchFields["Search games"], timeout: 1))
    }

    func testAGameAgainstTheComputerAndUndo() {
        launch()
        open("Dodgem")
        play()
        waitForStatus("Your move")
        touch(open)
        touch(open)
        // The computer answers.
        waitForStatus("Your move", timeout: 30)
        XCTAssert(app.buttons["Undo"].isEnabled)
        app.buttons["Undo"].tap()
        XCTAssert(app.buttons["Redo"].waitForExistence(timeout: 5))
        XCTAssert(app.buttons["Redo"].isEnabled)
        app.buttons["Redo"].tap()
        waitForStatus("Your move", timeout: 30)
    }

    func testTheComputerIsStopped() {
        launch(["-resetData", "-thinkSeconds", "60"])
        open("Dodgem")
        play()
        touch(open)
        touch(open)
        waitForStatus("Player 2 to move")
        XCTAssert(app.activityIndicators.firstMatch.waitForExistence(timeout: 5))
        app.buttons["Undo"].tap()
        waitForStatus("Your move", timeout: 3)
        app.buttons["Library"].tap()
        XCTAssert(app.searchFields["Search games"].waitForExistence(timeout: 3))
    }

    func testAGameGoesOnAfterTheAppWasEnded() {
        launch()
        open("Dodgem")
        seat(2, "Person")
        play()
        touch(open)
        touch(open)
        waitForStatus("Player 2 to move")
        let before = spots.allElementsBoundByIndex.map(\.label).sorted()
        app.terminate()
        launch([])
        waitForStatus("Player 2 to move", timeout: 30)
        XCTAssertEqual(spots.allElementsBoundByIndex.map(\.label).sorted(), before)
        app.buttons["Library"].tap()
        let resume = app.buttons.matching(NSPredicate(format: "label BEGINSWITH 'Continue'"))
        XCTAssert(resume.firstMatch.waitForExistence(timeout: 5))
    }

    func testMovesRulesAndPlayers() {
        launch()
        open("Dodgem")
        seat(2, "Person")
        play()
        touch(open)
        touch(open)
        waitForStatus("Player 2 to move")
        app.buttons["More"].tap()
        app.buttons["Moves so far"].tap()
        XCTAssert(app.buttons["move 1"].waitForExistence(timeout: 5))
        app.buttons["move 0"].tap()
        XCTAssert(app.buttons["Back to the game"].waitForExistence(timeout: 5))
        XCTAssertFalse(app.buttons["Undo"].exists)
        app.buttons["Back to the game"].tap()
        app.buttons["Rules"].tap()
        XCTAssert(app.navigationBars["Rules"].waitForExistence(timeout: 5))
        app.buttons["Done"].tap()
        app.buttons["More"].tap()
        app.buttons["Restart"].tap()
        // The game goes on until the player has said that its moves may go.
        XCTAssert(app.staticTexts["The moves so far will be lost."].waitForExistence(timeout: 5))
        XCTAssertEqual(status.label, "Player 2 to move")
        app.buttons["Restart"].firstMatch.tap()
        waitForStatus("Player 1 to move")
    }

    /// Screen readers go through the table and never through the library behind it.
    func testOnlyTheTableIsReadWhileAGameIsPlayed() throws {
        launch()
        open("Dodgem")
        play()
        XCTAssert(open.waitForExistence(timeout: 10))
        var names: [String] = []
        func walk(_ part: any XCUIElementSnapshot) {
            names += [part.identifier, part.label]
            part.children.forEach(walk)
        }
        walk(try app.snapshot())
        XCTAssert(names.contains("status") && names.contains("Undo") && names.contains("More"))
        XCTAssert(names.contains { $0.hasPrefix("spot ") })
        XCTAssertFalse(names.contains { $0.hasPrefix("game ") || $0 == "Search games" })
    }

    func testOptionsChangeTheBoard() {
        launch()
        open("Dodgem")
        let size = app.buttons["Board Size"]
        reveal(size)
        XCTAssertEqual(size.value as? String, "3x3")
        shot("options-before")
        size.tap()
        sleep(1)
        shot("options-menu")
        app.buttons["4x4"].tap()
        XCTAssertEqual(size.value as? String, "4x4")
        seat(2, "Person")
        play()
        // Three cars each on the larger board, instead of two.
        let cars = spots.matching(NSPredicate(format: "label BEGINSWITH 'Player '"))
        XCTAssert(cars.firstMatch.waitForExistence(timeout: 5))
        XCTAssertEqual(cars.count, 6)
        shot("dodgem-4x4")
    }
}

final class ChoiceTests: AppTest {
    private var choice: XCUIElement {
        app.buttons.matching(NSPredicate(format: "identifier BEGINSWITH 'choice '")).firstMatch
    }

    /// The choices that come after a touch make the board smaller once and not again.
    func testTheBoardStaysInPlaceWhileChoicesComeAndGo() {
        launch()
        open("Sudoku")
        play()
        touch(open)
        XCTAssert(choice.waitForExistence(timeout: 10))
        let before = spots.firstMatch.frame
        choice.tap()
        XCTAssert(choice.waitForNonExistence(timeout: 10))
        XCTAssertEqual(spots.firstMatch.frame, before)
        XCTAssert(app.buttons["Undo"].isEnabled)
    }

    /// A list of choices scrolls in its own place, above the buttons at the bottom.
    func testChoicesNeverCoverTheButtons() {
        launch()
        open("Sudoku")
        play()
        touch(open)
        for side in [UIDeviceOrientation.portrait, .landscapeLeft] {
            XCUIDevice.shared.orientation = side
            XCTAssert(choice.waitForExistence(timeout: 10))
            let list = app.scrollViews.containing(.button, identifier: choice.identifier).firstMatch
            XCTAssertLessThanOrEqual(list.frame.maxY, app.buttons["Undo"].frame.minY)
            XCTAssertGreaterThanOrEqual(list.frame.minY, status.frame.maxY)
            XCTAssertGreaterThan(list.frame.height, 100)
        }
        XCUIDevice.shared.orientation = .portrait
    }
}

final class SearchFieldTests: AppTest {
    /// The search field takes a new text after a game's page and after a game.
    func testSearchingAgain() {
        launch()
        open("Dodgem")
        app.buttons["close page"].tap()
        find("Banqi").tap()
        play()
        app.buttons["Library"].firstMatch.tap()
        find("Oware")
    }
}

final class RotationTests: AppTest {
    /// On the largest phones the page moves from a sheet to beside the library and back.
    func testAPageStaysOpenWhenTheDeviceIsTurned() {
        launch()
        open("Dodgem")
        XCUIDevice.shared.orientation = .landscapeLeft
        XCTAssert(app.buttons["Play"].waitForExistence(timeout: 10))
        XCUIDevice.shared.orientation = .portrait
        XCTAssert(app.buttons["Play"].waitForExistence(timeout: 10))
        let start = Date()
        play()
        // A touch waits a minute for an animation that never ends.
        XCTAssertLessThan(Date().timeIntervalSince(start), 60, "Something keeps moving")
        XCUIDevice.shared.orientation = .landscapeLeft
        waitForStatus("Your move")
        // The board stays on the screen.
        let window = app.windows.firstMatch.frame
        for place in spots.allElementsBoundByIndex {
            XCTAssert(window.contains(place.frame), "\(place.label) is off the screen")
        }
        XCUIDevice.shared.orientation = .portrait
    }
}

final class FileTests: AppTest {
    func testAFileOfThePlayer() throws {
        let file = try write("Corner.lud", ownGame)
        launch(["-resetData", "-openFile", file])
        XCTAssert(app.staticTexts["Corner Race"].waitForExistence(timeout: 30))
        seat(2, "Person")
        play()
        touch(spot("B2, empty"))
        waitForStatus("Player 2 to move")
        XCTAssert(spot("Player 1 disc on B2").exists)
    }

    /// Fingers that zoom and move a large board never touch it.
    func testZoomingAndMovingABoardMakesNoMove() throws {
        let large = ownGame.replacingOccurrences(of: "(square 3)", with: "(square 25)")
        launch(["-resetData", "-openFile", try write("Large.lud", large)])
        XCTAssert(app.buttons["Play"].waitForExistence(timeout: 30))
        seat(2, "Person")
        play()
        let middle = spot("M13, empty")
        XCTAssert(middle.waitForExistence(timeout: 10))
        let before = middle.frame
        app.pinch(withScale: 3, velocity: 2)
        XCTAssert(middle.waitForExistence(timeout: 10))
        let zoomed = middle.frame
        XCTAssertGreaterThan(zoomed.width, before.width * 1.5)
        let centre = app.coordinate(withNormalizedOffset: .zero)
            .withOffset(CGVector(dx: before.midX, dy: before.midY))
        centre.press(forDuration: 0.05, thenDragTo: centre.withOffset(CGVector(dx: -60, dy: 40)))
        XCTAssert(middle.waitForExistence(timeout: 10))
        XCTAssertEqual(middle.frame.width, zoomed.width, accuracy: 1)
        XCTAssertLessThan(middle.frame.midX, zoomed.midX - 30)
        XCTAssertGreaterThan(middle.frame.midY, zoomed.midY + 15)
        XCTAssertEqual(status.label, "Player 1 to move")
        XCTAssertFalse(app.buttons["Undo"].isEnabled)
        centre.doubleTap()
        XCTAssert(middle.waitForExistence(timeout: 10))
        XCTAssertEqual(middle.frame.midX, before.midX, accuracy: 1)
        XCTAssertFalse(app.buttons["Undo"].isEnabled)
        // A touch on the whole board still counts.
        touch(middle)
        waitForStatus("Player 2 to move")

        // A touch on the zoomed and moved board means the place under the finger.
        app.pinch(withScale: 3, velocity: 2)
        let near = spot("N13, empty")
        XCTAssert(near.waitForExistence(timeout: 10))
        XCTAssertGreaterThan(near.frame.width, before.width * 1.5)
        touch(near)
        waitForStatus("Player 1 to move")
        XCTAssert(spot("Player 2 cross on N13").exists)
    }

    func testAMistakeInAFileIsShownWithItsLine() throws {
        let bad = "(game \"Bad\" (players 2)\n  (equipment {(bored (square 3))})\n  (rules (play (move Add (to)))))"
        let file = try write("Bad.lud", bad)
        launch(["-resetData", "-openFile", file])
        let failure = app.descendants(matching: .any).matching(identifier: "failure").firstMatch
        XCTAssert(failure.waitForExistence(timeout: 30))
        XCTAssertFalse(app.buttons["Play"].exists)
        XCTAssert(failure.label.contains("Bad.lud, line 2"), failure.label)
        XCTAssert(failure.label.contains("bored"), failure.label)
    }

    /// No game of the collection counts phases, so the engine leaves it out.
    func testAGameThatNeedsMoreSaysSo() throws {
        let odd = ownGame.replacingOccurrences(
            of: "(is Full)", with: "(= (count Phases) 1)")
        launch(["-resetData", "-openFile", try write("Odd.lud", odd)])
        let play = app.buttons["Play"]
        XCTAssert(play.waitForExistence(timeout: 30))
        play.tap()
        let failure = app.descendants(matching: .any).matching(identifier: "failure").firstMatch
        XCTAssert(failure.waitForExistence(timeout: 30))
        XCTAssert(failure.label.contains("does not support"), failure.label)
        // More files would not help.
        XCTAssertFalse(app.buttons["Add definition files"].exists)
    }

    func testAFileWithoutItsDefinitionsAsksForThem() throws {
        let text = ownGame.replacingOccurrences(of: "(players 2)", with: "(\"Two Of Us\")")
        launch(["-resetData", "-openFile", try write("Alone.lud", text)])
        XCTAssert(app.buttons["Add definition files"].waitForExistence(timeout: 30))
        let failure = app.descendants(matching: .any).matching(identifier: "failure").firstMatch
        XCTAssert(failure.label.contains("Two Of Us"), failure.label)
    }

    func testAFileReachesAPlayerWhoIsElsewhere() throws {
        let file = try write("Corner.lud", ownGame)
        launch(["-resetData", "-openFile", file, "-openAfter", "10"])
        let settings = app.buttons["Settings"]
        XCTAssert(settings.waitForExistence(timeout: 30))
        settings.tap()
        XCTAssert(app.navigationBars["Settings"].waitForExistence(timeout: 5))
        XCTAssert(app.staticTexts["Corner Race"].waitForExistence(timeout: 20))
        XCTAssert(app.buttons["Play"].isHittable)
    }
}
#endif
