#if !ALL_GAMES
import XCTest

/// Games played from beginning to end by real touches, at places chosen with a fixed series of
/// numbers.
///
/// It runs only when `PLAY` names games, separated by `:`. `SHOTS` keeps a picture of each beginning
/// and end, `TURNS` says after how many touches a game may stop without an end.
final class WholeGames: AppTest {
    private static let environment = ProcessInfo.processInfo.environment
    private var last: UInt64 = 1

    func testWholeGamesByTouch() throws {
        let names = Self.environment["PLAY"] ?? ""
        try XCTSkipIf(names.isEmpty, "no games to play")
        for name in names.split(separator: ":").map(String.init) {
            launch()
            open(name)
            let each = app.buttons["Choose for each player"]
            if each.waitForExistence(timeout: 5) {
                reveal(each)
                each.tap()
            }
            for player in 2...8 where app.buttons["Player \(player)"].exists { seat(player, "Person") }
            // A game with secrets begins by asking who holds the device.
            app.buttons["Play"].tap()
            XCTAssert(app.buttons["Library"].firstMatch.waitForExistence(timeout: 30))
            shot("\(name)-0")
            let touches = playOn()
            shot("\(name)-1")
            print("PLAYED \(name): \(touches) touches, \(status.exists ? status.label : "not over")")
        }
    }

    /// Plays until the game is over, and says how many touches it took.
    private func playOn() -> Int {
        let limit = Self.environment["TURNS"].flatMap { Int($0) } ?? 400
        for count in 0..<limit {
            guard let next = nextTouch() else { return count }
            next.tap()
        }
        return limit
    }

    /// Something that can be touched now, or nothing once the game is over.
    private func nextTouch() -> XCUICoordinate? {
        let end = Date.now.addingTimeInterval(20)
        while Date.now < end {
            let parts = visible()
            if parts.contains(where: { $0.label == "Play again" }) { return nil }
            if let pass = parts.first(where: { $0.label.hasPrefix("I am ") }) { return middle(pass) }
            let places = parts.filter { $0.identifier.hasPrefix("spot ") }
            let open = places.filter { $0.value as? String == "can be chosen" }
            let instead = places.filter { ($0.value as? String)?.hasPrefix("can be chosen") == true }
            let choices = parts.filter { $0.identifier.hasPrefix("choice ") }
            let all = (open.isEmpty ? instead : open) + choices
            if !all.isEmpty { return middle(all[number(below: all.count)]) }
        }
        XCTFail("there is nothing to do")
        return nil
    }

    private func visible() -> [any XCUIElementSnapshot] {
        guard let root = try? app.snapshot() else { return [] }
        var found: [any XCUIElementSnapshot] = []
        func walk(_ part: any XCUIElementSnapshot) {
            found.append(part)
            part.children.forEach(walk)
        }
        walk(root)
        return found.filter { root.frame.contains(CGPoint(x: $0.frame.midX, y: $0.frame.midY)) }
    }

    private func middle(_ part: any XCUIElementSnapshot) -> XCUICoordinate {
        app.coordinate(withNormalizedOffset: .zero)
            .withOffset(CGVector(dx: part.frame.midX, dy: part.frame.midY))
    }

    private func number(below limit: Int) -> Int {
        last = last &* 6_364_136_223_846_793_005 &+ 1_442_695_040_888_963_407
        return Int((last >> 33) % UInt64(limit))
    }
}
#endif
