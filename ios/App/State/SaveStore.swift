import Foundation

/// A game in progress as the app keeps it.
struct SavedGame: Codable, Identifiable, Sendable, Hashable {
    var id: UUID
    var name: String
    /// The identifier in the pack, unless the game is from a file of the player's own.
    var pack: String?
    var players: Int
    var updated: Date
    var decisions: Int
    var over: Bool
    var status: String
    /// What the engine wrote down, which only the engine reads.
    var save: JSONValue
    /// The board as it stands, as the engine painted it. Games saved by an older version have none.
    var picture: JSONValue?

    /// The picture as shapes.
    var board: Picture? {
        guard let picture, let data = try? JSONEncoder().encode(picture) else { return nil }
        return try? JSONDecoder().decode(Picture.self, from: data)
    }
}

/// The saved games, one file each, and which of them is on the table.
///
/// Every write replaces a file as a whole, and the version before it is kept in case the file is
/// damaged later.
actor SaveStore {
    nonisolated let folder: URL

    struct Contents: Sendable {
        /// The newest first.
        var games: [SavedGame]
        /// Files that cannot be read.
        var damaged: [URL]
    }

    init(folder: URL = SaveStore.standard) {
        self.folder = folder
    }

    static var standard: URL {
        URL.applicationSupportDirectory.appending(path: "Games", directoryHint: .isDirectory)
    }

    private func url(_ id: UUID) -> URL {
        folder.appending(path: "\(id.uuidString).json")
    }

    private var marker: URL { folder.appending(path: "open.txt") }

    private func backup(of url: URL) -> URL {
        url.deletingPathExtension().appendingPathExtension("bak")
    }

    private func decode(_ url: URL) -> SavedGame? {
        guard let data = try? Data(contentsOf: url) else { return nil }
        return try? JSONDecoder().decode(SavedGame.self, from: data)
    }

    func write(_ game: SavedGame) throws {
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        let url = url(game.id)
        if decode(url) != nil, let before = try? Data(contentsOf: url) {
            try before.write(to: backup(of: url), options: .atomic)
        }
        try JSONEncoder().encode(game).write(to: url, options: .atomic)
    }

    /// The game with this identifier, from its backup if the file is damaged.
    func read(_ id: UUID) -> SavedGame? {
        decode(url(id)) ?? decode(backup(of: url(id)))
    }

    func all() -> Contents {
        let files = (try? FileManager.default.contentsOfDirectory(
            at: folder, includingPropertiesForKeys: nil)) ?? []
        var contents = Contents(games: [], damaged: [])
        for file in files where file.pathExtension == "json" {
            if let game = decode(file) ?? decode(backup(of: file)) {
                contents.games.append(game)
            } else {
                contents.damaged.append(file)
            }
        }
        contents.games.sort { $0.updated > $1.updated }
        return contents
    }

    func delete(_ id: UUID) {
        remove(url(id))
    }

    func remove(_ file: URL) {
        try? FileManager.default.removeItem(at: file)
        try? FileManager.default.removeItem(at: backup(of: file))
    }

    func deleteAll() {
        try? FileManager.default.removeItem(at: folder)
    }

    /// How many bytes the saved games take up.
    func size() -> Int {
        let files = (try? FileManager.default.contentsOfDirectory(
            at: folder, includingPropertiesForKeys: [.fileSizeKey])) ?? []
        return files.reduce(0) { total, file in
            total + ((try? file.resourceValues(forKeys: [.fileSizeKey]).fileSize) ?? 0)
        }
    }

    /// The game that was on the table, if one was.
    func open() -> UUID? {
        (try? String(contentsOf: marker, encoding: .utf8)).flatMap(UUID.init(uuidString:))
    }

    func setOpen(_ id: UUID?) {
        guard let id else {
            try? FileManager.default.removeItem(at: marker)
            return
        }
        try? FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        try? Data(id.uuidString.utf8).write(to: marker, options: .atomic)
    }
}
