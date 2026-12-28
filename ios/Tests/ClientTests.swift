import Foundation
import Testing

@testable import LudiiPlayer

/// The examples of answers that the engine's own tests write.
private let examples = URL(filePath: #filePath)
    .deletingLastPathComponent().appending(path: "../../fixtures/protocol").standardizedFileURL

struct ProtocolTests {
    @Test func everyExampleIsRead() throws {
        let files = try FileManager.default.contentsOfDirectory(
            at: examples, includingPropertiesForKeys: nil
        ).filter { $0.pathExtension == "json" }
        #expect(files.count >= 11)
        for file in files {
            let reply = try JSONDecoder().decode(Reply.self, from: Data(contentsOf: file))
            #expect(reply.v == 1)
            #expect(reply.ok == (reply.result != nil), "\(file.lastPathComponent)")
            #expect(reply.ok != (reply.error != nil), "\(file.lastPathComponent)")
        }
    }

    @Test func theViewKeepsItsParts() throws {
        let data = try Data(contentsOf: examples.appending(path: "view.json"))
        guard case .view(let session, let name, let view) = try JSONDecoder()
            .decode(Reply.self, from: data).result
        else {
            Issue.record("not a view")
            return
        }
        #expect(session == 1 && name == "Placing" && view.computer)
        #expect(view.players.map(\.seat) == [.human, .computer])
        let board = try #require(view.scene.panels.first)
        #expect(board.spots.count == 9 && board.backdrop != nil && board.pieces.count == 1)
        #expect(view.scene.drawings.count == 1)
    }

    @Test func commandsAreWrittenAsTheEngineReadsThem() throws {
        let command = Command.touch(
            Which(session: 2, revision: 7), panel: 0, x: 1.5, y: 2, reach: 3)
        let data = try JSONEncoder().encode(Request(number: 4, command: command))
        let written = try JSONDecoder().decode(JSONValue.self, from: data)
        #expect(written["op"]?.string == "touch")
        #expect(written["v"] == .int(1) && written["request"] == .int(4))
        #expect(written["revision"] == .int(7) && written["reach"] == .int(3))
    }

    @Test func coordinatesAreOnlyAskedForWhenTheyChange() throws {
        func written(_ command: Command) throws -> JSONValue {
            let data = try JSONEncoder().encode(Request(number: 1, command: command))
            return try JSONDecoder().decode(JSONValue.self, from: data)
        }
        let which = Which(session: 2)
        #expect(try written(.view(which))["coordinates"] == nil)
        #expect(try written(.view(which, coordinates: true))["coordinates"] == .bool(true))
    }

    @Test func aScoreComesWithTheWordsOfTheAuthor() throws {
        func score(_ rest: String) throws -> String? {
            let text = ##"{"number":1,"name":"A","colour":"#ffffff","seat":"human","playing":true\##(rest)}"##
            return try JSONDecoder().decode(GameView.Player.self, from: Data(text.utf8)).scoreText
        }
        #expect(try score("") == nil)
        #expect(try score(#","score":3"#) == "3")
        #expect(try score(#","score":-3,"scoreSuffix":"points""#) == "-3 points")
    }

    @Test func seedsAreSixtyFourDigits() {
        let seed = randomSeed()
        #expect(seed.count == 64 && seed.allSatisfy(\.isHexDigit))
        #expect(seed != randomSeed())
    }
}

/// The client against the real engine with the pack of the app.
@MainActor struct EngineTests {
    static let game = "board/race/escape/Dodgem"

    private var store: SaveStore {
        SaveStore(folder: URL.temporaryDirectory.appending(path: UUID().uuidString))
    }

    private func open(_ client: EngineClient, seats: [Seat] = [.human, .human]) async throws
        -> (Int, GameView)
    {
        let payload = try await client.send(.open(
            game: .pack(Self.game), options: [], ruleset: nil, seats: seats,
            seed: randomSeed()))
        guard case .view(let session, _, let view) = payload else {
            throw Problem(kind: .broken, message: "no view")
        }
        return (session, view)
    }

    @Test func listsEveryGame() async throws {
        let client = EngineClient.bundled()
        guard case .library(let library) = try await client.send(.library) else {
            Issue.record("no library")
            return
        }
        #expect(library.games.count == 1296)
        #expect(library.games.contains { $0.id == library.first })
    }

    @Test func refusesWhatItCannotDo() async throws {
        let client = EngineClient.bundled()
        await #expect(throws: Problem.self) { try await client.send(.history(session: 9)) }
        // The engine goes on after a new start.
        await client.restart()
        guard case .hello(let hello) = try await client.send(.hello) else {
            Issue.record("no greeting")
            return
        }
        #expect(hello.games == 1296)
    }

    /// Every place of the board is found again through the screen, in every arrangement.
    @Test(arguments: [false, true]) func aTouchOnTheScreenMeansThePlaceThere(beside: Bool)
        async throws
    {
        let client = EngineClient.bundled()
        let (session, view) = try await open(client)
        var book = SceneBook()
        let scene = book.complete(view.scene)
        let room: TableLayout.Room = beside
            ? .beside(
                board: CGRect(x: 0, y: 0, width: 400, height: 380),
                side: CGRect(x: 420, y: 40, width: 300, height: 200))
            : .stacked(CGRect(x: 6, y: 50, width: 380, height: 600))
        var layout = TableLayout(
            panels: scene.panels.map(TableLayout.Piece.init), players: 2, room: room, line: 24)
        layout.zoom = layout.clamped(.init(scale: 1.1, offset: .init(width: 8, height: -6)), to: 4)
        var latest = view
        // A move takes a touch for the piece and one for where it goes.
        for _ in 0..<8 where latest.decisions < 3 {
            let board = book.complete(latest.scene).panels[0]
            let spot = try #require(board.spots.first { $0.use == .open })
            let at = layout.point(of: spot.at.point, on: 0)
            layout.zoom = layout.clamped(layout.zoom, to: 4)
            let found = try #require(layout.boardArea.contains(at) ? layout.locate(at) : nil)
            let payload = try await client.send(.touch(
                Which(session: session, revision: latest.revision), panel: found.panel,
                x: found.position.x, y: found.position.y, reach: 0))
            guard case .view(_, _, let after) = payload else { break }
            latest = after
        }
        #expect(latest.decisions == 3)
    }

    #if ALL_GAMES
    /// The engine fails in the middle of a move. Only the build `Testing` can make it do so.
    @Test func aFailingEngineIsStartedAgainFromTheLastSave() async throws {
        let client = EngineClient.bundled()
        let table = TableModel(name: "Dodgem", pack: Self.game, client: client, store: store)
        try await table.open(
            game: .pack(Self.game), options: [], ruleset: nil, seats: [.human, .human])
        try await move(table)
        let before = try #require(table.view)
        let pieces = table.scene?.panels[0].pieces.map(\.drawing)
        _ = try await client.send(.panic(later: true))
        let piece = try #require(table.scene?.panels[0].spots.firstIndex { $0.use == .open })
        table.pick(panel: 0, spot: piece)
        await table.settle()
        #expect(table.notice == "The game engine had to restart. You are back at the last saved position.")
        #expect(table.failure == nil)
        #expect(table.view?.decisions == before.decisions && table.view?.status == before.status)
        #expect(table.scene?.panels[0].pieces.map(\.drawing) == pieces)
        try await move(table)
        #expect(table.view?.decisions == before.decisions + 1)
        await table.delete()
    }
    #endif

    /// Files made to be hard end in an answer on the phone's engine thread. The ones that would
    /// run for hours are left to the tests that stop the engine.
    @Test func nastyFilesAreRefusedOrOpened() async throws {
        let folder = examples.appending(path: "../nasty").standardizedFileURL
        let files = try FileManager.default.contentsOfDirectory(
            at: folder, includingPropertiesForKeys: nil
        ).filter { !$0.lastPathComponent.hasPrefix("endless") }
        #expect(files.count > 5)
        let client = EngineClient.bundled()
        for url in files {
            let file = TextFile(
                name: url.lastPathComponent, text: try String(contentsOf: url, encoding: .utf8))
            do {
                _ = try await client.send(.open(
                    game: .own(file: file, definitions: []), options: [], ruleset: nil,
                    seats: [.human, .human], seed: randomSeed()))
            } catch let problem as Problem {
                #expect(problem.kind != .broken, "\(file.name): \(problem.message)")
            }
        }
        guard case .hello = try await client.send(.hello) else {
            Issue.record("no greeting")
            return
        }
    }

    @Test func aTableSavesAfterEveryChangeAndGoesOn() async throws {
        let folder = URL.temporaryDirectory.appending(path: UUID().uuidString)
        let store = SaveStore(folder: folder)
        let client = EngineClient.bundled()
        let table = TableModel(name: "Dodgem", pack: Self.game, client: client, store: store)
        try await table.open(
            game: .pack(Self.game), options: [], ruleset: nil, seats: [.human, .human])
        let opening = try #require(await store.read(table.id))
        try await move(table)
        var saved = try #require(await store.read(table.id))
        #expect(saved.decisions == 1 && !saved.over)
        #expect(await store.open() == table.id)
        // The library shows the board as it stands.
        let board = try #require(saved.board)
        #expect(!board.shapes.isEmpty && saved.picture != opening.picture)
        let pictures = Pictures(folder: nil)
        let image = await pictures.image(.standing(saved), side: 60, scale: 1, dark: false)
        #expect(image.map { max($0.size.width, $0.size.height) } == 60)
        #expect(pictures.painted(.standing(saved), side: 60, dark: false) != nil)
        #expect(pictures.painted(.standing(opening), side: 60, dark: false) == nil)

        table.undo()
        await table.settle()
        table.redo()
        await table.settle()
        saved = try #require(await store.read(table.id))
        #expect(saved.decisions == 1)

        let again = TableModel(
            id: saved.id, name: saved.name, pack: saved.pack, client: EngineClient.bundled(),
            store: store)
        await again.resume(saved.save)
        #expect(again.failure == nil && again.view?.decisions == 1)
        #expect(again.view?.status == table.view?.status)
    }

    @Test func aBoardHasCoordinatesIfThePlayerWantsThem() async throws {
        func letters(_ wanted: Bool) async throws -> Int {
            UserDefaults.standard.set(wanted, forKey: Setting.coordinates)
            defer { UserDefaults.standard.removeObject(forKey: Setting.coordinates) }
            let table = TableModel(
                name: "Dodgem", pack: Self.game, client: EngineClient.bundled(), store: store)
            try await table.open(
                game: .pack(Self.game), options: [], ruleset: nil, seats: [.human, .human])
            let backdrop = table.scene?.panels.first?.backdrop ?? []
            await table.delete()
            return backdrop.count { if case .text = $0 { true } else { false } }
        }
        #expect(try await letters(false) == 0)
        #expect(try await letters(true) > 0)
    }

    /// Picks a piece and then a place for it.
    private func move(_ table: TableModel) async throws {
        for _ in 0..<2 {
            let spot = try #require(table.scene?.panels[0].spots.firstIndex { $0.use == .open })
            table.pick(panel: 0, spot: spot)
            await table.settle()
        }
    }

    @Test func theComputerMovesAndCanBeStopped() async throws {
        let store = SaveStore(folder: URL.temporaryDirectory.appending(path: UUID().uuidString))
        let table = TableModel(
            name: "Dodgem", pack: Self.game, client: EngineClient.bundled(), store: store)
        let before = TableModel.thinkTime
        defer { TableModel.thinkTime = before }
        TableModel.thinkTime = .seconds(30)
        try await table.open(
            game: .pack(Self.game), options: [], ruleset: nil, seats: [.computer, .human])
        try await Task.sleep(for: .milliseconds(300))
        #expect(table.thinking && table.view?.decisions == 0)
        let clock = ContinuousClock()
        let start = clock.now
        table.active = false
        while table.thinking { try await Task.sleep(for: .milliseconds(5)) }
        #expect(clock.now - start < .milliseconds(500))
        #expect(table.view?.decisions == 0)

        TableModel.thinkTime = .milliseconds(200)
        table.active = true
        while table.view?.decisions == 0 { try await Task.sleep(for: .milliseconds(20)) }
        #expect(table.view?.computer == false)
    }

    /// With a single move there is nothing to think about, so the engine rests until it is made.
    @Test func theComputerWaitsWithoutWorkingWhenItHasNoChoice() async throws {
        let text = """
            (game "Two Places" (players 2)
                (equipment {(board (rectangle 1 2)) (piece "Disc" Each)})
                (rules (play (move Add (to (sites Empty)))) (end (if (is Full) (result Mover Win)))))
            """
        let client = EngineClient.bundled()
        let table = TableModel(name: "Two Places", pack: nil, client: client, store: store)
        let before = TableModel.thinkTime
        defer { TableModel.thinkTime = before }
        TableModel.thinkTime = .milliseconds(500)
        try await table.open(
            game: .own(file: TextFile(name: "Two Places.lud", text: text), definitions: []),
            options: [], ruleset: nil, seats: [.human, .computer])
        let commands = await client.last
        let clock = ContinuousClock()
        let start = clock.now
        table.pick(panel: 0, spot: 0)
        while table.view?.over != true, clock.now - start < .seconds(20) {
            try await Task.sleep(for: .milliseconds(20))
        }
        #expect(table.view?.over == true && clock.now - start >= .milliseconds(500))
        // The two moves, their saves and two questions to the computer.
        #expect(await client.last - commands <= 5)
        await table.delete()
    }

    @Test func playersOfOneColourAreToldApartByTheirPieces() async throws {
        func tokens(_ game: String) async throws -> [Int] {
            let table = TableModel(name: game, pack: game, client: EngineClient.bundled(), store: nil)
            try await table.open(
                game: .pack(game), options: [], ruleset: nil, seats: [.human, .human])
            return (table.view?.players ?? []).map { $0.token?.count ?? 0 }
        }
        #expect(try await tokens("board/war/replacement/checkmate/shogi/Shogi").allSatisfy { $0 > 0 })
        #expect(try await tokens(Self.game) == [0, 0])
    }

    /// The report is a file with the player's words and the game that they are about.
    @Test func aReportCanBeShared() async throws {
        let table = TableModel(
            name: "Dodgem", pack: Self.game, client: EngineClient.bundled(), store: store)
        try await table.open(
            game: .pack(Self.game), options: [], ruleset: nil, seats: [.human, .human])
        let file = try #require(await table.report("This piece may not move"))
        let text = try String(contentsOf: file, encoding: .utf8)
        #expect(text.contains("This piece may not move") && text.contains(Self.game))
        await table.delete()
    }

    /// Screen readers say what was played, but not after it has been taken back.
    @Test func theLastMoveIsSpokenOnlyWhenItWasMade() async throws {
        let table = TableModel(
            name: "Dodgem", pack: Self.game, client: EngineClient.bundled(), store: store)
        try await table.open(
            game: .pack(Self.game), options: [], ruleset: nil, seats: [.human, .human])
        #expect(await table.spoken(moved: false) == "Player 1 to move")
        try await move(table)
        let spoken = try #require(await table.spoken(moved: true))
        #expect(spoken.hasPrefix("Player 1: Move ") && spoken.hasSuffix(". Player 2 to move"))
        table.undo()
        await table.settle()
        #expect(await table.spoken(moved: false) == "Player 1 to move")
        await table.delete()
    }

    /// The computer's turn begins while the player is on the way out.
    @Test(arguments: [false, true]) func nothingGoesOnAfterLeaving(deleting: Bool) async throws {
        let (store, client) = (store, EngineClient.bundled())
        let table = TableModel(name: "Dodgem", pack: Self.game, client: client, store: store)
        let before = TableModel.thinkTime
        defer { TableModel.thinkTime = before }
        TableModel.thinkTime = .milliseconds(100)
        try await table.open(
            game: .pack(Self.game), options: [], ruleset: nil, seats: [.human, .computer])
        let piece = try #require(table.scene?.panels[0].spots.firstIndex { $0.use == .open })
        table.pick(panel: 0, spot: piece)
        await table.settle()
        let goal = try #require(table.scene?.panels[0].spots.firstIndex { $0.use == .open })
        table.pick(panel: 0, spot: goal)
        if deleting { await table.delete() } else { await table.leave() }
        try await Task.sleep(for: .seconds(1))
        #expect(await store.read(table.id)?.decisions == (deleting ? nil : 1))
        #expect(await store.open() == nil)
        #expect(!table.thinking && table.failure == nil)
    }

    @Test func aGameThatWasLeftWhileItWasSetUpStaysClosed() async throws {
        let (store, client) = (store, EngineClient.bundled())
        let first = TableModel(name: "Dodgem", pack: Self.game, client: client, store: store)
        try await first.open(
            game: .pack(Self.game), options: [], ruleset: nil, seats: [.human, .human])
        try await move(first)
        await first.leave()
        let saved = try #require(await store.read(first.id))
        let again = TableModel(
            id: saved.id, name: saved.name, pack: saved.pack, client: client, store: store)
        let resuming = Task { await again.resume(saved.save) }
        await Task.yield()
        await again.leave()
        await resuming.value
        #expect(again.view == nil)
        #expect(await store.open() == nil)
        #expect(await store.read(saved.id)?.decisions == 1)
    }

    /// A button that is pressed twice must not choose something on the position after.
    @Test func aChoiceCountsOnlyForThePositionItWasMadeOn() async throws {
        let text = """
            (game "Passing" (players 2)
                (equipment {(board (square 3)) (piece "Disc" Each)})
                (rules (play (or (move Pass) (move Add (to (sites Empty)))))
                    (end (if (is Full) (result Mover Win)))))
            """
        let table = TableModel(
            name: "Passing", pack: nil, client: EngineClient.bundled(), store: store)
        try await table.open(
            game: .own(file: TextFile(name: "Passing.lud", text: text), definitions: []),
            options: [], ruleset: nil, seats: [.human, .human])
        let pass = try #require(table.view?.choices.first)
        table.play(pass)
        table.play(pass)
        await table.settle()
        #expect(table.view?.decisions == 1 && table.notice == nil)
        // Undo and redo mean the same on every position.
        table.pick(panel: 0, spot: 4)
        await table.settle()
        table.undo()
        table.undo()
        await table.settle()
        #expect(table.view?.decisions == 0)
    }

    /// After the first move, listing the next ones takes more work than anyone would wait for.
    @Test func aMoveThatTakesLongCanBeStopped() async throws {
        let text = """
            (game "Endless" (players 2)
                (equipment {(board (square 3)) (piece "Disc" Each)})
                (rules (play (if (> (count Moves) 0)
                        (forEach Value min:0 max:100000 (forEach Value min:0 max:100000
                            (move Add (to (sites Empty) if:False))))
                        (move Add (to (sites Empty)))))
                    (end (if (is Full) (result Mover Win)))))
            """
        let table = TableModel(
            name: "Endless", pack: nil, client: EngineClient.bundled(), store: store)
        try await table.open(
            game: .own(file: TextFile(name: "Endless.lud", text: text), definitions: []),
            options: [], ruleset: nil, seats: [.human, .human])
        let clock = ContinuousClock()
        let start = clock.now
        table.pick(panel: 0, spot: 4)
        while !table.slow, clock.now - start < .seconds(10) {
            try await Task.sleep(for: .milliseconds(10))
        }
        #expect(table.slow)
        table.cancel()
        await table.settle()
        #expect(!table.slow && table.view?.decisions == 0 && table.notice == nil)
        // Leaving does not wait for it either.
        table.pick(panel: 0, spot: 4)
        let leaving = clock.now
        await table.leave()
        #expect(clock.now - leaving < .seconds(5))
    }
}

/// What the app does when several things happen at once.
@MainActor struct AppModelTests {
    private func model() -> AppModel {
        let folder = URL.temporaryDirectory.appending(path: UUID().uuidString)
        return AppModel(store: SaveStore(folder: folder))
    }

    private func write(_ name: String, _ text: String) throws -> URL {
        let folder = URL.temporaryDirectory.appending(path: UUID().uuidString)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        let url = folder.appending(path: name)
        try Data(text.utf8).write(to: url)
        return url
    }

    /// Plays one move of a game against another person and goes back to the library.
    private func start(_ id: String, in model: AppModel) async throws {
        model.show(try #require(model.listing(id)))
        let page = try #require(model.page)
        try await wait { page.page != nil }
        page.seats = [.human, .human]
        await model.play()
        let table = try #require(model.table)
        for _ in 0..<2 where table.view?.decisions == 0 {
            let spot = try #require(table.scene?.panels[0].spots.firstIndex { $0.use == .open })
            table.pick(panel: 0, spot: spot)
            await table.settle()
        }
        await model.leaveTable()
    }

    @Test func onlyOneOfTwoCardsTouchedTogetherIsOpened() async throws {
        let model = model()
        await model.start()
        try await start(EngineTests.game, in: model)
        try await start("board/space/line/Tic-Tac-Toe", in: model)
        #expect(model.unfinished.count == 2)
        let (one, other) = (model.unfinished[0], model.unfinished[1])
        model.resume(one)
        model.resume(other)
        #expect(model.table?.id == one.id)
    }

    @Test func aSavedGameThatCannotBeReadSaysSo() async throws {
        let model = model()
        await model.start()
        await model.open([try write("a.ludsave", #"{"game":{"pack":"no/such"},"decisions":[]}"#)])
        #expect(model.table == nil && model.alert != nil)
        model.alert = nil
        await model.open([try write("a.txt", "hello")])
        #expect(model.alert == "a.txt is not a .lud, .def or saved game file.")
    }

    /// What goes wrong is said where the player is looking.
    @Test func aFileThatIsRefusedLeavesWhatIsOpen() async throws {
        let model = model()
        await model.start()
        let wrong = try write("a.txt", "hello")
        model.settings = true
        await model.open([wrong])
        #expect(!model.settings && model.alert != nil)
        model.alert = nil
        model.show(try #require(model.listing(EngineTests.game)))
        try await wait { model.page?.page != nil }
        await model.open([wrong])
        #expect(model.page?.failure != nil && model.page?.page != nil && model.alert == nil)
        await model.play()
        await model.open([wrong])
        #expect(model.table?.notice != nil && model.alert == nil)
    }

    @Test func aGameGoesOnAfterAFileWithAMistakeWasOpened() async throws {
        let model = model()
        await model.start()
        try await start(EngineTests.game, in: model)
        model.resume(try #require(model.unfinished.first))
        await model.table?.settle()
        let bad = try write("Bad.lud", "(game \"Bad\" (players 2)\n (nonsense))")
        await model.open([bad])
        #expect(model.page?.failure != nil && model.table == nil)
        model.page = nil
        model.resume(try #require(model.unfinished.first))
        let table = try #require(model.table)
        while table.view == nil { try await Task.sleep(for: .milliseconds(20)) }
        let before = try #require(table.view?.decisions)
        for _ in 0..<2 where table.view?.decisions == before {
            let spot = try #require(table.scene?.panels[0].spots.firstIndex { $0.use == .open })
            table.pick(panel: 0, spot: spot)
            await table.settle()
        }
        #expect(table.view?.decisions == before + 1 && table.failure == nil)
    }

    @Test func aFileWithAMistakeSaysSoAtOnce() async throws {
        let model = model()
        await model.open([try write("Bad.lud", "(game \"Bad\" (players 2)\n (nonsense))")])
        #expect(model.page?.failure?.line == 2 && model.page?.page?.text != nil)
        #expect(model.page?.failure?.stage == "While reading the rules")
        await model.play()
        #expect(model.table == nil && model.page?.failure?.line == 2)
    }

    @Test func aFileOfThePlayerIsReadWithItsDefinitions() async throws {
        let model = model()
        let text = """
            (game "Mine" (players 2)
                (equipment {(board ("Size" 3)) (piece "Disc" Each)})
                (rules (play (move Add (to (sites Empty)))) (end (if (is Full) (result Mover Win)))))
            """
        await model.open([try write("Mine.lud", text)])
        await model.play()
        #expect(model.table == nil && model.page?.failure != nil)
        await model.open([try write("Size.def", "(define \"Size\" (square #1))")])
        await model.play()
        #expect(model.table?.name == "Mine" && model.page == nil)
    }
}
