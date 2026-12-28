import Foundation
import Observation

/// What is read about a game and chosen before it starts.
@MainActor @Observable final class PageModel: Identifiable {
    nonisolated let id = UUID()
    private(set) var origin: Origin
    /// The game's place in the library, if it is from the pack.
    let listing: Listing?
    private(set) var page: GamePage?
    /// Why the page or the game could not be opened.
    var failure: Problem?
    private(set) var options: [String] = []
    private(set) var ruleset: Int?
    /// Who plays, the first player first.
    var seats: [Seat] = []
    private(set) var opening = false

    private let client: EngineClient

    init(origin: Origin, listing: Listing?, client: EngineClient) {
        self.origin = origin
        self.listing = listing
        self.client = client
    }

    var name: String {
        page?.name ?? listing?.name ?? fileName
    }

    private var fileName: String {
        if case .own(let file, _) = origin { file.name } else { "" }
    }

    /// The first player is a person and the others are the computer.
    static func seats(for players: Int) -> [Seat] {
        (0..<max(players, 0)).map { $0 == 0 ? .human : .computer }
    }

    /// Reads the page with the options as they are, and says whether that worked.
    @discardableResult func load() async -> Bool {
        do {
            let payload = try await client.send(
                .page(game: origin, options: options, ruleset: ruleset), for: id)
            guard case .page(let page) = payload else { return false }
            if seats.count != page.players { seats = Self.seats(for: page.players) }
            self.page = page
            failure = page.problem
            return page.problem == nil
        } catch {
            fail(with: error)
            return false
        }
    }

    /// Keeps what went wrong. Being stopped by the player is not a failure.
    private func fail(with error: any Error) {
        let problem = error as? Problem
        failure = problem?.kind == .cancelled ? nil : problem
    }

    func choose(group: Int, item: Int) async {
        guard let page else { return }
        options = page.options.enumerated().map { index, choices in
            choices.items[index == group ? item : choices.chosen].id
        }
        ruleset = nil
        await load()
    }

    func choose(ruleset number: Int) async {
        ruleset = number
        options = []
        await load()
    }

    /// Adds definition files to a file of the player's own.
    func add(definitions: [TextFile]) async {
        guard case .own(let file, let old) = origin else { return }
        let names = Set(definitions.map(\.name))
        origin = .own(file: file, definitions: old.filter { !names.contains($0.name) } + definitions)
        failure = nil
        await load()
    }

    /// Opens the game on a table. Nothing if the engine will not have it, and then `failure` says why.
    func play(on store: SaveStore) async -> TableModel? {
        opening = true
        defer { opening = false }
        // The seats have to be those of the options chosen last.
        guard await load() else { return nil }
        var pack: String?
        if case .pack(let id) = origin { pack = id }
        let table = TableModel(name: name, pack: pack, client: client, store: store)
        do {
            try await table.open(
                game: origin, options: options, ruleset: ruleset, seats: seats, for: id)
            return table
        } catch {
            fail(with: error)
            return nil
        }
    }

    /// A report of a game that cannot be opened, as a file that can be shared.
    func report(_ words: String) async -> URL? {
        var subject = Subject()
        subject.game = origin
        subject.options = options
        subject.ruleset = ruleset
        subject.trouble = failure?.message
        return await client.report(subject, words: words)
    }

    /// Stops what the page is waiting for.
    func cancel() {
        Task { await client.stop(id) }
    }
}
