import Foundation
import Testing

@testable import LudiiPlayer

/// Saved games as files: out of the app and back in, and between the two apps.
@MainActor struct SaveFileTests {
    private static let shared = fixtures.appending(path: "saves")

    private func pieces(_ table: TableModel) -> [String] {
        table.board?.spots.map(\.label) ?? []
    }

    @Test func anExportedGameComesBackAfterItWasDeleted() async throws {
        let store = temporaryStore()
        let model = AppModel(store: store)
        await model.open([try temporaryFile(
            "Mine.lud", try String(
                contentsOf: fixtures.appending(path: "games/Four Stones.lud"), encoding: .utf8))])
        try #require(model.page).seats = [.human, .human]
        await model.play()
        let table = try #require(model.table)
        try await table.moveOnce()
        try await table.moveOnce()
        let before = pieces(table)
        let data = try #require(table.exported())
        await model.deleteTable()
        #expect(model.saved.isEmpty)

        let file = try temporaryFile("Mine.ludsave", String(decoding: data, as: UTF8.self))
        await model.open([file])
        let again = try #require(model.table)
        #expect(again.view?.decisions == 2 && pieces(again) == before && model.alert == nil)
        await model.deleteTable()
    }

    /// Each app has exported one game. Both open here and go on, and the website's tests open the
    /// same two.
    @Test(arguments: ["iphone": 3, "website": 1])
    func theSavesOfBothAppsOpen(app: String, moves: Int) async throws {
        let model = AppModel(store: temporaryStore())
        await model.open([Self.shared.appending(path: "\(app).ludsave")])
        #expect(model.alert == nil)
        let table = try #require(model.table)
        #expect(table.view?.decisions == moves)
        try await table.moveOnce()
        await model.deleteTable()
    }

    /// A save that this version cannot read is refused, and stays as it is for one that can.
    @Test func aSaveOfAnotherVersionIsRefusedAndKept() async throws {
        let text = try String(
            contentsOf: Self.shared.appending(path: "iphone.ludsave"), encoding: .utf8)
        let newer = text.replacing(/"version" *: *1\b/, with: "\"version\" : 99")
        try #require(newer != text)
        let file = try temporaryFile("newer.ludsave", newer)
        let store = temporaryStore()
        let model = AppModel(store: store)
        await model.open([file])
        #expect(model.table == nil && model.alert?.contains("format 99") == true)
        #expect(try String(contentsOf: file, encoding: .utf8) == newer)

        // The same in the app's own store.
        let save = try JSONDecoder().decode(JSONValue.self, from: Data(newer.utf8))
        let game = SavedGame(
            id: UUID(), name: "Newer", pack: EngineTests.game, players: 2, updated: .now,
            decisions: 1, over: false, status: "Player 2 to move", save: save)
        try await store.write(game)
        let kept = store.folder.appending(path: "\(game.id.uuidString).json")
        let before = try Data(contentsOf: kept)
        model.resume(game)
        let table = try #require(model.table)
        try await wait { table.failure != nil }
        #expect(table.failure?.message.contains("format 99") == true)
        await model.leaveTable()
        #expect(try Data(contentsOf: kept) == before)
    }
}
