import Foundation
import Testing

@testable import LudiiPlayer

/// The files that the tests of all platforms share.
let fixtures = URL(filePath: #filePath)
    .deletingLastPathComponent().appending(path: "../../fixtures").standardizedFileURL

func temporaryStore() -> SaveStore {
    SaveStore(folder: URL.temporaryDirectory.appending(path: UUID().uuidString))
}

/// Writes a file of the player's own in a folder of its own.
func temporaryFile(_ name: String, _ text: String) throws -> URL {
    let folder = URL.temporaryDirectory.appending(path: UUID().uuidString)
    try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
    let url = folder.appending(path: name)
    try Data(text.utf8).write(to: url)
    return url
}

func own(_ name: String, _ text: String) -> Origin {
    .own(file: TextFile(name: "\(name).lud", text: text), definitions: [])
}

/// Waits until something holds, and fails if it takes longer than `limit`.
@MainActor func wait(
    _ limit: Duration = .seconds(20), sourceLocation: SourceLocation = #_sourceLocation,
    until done: () -> Bool
) async throws {
    let clock = ContinuousClock()
    let end = clock.now + limit
    while !done() {
        try #require(clock.now < end, "nothing happened", sourceLocation: sourceLocation)
        try await Task.sleep(for: .milliseconds(5))
    }
}

/// A game on a table, with two people at it.
@MainActor func table(
    _ origin: Origin, client: EngineClient = .bundled(), store: SaveStore = temporaryStore()
) async throws -> TableModel {
    var pack: String?
    if case .pack(let id) = origin { pack = id }
    let table = TableModel(name: "Game", pack: pack, client: client, store: store)
    try await table.open(game: origin, options: [], ruleset: nil, seats: [.human, .human])
    return table
}

extension TableModel {
    var board: Panel? { scene?.panels.first }

    /// The places of the board that can be chosen.
    var openSpots: [Int] {
        board?.spots.indices.filter { board?.spots[$0].use == .open } ?? []
    }

    func pickAndSettle(_ spot: Int) async {
        pick(panel: 0, spot: spot)
        await settle()
    }

    /// Makes one decision by touching the first place that can be chosen, twice for a move that
    /// goes from one place to another.
    func moveOnce() async throws {
        let before = try #require(view?.decisions)
        for _ in 0..<2 where view?.decisions == before {
            await pickAndSettle(try #require(openSpots.first))
        }
        #expect(view?.decisions == before + 1)
    }
}
