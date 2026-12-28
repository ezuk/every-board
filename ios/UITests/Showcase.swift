#if !ALL_GAMES
import XCTest

/// Pictures for a showcase, taken from tables where the computer has played.
///
/// It runs only when `SHOWCASE` names a folder for the pictures. `tools/showcase/iphone.sh` runs it.
final class Showcase: AppTest {
    private var folder: String { env("SHOWCASE") ?? "" }

    private func env(_ name: String) -> String? {
        ProcessInfo.processInfo.environment[name]
    }

    override func setUp() async throws {
        try await super.setUp()
        continueAfterFailure = true
        try XCTSkipIf(env("SHOWCASE") == nil, "no folder for pictures")
    }

    private func keep(_ name: String) {
        sleep(2)
        let url = URL(filePath: folder).appending(path: "\(name).png")
        try? XCUIScreen.main.screenshot().pngRepresentation.write(to: url)
    }

    private func wide(_ name: String) {
        XCUIDevice.shared.orientation = .landscapeLeft
        sleep(2)
        keep(name)
        XCUIDevice.shared.orientation = .portrait
        sleep(2)
    }

    private var seatMenus: XCUIElementQuery {
        app.buttons.matching(NSPredicate(format: "value == 'Person' OR value == 'Computer'"))
    }

    /// Gives every seat of a game's page to the computer, or to a person.
    private func seatAll(_ who: String) {
        let each = app.buttons["Choose for each player"]
        if each.waitForExistence(timeout: 5), !app.buttons["Player 1"].exists {
            reveal(each)
            each.tap()
        }
        for number in 1...8 {
            let menu = app.buttons["Player \(number)"]
            for _ in 0..<6 where !menu.exists { app.swipeUp() }
            if !menu.exists { break }
            reveal(menu)
            if menu.value as? String != who {
                menu.tap()
                choose(who)
            }
        }
    }

    /// Changes the seats at the table: the first `count` of them, or all.
    private func seats(_ who: String, count: Int = 8) {
        app.buttons["More"].tap()
        // The library behind the table has a button of the same name, higher up.
        sleep(1)
        let items = app.buttons.matching(identifier: "Players").allElementsBoundByIndex
            .filter { app.frame.intersects($0.frame) }
        if let item = items.max(by: { $0.frame.minY < $1.frame.minY }) { touch(item) }
        XCTAssert(app.navigationBars["Players"].waitForExistence(timeout: 10))
        sleep(1)
        for number in 0..<min(count, seatMenus.count) {
            let menu = seatMenus.element(boundBy: number)
            if menu.value as? String != who {
                if !menu.isHittable { app.swipeUp() }
                menu.tap()
                app.buttons[who].firstMatch.tap()
            }
        }
        app.buttons["Done"].tap()
    }

    private var working: XCUIElement { app.activityIndicators.firstMatch }

    /// Waits until the computer has made its moves and a person is to move.
    private func rest() {
        for _ in 0..<60 {
            sleep(1)
            if !working.exists { return }
        }
    }

    private var pass: XCUIElement {
        app.buttons.matching(NSPredicate(format: "label BEGINSWITH 'I am'")).firstMatch
    }

    /// Opens a game with the computer in every seat and starts it.
    private func start(_ name: String, arguments: [String] = []) {
        launch(["-resetData", "-thinkSeconds", env("THINK") ?? "1"] + arguments)
        open(name)
        seatAll("Computer")
        app.buttons["Play"].tap()
        XCTAssert(status.waitForExistence(timeout: 90))
    }

    /// Lets the computer play for some seconds, then gives the first seat to a person.
    private func playFor(_ seconds: Int) {
        let end = Date().addingTimeInterval(TimeInterval(seconds))
        while Date() < end && !app.buttons["Play again"].exists { sleep(1) }
        if app.buttons["Play again"].exists { return }
        seats("Person", count: 1)
        rest()
    }

    /// `SCENE` is `name|file|seconds,seconds`: a picture after each stretch of play.
    func testScene() throws {
        let parts = (env("SCENE") ?? "").split(separator: "|").map(String.init)
        try XCTSkipIf(parts.count != 3, "no scene named")
        let stops = parts[2].split(separator: ",").compactMap { Int($0) }
        start(parts[0])
        for (index, seconds) in stops.enumerated() {
            if index > 0 { seats("Computer") }
            playFor(seconds)
            keep("\(parts[1])-\(index + 1)")
            if app.buttons["Play again"].exists { break }
        }
        if env("WIDE") != nil { wide("\(parts[1])-wide") }
    }

    /// `PICK` is `name|file|seconds`: a piece with the most places to go to, after some play.
    func testPicked() throws {
        let parts = (env("PICK") ?? "").split(separator: "|").map(String.init)
        try XCTSkipIf(parts.count != 3, "no game named")
        start(parts[0])
        playFor(Int(parts[2]) ?? 10)
        keep("\(parts[1])-before")
        let chosen = NSPredicate(format: "value BEGINSWITH 'can be chosen'")
        let choosable = spots.matching(chosen).allElementsBoundByIndex.map(\.label)
        var best = ("", 0)
        for label in choosable where !label.hasSuffix(", empty") {
            touch(spot(label))
            let targets = spots.matching(chosen).count
            if targets > best.1 { best = (label, targets) }
            // A second touch lets go of it.
            touch(spot(label))
        }
        print("PICKED \(best)")
        touch(spot(best.0))
        keep("\(parts[1])-picked")
    }

    /// The pictures that are already on the table of the last run, in the dark look or on its side.
    func testResumed() throws {
        let name = env("RESUMED") ?? ""
        try XCTSkipIf(name.isEmpty, "no file named")
        launch(["-thinkSeconds", "1"] + (env("LOOK")?.split(separator: " ").map(String.init) ?? []))
        XCTAssert(status.waitForExistence(timeout: 60))
        sleep(2)
        keep(name)
        if env("WIDE") != nil { wide("\(name)-wide") }
        if env("LIBRARY") != nil {
            app.buttons["Library"].firstMatch.tap()
            app.buttons["Clear text"].firstMatch.tapIfThere()
            app.buttons.matching(NSPredicate(format: "label ==[c] 'close'")).firstMatch.tapIfThere()
            keep("\(name)-library")
        }
    }

    func testLibrarySearchPage() throws {
        try XCTSkipIf(env("SCREENS") == nil, "not asked for")
        launch()
        XCTAssert(app.buttons["Try a game"].waitForExistence(timeout: 60))
        sleep(5)
        keep("library")
        app.swipeUp()
        sleep(4)
        keep("library-further")
        app.swipeDown()
        app.swipeDown()
        let field = app.searchFields["Search games"]
        field.tap()
        field.typeText("shogi\n")
        sleep(5)
        keep("search")
        open("Hex")
        sleep(3)
        keep("page")
        app.swipeUp(velocity: .slow)
        sleep(2)
        keep("page-options")
    }

    func testSettings() throws {
        try XCTSkipIf(env("SCREENS") == nil, "not asked for")
        launch()
        let settings = app.buttons["Settings"]
        XCTAssert(settings.waitForExistence(timeout: 60))
        sleep(3)
        settings.tap()
        XCTAssert(app.navigationBars["Settings"].waitForExistence(timeout: 10))
        keep("settings")
        app.swipeUp()
        keep("settings-credits")
    }

    func testLargestText() throws {
        try XCTSkipIf(env("SCREENS") == nil, "not asked for")
        launch([
            "-resetData", "-UIPreferredContentSizeCategoryName",
            "UICTContentSizeCategoryAccessibilityXXXL",
        ])
        XCTAssert(app.searchFields["Search games"].waitForExistence(timeout: 60))
        sleep(5)
        keep("large-library")
        open("Dodgem")
        sleep(2)
        keep("large-page")
        seat(2, "Person")
        play()
        touch(open)
        keep("large-table")
    }

    /// Writes the digits that the engine allows until `SUDOKU` cells of a solution are filled.
    func testSudoku() throws {
        try XCTSkipIf(env("SUDOKU") == nil, "not asked for")
        launch()
        open("Sudoku")
        play()
        sleep(2)
        print("SPOTS " + spots.allElementsBoundByIndex.map {
            "\($0.label)=\($0.value as? String ?? "")@\(Int($0.frame.midX)),\(Int($0.frame.midY))"
        }.joined(separator: ";"))
        keep("sudoku-start")
        // The cells in rows from the top, then solved here, and part of the solution written in.
        var cells: [(label: String, x: CGFloat, y: CGFloat)] = spots.allElementsBoundByIndex.map {
            let frame = $0.frame
            return (label: $0.label, x: frame.midX, y: frame.midY)
        }
        cells.sort { a, b in abs(a.y - b.y) > 4 ? a.y < b.y : a.x < b.x }
        guard cells.count == 81 else { return XCTFail("\(cells.count) cells") }
        var grid = cells.map { cell -> Int in
            let last = cell.label.split(separator: " ").last.map(String.init) ?? ""
            return cell.label.hasSuffix("empty") ? 0 : Int(last) ?? Int(cell.label.prefix(1)) ?? 0
        }
        if let given = env("GIVEN") { grid = given.map { Int(String($0)) ?? 0 } }
        let empty = grid.indices.filter { grid[$0] == 0 }
        guard solve(&grid) else { return XCTFail("no solution: \(cells.map(\.label))") }
        let count = Int(env("SUDOKU") ?? "") ?? 25
        // Spread over the board, as a player's would be.
        let order = empty.sorted { ($0 * 37) % 83 < ($1 * 37) % 83 }.prefix(count)
        for index in order {
            touch(spot(cells[index].label))
            let choice = app.buttons.matching(NSPredicate(
                format: "identifier BEGINSWITH 'choice ' AND label ENDSWITH %@", "\(grid[index])"))
                .firstMatch
            XCTAssert(choice.waitForExistence(timeout: 5))
            choice.tap()
        }
        keep("sudoku")
        if let next = empty.first(where: { !order.contains($0) }) {
            touch(spot(cells[next].label))
            keep("sudoku-choosing")
        }
    }

    private func solve(_ grid: inout [Int]) -> Bool {
        guard let at = grid.firstIndex(of: 0) else { return true }
        let row = at / 9, column = at % 9
        for digit in 1...9 {
            let taken = (0..<9).contains {
                grid[row * 9 + $0] == digit || grid[$0 * 9 + column] == digit
                    || grid[(row / 3 * 3 + $0 / 3) * 9 + column / 3 * 3 + $0 % 3] == digit
            }
            if taken { continue }
            grid[at] = digit
            if solve(&grid) { return true }
            grid[at] = 0
        }
        return false
    }

    /// A game with secrets, played by the computer and then handed from person to person.
    func testSecrets() throws {
        try XCTSkipIf(env("SECRETS") == nil, "not asked for")
        start("L'attaque")
        sleep(UInt32(env("SECRETS") ?? "") ?? 40)
        seats("Person")
        if !pass.waitForExistence(timeout: 60) { keep("secret-no-pass") }
        XCTAssert(pass.exists)
        keep("pass")
        pass.tap()
        XCTAssert(status.waitForExistence(timeout: 30))
        keep("secret-board")
        let chosen = NSPredicate(format: "value BEGINSWITH 'can be chosen'")
        let choosable = spots.matching(chosen).allElementsBoundByIndex.map(\.label)
        for label in choosable {
            touch(spot(label))
            if spots.matching(chosen).count > 1 { break }
        }
        keep("secret-picked")
    }

    /// The largest board, as a whole and zoomed in.
    func testLargestBoard() throws {
        try XCTSkipIf(env("LARGEST") == nil, "not asked for")
        start("Taikyoku Shogi")
        playFor(Int(env("LARGEST") ?? "") ?? 40)
        keep("taikyoku")
        app.pinch(withScale: 4, velocity: 3)
        // Down the board, to where the pieces of the first player stand.
        for part in 1...2 {
            let from = app.coordinate(withNormalizedOffset: CGVector(dx: 0.6, dy: 0.66))
            let to = app.coordinate(withNormalizedOffset: CGVector(dx: 0.45, dy: 0.32))
            from.press(forDuration: 0.05, thenDragTo: to)
            keep("taikyoku-zoomed-\(part)")
        }
    }
}
#endif
