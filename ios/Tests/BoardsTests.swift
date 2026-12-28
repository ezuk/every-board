import SwiftUI
import Testing

@testable import LudiiPlayer

/// What there is to paint, as `ludii paint write` leaves it in `target/apps`.
private struct Index: Decodable {
    var cases: [Case]

    struct Case: Decodable, Sendable {
        var file: String
        var name: String
        var dark: Bool
        var width: Int
        var height: Int
        /// Where each panel is, or the picture.
        var places: [Place]
    }

    struct Place: Decodable, Sendable {
        var x: Double
        var y: Double
        var scale: Double

        var transform: CGAffineTransform {
            CGAffineTransform(a: scale, b: 0, c: 0, d: scale, tx: x, ty: y)
        }
    }
}

/// A file with one of the two.
private struct Art: Decodable {
    var scene: TableScene?
    var picture: Picture?
}

/// Lines that end where their last point is, a fault that was once in the website.
private struct Blunt<Under: Brush>: Brush {
    var brush: Under

    mutating func paint(
        _ path: Path, at transform: CGAffineTransform, fill: RGBA?, line: (RGBA, StrokeStyle)?
    ) {
        var line = line
        line?.1.lineCap = .butt
        brush.paint(path, at: transform, fill: fill, line: line)
    }
}

/// Paints scenes and pictures with the app's own painter into files, which `ludii paint check` then
/// compares with what the engine meant. `tools/ios.sh` does both. See docs/TESTING.md.
///
/// PAINT names another folder in target/apps to paint, instead of the sample.
@MainActor struct BoardsTests {
    private static let apps = URL(filePath: #filePath)
        .deletingLastPathComponent().appending(path: "../../target/apps").standardizedFileURL
    private static let folder = ProcessInfo.processInfo.environment["PAINT"] ?? "paint"

    @Test func boardsArePaintedForTheComparison() throws {
        #expect(try paint(blunt: false) > 0)
    }

    /// Shows that the comparison would notice.
    @Test func boardsArePaintedWithAFault() throws {
        #expect(try paint(blunt: true) > 0)
    }

    /// Paints everything in the folder, and returns how much that was.
    private func paint(blunt: Bool) throws -> Int {
        let from = Self.apps.appending(path: Self.folder)
        let into = Self.apps.appending(path: "\(Self.folder)-ios\(blunt ? "-ends" : "")")
        let index = try JSONDecoder().decode(
            Index.self, from: Data(contentsOf: from.appending(path: "index.json")))
        try? FileManager.default.removeItem(at: into)
        try FileManager.default.createDirectory(at: into, withIntermediateDirectories: true)
        for each in index.cases {
            try autoreleasepool {
                let data = try Data(contentsOf: from.appending(path: "\(each.file).json"))
                let art = try JSONDecoder().decode(Art.self, from: data)
                let image = try #require(Self.image(of: art, in: each, blunt: blunt), "\(each.name)")
                try #require(image.pngData()).write(to: into.appending(path: "\(each.file).png"))
            }
        }
        return index.cases.count
    }

    /// Everything on the ground that boards lie on, one pixel to a point.
    private static func image(of art: Art, in frame: Index.Case, blunt: Bool) -> UIImage? {
        let painter = Painter(
            dark: frame.dark, night: art.scene?.night ?? art.picture?.night)
        let size = CGSize(width: frame.width, height: frame.height)
        let format = UIGraphicsImageRendererFormat()
        format.scale = 1
        format.preferredRange = .standard
        var layer: UIImage?
        if let scene = art.scene {
            layer = canvas(size) { context in
                if blunt {
                    var brush = Blunt(brush: context)
                    paint(scene, in: frame, by: painter, on: &brush)
                } else {
                    paint(scene, in: frame, by: painter, on: &context)
                }
            }
        } else if let picture = art.picture, let place = frame.places.first {
            layer = UIGraphicsImageRenderer(size: size, format: format).image { renderer in
                if blunt {
                    var brush = Blunt(brush: renderer.cgContext)
                    painter.paint(picture.shapes, on: &brush, at: place.transform)
                } else {
                    let side = max(picture.width, picture.height) * place.scale
                    painter.image(of: picture, side: side, scale: 1)
                        .draw(at: CGPoint(x: place.x, y: place.y))
                }
            }
        }
        guard let layer else { return nil }
        return UIGraphicsImageRenderer(size: size, format: format).image { renderer in
            Palette.felt.value(dark: frame.dark).uiColor.setFill()
            renderer.fill(CGRect(origin: .zero, size: size))
            layer.draw(at: .zero)
        }
    }

    /// A SwiftUI canvas as an image, painted as the table paints its own.
    private static func canvas(
        _ size: CGSize, paint: @escaping (inout GraphicsContext) -> Void
    ) -> UIImage? {
        let renderer = ImageRenderer(
            content: Canvas { context, _ in paint(&context) }
                .frame(width: size.width, height: size.height))
        renderer.scale = 1
        return renderer.uiImage
    }

    private static func paint(
        _ scene: TableScene, in frame: Index.Case, by painter: Painter, on brush: inout some Brush
    ) {
        var book = SceneBook()
        let whole = book.complete(scene)
        for (panel, place) in zip(whole.panels, frame.places) {
            painter.paint(panel, of: book.drawings, on: &brush, at: place.transform)
        }
    }
}
