import Foundation

/// One line of the library.
public struct Listing: Codable, Hashable, Sendable, Identifiable {
    public var id: String
    public var name: String
    public var aliases: [String]?
    public var kind: String
    public var summary: String
    public var players: Int
    public var world: World?
}

/// The games, the one to try first and those that many people know.
public struct Library: Decodable, Sendable {
    public var games: [Listing]
    public var first: String?
    public var known: [String]?
}

public struct Hello: Decodable, Sendable {
    public var engine: String
    public var origin: String
    public var games: Int
}

/// The texts that come with a game.
public struct About: Decodable, Hashable, Sendable {
    public var aliases: [String]
    public var description: String
    public var rules: String
    public var origin: String
    public var date: String
    public var author: String
    public var publisher: String
    public var credit: String
    public var sources: [Source]

    public struct Source: Decodable, Hashable, Sendable {
        public var text: String
        public var link: String?
    }
}

/// Everything to read about a game, and what can be chosen before it starts.
public struct GamePage: Decodable, Sendable {
    public var name: String
    /// How many play it, or 0 if the text does not say.
    public var players: Int
    public var about: About
    public var options: [Group]
    public var rulesets: [Ruleset]
    public var ruleset: Int?
    public var text: String
    /// What is wrong with the text. The game then cannot be opened.
    public var problem: Problem?

    public struct Group: Decodable, Hashable, Sendable {
        public var heading: String
        public var items: [Item]
        public var chosen: Int
    }

    public struct Item: Decodable, Hashable, Sendable {
        public var id: String
        public var label: String
        public var description: String
    }

    public struct Ruleset: Decodable, Hashable, Sendable {
        public var number: Int
        public var name: String
    }
}

/// Why a command was not carried out.
public struct Problem: Decodable, LocalizedError, Hashable, Sendable {
    public enum Kind: String, Decodable, Sendable {
        case request, stale, missing, refused, text, unsupported, tooMuch, cancelled, broken
    }

    public var kind: Kind
    public var message: String
    /// What the engine was doing with the game when it failed, in words to show.
    public var stage: String?
    public var file: String?
    public var line: Int?
    public var column: Int?
    /// The definition that the text needs and that nobody has given.
    public var definition: String?

    public init(
        kind: Kind, message: String, file: String? = nil, line: Int? = nil, column: Int? = nil,
        definition: String? = nil
    ) {
        self.kind = kind
        self.message = message
        self.file = file
        self.line = line
        self.column = column
        self.definition = definition
    }

    public var errorDescription: String? { message }
}

/// Everything an app needs to show a session.
public struct GameView: Decodable, Sendable {
    public var revision: Int
    public var status: String
    public var notes: [String]
    public var mover: Int?
    /// The player who sits in front of the device, if only one person plays.
    public var you: Int?
    public var over: Bool
    public var computer: Bool
    /// Why no seat can be given to the computer, if none can.
    public var computerRefusal: String?
    public var players: [Player]
    public var passTo: Int?
    public var scene: TableScene
    public var choices: [Choice]
    public var picked: Bool
    public var canUndo: Bool
    public var canRedo: Bool
    public var decisions: Int

    public struct Player: Decodable, Sendable, Identifiable {
        public var number: Int
        public var name: String
        public var colour: Ink
        /// A piece of the player, in a square from -0.5 to 0.5, where the colour is not theirs alone.
        public var token: [Shape]?
        public var seat: Seat
        public var score: Int?
        /// Words that go after the score.
        public var scoreSuffix: String?
        public var playing: Bool
        public var rank: Double?
        public var id: Int { number }

        /// The score as it is shown, if there is one.
        public var scoreText: String? {
            score.map { [String($0), scoreSuffix].compactMap(\.self).joined(separator: " ") }
        }
    }

    public struct Choice: Decodable, Hashable, Sendable, Identifiable {
        public var number: Int
        public var label: String
        public var id: Int { number }
    }
}

/// A decision that has been made.
public struct Turn: Decodable, Hashable, Sendable {
    public var player: Int
    public var label: String
}

/// What came of a command.
public enum Payload: Decodable, Sendable {
    case hello(Hello)
    case library(Library)
    case page(GamePage)
    case view(session: Int, name: String, view: GameView)
    /// The computer goes on thinking. If it is done, it has nothing left to find out.
    case thinking(playouts: Int, done: Bool)
    /// A save, and the board as it stands.
    case save(JSONValue, picture: JSONValue?)
    case history([Turn])
    case recall(TableScene)
    /// A name for a file, and the report as its text.
    case report(name: String, text: String)
    case done
    #if ALL_GAMES
    case digest(String)
    #endif

    private enum Key: String, CodingKey {
        case `is`, session, name, view, playouts, done, save, picture, turns, scene, text, digest
    }

    public init(from decoder: any Decoder) throws {
        let values = try decoder.container(keyedBy: Key.self)
        switch try values.decode(String.self, forKey: .is) {
        case "hello": self = .hello(try Hello(from: decoder))
        case "library": self = .library(try Library(from: decoder))
        case "page": self = .page(try GamePage(from: decoder))
        case "view":
            self = .view(
                session: try values.decode(Int.self, forKey: .session),
                name: try values.decode(String.self, forKey: .name),
                view: try values.decode(GameView.self, forKey: .view))
        case "thinking":
            self = .thinking(
                playouts: try values.decode(Int.self, forKey: .playouts),
                done: try values.decode(Bool.self, forKey: .done))
        case "save":
            self = .save(
                try values.decode(JSONValue.self, forKey: .save),
                picture: try values.decodeIfPresent(JSONValue.self, forKey: .picture))
        case "history": self = .history(try values.decode([Turn].self, forKey: .turns))
        case "recall": self = .recall(try values.decode(TableScene.self, forKey: .scene))
        case "report":
            self = .report(
                name: try values.decode(String.self, forKey: .name),
                text: try values.decode(String.self, forKey: .text))
        case "done": self = .done
        #if ALL_GAMES
        case "digest": self = .digest(try values.decode(String.self, forKey: .digest))
        #endif
        case let other:
            throw DecodingError.dataCorruptedError(
                forKey: .is, in: values, debugDescription: "unknown kind of result \(other)")
        }
    }
}

/// The answer to one command.
public struct Reply: Decodable, Sendable {
    public var v: Int
    public var request: Int?
    public var ok: Bool
    public var result: Payload?
    public var error: Problem?
}
