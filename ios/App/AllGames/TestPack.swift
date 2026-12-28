#if ALL_GAMES
import Foundation

/// The 64-bit FNV-1a hash that test packs and reports name things by.
struct Fingerprint {
    private var hash: UInt64 = 0xcbf2_9ce4_8422_2325

    init() {}

    init(of data: some Sequence<UInt8>) {
        add(data)
    }

    mutating func add(_ bytes: some Sequence<UInt8>) {
        for byte in bytes { hash = (hash ^ UInt64(byte)) &* 0x100_0000_01b3 }
    }

    /// 16 hexadecimal digits.
    var text: String {
        let digits = String(hash, radix: 16)
        return String(repeating: "0", count: 16 - digits.count) + digits
    }
}

/// One step of a recorded move.
enum TestStep: Decodable, Hashable, Sendable {
    /// A touch at a position of a panel.
    case touch(panel: Int, x: Double, y: Double)
    /// A choice from the list that the view offers.
    case choose(Int)

    init(from decoder: any Decoder) throws {
        if var values = try? decoder.unkeyedContainer() {
            self = .touch(
                panel: try values.decode(Int.self), x: try values.decode(Double.self),
                y: try values.decode(Double.self))
        } else {
            self = .choose(try decoder.singleValueContainer().decode(Int.self))
        }
    }
}

/// One recording to play, which is one line of a test pack.
struct TestCase: Decodable, Sendable {
    var game: String
    var recording: String
    var options: [String]
    var chance: String
    /// The digest of the position before the first turn.
    var start: String
    var turns: [Turn]
    var end: End
    /// Why the recording could not be played to its end when the test was written.
    var problem: String?

    struct Turn: Decodable, Sendable {
        var steps: [TestStep]
        var digest: String

        private enum CodingKeys: String, CodingKey { case steps = "do", digest }
    }

    struct End: Decodable, Sendable {
        var over: Bool
        var status: String
    }

    var key: RecordingKey { RecordingKey(game: game, recording: recording) }
}

/// A recording, by its game and name.
struct RecordingKey: Hashable, Sendable {
    var game: String
    var recording: String
}

/// A fault put into one recording on purpose, to show that the test notices it.
enum Fault: String, Sendable, CaseIterable {
    case digest, touch, drawing
}

/// Why a test pack is refused.
struct Refusal: LocalizedError, Hashable {
    var message: String
    var errorDescription: String? { message }

    init(_ message: String) { self.message = message }
}

/// A test pack that has been checked from end to end. Only one line at a time is kept in memory.
struct TestPack: Sendable {
    /// The format of test packs that this app was built for.
    static let format = 2

    /// Where one recording is, and what the test needs to know about it before it is read.
    struct Entry: Sendable {
        var key: RecordingKey
        var file: URL
        var offset: UInt64
        var length: Int
        /// The faults that can be put into it.
        var breakable: Set<Fault>
    }

    /// The digest of `index.json`.
    var tests: String
    /// How many games there are in all, whether they can be tested or not.
    var games: Int
    var entries: [Entry]

    private struct Index: Decodable {
        var format: Int
        var `protocol`: Int
        var pack: String
        var games: Int
        var recordings: Int
        var files: [File]

        struct File: Decodable {
            var name: String
            var digest: String
            var recordings: Int
        }
    }

    /// Reads a test pack that belongs to the games in `pack`, the bytes of `pack.json`.
    ///
    /// Whatever is missing, changed or there twice is refused, so that no recording is left out
    /// without a word.
    init(folder: URL, pack: Data) throws {
        guard let text = try? Data(contentsOf: folder.appending(path: "index.json")) else {
            throw Refusal("This build holds no test pack")
        }
        guard let index = try? JSONDecoder().decode(Index.self, from: text) else {
            throw Refusal("The list of the test pack cannot be read")
        }
        guard index.format == Self.format, index.protocol == Request.version else {
            throw Refusal("The test pack has another format. Write it again")
        }
        guard Fingerprint(of: pack).text == index.pack else {
            throw Refusal("The test pack was written for other games. Write it again")
        }
        var entries: [Entry] = []
        var known: Set<RecordingKey> = []
        for file in index.files {
            let url = folder.appending(path: file.name)
            var lines = 0
            let digest = try Self.lines(of: url) { line, offset in
                lines += 1
                let entry = try autoreleasepool {
                    guard let test = try? JSONDecoder().decode(TestCase.self, from: line) else {
                        throw Refusal("Line \(lines) of \(file.name) cannot be read")
                    }
                    return Entry(
                        key: test.key, file: url, offset: offset, length: line.count,
                        breakable: Self.breakable(test))
                }
                guard known.insert(entry.key).inserted else {
                    throw Refusal("\(entry.key.game) \(entry.key.recording) is there twice")
                }
                entries.append(entry)
            }
            guard digest == file.digest else { throw Refusal("\(file.name) has been changed") }
            guard lines == file.recordings else {
                throw Refusal("\(file.name) does not hold \(file.recordings) recordings")
            }
        }
        guard !entries.isEmpty, entries.count == index.recordings else {
            throw Refusal(
                "The test pack holds \(entries.count) recordings, not \(index.recordings)")
        }
        tests = Fingerprint(of: text).text
        games = index.games
        self.entries = entries
    }

    private static func breakable(_ test: TestCase) -> Set<Fault> {
        var faults: Set<Fault> = []
        if test.turns.contains(where: { $0.digest.utf8.count == 16 }) { faults.insert(.digest) }
        if test.turns.contains(where: { turn in
            turn.steps.contains { if case .touch = $0 { true } else { false } }
        }) { faults.insert(.touch) }
        if !test.turns.isEmpty { faults.insert(.drawing) }
        return faults
    }

    /// Hands the lines of a file to `line` one after another, with where each begins, and returns
    /// the digest of the file.
    private static func lines(of url: URL, line: (Data, UInt64) throws -> Void) throws -> String {
        guard let file = try? FileHandle(forReadingFrom: url) else {
            throw Refusal("\(url.lastPathComponent) is missing")
        }
        defer { try? file.close() }
        var fingerprint = Fingerprint()
        var rest = Data()
        var offset: UInt64 = 0
        while let chunk = try file.read(upToCount: 1 << 18), !chunk.isEmpty {
            chunk.withUnsafeBytes { fingerprint.add($0) }
            var start = chunk.startIndex
            while let end = chunk[start...].firstIndex(of: 0x0A) {
                rest.append(chunk[start..<end])
                try line(rest, offset)
                offset += UInt64(rest.count) + 1
                rest.removeAll(keepingCapacity: true)
                start = chunk.index(after: end)
            }
            rest.append(chunk[start...])
        }
        if !rest.isEmpty { try line(rest, offset) }
        return fingerprint.text
    }

    /// Reads the recording of an entry.
    func test(_ entry: Entry) throws -> TestCase {
        let file = try FileHandle(forReadingFrom: entry.file)
        defer { try? file.close() }
        try file.seek(toOffset: entry.offset)
        let line = try file.read(upToCount: entry.length) ?? Data()
        return try JSONDecoder().decode(TestCase.self, from: line)
    }

    /// The first recording that a fault can be put into.
    func broken(by fault: Fault) -> Int? {
        entries.firstIndex { $0.breakable.contains(fault) }
    }

    /// The recordings of one of `parts` devices that share the test. They are dealt out so that
    /// each gets about the same length of lines, the same way every time.
    func share(of part: Int, in parts: Int) -> [Int] {
        guard parts > 1 else { return Array(entries.indices) }
        var loads = [Int](repeating: 0, count: parts)
        var shares = [[Int]](repeating: [], count: parts)
        let bySize = entries.indices.sorted {
            (entries[$0].length, $1) > (entries[$1].length, $0)
        }
        for index in bySize {
            let least = loads.indices.min { loads[$0] < loads[$1] }!
            loads[least] += entries[index].length
            shares[least].append(index)
        }
        return shares.indices.contains(part) ? shares[part].sorted() : []
    }
}

extension TestCase {
    /// Puts a fault into the recording. Drawings are lost while it plays.
    mutating func put(_ fault: Fault) {
        switch fault {
        case .digest:
            // The second half stands for the position.
            if let at = turns.firstIndex(where: { $0.digest.utf8.count == 16 }) {
                turns[at].digest = turns[at].digest.prefix(8) + "00000000"
            }
        case .touch:
            for turn in turns.indices {
                for step in turns[turn].steps.indices {
                    if case .touch(let panel, _, _) = turns[turn].steps[step] {
                        turns[turn].steps[step] = .touch(panel: panel, x: -1000, y: -1000)
                        return
                    }
                }
            }
        case .drawing:
            break
        }
    }
}
#endif
