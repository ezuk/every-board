import UIKit

/// The pictures of boards, read and painted as they are needed: how the games begin, which comes with
/// the app, and how saved games stand.
actor Pictures {
    /// How many pictures are in one file, in the order of the library.
    static let together = 48

    /// What a picture is of.
    enum Subject: Sendable, Equatable {
        /// How the game at a place in the library begins.
        case opening(Int)
        /// A saved game as it stands.
        case standing(SavedGame)

        /// Another one for every picture.
        var name: String {
            switch self {
            case .opening(let index): "\(index)"
            case .standing(let game): "\(game.id) \(game.updated.timeIntervalSinceReferenceDate)"
            }
        }

        static func == (one: Self, other: Self) -> Bool { one.name == other.name }
    }

    private var files: [Int: [Picture?]] = [:]
    private nonisolated(unsafe) let images = NSCache<NSString, UIImage>()
    private let folder: URL?

    init(folder: URL? = Bundle.main.url(forResource: "pictures", withExtension: nil)) {
        self.folder = folder
        images.totalCostLimit = 48 << 20
    }

    private nonisolated func key(
        _ subject: Subject, side: CGFloat, dark: Bool, tilted: Bool
    ) -> NSString {
        "\(subject.name) \(Int(side)) \(dark) \(tilted)" as NSString
    }

    /// An image that has been painted before.
    nonisolated func painted(
        _ subject: Subject, side: CGFloat, dark: Bool, tilted: Bool = false
    ) -> UIImage? {
        images.object(forKey: key(subject, side: side, dark: dark, tilted: tilted))
    }

    /// The shapes of a picture. Nothing for a game that cannot be set up yet.
    func picture(_ subject: Subject) -> Picture? {
        switch subject {
        case .opening(let index): opening(index)
        case .standing(let game): game.board
        }
    }

    private func opening(_ index: Int) -> Picture? {
        let number = index / Self.together
        if files[number] == nil {
            guard let url = folder?.appending(path: "\(number).json"),
                let data = try? Data(contentsOf: url),
                let file = try? JSONDecoder().decode([Picture?].self, from: data)
            else { return nil }
            files[number] = file
        }
        let file = files[number] ?? []
        let place = index % Self.together
        return place < file.count ? file[place] : nil
    }

    func image(
        _ subject: Subject, side: CGFloat, scale: CGFloat, dark: Bool, tilted: Bool = false
    ) -> UIImage? {
        if let image = painted(subject, side: side, dark: dark, tilted: tilted) { return image }
        // A cell that has scrolled away does not need its picture any more.
        guard !Task.isCancelled, let picture = picture(subject) else { return nil }
        var painter = Painter(dark: dark)
        painter.finishes = Painter.Finishes()
        painter.tilted = tilted
        let image = painter.image(of: picture, side: side, scale: scale)
        let cost = Int(image.size.width * image.size.height * scale * scale) * 4
        let key = key(subject, side: side, dark: dark, tilted: tilted)
        images.setObject(image, forKey: key, cost: cost)
        return image
    }

    /// Drops what can be read and painted again.
    func forget() {
        files = [:]
        images.removeAllObjects()
    }
}
