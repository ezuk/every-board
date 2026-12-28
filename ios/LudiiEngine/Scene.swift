import SwiftUI

/// A colour in sRGB.
public struct RGBA: Hashable, Sendable {
    public var red: Double
    public var green: Double
    public var blue: Double
    public var alpha: Double

    public init(_ hex: UInt32, alpha: Double = 1) {
        red = Double(hex >> 16 & 0xFF) / 255
        green = Double(hex >> 8 & 0xFF) / 255
        blue = Double(hex & 0xFF) / 255
        self.alpha = alpha
    }

    /// Reads `#rrggbb` or `#rrggbbaa`.
    public init?(_ text: String) {
        let digits = text.dropFirst()
        guard text.first == "#", digits.count == 6 || digits.count == 8,
            let value = UInt32(digits, radix: 16)
        else { return nil }
        if digits.count == 6 {
            self.init(value)
        } else {
            self.init(value >> 8, alpha: Double(value & 0xFF) / 255)
        }
    }

    public var color: Color { Color(.sRGB, red: red, green: green, blue: blue, opacity: alpha) }
    public var cgColor: CGColor { CGColor(srgbRed: red, green: green, blue: blue, alpha: alpha) }
}

/// A colour of a game, or a role that the app picks a colour for.
public enum Ink: Hashable, Sendable, Decodable {
    case colour(RGBA)
    case role(Role)

    public enum Role: String, Sendable {
        case selected, target, taken, edge, danger, recent, label

        /// Whether marks in this colour only show what could be done.
        public var isHint: Bool { self == .target || self == .taken || self == .edge }
    }

    public init(from decoder: any Decoder) throws {
        let value = try decoder.singleValueContainer()
        let text = try value.decode(String.self)
        if let role = Role(rawValue: text) {
            self = .role(role)
        } else if let colour = RGBA(text) {
            self = .colour(colour)
        } else {
            throw DecodingError.dataCorruptedError(in: value, debugDescription: "not a colour: \(text)")
        }
    }
}

/// The world of colours that the games of a family share. The app colours what is around them.
public enum World: String, Codable, Hashable, Sendable {
    case coral, pink, brick, steel, teal, amber, lilac, clay, sun, sky, mint, leaf, iris
}

/// What colours become in dark surroundings.
public struct Night: Hashable, Sendable, Decodable {
    private var colours: [RGBA: RGBA] = [:]

    public init() {}

    public init(from decoder: any Decoder) throws {
        let value = try decoder.singleValueContainer()
        for (day, night) in try value.decode([String: String].self) {
            guard let day = RGBA(day), let night = RGBA(night) else {
                throw DecodingError.dataCorruptedError(
                    in: value, debugDescription: "not colours: \(day), \(night)")
            }
            colours[day] = night
        }
    }

    mutating func add(_ others: Night) { colours.merge(others.colours) { $1 } }

    /// The colour itself if nothing is said about it.
    public subscript(_ colour: RGBA) -> RGBA { colours[colour] ?? colour }
}

/// A position in a panel, or a distance in the same units. `y` grows downwards.
public struct Pos: Hashable, Sendable, Decodable {
    public var x: Double
    public var y: Double

    public var point: CGPoint { CGPoint(x: x, y: y) }
}

public enum Dash: String, Sendable, Decodable {
    case solid, dashed, dotted
}

public struct Stroke: Hashable, Sendable, Decodable {
    public var ink: Ink
    public var width: Double
    public var dash: Dash?
}

/// Work that an app does on each line of writing as it is read, away from the main thread.
public typealias PrepareLabel = @Sendable (Shape.Label) -> Void

extension CodingUserInfoKey {
    static let prepareLabel = CodingUserInfoKey(rawValue: "prepareLabel")!
}

/// One thing to paint.
public enum Shape: Sendable, Decodable {
    case outline(Path, fill: Ink?, stroke: Stroke?)
    case text(Label)

    public struct Label: Sendable {
        public var text: String
        public var at: CGPoint
        public var size: Double
        public var ink: Ink
        public var rim: Ink?
        public var bold: Bool
    }

    private enum Key: String, CodingKey { case path, fill, stroke, text, at, size, ink, rim, bold }

    public init(from decoder: any Decoder) throws {
        let values = try decoder.container(keyedBy: Key.self)
        if let path = try values.decodeIfPresent(String.self, forKey: .path) {
            guard let parsed = Path(data: path) else {
                throw DecodingError.dataCorruptedError(
                    forKey: .path, in: values, debugDescription: "not an outline")
            }
            self = .outline(
                parsed,
                fill: try values.decodeIfPresent(Ink.self, forKey: .fill),
                stroke: try values.decodeIfPresent(Stroke.self, forKey: .stroke))
        } else {
            let label = Label(
                text: try values.decode(String.self, forKey: .text),
                at: try values.decode(Pos.self, forKey: .at).point,
                size: try values.decode(Double.self, forKey: .size),
                ink: try values.decode(Ink.self, forKey: .ink),
                rim: try values.decodeIfPresent(Ink.self, forKey: .rim),
                bold: try values.decodeIfPresent(Bool.self, forKey: .bold) ?? false)
            (decoder.userInfo[.prepareLabel] as? PrepareLabel)?(label)
            self = .text(label)
        }
    }
}

extension Path {
    /// Reads an outline written the way SVG writes it, with only `M`, `L`, `Q`, `C` and `Z` and
    /// absolute positions. Nothing if the text is not such an outline.
    public init?(data: String) {
        self.init()
        var numbers: [Double] = []
        var command: UInt8 = 0
        var bytes = data.utf8[...]

        func point(_ at: Int) -> CGPoint { CGPoint(x: numbers[at], y: numbers[at + 1]) }
        func finish() -> Bool {
            switch (command, numbers.count) {
            case (0, 0): return true
            case (UInt8(ascii: "M"), 2): move(to: point(0))
            case (UInt8(ascii: "L"), 2): addLine(to: point(0))
            case (UInt8(ascii: "Q"), 4): addQuadCurve(to: point(2), control: point(0))
            case (UInt8(ascii: "C"), 6):
                addCurve(to: point(4), control1: point(0), control2: point(2))
            case (UInt8(ascii: "Z"), 0): closeSubpath()
            default: return false
            }
            return true
        }

        while let byte = bytes.first {
            if byte >= UInt8(ascii: "A") && byte <= UInt8(ascii: "Z") {
                guard finish() else { return nil }
                command = byte
                numbers.removeAll(keepingCapacity: true)
                bytes.removeFirst()
            } else if byte == UInt8(ascii: " ") {
                bytes.removeFirst()
            } else {
                let end = bytes.firstIndex { $0 == UInt8(ascii: " ") || ($0 >= UInt8(ascii: "A") && $0 <= UInt8(ascii: "Z")) }
                    ?? bytes.endIndex
                guard let number = Double(Substring(bytes[..<end])), number.isFinite else {
                    return nil
                }
                numbers.append(number)
                bytes = bytes[end...]
            }
        }
        guard finish() else { return nil }
    }
}

/// A picture of a piece, around the middle of a square from -0.5 to 0.5.
public struct Drawing: Sendable, Decodable {
    public var name: String
    public var shapes: [Shape]
    /// The number of the shape that light falls on.
    public var body: Int?
}

public enum PanelKind: String, Sendable, Decodable {
    case board, hand, dice, deck
}

public struct Sprite: Sendable, Decodable {
    public var drawing: String
    public var at: Pos
    public var size: Double
    public var turn: Double?
    /// Where it was before the move that was just made.
    public var from: Origin?

    public struct Origin: Sendable, Hashable, Decodable {
        public var panel: Int
        public var at: Pos
    }
}

/// A place that can be touched.
public struct Spot: Sendable, Decodable {
    public var at: Pos
    public var reach: Double
    public var label: String
    public var use: Use
    /// Whether something can be seen on it.
    public var occupied: Bool?

    public enum Use: String, Sendable, Decodable {
        case none, picked, open, instead
    }
}

/// One container and what is in it.
public struct Panel: Sendable, Decodable {
    public var kind: PanelKind
    public var owner: Int
    public var label: String
    public var width: Double
    public var height: Double
    public var backdrop: [Shape]?
    /// The numbers of the shapes of the backdrop that are of wood in dark surroundings.
    public var grained: [Int]?
    /// Whether it has no area of its own, so that a sheet has to lie below it.
    public var bare: Bool?
    public var under: [Shape]
    public var pieces: [Sprite]
    public var over: [Shape]
    public var spots: [Spot]

    public var size: CGSize { CGSize(width: width, height: height) }
}

/// A position as one viewer may see it.
public struct TableScene: Sendable, Decodable {
    public var complete: Bool
    /// How many times the board can be enlarged when it fills a small phone.
    public var zoom: Double
    public var panels: [Panel]
    public var drawings: [Drawing]
    public var world: World?
    public var night: Night?
}

/// A board with its pieces, for the library.
public struct Picture: Sendable, Decodable {
    public var width: Double
    public var height: Double
    public var shapes: [Shape]
    public var world: World?
    public var night: Night?
    /// The numbers of the shapes that are of wood in dark surroundings.
    public var grained: [Int]?
    /// Whether it has no area of its own, so that a sheet has to lie below it.
    public var bare: Bool?
    /// Its pieces, if it has any.
    public var raised: Raised?

    /// The run of shapes that are pieces, and how thick those are.
    public struct Raised: Sendable, Decodable {
        public var first: Int
        public var count: Int
        public var height: Double
    }
}

/// Puts back what the engine sends only once: the backdrops, the drawings and their colours.
public struct SceneBook: Sendable {
    public init() {}

    private var backdrops: [[Shape]] = []
    private var night = Night()
    public private(set) var drawings: [String: [Shape]] = [:]
    /// For each drawing that has one, the number of the shape that light falls on.
    public private(set) var bodies: [String: Int] = [:]

    /// The scene with all of its backdrops.
    public mutating func complete(_ scene: TableScene) -> TableScene {
        if scene.complete {
            backdrops = []
            drawings = [:]
            bodies = [:]
            night = Night()
        }
        if let more = scene.night { night.add(more) }
        for drawing in scene.drawings {
            drawings[drawing.name] = drawing.shapes
            bodies[drawing.name] = drawing.body
        }
        var whole = scene
        whole.night = night
        for index in whole.panels.indices {
            if let backdrop = whole.panels[index].backdrop {
                while backdrops.count <= index { backdrops.append([]) }
                backdrops[index] = backdrop
            } else if index < backdrops.count {
                whole.panels[index].backdrop = backdrops[index]
            }
        }
        return whole
    }
}
