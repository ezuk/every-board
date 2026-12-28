import Foundation

/// Names, other names and kinds without case, accents and punctuation.
struct SearchIndex {
    let games: [Listing]
    let kinds: [String]
    let players: [Int]
    private let keys: [Key]

    private struct Key {
        var names: [String]
        /// The kind, which counts least.
        var kind: String
    }

    init(_ games: [Listing]) {
        self.games = games
        let many = Dictionary(grouping: games.map(\.kind).filter { !$0.isEmpty }, by: \.self)
        kinds = many.keys.sorted { (many[$0]!.count, $1) > (many[$1]!.count, $0) }
        players = Set(games.map(\.players)).filter { $0 > 0 }.sorted()
        keys = games.map { game in
            Key(names: ([game.name] + (game.aliases ?? [])).map(Self.plain), kind: Self.plain(game.kind))
        }
    }

    /// The words of a text, each with a space before it, without accents and apostrophes: "Men's"
    /// becomes "mens".
    static func plain(_ text: String) -> String {
        let folded = text.folding(options: [.caseInsensitive, .diacriticInsensitive], locale: nil)
        let kept = folded.filter { !"'’‘`".contains($0) }
        return kept.split { !$0.isLetter && !$0.isNumber }.map { " " + $0 }.joined()
    }

    /// The games that fit, the closest names first and otherwise in the order of the library.
    func find(_ search: String, kind: String?, players: Int?) -> [Listing] {
        let wanted = Self.plain(search)
        let fitting = zip(games, keys).compactMap { game, key -> (Listing, Int)? in
            guard kind == nil || game.kind == kind, players == nil || game.players == players,
                let distance = Self.distance(of: wanted, from: key)
            else { return nil }
            return (game, distance)
        }
        guard !wanted.isEmpty else { return fitting.map(\.0) }
        return (0...Self.farthest).flatMap { distance in
            fitting.filter { $0.1 == distance }.map(\.0)
        }
    }

    private static let farthest = 5

    /// How far a game is from what is wanted: 0 for its very name, and nothing if it does not fit.
    private static func distance(of wanted: String, from key: Key) -> Int? {
        if wanted.isEmpty || key.names.first == wanted { return 0 }
        if key.names.contains(wanted) { return 1 }
        if key.names.contains(where: { $0.hasPrefix(wanted) }) { return 2 }
        if key.names.contains(where: { $0.contains(wanted) }) { return 3 }
        // The words in any order, and parts of words.
        let words = wanted.split(separator: " ")
        if key.names.contains(where: { name in words.allSatisfy { name.contains($0) } }) { return 4 }
        let all = key.names.joined() + key.kind
        return words.allSatisfy { all.contains($0) } ? farthest : nil
    }
}
