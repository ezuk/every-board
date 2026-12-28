import Foundation
import Observation
import SwiftUI

/// Everything the app has on screen.
@MainActor @Observable final class AppModel {
    let client: EngineClient
    let store: SaveStore
    let pictures: Pictures

    private(set) var games: [Listing] = []
    /// The place of each game of the pack in the library.
    private(set) var places: [String: Int] = [:]
    /// The game to offer to someone who only wants to try one.
    private(set) var first: String?
    /// The games that many people know.
    private(set) var known: [Listing] = []
    private(set) var loading = true
    private(set) var loadFailure: String?
    private(set) var saved: [SavedGame] = []
    private(set) var damaged: [URL] = []
    var page: PageModel? {
        didSet { if oldValue !== page { oldValue?.cancel() } }
    }
    private(set) var table: TableModel?
    /// Whether the settings are shown.
    var settings = false
    /// Something that went wrong outside a game or a page.
    var alert: String?
    private var startup: Task<Void, Never>?

    init(
        client: EngineClient = .bundled(prepare: Lettering.prepare), store: SaveStore = SaveStore(),
        pictures: Pictures = Pictures()
    ) {
        self.client = client
        self.store = store
        self.pictures = pictures
    }

    /// The unfinished games, the newest first.
    var unfinished: [SavedGame] {
        saved.filter { !$0.over && $0.id != table?.id }
    }

    /// Reads the library and goes back to the game that was on the table. Only the first call does
    /// anything, and every call waits until that has been done.
    func start() async {
        let startup = startup ?? Task { await load() }
        self.startup = startup
        await startup.value
    }

    private func load() async {
        await refreshSaved()
        let open = await store.open()
        if let open, let game = await store.read(open) { resume(game) }
        do {
            if case .library(let library) = try await client.send(.library) {
                games = library.games
                places = Dictionary(
                    games.enumerated().map { ($1.id, $0) }, uniquingKeysWith: { first, _ in first })
                first = library.first
                known = (library.known ?? []).compactMap(listing)
            }
        } catch {
            loadFailure = error.localizedDescription
        }
        loading = false
    }

    func refreshSaved() async {
        let contents = await store.all()
        saved = contents.games
        damaged = contents.damaged
    }

    func listing(_ id: String) -> Listing? {
        places[id].map { games[$0] }
    }

    func show(_ game: Listing) {
        let page = PageModel(origin: .pack(game.id), listing: game, client: client)
        self.page = page
        Task { await page.load() }
    }

    /// Starts the game that the pack suggests. Its page only shows if that does not work.
    func tryGame() async {
        guard let game = first.flatMap(listing) else { return }
        let page = PageModel(origin: .pack(game.id), listing: game, client: client)
        guard let table = await page.play(on: store) else {
            self.page = page
            await page.load()
            return
        }
        // Something else may have been opened while the game was set up.
        guard self.page == nil, self.table == nil else { return await table.delete() }
        self.table = table
    }

    /// Starts the game of the page that is shown.
    func play() async {
        guard let page, let table = await page.play(on: store) else { return }
        // The page may have been closed while the game was set up.
        guard self.page === page else { return await table.delete() }
        self.page = nil
        self.table = table
    }

    func resume(_ game: SavedGame) {
        // Two cards can be touched at once.
        guard table == nil else { return }
        let table = TableModel(
            id: game.id, name: game.name, pack: game.pack, client: client, store: store)
        page = nil
        self.table = table
        Task { await table.resume(game.save) }
    }

    func leaveTable() async {
        guard let table else { return }
        await table.leave()
        self.table = nil
        await refreshSaved()
    }

    func deleteTable() async {
        guard let table else { return }
        await table.delete()
        self.table = nil
        await refreshSaved()
    }

    func delete(_ game: SavedGame) async {
        await store.delete(game.id)
        await refreshSaved()
    }

    func deleteDamaged() async {
        for file in damaged { await store.remove(file) }
        await refreshSaved()
    }

    func deleteEverything() async {
        await store.deleteAll()
        await refreshSaved()
    }

    /// Opens files of the player's own: from the file picker, the Files app or a share sheet.
    func open(_ urls: [URL]) async {
        // A file that started the app waits until the last game is back on the table.
        await start()
        settings = false
        defer { OwnFiles.discard(urls) }
        do {
            switch try await OwnFiles.read(urls) {
            case .game(let file, let definitions):
                await show(file: file, definitions: definitions)
            case .definitions(let definitions):
                if let page, case .own = page.origin {
                    await page.add(definitions: definitions)
                } else {
                    tell("Choose a .lud file together with its .def files.")
                }
            case .save(let save):
                await open(save: save)
            }
        } catch {
            tell(error.localizedDescription)
        }
    }

    /// Opens a game whose text the player has pasted.
    func open(pasted text: String) async {
        await start()
        await show(file: TextFile(name: "Pasted game.lud", text: text), definitions: [])
    }

    /// Shows the page of a game of the player's own.
    private func show(file: TextFile, definitions: [TextFile]) async {
        if table != nil { await leaveTable() }
        let page = PageModel(
            origin: .own(file: file, definitions: definitions), listing: nil, client: client)
        self.page = page
        await page.load()
    }

    /// Says what went wrong where the player is looking.
    private func tell(_ message: String) {
        if let page {
            page.failure = Problem(kind: .refused, message: message)
        } else if let table {
            table.notice = message
        } else {
            alert = message
        }
    }

    private func open(save: JSONValue) async {
        if table != nil { await leaveTable() }
        let pack = save["game"]?["pack"]?.string
        let table = TableModel(
            name: save["name"]?.string ?? "Saved game", pack: pack, client: client, store: store)
        page = nil
        self.table = table
        do {
            try await table.restore(save)
        } catch {
            // The player may have left while the game was set up.
            guard self.table === table else { return }
            self.table = nil
            // Being stopped by the player is not a failure.
            if (error as? Problem)?.kind != .cancelled { alert = error.localizedDescription }
        }
    }

    /// Drops what can be worked out again.
    func lowMemory() {
        Lettering.forget()
        Task { await pictures.forget() }
    }
}
