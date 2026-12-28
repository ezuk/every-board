import CoreText
import Synchronization
import SwiftUI

/// How a board is seen from the side.
enum Tilt {
    /// How far it is turned and how far it leans back, in degrees.
    static let turn = 30.0
    static let lean = 50.0
    /// The heights at which the side of a piece is painted, as parts of its own.
    static let side = (0..<10).map { CGFloat($0) / 10 }

    /// The move on the board that lifts something by a height, as it is seen.
    static func lift(_ height: CGFloat) -> CGAffineTransform {
        let angle = turn * .pi / 180
        return CGAffineTransform(translationX: sin(angle) * height, y: -cos(angle) * height)
    }
}

/// What outlines are painted with: a SwiftUI canvas, or a bitmap for pictures and tests.
protocol Brush {
    mutating func paint(
        _ path: Path, at transform: CGAffineTransform, fill: RGBA?, line: (RGBA, StrokeStyle)?)

    /// Puts a finish on a shape that has been painted.
    mutating func finish(_ path: Path, at transform: CGAffineTransform, with finish: Finish)
}

extension Brush {
    mutating func finish(_ path: Path, at transform: CGAffineTransform, with finish: Finish) {}
}

/// What only the app paints over the shapes of a scene.
enum Finish {
    /// The lines of a plank.
    case grain
    /// A soft shine from the upper left and a little shade at the lower right.
    case light

    /// The lines of a plank in a square of 400, always the same ones.
    static let lines: [(path: Path, width: CGFloat, opacity: Double)] = (0..<64).map { at in
        let y = CGFloat(at) * 6.3 + CGFloat((at * 37) % 5)
        let bend = CGFloat((at * 23) % 9 - 4)
        var path = Path()
        path.move(to: CGPoint(x: 0, y: y))
        path.addCurve(
            to: CGPoint(x: 200, y: y), control1: CGPoint(x: 70, y: y + bend),
            control2: CGPoint(x: 130, y: y - bend))
        path.addCurve(
            to: CGPoint(x: 400, y: y - bend / 2), control1: CGPoint(x: 270, y: y + bend),
            control2: CGPoint(x: 330, y: y + bend))
        let width = 0.7 + CGFloat((at * 11) % 7) / 3
        return (path, width, 0.07 + Double((at * 13) % 8) / 55)
    }
    static let wood = RGBA(0x2A0E06)

    static let shine: [(colour: RGBA, at: CGFloat)] = [
        (RGBA(0xFFFFFF, alpha: 0.34), 0), (RGBA(0xFFFFFF, alpha: 0), 0.52),
        (RGBA(0x1B1330, alpha: 0), 0.52), (RGBA(0x1B1330, alpha: 0.24), 1),
    ]
    /// Where the lamp is and how far its light reaches, in a square of 1 around the shape.
    static let lamp = (centre: CGPoint(x: 0.36, y: 0.28), radius: 0.85)
}

extension GraphicsContext: Brush {
    mutating func finish(_ path: Path, at transform: CGAffineTransform, with finish: Finish) {
        let bounds = path.boundingRect
        guard bounds.width > 0, bounds.height > 0 else { return }
        var moved = self
        moved.concatenate(transform)
        moved.clip(to: path)
        moved.translateBy(x: bounds.minX, y: bounds.minY)
        switch finish {
        case .grain:
            moved.scaleBy(x: bounds.width / 400, y: bounds.height / 400)
            for line in Finish.lines {
                moved.stroke(
                    line.path, with: .color(Finish.wood.color.opacity(line.opacity)),
                    lineWidth: line.width)
            }
        case .light:
            moved.scaleBy(x: bounds.width, y: bounds.height)
            let stops = Finish.shine.map { Gradient.Stop(color: $0.colour.color, location: $0.at) }
            moved.fill(
                Path(CGRect(x: 0, y: 0, width: 1, height: 1)),
                with: .radialGradient(
                    Gradient(stops: stops), center: Finish.lamp.centre, startRadius: 0,
                    endRadius: Finish.lamp.radius))
        }
    }

    mutating func paint(
        _ path: Path, at transform: CGAffineTransform, fill: RGBA?, line: (RGBA, StrokeStyle)?
    ) {
        var moved = self
        moved.concatenate(transform)
        if let fill { moved.fill(path, with: .color(fill.color)) }
        if let (colour, style) = line { moved.stroke(path, with: .color(colour.color), style: style) }
    }
}

extension CGContext: Brush {
    func finish(_ path: Path, at transform: CGAffineTransform, with finish: Finish) {
        let bounds = path.boundingRect
        guard bounds.width > 0, bounds.height > 0 else { return }
        saveGState()
        defer { restoreGState() }
        concatenate(transform)
        addPath(path.cgPath)
        clip()
        translateBy(x: bounds.minX, y: bounds.minY)
        switch finish {
        case .grain:
            scaleBy(x: bounds.width / 400, y: bounds.height / 400)
            for line in Finish.lines {
                addPath(line.path.cgPath)
                setStrokeColor(Finish.wood.cgColor.copy(alpha: line.opacity) ?? Finish.wood.cgColor)
                setLineWidth(line.width)
                strokePath()
            }
        case .light:
            scaleBy(x: bounds.width, y: bounds.height)
            guard
                let gradient = CGGradient(
                    colorsSpace: CGColorSpace(name: CGColorSpace.sRGB),
                    colors: Finish.shine.map(\.colour.cgColor) as CFArray,
                    locations: Finish.shine.map(\.at))
            else { return }
            drawRadialGradient(
                gradient, startCenter: Finish.lamp.centre, startRadius: 0,
                endCenter: Finish.lamp.centre, endRadius: Finish.lamp.radius,
                options: .drawsAfterEndLocation)
        }
    }

    func paint(
        _ path: Path, at transform: CGAffineTransform, fill: RGBA?, line: (RGBA, StrokeStyle)?
    ) {
        saveGState()
        defer { restoreGState() }
        concatenate(transform)
        let outline = path.cgPath
        if let fill {
            addPath(outline)
            setFillColor(fill.cgColor)
            fillPath(using: .winding)
        }
        if let (colour, style) = line {
            addPath(outline)
            setStrokeColor(colour.cgColor)
            setLineWidth(style.lineWidth)
            setLineCap(style.lineCap)
            setLineJoin(style.lineJoin)
            setLineDash(phase: 0, lengths: style.dash)
            strokePath()
        }
    }
}

/// The first thing that a painter could not paint.
final class PaintFaults: Sendable {
    private let kept = Mutex<String?>(nil)

    var first: String? { kept.withLock { $0 } }

    func note(_ fault: String) {
        kept.withLock { $0 = $0 ?? fault }
    }
}

/// Paints the shapes of scenes and pictures.
struct Painter {
    /// Whether the surroundings are dark.
    var dark: Bool
    /// What the colours of a scene become then.
    var night: Night?
    /// Whether to show where pieces can go.
    var targets = true
    /// Where to note what could not be painted. Nothing is noted without one.
    var faults: PaintFaults?
    /// Wood and light. The painting test leaves them out, because the engine knows nothing of them.
    var finishes: Finishes?
    /// Whether pictures are of boards seen from the side, where pieces have some height.
    var tilted = false
    /// How much of the light reaches what is painted.
    private var light = 1.0

    struct Finishes {
        /// For each drawing that has one, the number of the shape that light falls on.
        var bodies: [String: Int] = [:]
    }

    private func colour(_ ink: Ink) -> RGBA? {
        switch ink {
        case .colour(let colour): shaded(dark ? night?[colour] ?? colour : colour)
        case .role(let role) where role.isHint && !targets: nil
        case .role(let role): Palette.colour(of: role).value(dark: dark)
        }
    }

    private func shaded(_ colour: RGBA) -> RGBA {
        var shaded = colour
        shaded.red *= light
        shaded.green *= light
        shaded.blue *= light
        return shaded
    }

    private func line(_ stroke: Stroke) -> (RGBA, StrokeStyle)? {
        guard let colour = colour(stroke.ink) else { return nil }
        var style = StrokeStyle(lineWidth: stroke.width, lineCap: .round, lineJoin: .round)
        switch stroke.dash {
        case .dashed: style.dash = [3 * stroke.width, 3 * stroke.width]
        case .dotted: style.dash = [0, 2.5 * stroke.width]
        case .solid, nil: break
        }
        return (colour, style)
    }

    /// `grained` holds the numbers of the shapes that are of wood in dark surroundings.
    func paint(
        _ shapes: [Shape], grained: [Int]? = nil, on brush: inout some Brush,
        at transform: CGAffineTransform
    ) {
        let grain = finishes != nil && dark ? Set(grained ?? []) : []
        for (number, shape) in shapes.enumerated() {
            switch shape {
            case .outline(let path, let fill, let stroke):
                brush.paint(
                    path, at: transform, fill: fill.flatMap(colour), line: stroke.flatMap(line))
                if grain.contains(number) { brush.finish(path, at: transform, with: .grain) }
            case .text(let label):
                paint(label, on: &brush, at: transform)
            }
        }
    }

    /// Paints what a panel or a picture without a large area of its own lies on.
    func paintGround(_ size: CGSize, on brush: inout some Brush, at transform: CGAffineTransform) {
        let corner = min(8, size.width / 8, size.height / 8)
        let ground = Path(roundedRect: CGRect(origin: .zero, size: size), cornerRadius: corner)
        brush.paint(ground, at: transform, fill: Palette.bare.value(dark: dark), line: nil)
    }

    /// Paints a panel with everything on it.
    func paint(
        _ panel: Panel, of drawings: [String: [Shape]], on brush: inout some Brush,
        at transform: CGAffineTransform
    ) {
        paintBase(of: panel, on: &brush, at: transform)
        paintPieces(of: panel, from: drawings, on: &brush, at: transform)
    }

    /// Paints what lies under the pieces of a panel.
    func paintBase(of panel: Panel, on brush: inout some Brush, at transform: CGAffineTransform) {
        if panel.bare == true { paintGround(panel.size, on: &brush, at: transform) }
        paint(panel.backdrop ?? [], grained: panel.grained, on: &brush, at: transform)
        paint(panel.under, on: &brush, at: transform)
    }

    /// Paints the pieces of a panel, except those that are on their way, and the marks over them.
    func paintPieces(
        of panel: Panel, from drawings: [String: [Shape]], on brush: inout some Brush,
        at transform: CGAffineTransform, except moving: (Sprite) -> Bool = { _ in false }
    ) {
        for piece in panel.pieces where !moving(piece) {
            paint(piece, of: drawings, at: piece.at.point, on: &brush, at: transform)
        }
        paint(panel.over, on: &brush, at: transform)
    }

    /// Paints a piece where it is, turned and made as large as it says. `transform` takes positions
    /// of the panel to the canvas.
    func paint(
        _ piece: Sprite, of drawings: [String: [Shape]], at middle: CGPoint,
        on brush: inout some Brush, at transform: CGAffineTransform
    ) {
        guard let shapes = drawings[piece.drawing] else {
            faults?.note("there is no drawing \"\(piece.drawing)\"")
            return
        }
        let placed = CGAffineTransform(scaleX: piece.size, y: piece.size)
            .concatenating(CGAffineTransform(rotationAngle: (piece.turn ?? 0) * .pi / 180))
            .concatenating(CGAffineTransform(translationX: middle.x, y: middle.y))
        let body = finishes?.bodies[piece.drawing]
        for (number, shape) in shapes.enumerated() {
            if case .text(var label) = shape {
                // Text goes where the turned drawing puts it, but stays upright.
                label.at = label.at.applying(placed)
                label.size *= piece.size
                paint(label, on: &brush, at: transform)
            } else {
                paint([shape], on: &brush, at: placed.concatenating(transform))
                if number == body, case .outline(let path, _, _) = shape {
                    brush.finish(path, at: placed.concatenating(transform), with: .light)
                }
            }
        }
    }

    private func paint(
        _ label: Shape.Label, on brush: inout some Brush, at transform: CGAffineTransform
    ) {
        let outline = Lettering.outline(of: label.text, bold: label.bold)
        if outline.isEmpty, label.text.contains(where: { !$0.isWhitespace }) {
            faults?.note("there are no letters for \"\(label.text)\"")
        }
        let scale = label.size / Lettering.size
        // The baseline lies a little below the middle of the letters.
        let placed = CGAffineTransform(
            a: scale, b: 0, c: 0, d: scale, tx: label.at.x, ty: label.at.y + label.size * 0.36
        ).concatenating(transform)
        if let rim = label.rim.flatMap(colour) {
            let style = StrokeStyle(lineWidth: Lettering.size * 0.18, lineJoin: .round)
            brush.paint(outline, at: placed, fill: nil, line: (rim, style))
        }
        brush.paint(outline, at: placed, fill: colour(label.ink), line: nil)
    }
}

/// The outlines of lines of text in the system's font, worked out once.
enum Lettering {
    /// The font size of the kept outlines.
    static let size = 100.0

    private struct Key: Hashable {
        var text: String
        var bold: Bool
    }

    private static let kept = Mutex<[Key: Path]>([:])

    /// The outline of a line, centred on x = 0 with its baseline on y = 0.
    static func outline(of text: String, bold: Bool) -> Path {
        let key = Key(text: text, bold: bold)
        if let path = kept.withLock({ $0[key] }) { return path }
        let path = make(text, bold: bold)
        kept.withLock { $0[key] = path }
        return path
    }

    /// Works out a line ahead of painting it.
    @Sendable static func prepare(_ label: Shape.Label) {
        _ = outline(of: label.text, bold: label.bold)
    }

    static func keeps(_ text: String, bold: Bool) -> Bool {
        kept.withLock { $0[Key(text: text, bold: bold)] != nil }
    }

    static func forget() {
        kept.withLock { $0 = [:] }
    }

    private static func make(_ text: String, bold: Bool) -> Path {
        let font = UIFont.systemFont(ofSize: size, weight: bold ? .bold : .regular)
        let line = CTLineCreateWithAttributedString(
            NSAttributedString(string: text, attributes: [.font: font]))
        let width = CTLineGetTypographicBounds(line, nil, nil, nil)
        let outline = CGMutablePath()
        for run in CTLineGetGlyphRuns(line) as? [CTRun] ?? [] {
            let attributes = CTRunGetAttributes(run) as NSDictionary
            guard let value = attributes[kCTFontAttributeName as String] else { continue }
            let face = value as! CTFont
            let count = CTRunGetGlyphCount(run)
            var glyphs = [CGGlyph](repeating: 0, count: count)
            var places = [CGPoint](repeating: .zero, count: count)
            CTRunGetGlyphs(run, CFRange(), &glyphs)
            CTRunGetPositions(run, CFRange(), &places)
            for (glyph, place) in zip(glyphs, places) {
                guard let letter = CTFontCreatePathForGlyph(face, glyph, nil) else { continue }
                // Glyphs grow upwards, scenes downwards.
                let placed = CGAffineTransform(
                    a: 1, b: 0, c: 0, d: -1, tx: place.x - width / 2, ty: -place.y)
                outline.addPath(letter, transform: placed)
            }
        }
        return Path(outline)
    }
}

/// A panel with everything on it as one image, which is shown more quickly than it is painted.
struct Still {
    let image: UIImage
    /// The part of the panel that the image shows, which is more than all of it if stacks stick out.
    let area: CGRect

    /// Paints it `side` pixels wide or high, whichever is more.
    init(_ panel: Panel, of drawings: [String: [Shape]], by painter: Painter, side: CGFloat) {
        let piece = TableLayout.Piece(panel)
        area = CGRect(
            x: 0, y: -piece.over, width: panel.width, height: panel.height + piece.over + piece.under)
        let scale = side / max(area.width, area.height, 1)
        let format = UIGraphicsImageRendererFormat()
        format.scale = 1
        format.opaque = false
        let size = CGSize(width: area.width * scale, height: area.height * scale)
        let transform = CGAffineTransform(scaleX: scale, y: scale).translatedBy(x: 0, y: -area.minY)
        image = UIGraphicsImageRenderer(size: size, format: format).image { renderer in
            var context = renderer.cgContext
            painter.paint(panel, of: drawings, on: &context, at: transform)
        }
    }
}

extension Painter {
    /// A library picture as an image, as large as it fits into a square of `side` points.
    func image(of picture: Picture, side: CGFloat, scale: CGFloat) -> UIImage {
        var painter = self
        painter.night = picture.night
        let pieces = tilted ? picture.raised : nil
        // Room for what stands out past the far edge.
        let margin = pieces?.height ?? 0
        let width = picture.width + 2 * margin
        let height = picture.height + 2 * margin
        let fit = side / max(width, height, 1)
        let format = UIGraphicsImageRendererFormat()
        format.scale = scale
        format.opaque = false
        let size = CGSize(width: width * fit, height: height * fit)
        return UIGraphicsImageRenderer(size: size, format: format).image { renderer in
            var context = renderer.cgContext
            let transform = CGAffineTransform(scaleX: fit, y: fit)
                .translatedBy(x: margin, y: margin)
            let whole = CGSize(width: picture.width, height: picture.height)
            if picture.bare == true {
                painter.paintGround(whole, on: &context, at: transform)
            }
            if let pieces {
                painter.paint(picture, standing: pieces, on: &context, at: transform)
            } else {
                painter.paint(picture.shapes, grained: picture.grained, on: &context, at: transform)
            }
        }
    }

    /// Paints a picture with its pieces standing on the board, each with a side in the shade.
    private func paint(
        _ picture: Picture, standing pieces: Picture.Raised, on brush: inout some Brush,
        at transform: CGAffineTransform
    ) {
        let count = picture.shapes.count
        let first = min(max(pieces.first, 0), count)
        let end = min(first + max(pieces.count, 0), count)
        let tiles = Array(picture.shapes[first..<end])
        paint(Array(picture.shapes[..<first]), grained: picture.grained, on: &brush, at: transform)
        var shade = self
        shade.light = 0.62
        // Writing has no sides.
        let outlines = tiles.filter { if case .outline = $0 { true } else { false } }
        for part in Tilt.side {
            let lifted = Tilt.lift(pieces.height * part).concatenating(transform)
            shade.paint(outlines, on: &brush, at: lifted)
        }
        paint(tiles, on: &brush, at: Tilt.lift(pieces.height).concatenating(transform))
        paint(Array(picture.shapes[end...]), on: &brush, at: transform)
    }
}
