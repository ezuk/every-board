#if ALL_GAMES
import Foundation
import SwiftUI
import Synchronization
import Testing

@testable import LudiiPlayer

private let games = Data("the games".utf8)

/// A line of a test pack. What the engine would refuse does not matter for reading it.
private func line(_ game: String, _ recording: String = "r", turns: Int = 1) -> String {
    let turn = #"{"do":[[0,1.5,2.0],3],"digest":"0123456789abcdef"}"#
    return #"{"game":"\#(game)","recording":"\#(recording)","options":[],"chance":"","#
        + #""start":"0123456789abcdef","turns":[\#(Array(repeating: turn, count: turns).joined(separator: ","))],"#
        + #""end":{"over":true,"status":"Player 1 wins"}}"#
}

/// A test pack in a folder of its own, with what its index says open to change.
private func pack(
    _ lines: [String], change: (inout [String: Any]) -> Void = { _ in },
    changeFile: (inout Data) -> Void = { _ in }
) throws -> URL {
    let folder = FileManager.default.temporaryDirectory.appending(path: UUID().uuidString)
    try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
    var text = Data(lines.map { $0 + "\n" }.joined().utf8)
    let digest = Fingerprint(of: text).text
    changeFile(&text)
    try text.write(to: folder.appending(path: "tests-000.jsonl"))
    var index: [String: Any] = [
        "format": 2, "protocol": 1, "pack": Fingerprint(of: games).text, "games": 1296,
        "recordings": lines.count,
        "files": [["name": "tests-000.jsonl", "digest": digest, "recordings": lines.count]],
    ]
    change(&index)
    try JSONSerialization.data(withJSONObject: index).write(to: folder.appending(path: "index.json"))
    return folder
}

private func temporaryReport() -> URL {
    FileManager.default.temporaryDirectory.appending(path: "\(UUID().uuidString)/report.jsonl")
}

private let header = Report.Header(tests: "aaaa", build: "bbbb")

private func key(_ game: String, _ recording: String = "r") -> RecordingKey {
    RecordingKey(game: game, recording: recording)
}

@MainActor @Suite(.serialized) struct AllGamesTests {
    // MARK: The test pack

    @Test func fingerprintsAreThoseOfTheTools() {
        #expect(Fingerprint().text == "cbf29ce484222325")
        #expect(Fingerprint(of: Data("a".utf8)).text == "af63dc4c8601ec8c")
    }

    @Test func aPackIsReadOneLineAtATime() throws {
        // One line is longer than what is read of the file at once.
        let folder = try pack([line("a"), line("b", turns: 6000), line("c")])
        let read = try TestPack(folder: folder, pack: games)
        #expect(read.games == 1296 && read.entries.count == 3)
        #expect(try read.entries.map { try read.test($0).game } == ["a", "b", "c"])
        #expect(try read.test(read.entries[1]).turns.count == 6000)
        let steps = try read.test(read.entries[0]).turns[0].steps
        #expect(steps == [.touch(panel: 0, x: 1.5, y: 2), .choose(3)])
    }

    @Test func whatIsMissingChangedOrThereTwiceIsRefused() throws {
        func refused(_ folder: URL, _ words: String, pack data: Data = games) {
            #expect {
                _ = try TestPack(folder: folder, pack: data)
            } throws: {
                $0.localizedDescription.contains(words)
            }
        }
        let two = [line("a"), line("b")]
        refused(FileManager.default.temporaryDirectory.appending(path: "nothing"), "no test pack")
        refused(try pack(two) { $0["format"] = 3 }, "another format")
        refused(try pack(two) { $0["protocol"] = 2 }, "another format")
        refused(try pack(two), "other games", pack: Data("other games".utf8))
        refused(try pack(two, changeFile: { $0[$0.count - 5] = UInt8(ascii: "t") }), "has been changed")
        refused(try pack(two, changeFile: { $0.append(contentsOf: Data("\n".utf8)) }), "cannot be read")
        refused(try pack(two) { $0["recordings"] = 3 }, "2 recordings, not 3")
        refused(try pack([]), "0 recordings")
        refused(try pack([line("a"), line("a")]), "there twice")
        refused(try pack([line("a"), "{"]), "Line 2")
        refused(
            try pack(two) {
                var files = $0["files"] as! [[String: Any]]
                files[0]["recordings"] = 1
                $0["files"] = files
            }, "does not hold 1")
    }

    @Test func devicesShareEveryRecordingOnce() throws {
        let lines = (0..<9).map { line("g\($0)", turns: 1 + $0 * 3) }
        let read = try TestPack(folder: try pack(lines), pack: games)
        let shares = (0..<4).map { read.share(of: $0, in: 4) }
        #expect(shares.flatMap { $0 }.sorted() == Array(0..<9))
        #expect(shares == (0..<4).map { read.share(of: $0, in: 4) })
        #expect(shares.allSatisfy { !$0.isEmpty })
        #expect(read.share(of: 0, in: 1) == Array(0..<9))
    }

    // MARK: Reports

    @Test func aReportGoesOnWhereItWas() throws {
        let url = temporaryReport()
        let (first, nothing) = try Report.open(url, header: header)
        #expect(nothing.done.isEmpty)
        try first.start(key("a"))
        try first.append(Outcome(key("a")))
        try first.start(key("b"))
        // The app ends in the middle of a line.
        try FileHandle(forWritingTo: url).appending("{\"game\":\"c\",\"rec")
        let (second, earlier) = try Report.open(url, header: header)
        #expect(earlier.done.map(\.game) == ["a"] && !earlier.hasCrashed(key("b")))
        try second.start(key("b"))
        let (_, again) = try Report.open(url, header: header)
        #expect(again.hasCrashed(key("b")) && !again.hasCrashed(key("a")))
        #expect(try String(contentsOf: url, encoding: .utf8).contains("\"rec\n{"))
    }

    @Test func aRecordingStoppedByTheAppHasNotEndedIt() throws {
        let (report, _) = try Report.open(temporaryReport(), header: header)
        for _ in 0..<3 {
            try report.start(key("a"))
            try report.abandon(key("a"))
        }
        try report.start(key("a"))
        var earlier = try Report.read(report.url, header: header)
        #expect(!earlier.hasCrashed(key("a")))
        try report.start(key("a"))
        earlier = try Report.read(report.url, header: header)
        #expect(earlier.hasCrashed(key("a")))
    }

    @Test func aReportOfAnotherBuildStartsAgain() throws {
        let url = temporaryReport()
        let (report, _) = try Report.open(url, header: header)
        try report.append(Outcome(key("a")))
        var other = header
        other.fault = "touch"
        #expect(try Report.read(url, header: other).done.isEmpty)
        let (_, earlier) = try Report.open(url, header: other)
        #expect(earlier.done.isEmpty)
        #expect(try String(contentsOf: url, encoding: .utf8) == other.line + "\n")
    }

    /// Otherwise what it holds would be lost.
    @Test func aReportThatCannotBeReadIsNotStartedAgain() throws {
        let url = temporaryReport()
        let (report, _) = try Report.open(url, header: header)
        try report.append(Outcome(key("a")))
        let files = FileManager.default
        try files.setAttributes([.posixPermissions: 0o200], ofItemAtPath: url.path)
        #expect(throws: (any Error).self) { _ = try Report.open(url, header: header) }
        try files.setAttributes([.posixPermissions: 0o600], ofItemAtPath: url.path)
        #expect(try Report.read(url, header: header).done.count == 1)
    }

    @Test func aGameCountsOnlyWhenAllItsRecordingsPass() throws {
        let read = try TestPack(
            folder: try pack([line("a", "1"), line("a", "2"), line("b")]), pack: games)
        var tally = Tally(read)
        tally.add(Outcome(key("a", "1")))
        #expect(tally.passedGames == [0, 0, 0] && tally.passedRecordings == [1, 1, 1])
        var poor = Outcome(key("a", "2"))
        poor.display = false
        tally.add(poor)
        // A second outcome of a recording and one of another pack count for nothing.
        tally.add(Outcome(key("a", "2")))
        tally.add(Outcome(key("z")))
        #expect(tally.passedGames == [1, 0, 1] && tally.passedRecordings == [2, 1, 2])
        tally.add(Outcome(key("b")))
        #expect(tally.passedGames == [2, 1, 2] && tally.run == 3 && !tally.passed)
        #expect(tally.failures.map(\.recording) == ["2"])
    }

    // MARK: Playing, with the test pack of this build

    private static let folder = Bundle.main.bundleURL.appending(path: "tests")
    private static let screen = TestScreen(size: CGSize(width: 390, height: 763))

    private func bundled() throws -> TestPack {
        let games = try #require(Bundle.main.url(forResource: "pack", withExtension: "json"))
        return try TestPack(folder: Self.folder, pack: Data(contentsOf: games))
    }

    private func player(_ client: EngineClient = .bundled()) -> RecordingPlayer {
        RecordingPlayer(
            client: client, measure: TableMeasure(Self.screen), easel: Easel(Self.screen))
    }

    private func shortest() throws -> TestCase {
        let pack = try bundled()
        return try pack.test(try #require(pack.entries.min { $0.length < $1.length }))
    }

    /// The shortest recording that the fault can be put into, played with it.
    private func play(_ fault: Fault?) async throws -> Outcome {
        let pack = try bundled()
        let entries = pack.entries.filter { $0.breakable.isSuperset(of: Fault.allCases) }
        let entry = try #require(entries.min { $0.length < $1.length })
        var test = try pack.test(entry)
        if let fault { test.put(fault) }
        return try await player().play(test, losingDrawings: fault == .drawing)
    }

    @Test func aRecordingPasses() async throws {
        let outcome = try await play(nil)
        #expect(outcome.passed, "\(outcome.problem)")
    }

    @Test func aChangedDigestFailsTheMatch() async throws {
        let outcome = try await play(.digest)
        #expect(!outcome.matches && outcome.display && outcome.touch, "\(outcome.problem)")
    }

    @Test func aTouchBesideTheBoardFailsTouchAndMatch() async throws {
        let outcome = try await play(.touch)
        #expect(!outcome.matches && outcome.display && !outcome.touch, "\(outcome.problem)")
    }

    @Test func lostDrawingsFailTheDisplay() async throws {
        let outcome = try await play(.drawing)
        #expect(outcome.matches && !outcome.display && outcome.touch, "\(outcome.problem)")
    }

    @Test func aChoiceThatIsNotOfferedStopsTheRecording() async throws {
        var test = try shortest()
        test.turns[0].steps = [.choose(999)]
        let outcome = try await player().play(test)
        #expect(!outcome.matches && !outcome.touch && outcome.display)
        #expect(outcome.problem == "move 1: choice 999 is not offered")
    }

    @Test func problemsSayInWhichMoveTheyAre() async throws {
        var test = try shortest()
        test.turns[1].digest = "00000000" + test.turns[1].digest.suffix(8)
        #expect(try await player().play(test).problem == "move 2: another move was made")
        test = try shortest()
        test.end.status = "Nobody knows"
        let outcome = try await player().play(test)
        #expect(!outcome.matches && outcome.touch && outcome.problem.hasPrefix("the end: it says"))
        #expect(try await play(.drawing).problem.hasPrefix("move 1: there is no drawing"))
    }

    @Test func aRecordingThatCouldNotBeWrittenFails() async throws {
        var test = try shortest()
        test.problem = "move 9: the reason"
        let outcome = try await player().play(test)
        #expect(!outcome.matches && !outcome.touch && outcome.display)
        #expect(outcome.problem == "move 9: the reason")
    }

    /// A phone ends an app that takes more and more memory, and the whole test takes hours.
    @Test func memoryDoesNotGrowWithTheMoves() async throws {
        func inUse() -> Int {
            var all = malloc_statistics_t()
            malloc_zone_statistics(nil, &all)
            return all.size_in_use
        }
        let pack = try bundled()
        let test = try pack.test(pack.entries[0])
        let player = player()
        #expect(try await player.play(test).passed)
        let before = inUse()
        for _ in 0..<3 { _ = try await player.play(test) }
        let bytes = (inUse() - before) / (3 * test.turns.count)
        #expect(bytes < 300, "\(bytes) bytes are kept for each move")
    }

    @Test func aGameThatIsNotThereFailsAllThree() async throws {
        var test = try shortest()
        test.game = "no/such"
        let outcome = try await player().play(test)
        #expect(!outcome.matches && !outcome.display && !outcome.touch)
    }

    /// The first engine never finishes reading its games, as if it hung.
    @Test func anEngineThatDoesNotAnswerIsGivenUp() async throws {
        let starts = Mutex(0)
        let games = try #require(Bundle.main.url(forResource: "pack", withExtension: "json"))
        let client = EngineClient {
            if starts.withLock({ $0 += 1; return $0 }) == 1 { Thread.sleep(forTimeInterval: 3600) }
            return try Data(contentsOf: games)
        }
        var player = player(client)
        player.patience = .seconds(1)
        let outcome = try await player.play(try shortest())
        #expect(!outcome.matches && !outcome.display && !outcome.touch)
        #expect(outcome.problem == "open: The engine does not answer")
        player.patience = .seconds(60)
        #expect(try await player.play(try shortest()).passed)
    }

    /// A pack that counted fewer games would say that all have passed.
    @Test func aPackThatCountsOtherGamesIsRefused() async throws {
        let folder = try pack([line("a")]) {
            let games = Bundle.main.url(forResource: "pack", withExtension: "json")!
            $0["pack"] = Fingerprint(of: try! Data(contentsOf: games)).text
            $0["games"] = 1
        }
        let model = AllGamesModel(
            folder: folder, reports: temporaryReport().deletingLastPathComponent(),
            request: TestRequest())
        await model.load()
        #expect(
            model.phase
                == .refused("The test pack counts another number of games. Write it again"))
    }

    @Test func theRunGoesOnAfterItWasStopped() async throws {
        let reports = temporaryReport().deletingLastPathComponent()
        let model = AllGamesModel(reports: reports, request: TestRequest())
        await model.load()
        let recordings = try bundled().entries.count
        #expect(model.phase == .stopped && model.tally?.recordings == recordings)
        model.start()
        model.suspend()
        await model.settle()
        #expect(model.phase == .stopped && model.tally?.run == 0)
        model.resume()
        #expect(model.running)
        await model.settle()
        #expect(model.phase == .done && model.tally?.passed == true)
        // What has an outcome is not run again.
        let written = try Data(contentsOf: model.reportURL)
        let again = AllGamesModel(reports: reports, request: TestRequest())
        await again.load()
        #expect(again.phase == .done && again.tally?.run == recordings)
        #expect(try Data(contentsOf: again.reportURL) == written)
    }

    // MARK: The screen

    /// A table with a board and a hand, as the engine would send it.
    private func scene(
        piece: String = #"{"drawing":"a","at":{"x":50,"y":50},"size":20}"#, width: String = "100",
        ink: String = "#336699", shape: String? = nil, spot: String = "A1"
    ) throws -> TableScene {
        let shape = shape ?? #"{"path":"M0 0L100 0L100 100L0 100Z","fill":"\#(ink)"}"#
        let text = ##"""
            {"complete":true,"zoom":4,"drawings":[
              {"name":"a","shapes":[{"path":"M-0.5 0L0.5 0","stroke":{"ink":"#000000","width":0.1}}]},
              {"name":"empty","shapes":[]}],
             "panels":[
              {"kind":"board","owner":0,"label":"Board","width":\##(width),"height":100,
               "backdrop":[\##(shape)],"under":[],"pieces":[\##(piece)],"over":[],
               "spots":[{"at":{"x":50,"y":50},"reach":2,"label":"\##(spot)","use":"open"}]},
              {"kind":"hand","owner":1,"label":"Hand","width":100,"height":20,"backdrop":[],
               "under":[],"pieces":[],"over":[],"spots":[]}]}
            """##
        var book = SceneBook()
        return book.complete(try JSONDecoder().decode(TableScene.self, from: Data(text.utf8)))
    }

    private static let room = CGRect(x: 6, y: 50, width: 378, height: 500)

    private func layout(_ scene: TableScene, in room: CGRect = Self.room) -> TestLayout {
        TestLayout(
            layout: TableLayout(scene: scene, players: 2, room: .stacked(room), line: 24),
            rooms: [Self.room])
    }

    /// What keeps a scene from being painted.
    private func fault(_ scene: TableScene, in room: CGRect = Self.room) async -> String? {
        let layout = layout(scene, in: room)
        if let fault = layout.fault(in: scene) { return fault }
        let drawings = Dictionary(uniqueKeysWithValues: scene.drawings.map { ($0.name, $0.shapes) })
        return await Easel(Self.screen).paint(scene, of: drawings, layout: layout.layout)
    }

    @Test func whatCannotBePaintedIsNoticed() async throws {
        #expect(await fault(try scene()) == nil)
        func piece(_ drawing: String, x: String = "50", size: String = "20") -> String {
            #"{"drawing":"\#(drawing)","at":{"x":\#(x),"y":50},"size":\#(size)}"#
        }
        #expect(await fault(try scene(piece: piece("b"))) == "there is no drawing \"b\"")
        #expect(await fault(try scene(piece: piece("empty")))?.contains("not painted") == true)
        #expect(await fault(try scene(piece: piece("a", size: "0"))) == "a piece of panel 0 has no size")
        #expect(await fault(try scene(width: "0")) == "panel 0 has no size")
        #expect(await fault(try scene(spot: "")) == "a spot of panel 0 has no label")
        // This is a picture and not a letter, so it has no outline.
        let picture = ##"{"text":"\##u{1F600}","at":{"x":5,"y":5},"size":9,"ink":"label"}"##
        #expect(await fault(try scene(shape: picture))?.hasPrefix("there are no letters") == true)
        // What cannot be read is a fault of the engine, and nothing of it is shown.
        for bad in ["1e999", "null", "\"5\""] {
            #expect(throws: (any Error).self, "\(bad)") { try scene(piece: piece("a", x: bad)) }
        }
        #expect(throws: (any Error).self) { try scene(ink: "purple") }
        #expect(throws: (any Error).self) { try scene(shape: ##"{"circle":5,"fill":"#000000"}"##) }
        #expect(throws: (any Error).self) { try scene(shape: ##"{"path":"M0 0A5 5","fill":"#000000"}"##) }
    }

    /// Every kind of shape leaves the marks that the test counts on.
    @Test func whatIsPaintedIsCounted() async throws {
        let shapes = [
            ##"{"path":"M0 0L9 9","fill":"#336699","stroke":{"ink":"target","width":1}}"##,
            ##"{"path":"M0 0L9 9","stroke":{"ink":"target","width":1,"dash":"dotted"}}"##,
            ##"{"text":"10","at":{"x":0,"y":0},"size":0.5,"ink":"label"}"##,
        ]
        for dark in [false, true] {
            var screen = Self.screen
            screen.dark = dark
            for shape in shapes {
                let scene = try scene(shape: shape)
                let drawings = ["a": scene.panels[0].backdrop ?? []]
                #expect(
                    await Easel(screen).paint(scene, of: drawings, layout: layout(scene).layout)
                        == nil, "\(shape)")
            }
        }
    }

    @Test func aPanelThatIsNotAllOnTheScreenIsNoticed() async throws {
        let scene = try scene()
        for (x, y) in [(0.0, 300.0), (-60, 0), (0, -100)] {
            let fault = await fault(scene, in: Self.room.offsetBy(dx: x, dy: y))
            #expect(fault?.hasSuffix("is not all on the screen") == true, "\(x) \(y)")
        }
        #expect(await fault(scene, in: CGRect(x: 6, y: 50, width: 378, height: 20)) != nil)
    }

    @Test func aTouchBesideTheScreenDoesNotCount() throws {
        let scene = try scene()
        let shown = layout(scene)
        let middle = CGPoint(x: 50, y: 50)
        #expect(shown.touch(middle, on: 0)?.panel == 0)
        #expect(shown.touch(CGPoint(x: -1000, y: -1000), on: 0) == nil)
        #expect(layout(scene, in: Self.room.offsetBy(dx: 0, dy: 600)).touch(middle, on: 0) == nil)
        // Zoomed in, every place of the board is found again.
        for x in stride(from: 1.0, through: 99, by: 7) {
            for y in stride(from: 1.0, through: 99, by: 7) {
                let place = CGPoint(x: x, y: y)
                let close = shown.zoomed(on: place, of: 0, zoom: scene.zoom)
                let found = try #require(close.touch(place, on: 0))
                #expect(close.layout.zoom.scale > 2 && found.panel == 0)
                #expect(hypot(found.position.x - x, found.position.y - y) < 0.01)
            }
        }
    }

    /// The test works out where the table screen puts things. This asks the table screen itself.
    @Test(
        arguments: [
            CGSize(width: 375, height: 647), CGSize(width: 440, height: 860),
            CGSize(width: 667, height: 375), CGSize(width: 832, height: 419),
        ], [DynamicTypeSize.large, .accessibility5])
    func theTableIsLaidOutAsOnTheTableScreen(size: CGSize, text: DynamicTypeSize) async throws {
        let client = EngineClient.bundled()
        let model = AppModel(client: client)
        let window = UIWindow(windowScene: try await windowScene())
        let outside = UIViewController()
        window.rootViewController = outside
        window.isHidden = false
        defer { window.isHidden = true }
        let measure = TableMeasure(TestScreen(size: size, textSize: text))
        for game in [
            "board/war/replacement/checkmate/chess/Chess", "board/race/escape/Backgammon",
            "board/sow/two_rows/Oware", "dominoes/Block", "math/Mastermind", "math/hand/Morra",
            "board/war/replacement/checkmate/shogi/Shogi", "math/So Long Sucker",
            "board/race/escape/Pagade Kayi Ata (Sixteen-handed)", "puzzle/deduction/Sudoku",
        ] {
            let table = TableModel(name: game, pack: game, client: client, store: nil)
            try await table.open(game: .pack(game), options: [], ruleset: nil, seats: [])
            /// Waits for the answer. A page to pass the device on hides the table until it is left.
            func settled() async {
                await table.settle()
                guard table.view?.passTo != nil else { return }
                table.look()
                await table.settle()
            }
            await settled()
            var seen: TableLayout?
            let host = UIHostingController(
                rootView: TableScreen(table: table, onLayout: { seen = $0 })
                    .environment(model)
                    .environment(\.dynamicTypeSize, text))
            host.safeAreaRegions = []
            host.view.frame = CGRect(origin: .zero, size: size)
            outside.view.addSubview(host.view)
            var wanted = try measured()
            func measured() throws -> TableLayout {
                let (view, position) = (try #require(table.view), try #require(table.scene))
                return measure.layout(position, of: table, view: view).layout
            }
            func agrees() -> Bool {
                guard let seen, seen.panels.count == wanted.panels.count else { return false }
                return zip([seen.boardArea] + seen.panels, [wanted.boardArea] + wanted.panels)
                    .allSatisfy { seen, wanted in
                        abs(seen.minX - wanted.minX) <= 1 && abs(seen.minY - wanted.minY) <= 1
                            && abs(seen.maxX - wanted.maxX) <= 1 && abs(seen.maxY - wanted.maxY) <= 1
                    }
            }
            func compare(_ position: String) async throws {
                wanted = try measured()
                let start = ContinuousClock.now
                while !agrees(), .now - start < .seconds(5) {
                    host.view.layoutIfNeeded()
                    try await Task.sleep(for: .milliseconds(20))
                }
                #expect(agrees(), "\(game), \(position): \(String(describing: seen)), not \(wanted)")
            }
            try await compare("the opening")
            // Choices that come after a touch take room from the board, which it does not get back.
            if let place = table.scene?.firstOpen {
                table.pick(panel: place.panel, spot: place.spot)
                await settled()
                try await compare("after a touch")
            }
            if let choice = table.view?.choices.first {
                table.play(choice)
                await settled()
                try await compare("after a choice")
            }
            host.view.removeFromSuperview()
            measure.forget()
            await table.leave()
        }
    }

    /// The scene of the app, which can still be on its way when the first test begins.
    private func windowScene() async throws -> UIWindowScene {
        func connected() -> UIWindowScene? {
            UIApplication.shared.connectedScenes.first as? UIWindowScene
        }
        let start = ContinuousClock.now
        while connected() == nil, .now - start < .seconds(30) {
            try await Task.sleep(for: .milliseconds(20))
        }
        return try #require(connected())
    }

    /// Or the phone would open a game file in the test and not in the app for players.
    @Test func theTestAppOpensNoFiles() {
        for key in ["CFBundleDocumentTypes", "UTExportedTypeDeclarations"] {
            #expect(Bundle.main.object(forInfoDictionaryKey: key) == nil, "\(key)")
        }
    }

    @Test func theCommandLineIsRead() {
        let request = TestRequest(
            ["app", "-games.run", "-games.part", "2", "-games.parts", "4", "-games.break", "touch"])
        #expect(request.run && !request.exit && request.part == 2 && request.parts == 4)
        #expect(request.fault == .touch)
        #expect(TestRequest(["app"]) == TestRequest())
    }
}

extension TableScene {
    /// The first spot that a player can touch.
    fileprivate var firstOpen: (panel: Int, spot: Int)? {
        for (panel, each) in panels.enumerated() {
            if let spot = each.spots.firstIndex(where: { $0.use == .open }) { return (panel, spot) }
        }
        return nil
    }
}

extension FileHandle {
    fileprivate func appending(_ text: String) throws {
        try seekToEnd()
        try write(contentsOf: Data(text.utf8))
        try close()
    }
}
#else
import Foundation
import Testing

@testable import LudiiPlayer

struct NoTestCommandsTests {
    /// The engine that players get knows nothing of the all-games test.
    @Test func theEngineRefusesTheTestCommands() async throws {
        #expect(Bundle.main.url(forResource: "tests", withExtension: nil) == nil)
        let games = try #require(Bundle.main.url(forResource: "pack", withExtension: "json"))
        let engine = EngineThread { try Data(contentsOf: games) }
        defer { engine.close() }
        let command = Data(#"{"v":1,"request":1,"op":"digest","session":1}"#.utf8)
        let reply = try JSONDecoder().decode(Reply.self, from: try await engine.answer(command))
        #expect(reply.error?.kind == .request)
    }
}
#endif
