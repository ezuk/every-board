import SwiftUI
import Testing

@testable import LudiiPlayer

private let environment = ProcessInfo.processInfo.environment

/// How long the steps of showing a large board take, on a simulator. It only prints.
///
/// It runs only when `TIMES` holds identifiers of games, separated by `:`.
@MainActor struct TimingTests {
    @Test(.enabled(if: environment["TIMES"] != nil))
    func showingLargeBoards() async throws {
        let client = EngineClient.bundled()
        let clock = ContinuousClock()
        var start = clock.now
        func lap(_ label: String) {
            print("TIME \(label) \(Int((clock.now - start) / .milliseconds(1))) ms")
            start = clock.now
        }
        _ = try await client.send(.hello)
        lap("engine start")
        _ = try await client.send(.library)
        lap("library")
        for id in (environment["TIMES"] ?? "").split(separator: ":").map(String.init) {
            start = clock.now
            let payload = try await client.send(.open(
                game: .pack(id), options: [], ruleset: nil, seats: [.human, .human],
                seed: randomSeed()))
            lap("\(id): open and decode")
            guard case .view(let session, _, let view) = payload else { continue }
            var book = SceneBook()
            let scene = book.complete(view.scene)
            let layout = TableLayout(
                panels: scene.panels.map(TableLayout.Piece.init),
                players: 2, room: .stacked(CGRect(x: 6, y: 60, width: 390, height: 600)), line: 24)
            let painter = Painter(dark: false)
            let format = UIGraphicsImageRendererFormat()
            format.scale = 3
            let renderer = UIGraphicsImageRenderer(
                size: CGSize(width: 402, height: 700), format: format)
            start = clock.now
            _ = renderer.image { renderer in
                var context = renderer.cgContext
                for (index, panel) in scene.panels.enumerated() {
                    painter.paintBase(of: panel, on: &context, at: layout.transform(of: index))
                }
            }
            lap("\(id): paint the board")
            _ = renderer.image { renderer in
                var context = renderer.cgContext
                for (index, panel) in scene.panels.enumerated() {
                    for piece in panel.pieces {
                        painter.paint(
                            piece, of: book.drawings, at: piece.at.point, on: &context,
                            at: layout.transform(of: index))
                    }
                }
            }
            lap("\(id): paint \(scene.panels.map(\.pieces.count).reduce(0, +)) pieces")
            if let board = scene.panels.first {
                _ = Still(board, of: book.drawings, by: painter, side: BoardView.stillSide)
                lap("\(id): paint the image for zooming")
            }
            _ = try await client.send(.view(Which(session: session)))
            lap("\(id): view again")
            _ = try await client.send(.save(session: session))
            lap("\(id): save")
            _ = try await client.send(.close(session: session))
        }
    }
}

/// What a move costs on the way to the screen, and how fast the computer searches, on a simulator.
/// It only prints, and runs only when `TIMES` is set, as above.
struct MessageTimingTests {
    @Test(.enabled(if: environment["TIMES"] != nil))
    func messagesAndSearch() async throws {
        let pack = try Data(contentsOf: #require(
            Bundle.main.url(forResource: "pack", withExtension: "json")))
        let engine = EngineThread { pack }
        defer { engine.close() }
        let clock = ContinuousClock()
        var number = 0

        /// Sends a command, and says how large the answer is and how long it takes to read.
        func send(_ command: Command) async throws -> (Payload, bytes: Int, read: Duration) {
            number += 1
            let request = try JSONEncoder().encode(Request(number: number, command: command))
            let answer = try await engine.answer(request)
            let start = clock.now
            let reply = try JSONDecoder().decode(Reply.self, from: answer)
            return (try #require(reply.result), answer.count, clock.now - start)
        }

        for id in (environment["TIMES"] ?? "").split(separator: ":").map(String.init) {
            var (payload, bytes, read) = try await send(.open(
                game: .pack(id), options: [], ruleset: nil, seats: [.human, .human],
                seed: randomSeed()))
            print("SIZE \(id): open \(bytes) bytes, read in \(read / .microseconds(1)) us")
            guard case .view(let session, _, var view) = payload else { continue }
            var (sizes, reads) = ([Int](), [Duration]())
            while view.decisions < 6 && !view.over {
                // A place before a choice by name, which in some games is only to pass.
                if let spot = view.scene.panels[0].spots.firstIndex(where: { $0.use == .open }) {
                    (payload, bytes, read) = try await send(
                        .pick(Which(session: session), panel: 0, spot: spot))
                } else {
                    let choice = try #require(view.choices.first)
                    (payload, bytes, read) = try await send(
                        .play(Which(session: session), choice: choice.number))
                }
                guard case .view(_, _, let after) = payload else { break }
                view = after
                sizes.append(bytes)
                reads.append(read)
            }
            print(
                "SIZE \(id): move \(sizes.sorted()[sizes.count / 2]) bytes, read in "
                    + "\(reads.sorted()[reads.count / 2] / .microseconds(1)) us")

            _ = try await send(.seats(Which(session: session), seats: [.computer, .computer]))
            let start = clock.now
            var playouts = 0
            while clock.now - start < .seconds(2) {
                let (thought, _, _) = try await send(.think(
                    Which(session: session), seed: randomSeed(), work: 200_000, finish: false))
                if case .thinking(let done, _) = thought { playouts = done }
            }
            let seconds = (clock.now - start) / .seconds(1)
            print("SEARCH \(id): \(Int(Double(playouts) / seconds)) playouts a second")

            // From a touch of Stop to the answer, in the middle of a long step.
            number += 1
            let long = try JSONEncoder().encode(Request(number: number, command: .think(
                Which(session: session), seed: randomSeed(), work: 1 << 30, finish: false)))
            let running = Task { try await engine.answer(long) }
            try await Task.sleep(for: .milliseconds(200))
            let asked = clock.now
            engine.stop()
            _ = try? await running.value
            print("CANCEL \(id): \((clock.now - asked) / .microseconds(1)) us")
            (payload, _, _) = try await send(.close(session: session))
        }
    }
}
