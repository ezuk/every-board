import Foundation
import UniformTypeIdentifiers

extension UTType {
    /// A game written for Ludii. The identifiers are declared in Info.plist.
    static let ludGame = own("lud")
    static let ludDefinition = own("def")
    static let ludSave = own("ludsave")

    private static func own(_ extension: String) -> UTType {
        let app = Bundle.main.bundleIdentifier ?? "app"
        return UTType(importedAs: "\(app).\(`extension`)")
    }
}

/// What the player's files hold.
enum Opened: Sendable {
    /// A game with its definitions.
    case game(file: TextFile, definitions: [TextFile])
    /// Definitions for a game that was opened before.
    case definitions([TextFile])
    /// A saved game.
    case save(JSONValue)
}

/// Why the player's files cannot be opened.
struct FileProblem: LocalizedError, Equatable {
    let message: String
    var errorDescription: String? { message }
}

enum OwnFiles {
    /// The engine reads no larger command.
    static let largest = 15 << 20

    /// Reads files that the player picked or that another app handed over. A file that is still in
    /// the cloud is fetched first, so this never runs on the main thread.
    @concurrent static func read(_ urls: [URL]) async throws -> Opened {
        var games: [TextFile] = []
        var definitions: [TextFile] = []
        var left = largest
        for url in urls {
            let name = url.lastPathComponent
            let data = try contents(of: url, atMost: left)
            left -= data.count
            switch url.pathExtension.lowercased() {
            case "ludsave", "json":
                return .save(try save(data, name: name))
            case "lud":
                games.append(TextFile(name: name, text: try text(data, name: name)))
            case "def":
                definitions.append(TextFile(name: name, text: try text(data, name: name)))
            default:
                throw FileProblem(message: "\(name) is not a .lud, .def or saved game file.")
            }
        }
        if let game = games.first {
            guard games.count == 1 else { throw FileProblem(message: "Open one .lud file at a time.") }
            return .game(file: game, definitions: definitions)
        }
        guard !definitions.isEmpty else { throw FileProblem(message: "There was no file to open.") }
        return .definitions(definitions)
    }

    /// What is in a file, unless it is larger than `most` bytes.
    private static func contents(of url: URL, atMost most: Int) throws -> Data {
        let name = url.lastPathComponent
        let scoped = url.startAccessingSecurityScopedResource()
        defer { if scoped { url.stopAccessingSecurityScopedResource() } }
        var result: Result<Data, FileProblem> = .failure(.init(message: "\(name) cannot be read."))
        NSFileCoordinator().coordinate(readingItemAt: url, error: nil) { url in
            let size = (try? url.resourceValues(forKeys: [.fileSizeKey]).fileSize) ?? 0
            if size > most {
                result = .failure(.init(message: "\(name) is too large to open."))
            } else if let data = try? Data(contentsOf: url) {
                result = .success(data)
            }
        }
        return try result.get()
    }

    /// Deletes the copies that other apps have left in this app's inbox.
    static func discard(_ urls: [URL]) {
        for url in urls where url.deletingLastPathComponent().lastPathComponent == "Inbox" {
            guard url.path.hasPrefix(URL.documentsDirectory.path) else { continue }
            try? FileManager.default.removeItem(at: url)
        }
    }

    private static func text(_ data: Data, name: String) throws -> String {
        // Some editors start a file with a mark of its encoding, which is not part of the text.
        let wide = data.starts(with: [0xFF, 0xFE]) || data.starts(with: [0xFE, 0xFF])
        let encodings: [String.Encoding] = wide ? [.utf16] : [.utf8, .windowsCP1252]
        guard let text = encodings.lazy.compactMap({ String(data: data, encoding: $0) }).first else {
            throw FileProblem(message: "\(name) is not a text file.")
        }
        return text.hasPrefix("\u{FEFF}") ? String(text.unicodeScalars.dropFirst()) : text
    }

    private static func save(_ data: Data, name: String) throws -> JSONValue {
        guard let value = try? JSONDecoder().decode(JSONValue.self, from: data),
            value["game"] != nil, value["decisions"] != nil
        else { throw FileProblem(message: "\(name) is not a saved game.") }
        return value
    }

    /// The line of a file that a problem points to.
    static func line(of problem: Problem, in origin: Origin) -> String? {
        guard case .own(let file, let definitions) = origin, let number = problem.line, number > 0,
            let source = ([file] + definitions).first(where: { $0.name == problem.file })
        else { return nil }
        let lines = source.text.split(separator: "\n", omittingEmptySubsequences: false)
        guard number <= lines.count else { return nil }
        return String(lines[number - 1]).trimmingCharacters(in: .whitespaces)
    }
}
