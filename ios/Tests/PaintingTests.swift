import SwiftUI
import Testing

@testable import LudiiPlayer

/// A bitmap with its top left corner at the origin, as scenes are.
private struct Bitmap {
    let side: Int
    var context: CGContext

    init(_ side: Int) {
        self.side = side
        context = CGContext(
            data: nil, width: side, height: side, bitsPerComponent: 8, bytesPerRow: side * 4,
            space: CGColorSpace(name: CGColorSpace.sRGB)!,
            bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
        context.translateBy(x: 0, y: CGFloat(side))
        context.scaleBy(x: 1, y: -1)
    }

    /// The colour at a point, as `rrggbbaa`.
    subscript(x: Int, y: Int) -> String {
        let data = context.data!.assumingMemoryBound(to: UInt8.self)
        let at = (y * side + x) * 4
        return (0..<4).map { String(format: "%02x", data[at + $0]) }.joined()
    }
}

private func shapes(_ json: String) throws -> [Shape] {
    try JSONDecoder().decode([Shape].self, from: Data(json.utf8))
}

private typealias Shape = LudiiPlayer.Shape
private let identity = CGAffineTransform.identity

struct PaintingTests {
    @Test func outlinesAreReadOnce() throws {
        let path = try #require(Path(data: "M0 0L10 0Q10 10 0 10C-1.5 8 -1.5 2 0 0Z"))
        #expect(path.boundingRect.width > 10 && path.boundingRect.height == 10)
        for bad in ["M0", "L1 x", "A1 2", "M1 2 3", "M0 0L1e999 0"] {
            #expect(Path(data: bad) == nil, "\(bad)")
        }
        #expect(Path(data: "")?.isEmpty == true)
    }

    @Test func fillsAndRolesHaveTheirColours() throws {
        var bitmap = Bitmap(30)
        let square = try shapes(
            """
            [{"path":"M0 0L10 0L10 10L0 10Z","fill":"#336699"},
             {"path":"M10 0L20 0L20 10L10 10Z","fill":"target"},
             {"path":"M0 10L10 10L10 20L0 20Z","fill":"recent"}]
            """)
        Painter(dark: false).paint(square, on: &bitmap.context, at: identity)
        #expect(bitmap[5, 5] == "336699ff")
        #expect(bitmap[15, 5] == "2b2140ff")
        #expect(bitmap[5, 15].hasSuffix("99"), "recent is at 60%: \(bitmap[5, 15])")
        #expect(bitmap[25, 25] == "00000000")
    }

    @Test func coloursOfTheGameChangeInTheDark() throws {
        var bitmap = Bitmap(30)
        let square = try shapes(
            """
            [{"path":"M0 0L10 0L10 10L0 10Z","fill":"#336699"},
             {"path":"M10 0L20 0L20 10L10 10Z","fill":"#112233"},
             {"path":"M0 10L10 10L10 20L0 20Z","fill":"target"}]
            """)
        let night = try JSONDecoder().decode(Night.self, from: Data(##"{"#336699":"#804020"}"##.utf8))
        Painter(dark: true, night: night).paint(square, on: &bitmap.context, at: identity)
        #expect(bitmap[5, 5] == "804020ff")
        #expect(bitmap[15, 5] == "112233ff")
        #expect(bitmap[5, 15] == "ff9b85ff")
    }

    @Test(arguments: [false, true]) func whatHasNoBoardLiesOnAGround(dark: Bool) {
        var bitmap = Bitmap(40)
        let panel = CGSize(width: 20, height: 10)
        Painter(dark: dark).paintGround(
            panel, on: &bitmap.context, at: CGAffineTransform(scaleX: 2, y: 2))
        #expect(bitmap[20, 10] == (dark ? "b98a5cff" : "ffffffff"))
        #expect(bitmap[20, 30] == "00000000")
    }

    @Test func placesToGoCanBeHiddenWithTheirEdges() throws {
        for role in ["target", "taken"] {
            let marks = try shapes(
                """
                [{"path":"M0 0L8 0L8 8L0 8Z","fill":"\(role)","stroke":{"ink":"edge","width":2}},
                 {"path":"M0 15L20 15","stroke":{"ink":"edge","width":4}},
                 {"path":"M0 15L20 15","stroke":{"ink":"\(role)","width":2}}]
                """)
            var (shown, hidden) = (Bitmap(20), Bitmap(20))
            Painter(dark: false).paint(marks, on: &shown.context, at: identity)
            Painter(dark: false, targets: false).paint(marks, on: &hidden.context, at: identity)
            for (x, y) in [(4, 4), (8, 4), (10, 15), (10, 13)] {
                #expect(shown[x, y] != "00000000", "\(role) at \(x), \(y)")
                #expect(hidden[x, y] == "00000000", "\(role) at \(x), \(y)")
            }
        }
    }

    @Test func aPieceIsPlacedTurnedAndGrown() throws {
        var bitmap = Bitmap(40)
        // A bar towards the right of its square, turned a quarter clockwise so it points down.
        let drawing = try shapes(##"[{"path":"M0 -0.1L0.5 -0.1L0.5 0.1L0 0.1Z","fill":"#ff0000"}]"##)
        let piece = try JSONDecoder().decode(
            Sprite.self,
            from: Data(#"{"drawing":"a","at":{"x":20,"y":20},"size":20,"turn":90}"#.utf8))
        Painter(dark: false).paint(
            piece, of: ["a": drawing], at: piece.at.point, on: &bitmap.context, at: identity)
        #expect(bitmap[20, 27] == "ff0000ff")
        #expect(bitmap[27, 20] == "00000000")
    }

    /// The image that stands in for a board has the parts of its stacks that stick out.
    @Test func aStillBoardShowsAllOfIt() throws {
        let panel = try JSONDecoder().decode(
            Panel.self,
            from: Data(
                ##"""
                {"kind":"board","owner":0,"label":"Board","width":20,"height":10,"under":[],"over":[],
                 "backdrop":[{"path":"M0 0L20 0L20 10L0 10Z","fill":"#336699"}],"spots":[],
                 "pieces":[{"drawing":"a","at":{"x":10,"y":-5},"size":10}]}
                """##.utf8))
        let drawing = try shapes(##"[{"path":"M-0.5 -0.5L0.5 -0.5L0.5 0.5L-0.5 0.5Z","fill":"#ff0000"}]"##)
        let still = Still(panel, of: ["a": drawing], by: Painter(dark: false), side: 40)
        #expect(still.area == CGRect(x: 0, y: -10, width: 20, height: 20))
        #expect(still.image.size == CGSize(width: 40, height: 40))
        let bitmap = Bitmap(40)
        UIGraphicsPushContext(bitmap.context)
        still.image.draw(at: .zero)
        UIGraphicsPopContext()
        #expect(bitmap[20, 10] == "ff0000ff" && bitmap[5, 30] == "336699ff")
        #expect(bitmap[5, 10] == "00000000")
    }

    @Test func dashesLeaveGaps() throws {
        var bitmap = Bitmap(30)
        let line = try shapes(
            ##"[{"path":"M0 5L30 5","stroke":{"ink":"#000000","width":2,"dash":"dashed"}}]"##)
        Painter(dark: false).paint(line, on: &bitmap.context, at: identity)
        #expect(bitmap[2, 5] == "000000ff")
        #expect(bitmap[9, 5] == "00000000")
    }

    @Test func textIsCentredAndUpright() throws {
        var bitmap = Bitmap(100)
        let text = try shapes(
            ##"[{"text":"I","at":{"x":50,"y":50},"size":60,"ink":"#000000","bold":true}]"##)
        Painter(dark: false).paint(text, on: &bitmap.context, at: identity)
        #expect(bitmap[50, 50] == "000000ff")
        #expect(bitmap[50, 8] == "00000000" && bitmap[20, 50] == "00000000")
        let box = Lettering.outline(of: "I", bold: true).boundingRect
        #expect(abs(box.midX) < 3 && box.maxY <= 1 && box.minY < -60)
    }

    @Test func whatIsSentOnceIsKept() throws {
        func scene(_ json: String) throws -> TableScene {
            try JSONDecoder().decode(TableScene.self, from: Data(json.utf8))
        }
        let panel = { (backdrop: String) in
            #"{"kind":"board","owner":0,"label":"Board","width":1,"height":1,\#(backdrop)"under":[],"pieces":[],"over":[],"spots":[]}"#
        }
        var book = SceneBook()
        _ = book.complete(try scene(
            ##"{"complete":true,"zoom":4,"panels":[\##(panel(#""backdrop":[],"#))],"drawings":[{"name":"a","shapes":[]}],"night":{"#000000":"#100000"}}"##))
        let next = book.complete(try scene(
            #"{"complete":false,"zoom":4,"panels":[\#(panel(""))],"drawings":[]}"#))
        #expect(next.panels[0].backdrop != nil && book.drawings["a"] != nil)
        #expect(next.night?[RGBA(0x000000)] == RGBA(0x100000))
        _ = book.complete(try scene(#"{"complete":true,"zoom":4,"panels":[],"drawings":[]}"#))
        #expect(book.drawings.isEmpty)
    }
}

struct ColourTests {
    @Test(arguments: [false, true]) func everyPairForTextCanBeRead(dark: Bool) {
        let pairs: [(Tone, Tone)] = [
            (Palette.ink, Palette.felt), (Palette.ink, Palette.sheet),
            (Palette.quiet, Palette.felt), (Palette.quiet, Palette.sheet),
            (Palette.onAct, Palette.act), (Palette.act, Palette.sheet),
            (Palette.danger, Palette.sheet), (Palette.danger, Palette.felt),
        ]
        for (text, ground) in pairs {
            let contrast = text.value(dark: dark).contrast(with: ground.value(dark: dark))
            #expect(contrast >= 4.5, "\(text) on \(ground): \(contrast)")
        }
    }

    @Test(arguments: [false, true]) func aSwitchShowsThatItIsOn(dark: Bool) {
        let on = Palette.switchedOn.value(dark: dark)
        #expect(on.contrast(with: RGBA(0xFFFFFF)) >= 3)
        #expect(on.contrast(with: Palette.sheet.value(dark: dark)) >= 3)
    }

    @Test(arguments: [false, true]) func theAssetsMatchThePalette(dark: Bool) throws {
        let traits = UITraitCollection(userInterfaceStyle: dark ? .dark : .light)
        for (name, tone) in [("LaunchBackground", Palette.felt), ("AccentColor", Palette.ink)] {
            let colour = try #require(UIColor(named: name, in: .main, compatibleWith: traits))
            var (red, green, blue, alpha): (CGFloat, CGFloat, CGFloat, CGFloat) = (0, 0, 0, 0)
            colour.resolvedColor(with: traits).getRed(&red, green: &green, blue: &blue, alpha: &alpha)
            let wanted = tone.value(dark: dark)
            #expect(abs(red - wanted.red) < 0.01 && abs(green - wanted.green) < 0.01)
            #expect(abs(blue - wanted.blue) < 0.01)
        }
    }
}
