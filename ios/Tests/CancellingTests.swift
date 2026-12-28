import Foundation
import Testing

@testable import LudiiPlayer

/// The app has no way to end an engine that does not answer, so everything that can run long has to
/// give up as soon as it is stopped.
@Suite(.serialized) struct CancellingTests {
    /// How long the engine may take to answer once it has been stopped.
    static let prompt = Duration.milliseconds(500)
    private static let seats: [Seat] = [.human, .human]

    /// Stops a command shortly after it has begun.
    private func expectStop(
        of command: Command, on client: EngineClient, _ what: String,
        sourceLocation: SourceLocation = #_sourceLocation
    ) async throws {
        let running = Task { try await client.send(command) }
        try await Task.sleep(for: .milliseconds(100))
        let clock = ContinuousClock()
        let start = clock.now
        await client.stop()
        await #expect(sourceLocation: sourceLocation) {
            _ = try await running.value
        } throws: {
            ($0 as? Problem)?.kind == .cancelled
        }
        let took = clock.now - start
        print("STOP \(what) \(Int(took / .microseconds(1))) us")
        #expect(took < Self.prompt, sourceLocation: sourceLocation)
    }

    /// An engine that has read the games, so that only the command itself is timed.
    private func ready() async throws -> EngineClient {
        let client = EngineClient.bundled()
        _ = try await client.send(.hello)
        return client
    }

    private func open(_ name: String, _ text: String) -> Command {
        .open(
            game: own(name, text), options: [], ruleset: nil, seats: Self.seats, seed: randomSeed())
    }

    @Test func writingOutATextStops() async throws {
        let client = try await ready()
        let text = HeavyGames.endlessText
        try await expectStop(of: open("Text", text), on: client, "open a text")
        let page = Command.page(game: own("Text", text), options: [], ruleset: nil)
        try await expectStop(of: page, on: client, "read a page")
    }

    @Test func settingUpAGameStops() async throws {
        let client = try await ready()
        try await expectStop(
            of: open("Setup", HeavyGames.endlessSetup), on: client, "set up a game")
    }

    /// Restoring a long save and looking back both play the moves again.
    @Test func playingMovesAgainStops() async throws {
        let client = try await ready()
        var payload = try await client.send(open("Slow", HeavyGames.slowTurns))
        guard case .view(let session, _, var view) = payload else { return }
        // Only every 64th of the older positions is kept.
        while view.decisions < 130 {
            let spot = try #require(view.scene.panels[0].spots.firstIndex { $0.use == .open })
            payload = try await client.send(.pick(Which(session: session), panel: 0, spot: spot))
            guard case .view(_, _, let after) = payload else { return }
            view = after
        }
        guard case .save(let save, _) = try await client.send(.save(session: session)) else { return }
        try await expectStop(of: .recall(session: session, decisions: 63), on: client, "look back")
        try await expectStop(of: .restore(save: save), on: client, "restore a save")
        // The game that was open is as it was.
        guard case .view(_, _, let after) = try await client.send(.view(Which(session: session)))
        else { return }
        #expect(after.decisions == 130)
    }
}

/// How deeply a text may be nested, on the thread that the phone gives the engine.
struct NestingTests {
    /// A game whose end asks for a sum of so many brackets.
    private func nested(_ sums: Int) -> String {
        let sum = String(repeating: "(+ 1 ", count: sums) + "0" + String(repeating: ")", count: sums)
        return """
            (game "Deep" (players 2)
                (equipment {(board (square 3)) (piece "Disc" Each)})
                (rules (play (move Add (to (sites Empty))))
                    (end (if (= \(sum) -1) (result Mover Win)))))
            """
    }

    /// The deepest text that is allowed opens and is played, and one bracket more is refused.
    @Test func theDeepestTextFitsTheStackOfTheEngine() async throws {
        let client = EngineClient.bundled()
        func open(_ sums: Int) async throws -> Payload {
            try await client.send(.open(
                game: own("Deep", nested(sums)), options: [], ruleset: nil,
                seats: [.human, .human], seed: randomSeed()))
        }
        // The game, its rules, their end, the condition and the comparison are five levels more.
        let most = 195
        guard case .view(let session, _, let view) = try await open(most) else {
            Issue.record("not opened")
            return
        }
        let spot = try #require(view.scene.panels[0].spots.firstIndex { $0.use == .open })
        guard case .view(_, _, let after) = try await client.send(
            .pick(Which(session: session), panel: 0, spot: spot))
        else { return }
        #expect(after.decisions == 1)
        await #expect {
            _ = try await open(most + 1)
        } throws: {
            let problem = $0 as? Problem
            return problem?.kind == .tooMuch && problem?.message.contains("nested") == true
        }
    }
}
