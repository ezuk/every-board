import Foundation
import Testing

@testable import LudiiPlayer

/// A trace that Java wrote of a small game of this project: what could be chosen and what was, at
/// every turn, and how it ended. The website replays the same ones.
private struct Trace {
    var turns: [Turn]
    var end: Turn

    struct Turn: Decodable {
        var kind: String
        var winners: [Int]?
        var containers: [Container]?
        var legal: [Legal]?
        var index: Int?
    }

    struct Container: Decodable {
        var cells: [Held]?
        enum CodingKeys: String, CodingKey { case cells = "Cell" }
    }

    struct Held: Decodable { var site: Int, who: Int }
    struct Legal: Decodable { var from: Int, to: Int }

    init(_ name: String) throws {
        let url = fixtures.appending(path: "traces/own/\(name).jsonl")
        let lines = try String(contentsOf: url, encoding: .utf8).split(separator: "\n")
        let all = try lines.map { try JSONDecoder().decode(Turn.self, from: Data($0.utf8)) }
        turns = all.filter { $0.kind == "turn" }
        end = try #require(all.last { $0.kind == "end" })
    }
}

/// The site of a place on a square board, read from its name: "B2" is one up and one along.
private func site(_ label: String, side: Int) throws -> Int {
    let name = try #require(label.firstMatch(of: /\b([A-Z])([0-9]+)\b/))
    let column = Int(try #require(name.1.first?.asciiValue)) - Int(Character("A").asciiValue!)
    return (try #require(Int(name.2)) - 1) * side + column
}

/// Phase 1E: the small games open as a player's own files, and the engine of the phone plays them
/// as Java does.
@MainActor struct DemonstrationTests {
    nonisolated static let games = ["Ferry", "Ferry to Avoid", "Four Stones", "Four Stones to Avoid"]

    private func text(_ game: String) throws -> String {
        try String(contentsOf: fixtures.appending(path: "games/\(game).lud"), encoding: .utf8)
    }

    /// Plays the decisions of a trace and compares what can be chosen and where the pieces are.
    private func replay(_ trace: Trace, on table: TableModel) async throws {
        let board = try #require(table.board)
        let side = Int(Double(board.spots.count).squareRoot())
        let sites = try board.spots.map { try site($0.label, side: side) }
        func spot(_ wanted: Int) throws -> Int { try #require(sites.firstIndex(of: wanted)) }
        func open() -> Set<Int> { Set(table.openSpots.map { sites[$0] }) }

        for (number, turn) in trace.turns.enumerated() {
            let legal = try #require(turn.legal)
            let chosen = legal[try #require(turn.index)]
            let moves = legal.contains { $0.from != $0.to }
            // A move from nowhere is the pass of a player who cannot move.
            try #require(open() == Set(legal.map(\.from).filter { $0 >= 0 }), "turn \(number)")
            var taken: [Int: Int] = [:]
            for (index, place) in try #require(table.board).spots.enumerated() {
                guard let owner = place.label.firstMatch(of: /Player ([0-9]+)\s/) else { continue }
                taken[sites[index]] = Int(owner.1)
            }
            let cells = try #require(turn.containers?.first).cells ?? []
            #expect(
                taken == Dictionary(uniqueKeysWithValues: cells.map { ($0.site, $0.who) }),
                "turn \(number)")
            if chosen.from < 0 {
                table.play(try #require(table.view?.choices.first { $0.label == "Pass" }))
                await table.settle()
            } else {
                await table.pickAndSettle(try spot(chosen.from))
            }
            if moves && chosen.from >= 0 {
                #expect(open() == Set(legal.filter { $0.from == chosen.from }.map(\.to)))
                await table.pickAndSettle(try spot(chosen.to))
            }
            try #require(table.view?.decisions == number + 1, "turn \(number)")
        }
    }

    private func expectEnd(_ trace: Trace, of table: TableModel) throws {
        let view = try #require(table.view)
        #expect(view.over)
        let winners = try #require(trace.end.winners)
        #expect(view.status == (winners.first.map { "Player \($0) wins" } ?? "Draw"))
    }

    /// A win and a draw, and both games with the victory condition turned around.
    @Test(arguments: games, [1, 2]) func theTracesOfJavaAreReplayed(game: String, number: Int)
        async throws
    {
        let trace = try Trace("\(game) \(number)")
        let table = try await table(own(game, try text(game)))
        try await replay(trace, on: table)
        try expectEnd(trace, of: table)
        await table.delete()
    }

    /// An author changes a file and opens it again, without the app being built again: the same
    /// moves now end the other way.
    @Test func aChangedFileIsReadAfresh() async throws {
        let folder = URL.temporaryDirectory.appending(path: UUID().uuidString)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        let url = folder.appending(path: "Race.lud")
        let model = AppModel(store: temporaryStore())
        var endings: [String] = []
        for game in ["Four Stones", "Four Stones to Avoid"] {
            try Data(try text(game).utf8).write(to: url)
            await model.open([url])
            let page = try #require(model.page)
            page.seats = [.human, .human]
            await model.play()
            let table = try #require(model.table)
            let trace = try Trace("Four Stones 1")
            try await replay(trace, on: table)
            endings.append(try #require(table.view?.status))
            await model.deleteTable()
        }
        #expect(endings == ["Player 2 wins", "Player 1 wins"])
    }
}
