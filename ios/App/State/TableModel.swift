import Observation
import SwiftUI

/// A game on the table: what is shown of it and everything that can be done with it.
///
/// Commands go to the engine one at a time, in the order they were given, and every change is
/// saved before the next command is sent.
@MainActor @Observable final class TableModel {
    /// The number under which the game is saved.
    let id: UUID
    private(set) var name: String
    /// The identifier in the pack, unless the game is from a file of the player's own.
    let pack: String?
    private(set) var view: GameView?
    /// The position with everything that the engine sends only once.
    private(set) var scene: TableScene?
    private(set) var drawings: [String: [Shape]] = [:]
    /// For each drawing that has one, the number of the shape that light falls on.
    private(set) var bodies: [String: Int] = [:]
    /// Goes up whenever pieces have moved, for the animation.
    private(set) var moves = 0
    private(set) var thinking = false
    /// Something the player did takes so long that they may want to stop it.
    private(set) var slow = false
    /// Something that went wrong, said in one line.
    var notice: String?
    /// The game could not be opened or restored at all.
    private(set) var failure: Problem?
    /// The last save, as the engine wrote it.
    private(set) var save: JSONValue?
    /// The last thing that the engine would not do or could not.
    var lastProblem: Problem?
    #if ALL_GAMES
    /// Drops the drawings of the next position that has some, to show that the test notices.
    var losesDrawings = false
    #endif

    /// Whether a touch on the board does anything.
    var takesTouches: Bool { view.map { !$0.over } ?? false }

    /// Set while the app is in front. The computer only thinks then.
    var active = true {
        didSet { if active { think() } else { Task { await stopThinking() } } }
    }
    /// Set while a sheet hides the table, so that the computer waits.
    var covered = false {
        didSet { if covered { Task { await stopThinking() } } else { think() } }
    }

    /// How long the computer thinks about a move.
    static var thinkTime: Duration = .seconds(1)
    /// Set once the computer has moved and has another move to make with a person at the table,
    /// which gets half the time.
    private var further = false
    /// How long something may take before it counts as slow.
    static let patience: Duration = .milliseconds(700)

    private let client: EngineClient
    /// Nothing is saved without one.
    private let store: SaveStore?
    private var session: Int?
    private var book = SceneBook()
    private var queue: Task<Void, Never>?
    private var thought: Task<Void, Never>?
    /// Who asks when the computer thinks, so that stopping it stops nothing else.
    private let thinker = UUID()
    private var waiting = 0
    /// Set once the table has been left. What is still under way then starts nothing new.
    private var left = false
    /// Whether the board has coordinates around it.
    private let coordinates = UserDefaults.standard.bool(forKey: Setting.coordinates)
    /// How often in a row the engine has failed without the position moving on.
    private var failures = 0

    init(
        id: UUID = UUID(), name: String, pack: String?, client: EngineClient, store: SaveStore?
    ) {
        self.id = id
        self.name = name
        self.pack = pack
        self.client = client
        self.store = store
    }

    // MARK: Starting

    /// Opens a new game. Throws if the engine will not have it, and then nothing has changed. The
    /// `owner` can stop it.
    func open(
        game: Origin, options: [String], ruleset: Int?, seats: [Seat], for owner: UUID? = nil
    ) async throws {
        let payload = try await client.send(.open(
            game: game, options: options, ruleset: ruleset, seats: seats, seed: randomSeed()),
            for: owner)
        try await start(payload)
        if seats.contains(.computer) { notice = view?.computerRefusal }
    }

    /// Goes on with a saved game.
    func restore(_ save: JSONValue) async throws {
        self.save = save
        try await start(try await client.send(.restore(save: save), for: id))
    }

    /// Restores a saved game on the table, and keeps the problem if it cannot be done.
    func resume(_ save: JSONValue) async {
        // Marked again once the game is back, so that one that ends the app is not tried forever.
        await store?.setOpen(nil)
        do {
            try await restore(save)
        } catch {
            if !left { failure = problem(error) }
        }
    }

    private func start(_ payload: Payload) async throws {
        guard case .view(let session, let name, var view) = payload else {
            throw Problem(kind: .broken, message: "The engine gave no game")
        }
        if coordinates, case .view(_, _, let marked) = try? await client.send(
            .view(Which(session: session), coordinates: true))
        {
            view = marked
        }
        guard !left else {
            _ = try? await client.send(.close(session: session))
            throw Problem(kind: .cancelled, message: "The game has been left")
        }
        self.session = session
        self.name = name
        self.view = nil
        book = SceneBook()
        show(view)
        await write()
        await store?.setOpen(id)
        think()
    }

    #if ALL_GAMES
    // MARK: The all-games test

    /// Opens a game of the pack with listed chance results instead of a seed, every player a person.
    func open(listed chance: String, game: String, options: [String]) async throws {
        try await start(try await client.send(.openListed(
            game: .pack(game), options: options, chance: chance)))
    }

    /// The engine's digest of the position, as a test pack holds it.
    func digest() async throws -> String {
        guard let session,
            case .digest(let digest) = try await client.send(.digest(session: session))
        else { throw Problem(kind: .broken, message: "The engine gave no digest") }
        return digest
    }
    #endif

    // MARK: What a player does

    func touch(_ touch: TableLayout.Touch) {
        choose {
            .touch(
                $0, panel: touch.panel, x: touch.position.x, y: touch.position.y, reach: touch.reach)
        }
    }

    func pick(panel: Int, spot: Int) {
        choose { .pick($0, panel: panel, spot: spot) }
    }

    func play(_ choice: GameView.Choice) {
        choose { .play($0, choice: choice.number) }
    }

    /// Something chosen on the position that is shown. It counts for no other: of two quick touches
    /// the second must not fall on the position after the first.
    private func choose(_ command: @escaping (Which) -> Command) {
        guard let view, !view.computer else { return }
        act(on: view.revision, command)
    }

    func look() { act { .look($0) } }
    func undo() { act { .undo($0) } }
    func redo() { act { .redo($0) } }
    func restart() { act { .restart($0, seed: randomSeed()) } }
    func set(seats: [Seat]) { act { .seats($0, seats: seats) } }

    /// The decisions so far.
    func history() async -> [Turn] {
        guard let session, case .history(let turns) = try? await client.send(.history(session: session))
        else { return [] }
        return turns
    }

    /// A decision in words, with the player who made it.
    func label(of turn: Turn) -> String {
        let name = view?.players.first { $0.number == turn.player }?.name
        return [name, turn.label].compactMap(\.self).joined(separator: ": ")
    }

    /// What a screen reader says after a change: the move that was just made, if there was one, and
    /// what the game says now. Nothing if there has been another change since.
    func spoken(moved: Bool) async -> String? {
        let revision = view?.revision
        let last = moved ? await history().last : nil
        guard let view, view.revision == revision else { return nil }
        return ([last.map(label)].compactMap(\.self) + view.notes + [view.status])
            .joined(separator: ". ")
    }

    /// The position after a number of decisions, with all its backdrops and drawings.
    func recall(_ decisions: Int) async -> TableScreen.Recalled? {
        guard let session,
            case .recall(let scene) = try? await client.send(
                .recall(session: session, decisions: decisions))
        else { return nil }
        var book = SceneBook()
        let whole = book.complete(scene)
        return .init(scene: whole, drawings: book.drawings, bodies: book.bodies, after: decisions)
    }

    /// What there is to read about the game, with the options it is played with.
    func rules() async -> GamePage? {
        guard let game = save?["game"], let data = try? JSONEncoder().encode(game),
            let origin = try? JSONDecoder().decode(Origin.self, from: data)
        else { return nil }
        var options: [String] = []
        if case .array(let chosen) = save?["options"] { options = chosen.compactMap(\.string) }
        var ruleset: Int?
        if case .int(let number) = save?["ruleset"] { ruleset = Int(number) }
        let command = Command.page(game: origin, options: options, ruleset: ruleset)
        guard case .page(let page) = try? await client.send(command) else { return nil }
        return page
    }

    /// The save as a file holds it.
    func exported() -> Data? {
        guard let save else { return nil }
        let encoder = JSONEncoder()
        encoder.outputFormatting = [.prettyPrinted, .sortedKeys]
        return try? encoder.encode(save)
    }

    /// A report of a problem with this game, as a file that can be shared.
    func report(_ words: String) async -> URL? {
        var subject = Subject()
        if failure == nil, let session { subject.session = session } else { subject.save = save }
        subject.trouble = failure?.message
        return await client.report(subject, words: words)
    }

    /// Stops what is going on and forgets the session. The save stays unless the game is over or
    /// nothing has happened in it.
    func leave() async {
        await close()
        if view.map({ $0.over || $0.decisions == 0 }) ?? false { await store?.delete(id) }
        await store?.setOpen(nil)
    }

    func delete() async {
        await close()
        await store?.delete(id)
        await store?.setOpen(nil)
    }

    /// Ends the session. The last move is still made and saved, unless it takes long.
    private func close() async {
        left = true
        // A saved game that is still being set up has nothing to lose.
        if session == nil { await client.stop(id) }
        await stopThinking()
        let stopping = Task {
            while !Task.isCancelled {
                try await Task.sleep(for: Self.patience)
                await client.stop(id)
            }
        }
        await queue?.value
        stopping.cancel()
        if let session {
            do { _ = try await client.send(.close(session: session)) } catch { lastProblem = problem(error) }
        }
        session = nil
    }

    /// Waits until everything asked for so far has been done.
    func settle() async {
        await queue?.value
    }

    /// Stops the command that is being carried out.
    func cancel() {
        Task { await client.stop(id) }
    }

    // MARK: The queue

    /// Puts a command in the queue. With a revision it only counts for that one.
    private func act(on revision: Int? = nil, _ command: @escaping (Which) -> Command) {
        guard !left else { return }
        let before = queue
        waiting += 1
        further = false
        // Anything a player does stops the computer at once.
        let stopping = Task { await stopThinking() }
        queue = Task {
            await before?.value
            await stopping.value
            let clock = Task {
                try await Task.sleep(for: Self.patience)
                slow = true
            }
            await carryOut(command, on: revision)
            clock.cancel()
            slow = false
            waiting -= 1
            if waiting == 0 { think() }
        }
    }

    private func carryOut(_ command: (Which) -> Command, on revision: Int?) async {
        guard let session, let view, revision == nil || revision == view.revision else { return }
        let which = Which(session: session, revision: view.revision)
        do {
            try await take(try await client.send(command(which), for: id))
        } catch {
            await recover(from: problem(error))
        }
    }

    /// Shows a new position and saves it.
    private func take(_ payload: Payload) async throws {
        guard case .view(let session, _, let view) = payload, session == self.session else { return }
        guard view.revision >= self.view?.revision ?? 0 else { return }
        show(view)
        await write()
    }

    private func show(_ view: GameView) {
        #if ALL_GAMES
        var view = view
        if losesDrawings, !view.scene.drawings.isEmpty {
            view.scene.drawings = []
            losesDrawings = false
        }
        #endif
        if let before = self.view, view.decisions != before.decisions { failures = 0 }
        let scene = book.complete(view.scene)
        let moved = scene.panels.contains { $0.pieces.contains { $0.from != nil } }
        self.view = view
        self.scene = scene
        drawings = book.drawings
        bodies = book.bodies
        if moved { moves += 1 }
    }

    private func write() async {
        guard let store, let session, let view else { return }
        do {
            guard case .save(let save, let picture) = try await client.send(.save(session: session))
            else { return }
            self.save = save
            try await store.write(SavedGame(
                id: id, name: name, pack: pack, players: view.players.count, updated: .now,
                decisions: view.decisions, over: view.over, status: view.status, save: save,
                picture: picture))
        } catch {
            notice = Self.unsaved(error)
        }
    }

    /// What the player is told when a game cannot be saved.
    static func unsaved(_ error: any Error) -> String {
        let full = (error as? CocoaError)?.code == .fileWriteOutOfSpace
        return "The game could not be saved" + (full ? ": this device is full." : ".")
            + " Moves from now on may be lost."
    }

    private func problem(_ error: any Error) -> Problem {
        error as? Problem ?? Problem(kind: .broken, message: error.localizedDescription)
    }

    private func recover(from problem: Problem) async {
        guard !left else { return }
        lastProblem = problem
        switch problem.kind {
        case .stale:
            guard let session else { return }
            if let payload = try? await client.send(.view(Which(session: session))) {
                try? await take(payload)
            }
        case .cancelled:
            break
        case .broken, .missing:
            failures += 1
            if failures <= 2 {
                await restartEngine()
            } else {
                await client.restart()
                session = nil
                failure = problem
            }
        default:
            notice = problem.message
        }
    }

    /// Starts a new engine and goes on from the last save.
    private func restartEngine() async {
        await client.restart()
        session = nil
        guard let save else { return }
        do {
            try await restore(save)
            notice = "The game engine had to restart. You are back at the last saved position."
        } catch {
            failure = self.problem(error)
        }
    }

    // MARK: The computer

    private var computerShouldThink: Bool {
        guard let view, session != nil, !left else { return false }
        return active && !covered && view.computer && !view.over && view.passTo == nil
            && waiting == 0
    }

    private func think() {
        guard thought == nil, computerShouldThink else { return }
        thinking = true
        thought = Task {
            let problem = await search()
            thought = nil
            thinking = false
            if let problem {
                await recover(from: problem)
            } else if !Task.isCancelled {
                think()
            }
        }
    }

    /// Lets the computer think in small steps, then makes its move.
    private func search() async -> Problem? {
        guard let session, let view else { return nil }
        let which = Which(session: session, revision: view.revision)
        let clock = ContinuousClock()
        let start = clock.now
        let time = further ? Self.thinkTime / 2 : Self.thinkTime
        var work = 20_000
        do {
            while !Task.isCancelled {
                let finish = clock.now - start >= time
                let began = clock.now
                let payload = try await client.send(
                    .think(which, seed: randomSeed(), work: work, finish: finish), for: thinker)
                if finish {
                    try await take(payload)
                    further = self.view.map { now in
                        now.computer && now.players.contains { $0.seat == .human }
                    } ?? false
                    break
                }
                if case .thinking(_, done: true) = payload {
                    // The rest of the time passes without work.
                    try await clock.sleep(until: start + time)
                    continue
                }
                // Steps of about a twentieth of a second.
                let took = max((clock.now - began) / .seconds(1), 0.0001)
                let growth = min(0.05 / took, 4)
                work = min(max(Int(Double(work) * growth), 1000), 1 << 30)
            }
        } catch {
            let problem = problem(error)
            return Task.isCancelled || problem.kind == .cancelled ? nil : problem
        }
        return nil
    }

    private func stopThinking() async {
        guard let thought else { return }
        thought.cancel()
        await client.stop(thinker)
        await thought.value
    }
}
