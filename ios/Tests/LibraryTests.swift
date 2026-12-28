import SwiftUI
import Testing

@testable import LudiiPlayer

private let environment = ProcessInfo.processInfo.environment

/// Every game of the pack through the client, the layout and the painting, played by touching the
/// screen at places chosen with a fixed series of numbers.
///
/// It runs only when `ALL_GAMES` is set, to parts of the identifiers to look at, separated by `:`, or
/// to `all`. `TURNS` says how many touches and choices each game gets, 12 without it. What was found
/// is written to the folder that `SHOTS` names, with a picture of each table after its last turn.
@MainActor struct LibraryTests {
    /// The room of the board on the smallest screen, held upright.
    private static let room = CGRect(x: 6, y: 50, width: 363, height: 480)
    private static let turns = environment["TURNS"].flatMap { Int($0) } ?? 12

    private struct Report {
        var games = 0
        var opened = 0
        var moved = 0
        var finished: [String] = []
        var refused: [String: Int] = [:]
        var faults: [String] = []
        var slowOpen: [(Double, String)] = []
        var slowPaint: [(Double, String)] = []
        /// How many points wide the smallest place beside each board is.
        var places: [(Double, String)] = []

        var text: String {
            func slowest(_ times: [(Double, String)]) -> String {
                times.sorted { $0.0 > $1.0 }.prefix(12)
                    .map { String(format: "  %.3f s  %@", $0.0, $0.1) }.joined(separator: "\n")
            }
            let reasons = refused.sorted { $0.value > $1.value }
                .map { "  \($0.value)  \($0.key)" }.joined(separator: "\n")
            return """
                games \(games), opened \(opened), turns played \(moved), faults \(faults.count)
                played to the end \(finished.count):
                \(finished.joined(separator: "\n"))
                faults:
                \(faults.joined(separator: "\n"))
                slowest to open:
                \(slowest(slowOpen))
                slowest to paint:
                \(slowest(slowPaint))
                smallest places beside the board, in points:
                \(places.sorted { $0.0 < $1.0 }.prefix(24)
                    .map { String(format: "  %.0f  %@", $0.0, $0.1) }.joined(separator: "\n"))
                not opened:
                \(reasons)
                """
        }
    }

    @Test(.enabled(if: environment["ALL_GAMES"] != nil), .timeLimit(.minutes(60)))
    func everyGameCanBeShownAndTouched() async throws {
        let wanted = (environment["ALL_GAMES"] ?? "all").split(separator: ":")
        let client = EngineClient.bundled()
        guard case .library(let library) = try await client.send(.library) else {
            Issue.record("no library")
            return
        }
        var report = Report()
        for game in library.games where wanted == ["all"] || wanted.contains(where: game.id.contains) {
            report.games += 1
            do {
                try await play(game, on: client, &report)
            } catch let problem as Problem {
                report.faults.append("\(game.id): \(problem.kind) \(problem.message)")
                if problem.kind == .broken { await client.restart() }
            }
            if let folder = environment["SHOTS"], report.games % 50 == 0 {
                try? Data(report.text.utf8).write(to: URL(filePath: folder).appending(path: "library.txt"))
            }
        }
        if let folder = environment["SHOTS"] {
            try Data(report.text.utf8).write(to: URL(filePath: folder).appending(path: "library.txt"))
        }
        #expect(report.faults.isEmpty, "\(report.text)")
    }

    private func play(_ game: Listing, on client: EngineClient, _ report: inout Report) async throws {
        let clock = ContinuousClock()
        var start = clock.now
        let seats = Array(repeating: Seat.human, count: max(game.players, 0))
        let payload: Payload
        do {
            payload = try await client.send(.open(
                game: .pack(game.id), options: [], ruleset: nil, seats: seats,
                seed: String(repeating: "5a", count: 32)))
        } catch let problem as Problem where problem.kind == .unsupported {
            report.refused[problem.message, default: 0] += 1
            return
        }
        report.slowOpen.append(((clock.now - start) / .seconds(1), game.id))
        guard case .view(let session, _, var view) = payload else {
            report.faults.append("\(game.id): no position")
            return
        }
        report.opened += 1
        var book = SceneBook()
        var numbers = Numbers()
        var shown: (scene: TableScene, layout: TableLayout)?
        for turn in 0..<Self.turns {
            let scene = book.complete(view.scene)
            let layout = TableLayout(
                panels: scene.panels.map(TableLayout.Piece.init),
                players: view.players.count, room: .stacked(Self.room), line: 24)
            shown = (scene, layout)
            if turn == 0 {
                start = clock.now
                _ = paint(scene, drawings: book.drawings, layout: layout)
                report.slowPaint.append(((clock.now - start) / .seconds(1), game.id))
                check(scene, drawings: book.drawings, layout: layout, game.id, &report)
            }
            let which = Which(session: session, revision: view.revision)
            let command: Command
            if view.passTo != nil {
                command = .look(which)
            } else if view.over {
                report.finished.append("  \(game.id): \(view.status) after \(view.decisions)")
                break
            } else if let choice = numbers.pick(from: view.choices, besides: open(in: scene).count) {
                command = .play(which, choice: choice.number)
            } else if let (panel, spot) = numbers.pick(from: open(in: scene)) {
                let at = layout.point(of: spot.at.point, on: panel)
                guard let found = layout.locate(at), found.panel == panel else {
                    report.faults.append("\(game.id): a place cannot be reached on the screen")
                    break
                }
                command = .touch(
                    which, panel: found.panel, x: found.position.x, y: found.position.y,
                    reach: TableLayout.finger / layout.scale(of: found.panel))
            } else {
                report.faults.append("\(game.id): nothing to do, \(view.status)")
                break
            }
            guard case .view(_, _, let next) = try await client.send(command) else { break }
            if next.revision == view.revision {
                report.faults.append("\(game.id): \(command.name) changed nothing, \(view.status)")
                break
            }
            report.moved += next.decisions > view.decisions ? 1 : 0
            view = next
        }
        if let (scene, layout) = shown {
            let beside = scene.panels.enumerated().dropFirst().flatMap { index, panel in
                panel.spots.map { 2 * $0.reach * layout.scale(of: index) }
            }
            if let least = beside.min() { report.places.append((least, game.id)) }
            check(scene, drawings: book.drawings, layout: layout, game.id, &report)
            if let folder = environment["SHOTS"] {
                let name = game.id.replacingOccurrences(of: "/", with: "-") + ".png"
                try paint(scene, drawings: book.drawings, layout: layout).pngData()?
                    .write(to: URL(filePath: folder).appending(path: name))
            }
        }
        _ = try await client.send(.close(session: session))
    }

    /// The places that can be touched. Those that would pick something else instead only count if
    /// there are no others.
    private func open(in scene: TableScene) -> [(Int, Spot)] {
        func places(_ use: Spot.Use) -> [(Int, Spot)] {
            scene.panels.enumerated().flatMap { index, panel in
                panel.spots.filter { $0.use == use }.map { (index, $0) }
            }
        }
        let open = places(.open)
        return open.isEmpty ? places(.instead) : open
    }

    /// A fixed series of numbers that look like chance.
    private struct Numbers {
        private var last: UInt64 = 1

        private mutating func next(below limit: Int) -> Int {
            last = last &* 6_364_136_223_846_793_005 &+ 1_442_695_040_888_963_407
            return Int((last >> 33) % UInt64(limit))
        }

        /// One of the things, or nothing if one of so many others is to be chosen.
        mutating func pick<Thing>(from things: [Thing], besides others: Int = 0) -> Thing? {
            guard things.count + others > 0 else { return nil }
            let at = next(below: things.count + others)
            return at < things.count ? things[at] : nil
        }
    }

    /// The panels of a table on the smallest screen.
    private func paint(
        _ scene: TableScene, drawings: [String: [LudiiPlayer.Shape]], layout: TableLayout
    ) -> UIImage {
        UIGraphicsImageRenderer(size: CGSize(width: 375, height: 540)).image { renderer in
            var context = renderer.cgContext
            let painter = Painter(dark: false)
            UIColor(Palette.felt.color).setFill()
            renderer.fill(renderer.format.bounds)
            for (index, panel) in scene.panels.enumerated() {
                painter.paint(panel, of: drawings, on: &context, at: layout.transform(of: index))
            }
        }
    }

    /// Everything that is painted has what it needs.
    private func check(
        _ scene: TableScene, drawings: [String: [LudiiPlayer.Shape]], layout: TableLayout, _ game: String,
        _ report: inout Report
    ) {
        for (index, panel) in scene.panels.enumerated() {
            if panel.pieces.contains(where: { drawings[$0.drawing] == nil }) {
                report.faults.append("\(game): a drawing is missing on panel \(index)")
            }
            let frame = layout.frame(of: index)
            if !CGRect(x: 0, y: 0, width: 375, height: 667).insetBy(dx: -1, dy: -1).contains(frame) {
                report.faults.append("\(game): panel \(index) leaves the screen, \(frame)")
            } else if min(frame.width, frame.height) < 8 {
                report.faults.append("\(game): panel \(index) is tiny, \(frame)")
            }
        }
    }
}
