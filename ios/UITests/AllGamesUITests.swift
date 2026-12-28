#if ALL_GAMES
import XCTest

/// The screen of the test build, with whatever test pack it was built with. A very small one is
/// best.
@MainActor final class AllGamesUITests: XCTestCase {
    let app = XCUIApplication()

    override func setUp() async throws {
        continueAfterFailure = false
        XCUIDevice.shared.orientation = .portrait
    }

    private var state: XCUIElement { app.staticTexts["test state"] }

    /// What it says after a test pack that holds some of the games has passed.
    private let passed = "Every recording passed"

    private func wait(for words: String, timeout: TimeInterval) {
        let wait = XCTNSPredicateExpectation(
            predicate: NSPredicate(format: "label BEGINSWITH %@", words), object: state)
        XCTAssertEqual(
            XCTWaiter().wait(for: [wait], timeout: timeout), .completed, "it says \(state.label)")
    }

    /// Opens the app without a report and starts the test.
    private func start() {
        app.launchArguments = ["-games.reset"]
        app.launch()
        XCTAssert(app.staticTexts["Test all games"].waitForExistence(timeout: 60))
        let start = app.buttons["Start"]
        XCTAssert(start.waitForExistence(timeout: 60))
        start.tap()
    }

    /// Leaving the app and turning the phone while a recording runs. The test pack needs one that
    /// takes more than a few seconds.
    func testTheTestGoesOnAfterAnInterruption() {
        start()
        wait(for: "Running", timeout: 10)
        for _ in 0..<3 {
            XCUIDevice.shared.press(.home)
            XCTAssert(app.wait(for: .runningBackground, timeout: 20))
            app.activate()
            wait(for: "Running", timeout: 20)
        }
        XCUIDevice.shared.orientation = .landscapeLeft
        XCTAssert(app.buttons["Stop"].waitForExistence(timeout: 10))
        app.buttons["Stop"].tap()
        // It says "Start" as long as no recording has been finished.
        let again = app.buttons.matching(NSPredicate(format: "label IN {'Start', 'Go on'}"))
        XCTAssert(again.firstMatch.waitForExistence(timeout: 10))
        again.firstMatch.tap()
        XCUIDevice.shared.orientation = .portrait
        wait(for: passed, timeout: 600)
    }

    func testTheTestRunsAndIsRemembered() {
        start()
        wait(for: passed, timeout: 600)
        app.buttons["Share report"].tap()
        let sheet = app.otherElements["ActivityListView"]
        XCTAssert(sheet.waitForExistence(timeout: 30))
        let ways = XCTAttachment(screenshot: app.screenshot())
        ways.lifetime = .keepAlways
        add(ways)
        app.terminate()
        app.launchArguments = []
        app.launch()
        wait(for: passed, timeout: 60)
        let progress = app.staticTexts["test progress"].label
        for test in ["Match", "Display", "Touch"] {
            XCTAssert(app.descendants(matching: .any)["test \(test)"].firstMatch.exists, test)
        }
        app.terminate()
        app.launchArguments = []
        app.launch()
        wait(for: passed, timeout: 60)
        XCTAssertEqual(app.staticTexts["test progress"].label, progress)
    }
}
#endif
