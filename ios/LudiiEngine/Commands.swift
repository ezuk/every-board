import Foundation

/// A text file of the player's own.
public struct TextFile: Codable, Hashable, Sendable {
    public var name: String
    public var text: String

    public init(name: String, text: String) {
        self.name = name
        self.text = text
    }
}

/// Where a game comes from.
public enum Origin: Codable, Hashable, Sendable {
    /// The pack that comes with the app, by identifier.
    case pack(String)
    /// A file of the player's own, with the definitions that came with it.
    case own(file: TextFile, definitions: [TextFile])

    private enum Key: String, CodingKey { case pack, own }
    private struct Own: Codable {
        var file: TextFile
        var definitions: [TextFile]
    }

    public init(from decoder: any Decoder) throws {
        let values = try decoder.container(keyedBy: Key.self)
        if let id = try values.decodeIfPresent(String.self, forKey: .pack) {
            self = .pack(id)
        } else {
            let own = try values.decode(Own.self, forKey: .own)
            self = .own(file: own.file, definitions: own.definitions)
        }
    }

    public func encode(to encoder: any Encoder) throws {
        var values = encoder.container(keyedBy: Key.self)
        switch self {
        case .pack(let id): try values.encode(id, forKey: .pack)
        case .own(let file, let definitions):
            try values.encode(Own(file: file, definitions: definitions), forKey: .own)
        }
    }
}

/// Who makes the moves of a player.
public enum Seat: String, Codable, Sendable, CaseIterable {
    case human, computer
}

/// A session. With a revision, a command only counts if the session has not changed since.
public struct Which: Hashable, Sendable {
    public var session: Int
    public var revision: Int?

    public init(session: Int, revision: Int? = nil) {
        self.session = session
        self.revision = revision
    }
}

/// Random bytes from the secure source of the device, as the engine reads them.
public func randomSeed() -> String {
    var random = SystemRandomNumberGenerator()
    return (0..<4).map { _ in
        let digits = String(random.next() as UInt64, radix: 16)
        return String(repeating: "0", count: 16 - digits.count) + digits
    }.joined()
}

/// What a report of a problem is about: a session, a save that cannot go on, or another game.
public struct Subject: Sendable {
    public var session: Int?
    public var save: JSONValue?
    public var game: Origin?
    public var options: [String] = []
    public var ruleset: Int?
    /// What the app said about it.
    public var trouble: String?

    public init() {}
}

/// What an app can ask for. `crates/ludii-app/src/engine/command.rs` says what each one does.
public enum Command: Sendable {
    case hello
    case library
    case page(game: Origin, options: [String], ruleset: Int?)
    case open(game: Origin, options: [String], ruleset: Int?, seats: [Seat], seed: String)
    case restore(save: JSONValue)
    case close(session: Int)
    /// With `coordinates`, from now on with or without coordinates around the board.
    case view(Which, coordinates: Bool? = nil)
    case touch(Which, panel: Int, x: Double, y: Double, reach: Double)
    case pick(Which, panel: Int, spot: Int)
    case play(Which, choice: Int)
    case look(Which)
    case undo(Which)
    case redo(Which)
    case restart(Which, seed: String)
    case seats(Which, seats: [Seat])
    case think(Which, seed: String, work: Int, finish: Bool)
    case save(session: Int)
    case history(session: Int)
    case recall(session: Int, decisions: Int)
    /// A report of a problem. Nothing is sent anywhere.
    case report(Subject, app: String, words: String)
    #if ALL_GAMES
    /// Only an engine built for the all-games test knows these.
    case openListed(game: Origin, options: [String], chance: String)
    case digest(session: Int)
    /// Makes the engine fail, at once or with `later` in the command after this one.
    case panic(later: Bool)
    #endif

    public var name: String {
        switch self {
        case .hello: "hello"
        case .library: "library"
        case .page: "page"
        case .open: "open"
        case .restore: "restore"
        case .close: "close"
        case .view: "view"
        case .touch: "touch"
        case .pick: "pick"
        case .play: "play"
        case .look: "look"
        case .undo: "undo"
        case .redo: "redo"
        case .restart: "restart"
        case .seats: "seats"
        case .think: "think"
        case .save: "save"
        case .history: "history"
        case .recall: "recall"
        case .report: "report"
        #if ALL_GAMES
        case .openListed: "open"
        case .digest: "digest"
        case .panic: "panic"
        #endif
        }
    }
}

/// A command with its number, as it goes to the engine.
struct Request: Encodable, Sendable {
    /// The version of commands and answers.
    static let version = 1

    var number: Int
    var command: Command

    private struct Key: CodingKey {
        var stringValue: String
        var intValue: Int? { nil }
        init(_ text: String) { stringValue = text }
        init?(stringValue: String) { self.stringValue = stringValue }
        init?(intValue: Int) { nil }
    }

    func encode(to encoder: any Encoder) throws {
        var values = encoder.container(keyedBy: Key.self)
        func put(_ key: String, _ value: some Encodable) throws {
            try values.encode(value, forKey: Key(key))
        }
        func put(_ which: Which) throws {
            try put("session", which.session)
            if let revision = which.revision { try put("revision", revision) }
        }
        try put("v", Self.version)
        try put("request", number)
        try put("op", command.name)
        switch command {
        case .hello, .library:
            break
        case .page(let game, let options, let ruleset):
            try put("game", game)
            try put("options", options)
            if let ruleset { try put("ruleset", ruleset) }
        case .open(let game, let options, let ruleset, let seats, let seed):
            try put("game", game)
            try put("options", options)
            if let ruleset { try put("ruleset", ruleset) }
            try put("seats", seats)
            try put("seed", seed)
        case .restore(let save):
            try put("save", save)
        case .close(let session), .save(let session), .history(let session):
            try put("session", session)
        case .look(let which), .undo(let which), .redo(let which):
            try put(which)
        case .view(let which, let coordinates):
            try put(which)
            if let coordinates { try put("coordinates", coordinates) }
        case .touch(let which, let panel, let x, let y, let reach):
            try put(which)
            try put("panel", panel)
            try put("x", x)
            try put("y", y)
            try put("reach", reach)
        case .pick(let which, let panel, let spot):
            try put(which)
            try put("panel", panel)
            try put("spot", spot)
        case .play(let which, let choice):
            try put(which)
            try put("choice", choice)
        case .restart(let which, let seed):
            try put(which)
            try put("seed", seed)
        case .seats(let which, let seats):
            try put(which)
            try put("seats", seats)
        case .think(let which, let seed, let work, let finish):
            try put(which)
            try put("seed", seed)
            try put("work", work)
            try put("finish", finish)
        case .recall(let session, let decisions):
            try put("session", session)
            try put("decisions", decisions)
        case .report(let subject, let app, let words):
            try put("app", app)
            try put("words", words)
            if let session = subject.session { try put("session", session) }
            if let save = subject.save { try put("save", save) }
            if let game = subject.game { try put("game", game) }
            try put("options", subject.options)
            if let ruleset = subject.ruleset { try put("ruleset", ruleset) }
            if let trouble = subject.trouble { try put("trouble", trouble) }
        #if ALL_GAMES
        case .openListed(let game, let options, let chance):
            try put("game", game)
            try put("options", options)
            try put("chance", chance)
        case .digest(let session):
            try put("session", session)
        case .panic(let later):
            try put("later", later)
        #endif
        }
    }
}
