import Foundation
import Testing

@testable import LudiiPlayer

struct SavingTests {
    private func store() -> SaveStore {
        SaveStore(folder: URL.temporaryDirectory.appending(path: UUID().uuidString))
    }

    private func game(_ decisions: Int, id: UUID = UUID()) -> SavedGame {
        SavedGame(
            id: id, name: "Game", pack: "a/b", players: 2, updated: .now, decisions: decisions,
            over: false, status: "Player 1 to move",
            save: .object(["version": .int(1), "decisions": .array([])]))
    }

    @Test func aDamagedFileGivesWayToTheVersionBefore() async throws {
        let store = store()
        let id = UUID()
        try await store.write(game(1, id: id))
        try await store.write(game(2, id: id))
        #expect(await store.read(id)?.decisions == 2)
        let file = store.folder.appending(path: "\(id.uuidString).json")
        try Data("half a fi".utf8).write(to: file)
        #expect(await store.read(id)?.decisions == 1)
        #expect(await store.all().games.map(\.decisions) == [1])
    }

    /// An older version of the app saved no pictures.
    @Test func aGameWithoutAPictureIsStillRead() throws {
        let old = try JSONEncoder().encode(game(1))
        #expect(!String(decoding: old, as: UTF8.self).contains("picture"))
        let read = try JSONDecoder().decode(SavedGame.self, from: old)
        #expect(read.decisions == 1 && read.board == nil)
    }

    @Test func aFileWithoutABackupIsReported() async throws {
        let store = store()
        try await store.write(game(3))
        let bad = store.folder.appending(path: "bad.json")
        try Data("{}".utf8).write(to: bad)
        var contents = await store.all()
        #expect(contents.games.count == 1 && contents.damaged.map(\.lastPathComponent) == ["bad.json"])
        await store.remove(bad)
        contents = await store.all()
        #expect(contents.damaged.isEmpty)
        #expect(await store.size() > 0)
        await store.deleteAll()
        #expect(await store.all().games.isEmpty)
    }

    @Test func filesOfThePlayerAreToldApart() async throws {
        let folder = URL.temporaryDirectory.appending(path: UUID().uuidString)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        func file(_ name: String, _ text: String) throws -> URL {
            let url = folder.appending(path: name)
            try Data(text.utf8).write(to: url)
            return url
        }
        let lud = try file("A.lud", "(game \"A\")\n  (second line)")
        let def = try file("B.def", "(define \"B\" 1)")
        guard case .game(let game, let definitions) = try await OwnFiles.read([def, lud]) else {
            Issue.record("not a game")
            return
        }
        #expect(game.name == "A.lud" && definitions.map(\.name) == ["B.def"])
        let problem = Problem(kind: .text, message: "", file: "A.lud", line: 2)
        #expect(
            OwnFiles.line(of: problem, in: .own(file: game, definitions: definitions))
                == "(second line)")
        await #expect(throws: FileProblem.self) { try await OwnFiles.read([file("c.ludsave", "[]")]) }
        await #expect(throws: FileProblem.self) { try await OwnFiles.read([file("c.txt", "x")]) }
        guard case .save = try await OwnFiles.read([file("d.ludsave", #"{"game":{},"decisions":[]}"#)])
        else {
            Issue.record("not a save")
            return
        }
    }

    /// Whatever editor a file comes from.
    @Test(arguments: [
        Data("(game \"Bräme\")".utf8), Data([0xEF, 0xBB, 0xBF] + "(game \"Bräme\")".utf8),
        "(game \"Bräme\")".data(using: .utf16)!, "(game \"Bräme\")".data(using: .windowsCP1252)!,
    ])
    func textsInOtherEncodingsAreRead(data: Data) async throws {
        let folder = URL.temporaryDirectory.appending(path: UUID().uuidString)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        let url = folder.appending(path: "a.lud")
        try data.write(to: url)
        guard case .game(let file, _) = try await OwnFiles.read([url]) else {
            Issue.record("not a game")
            return
        }
        #expect(file.text == "(game \"Bräme\")")
    }

    @Test func aFileThatIsTooLargeOrGoneIsRefused() async throws {
        let folder = URL.temporaryDirectory.appending(path: UUID().uuidString)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        let large = folder.appending(path: "a.lud")
        try Data(count: OwnFiles.largest + 1).write(to: large)
        await #expect(throws: FileProblem(message: "a.lud is too large to open.")) {
            try await OwnFiles.read([large])
        }
        await #expect(throws: FileProblem(message: "b.lud cannot be read.")) {
            try await OwnFiles.read([folder.appending(path: "b.lud")])
        }
    }

    /// The store cannot write where a file is in the way of its folder.
    @Test func aFullOrBrokenDiskIsReported() async throws {
        let folder = URL.temporaryDirectory.appending(path: UUID().uuidString)
        try Data().write(to: folder)
        await #expect(throws: (any Error).self) {
            try await SaveStore(folder: folder).write(game(1))
        }
    }
}

struct SearchTests {
    private func listing(_ name: String, _ aliases: [String] = [], kind: String = "War", players: Int = 2)
        -> Listing
    {
        Listing(id: name, name: name, aliases: aliases, kind: kind, summary: "", players: players)
    }

    @Test func searchIgnoresCaseAccentsAndPunctuation() {
        let index = SearchIndex([
            listing("Pétanque", ["Boules"]), listing("Tic-Tac-Toe", kind: "Line"),
            listing("Nine Men's Morris", ["Merels"], kind: "Line", players: 1),
        ])
        func find(_ text: String, kind: String? = nil, players: Int? = nil) -> [String] {
            index.find(text, kind: kind, players: players).map(\.name)
        }
        #expect(find("PETAN") == ["Pétanque"] && find("boul") == ["Pétanque"])
        #expect(find("tic tac toe") == ["Tic-Tac-Toe"] && find("tic-t") == ["Tic-Tac-Toe"])
        for text in ["nine mens", "nine men’s morris", "morris nine ", "ERELS"] {
            #expect(find(text) == ["Nine Men's Morris"], "\(text)")
        }
        #expect(find("", kind: "War") == ["Pétanque"] && find(" ", players: 1).count == 1)
        #expect(find("tac", kind: "War").isEmpty && find("nothing").isEmpty)
        #expect(index.kinds == ["Line", "War"] && index.players == [1, 2])
    }

    @Test func theClosestNamesComeFirst() {
        let index = SearchIndex([
            listing("Alice Chess"), listing("Banqi", kind: "Chess family"), listing("Chess"),
            listing("Chessence"), listing("Dog Chess Go"), listing("Shatranj", ["Chess"]),
        ])
        #expect(index.find("chess", kind: nil, players: nil).map(\.name)
            == ["Chess", "Shatranj", "Chessence", "Alice Chess", "Dog Chess Go", "Banqi"])
    }
}
