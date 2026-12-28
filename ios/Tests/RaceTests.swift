import Foundation
import Testing
import UIKit

@testable import LudiiPlayer

/// What a player does while the app is busy, and what the phone does to it.
@MainActor struct RaceTests {
    private var dodgem: Origin { .pack(EngineTests.game) }

    @Test func restartingWhileTheComputerThinks() async throws {
        let before = TableModel.thinkTime
        defer { TableModel.thinkTime = before }
        TableModel.thinkTime = .seconds(30)
        let client = EngineClient.bundled()
        let table = TableModel(
            name: "Dodgem", pack: EngineTests.game, client: client, store: temporaryStore())
        try await table.open(
            game: dodgem, options: [], ruleset: nil, seats: [.human, .computer])
        try await table.moveOnce()
        try await wait { table.thinking }
        let clock = ContinuousClock()
        let start = clock.now
        table.restart()
        await table.settle()
        #expect(clock.now - start < CancellingTests.prompt)
        #expect(table.view?.decisions == 0 && !table.thinking && table.notice == nil)
        try await table.moveOnce()
        try await wait { table.thinking }
        await table.delete()
    }

    /// Opens a small file, and fails if its page does not come soon, as it would behind a command
    /// that nobody has stopped.
    private func openAnother(in model: AppModel) async throws {
        let quick = try temporaryFile(
            "Quick.lud", try String(
                contentsOf: fixtures.appending(path: "games/Four Stones.lud"), encoding: .utf8))
        Task { await model.open([quick]) }
        try await wait { model.page?.name == "Four Stones" }
        #expect(model.page?.failure == nil)
    }

    /// The second file is shown, and the first one does not get in its way.
    @Test func openingAnotherFileWhileOneIsRead() async throws {
        let model = AppModel(store: temporaryStore())
        await model.start()
        let slow = try temporaryFile("Slow.lud", HeavyGames.endlessText)
        let first = Task { await model.open([slow]) }
        try await wait { model.page != nil }
        try await Task.sleep(for: .milliseconds(100))
        #expect(model.page?.page == nil)
        try await openAnother(in: model)
        await first.value
        #expect(model.page?.name == "Four Stones" && model.page?.failure == nil)
        await model.play()
        #expect(model.table?.name == "Four Stones")
        await model.deleteTable()
    }

    /// The page that closes has its answer already, but has not heard of it: the app was busy. The
    /// page after it is read all the same.
    @Test func closingAPageStopsNoOtherPage() async throws {
        let client = EngineClient.bundled()
        _ = try await client.send(.hello)
        let first = PageModel(origin: own("First", "(game \"First\")"), listing: nil, client: client)
        let second = PageModel(origin: own("Second", HeavyGames.longText), listing: nil, client: client)
        let reading = Task { await first.load() }
        await Task.yield()
        usleep(500_000)
        first.cancel()
        await second.load()
        _ = await reading.value
        // It was read to its end, where its words turn out to mean nothing.
        #expect(second.page?.name == "Second")
    }

    @Test func openingAnotherFileWhileAGameIsSetUp() async throws {
        let model = AppModel(store: temporaryStore())
        await model.open([try temporaryFile("Setup.lud", HeavyGames.endlessSetup)])
        let slow = try #require(model.page)
        let playing = Task { await model.play() }
        try await wait { slow.opening }
        try await Task.sleep(for: .milliseconds(100))
        try await openAnother(in: model)
        await playing.value
        #expect(model.table == nil && model.page?.name == "Four Stones")
    }

    /// The same with a saved game, which has no page.
    @Test func openingAnotherFileWhileASavedGameIsSetUp() async throws {
        let data = try Data(contentsOf: fixtures.appending(path: "saves/iphone.ludsave"))
        var save = try JSONDecoder().decode([String: JSONValue].self, from: data)
        let endless = try JSONEncoder().encode(own("Setup", HeavyGames.endlessSetup))
        save["game"] = try JSONDecoder().decode(JSONValue.self, from: endless)
        let slow = try temporaryFile(
            "Slow.ludsave", String(decoding: try JSONEncoder().encode(save), as: UTF8.self))

        let model = AppModel(store: temporaryStore())
        await model.start()
        let first = Task { await model.open([slow]) }
        try await wait { model.table != nil }
        try await Task.sleep(for: .milliseconds(100))
        #expect(model.table?.view == nil && model.table?.failure == nil)
        try await openAnother(in: model)
        await first.value
        #expect(model.table == nil && model.alert == nil && model.page?.name == "Four Stones")
    }

    @Test func cancellingAGameThatIsSetUp() async throws {
        let model = AppModel(store: temporaryStore())
        await model.open([try temporaryFile("Setup.lud", HeavyGames.endlessSetup)])
        let page = try #require(model.page)
        let playing = Task { await model.play() }
        try await wait { page.opening }
        try await Task.sleep(for: .milliseconds(100))
        let clock = ContinuousClock()
        let start = clock.now
        page.cancel()
        try await wait { !page.opening }
        #expect(clock.now - start < CancellingTests.prompt)
        await playing.value
        #expect(model.table == nil && model.page === page && page.failure == nil)
        try await openAnother(in: model)
        await model.play()
        #expect(model.table?.name == "Four Stones")
        await model.deleteTable()
    }

    /// The app drops what it can make again, and the game goes on.
    @Test func aWarningThatMemoryIsLow() async throws {
        let table = try await table(dodgem)
        try await table.moveOnce()
        let word = "memory \(UUID())"
        _ = Lettering.outline(of: word, bold: false)
        NotificationCenter.default.post(
            name: UIApplication.didReceiveMemoryWarningNotification, object: nil)
        try await wait { !Lettering.keeps(word, bold: false) }
        try await table.moveOnce()
        #expect(table.failure == nil && table.notice == nil)
        await table.delete()
    }

    @Test func aDiskThatCannotBeWrittenIsSaidAndTheGameGoesOn() async throws {
        // A file is where the folder of the saves should be.
        let folder = try temporaryFile("saves", "")
        let table = try await table(dodgem, store: SaveStore(folder: folder))
        let said = "The game could not be saved. Moves from now on may be lost."
        #expect(table.notice == said)
        table.notice = nil
        try await table.moveOnce()
        #expect(table.notice == said && table.failure == nil)
        try await table.moveOnce()
        await table.delete()
    }

    @Test func aFullDeviceIsNamed() {
        #expect(
            TableModel.unsaved(CocoaError(.fileWriteOutOfSpace))
                == "The game could not be saved: this device is full. Moves from now on may be lost.")
    }
}
