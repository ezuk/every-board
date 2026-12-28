#if ALL_GAMES
import Foundation

/// How one recording went. It is one line of a report.
struct Outcome: Codable, Hashable, Sendable {
    var game: String
    var recording: String
    var matches = true
    var display = true
    var touch = true
    /// The first thing that went wrong, or nothing.
    var problem = ""

    private enum CodingKeys: String, CodingKey {
        case game, recording, matches = "match", display, touch, problem
    }

    init(_ key: RecordingKey) {
        (game, recording) = (key.game, key.recording)
    }

    /// The outcome of a recording that ended the engine.
    static func failed(_ key: RecordingKey, _ problem: String) -> Outcome {
        var outcome = Outcome(key)
        (outcome.matches, outcome.display, outcome.touch) = (false, false, false)
        outcome.problem = problem
        return outcome
    }

    var key: RecordingKey { RecordingKey(game: game, recording: recording) }
    var passed: Bool { matches && display && touch }

    /// Keeps the first problem.
    mutating func note(_ problem: String) {
        if self.problem.isEmpty { self.problem = problem }
    }
}

/// A report that lines are only added to, so that the test can be interrupted at any moment.
struct Report {
    /// How often a recording may be started without an outcome before it counts as failed.
    static let tries = 2

    /// What is being tested, which is the first line.
    struct Header: Codable, Hashable, Sendable {
        var format = TestPack.format
        var tests: String
        var build: String
        var fault: String?

        var line: String {
            let fault = fault.map { ",\"fault\":\"\($0)\"" } ?? ""
            return "{\"format\":\(format),\"tests\":\"\(tests)\",\"build\":\"\(build)\"\(fault)}"
        }
    }

    /// A recording is about to run, or with `started` false was stopped by the app.
    private struct Started: Codable {
        var game: String
        var recording: String
        var started: Bool
    }

    /// What earlier runs of the same tests left.
    struct Earlier: Sendable {
        var done: [Outcome] = []
        /// How often each recording was started and neither finished nor stopped by the app.
        private(set) var started: [RecordingKey: Int] = [:]

        init() {}

        /// Reads the lines after the header. A line cut off by an interruption does not parse.
        init(_ text: String) {
            let decoder = JSONDecoder()
            var known: Set<RecordingKey> = []
            for line in text.split(separator: "\n").dropFirst() {
                let data = Data(line.utf8)
                if let outcome = try? decoder.decode(Outcome.self, from: data) {
                    if known.insert(outcome.key).inserted { done.append(outcome) }
                } else if let start = try? decoder.decode(Started.self, from: data) {
                    let key = RecordingKey(game: start.game, recording: start.recording)
                    started[key] = max((started[key] ?? 0) + (start.started ? 1 : -1), 0)
                }
            }
        }

        /// Whether a recording ended the app every time it was tried.
        func hasCrashed(_ key: RecordingKey) -> Bool {
            (started[key] ?? 0) >= Report.tries
        }
    }

    let url: URL
    private let file: FileHandle

    /// Opens a report to add to, and reads what it holds. A report of other tests or of another
    /// build is started again.
    static func open(_ url: URL, header: Header) throws -> (Report, Earlier) {
        var earlier = Earlier()
        var text = try Self.text(of: url)
        if belongs(text, to: header) {
            earlier = Earlier(text)
        } else {
            text = header.line + "\n"
            try FileManager.default.createDirectory(
                at: url.deletingLastPathComponent(), withIntermediateDirectories: true)
            try Data(text.utf8).write(to: url, options: .atomic)
        }
        let file = try FileHandle(forWritingTo: url)
        try file.seekToEnd()
        if !text.hasSuffix("\n") { try file.write(contentsOf: Data("\n".utf8)) }
        return (Report(url: url, file: file), earlier)
    }

    /// What a report holds, without changing it. Nothing if it is of other tests.
    static func read(_ url: URL, header: Header) throws -> Earlier {
        let text = try text(of: url)
        return belongs(text, to: header) ? Earlier(text) : Earlier()
    }

    /// Empty if there is no report. One that cannot be read is an error, or it would be started
    /// again and what it holds would be lost.
    private static func text(of url: URL) throws -> String {
        guard FileManager.default.fileExists(atPath: url.path) else { return "" }
        return String(decoding: try Data(contentsOf: url), as: UTF8.self)
    }

    private static func belongs(_ text: String, to header: Header) -> Bool {
        let first = text.prefix { $0 != "\n" }
        return (try? JSONDecoder().decode(Header.self, from: Data(first.utf8))) == header
    }

    func start(_ key: RecordingKey) throws {
        try append(Started(game: key.game, recording: key.recording, started: true))
    }

    /// Takes back a start.
    func abandon(_ key: RecordingKey) throws {
        try append(Started(game: key.game, recording: key.recording, started: false))
    }

    func append(_ line: some Encodable) throws {
        let encoder = JSONEncoder()
        encoder.outputFormatting = [.sortedKeys, .withoutEscapingSlashes]
        var data = try encoder.encode(line)
        data.append(0x0A)
        try file.write(contentsOf: data)
    }
}

/// The three numbers, kept up to date as outcomes arrive.
struct Tally: Sendable {
    enum Test: Int, CaseIterable, Sendable {
        case match, display, touch

        var name: String {
            switch self {
            case .match: "Match"
            case .display: "Display"
            case .touch: "Touch"
            }
        }

        func passed(_ outcome: Outcome) -> Bool {
            switch self {
            case .match: outcome.matches
            case .display: outcome.display
            case .touch: outcome.touch
            }
        }
    }

    /// How many games there are in all.
    let games: Int
    let recordings: Int
    private(set) var run = 0
    private(set) var failures: [Outcome] = []
    private(set) var passedRecordings = [Int](repeating: 0, count: Test.allCases.count)
    private(set) var passedGames = [Int](repeating: 0, count: Test.allCases.count)
    /// How many recordings of each game have not passed yet.
    private var missing: [String: [Int]] = [:]
    private var expected: Set<RecordingKey>

    init(_ pack: TestPack) {
        games = pack.games
        recordings = pack.entries.count
        expected = Set(pack.entries.map(\.key))
        for entry in pack.entries {
            missing[entry.key.game, default: [0, 0, 0]] =
                missing[entry.key.game, default: [0, 0, 0]].map { $0 + 1 }
        }
    }

    /// Counts an outcome. Only the first one of a recording of the test pack counts.
    mutating func add(_ outcome: Outcome) {
        guard expected.remove(outcome.key) != nil else { return }
        run += 1
        if !outcome.passed { failures.append(outcome) }
        for test in Test.allCases where test.passed(outcome) {
            passedRecordings[test.rawValue] += 1
            missing[outcome.game]?[test.rawValue] -= 1
            if missing[outcome.game]?[test.rawValue] == 0 { passedGames[test.rawValue] += 1 }
        }
    }

    /// Whether every recording has passed all three.
    var passed: Bool { passedRecordings.allSatisfy { $0 == recordings } }
}
#endif
