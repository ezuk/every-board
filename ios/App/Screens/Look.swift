import SwiftUI

extension World {
    /// The ground of the world from the top to the bottom, and the edge of its boards by day.
    var ground: (from: RGBA, to: RGBA, edge: RGBA) {
        switch self {
        case .coral: (RGBA(0xFFC2AB), RGBA(0xF99C83), RGBA(0xB9482F))
        case .pink: (RGBA(0xF9CFE2), RGBA(0xF1A9C9), RGBA(0xA23B6B))
        case .brick: (RGBA(0xFAC9C3), RGBA(0xF0A29C), RGBA(0x9C3A3E))
        case .steel: (RGBA(0xCFE2EB), RGBA(0xA3C4D4), RGBA(0x3B6B82))
        case .teal: (RGBA(0xC6EAE4), RGBA(0x92D2C9), RGBA(0x22756E))
        case .amber: (RGBA(0xFFDF9E), RGBA(0xF9C25E), RGBA(0xA8621A))
        case .lilac: (RGBA(0xDDD4FA), RGBA(0xBBABF0), RGBA(0x634BAB))
        case .clay: (RGBA(0xF9CFB1), RGBA(0xF0AA80), RGBA(0x9C4F26))
        case .sun: (RGBA(0xFFE996), RGBA(0xFFD450), RGBA(0x94700F))
        case .sky: (RGBA(0xC9E4FA), RGBA(0x98C9F1), RGBA(0x2C669F))
        case .mint: (RGBA(0xC6EEDC), RGBA(0x92DABA), RGBA(0x2A7A55))
        case .leaf: (RGBA(0xDDEFB9), RGBA(0xBBDD84), RGBA(0x567A25))
        case .iris: (RGBA(0xD3D7FA), RGBA(0xABB3F2), RGBA(0x474EA6))
        }
    }

    /// The edge of a board, which is the same for every world by night.
    static func edge(of world: World?, dark: Bool) -> RGBA {
        dark ? RGBA(0x2D120C) : world?.ground.edge ?? RGBA(0x655B7B)
    }
}

/// What lies around a board: by day the ground of its world, by night plum in the light of a lamp.
struct Surroundings: View {
    enum Place {
        /// The wall of boards and the sheets over it.
        case library
        case page
        case table
    }

    @Environment(\.colorScheme) private var scheme
    var world: World?
    var place = Place.library

    var body: some View {
        ground.ignoresSafeArea()
    }

    @ViewBuilder private var ground: some View {
        if scheme == .dark {
            Lamp(place: place)
        } else if let world, place != .library {
            LinearGradient(
                colors: [world.ground.from.color, world.ground.to.color], startPoint: .top,
                endPoint: UnitPoint(x: 0.5, y: place == .table ? 0.72 : 0.5))
        } else {
            Palette.felt.color
        }
    }
}

/// The ground of a card by day, in the colours of its world.
struct Ground: View {
    var world: World?
    var radius: CGFloat

    var body: some View {
        let shape = RoundedRectangle(cornerRadius: radius, style: .continuous)
        if let world {
            shape.fill(LinearGradient(
                colors: [world.ground.from.color, world.ground.to.color],
                startPoint: UnitPoint(x: 0.33, y: 0), endPoint: UnitPoint(x: 0.67, y: 1)))
        } else {
            shape.fill(Palette.soft.color)
        }
    }
}

/// The light around a board by night.
struct Glow: View {
    var strength: Double

    var body: some View {
        Ellipse().fill(EllipticalGradient(stops: [
            .init(color: RGBA(0xFFB79A, alpha: strength).color, location: 0),
            .init(color: RGBA(0xFF9B85, alpha: strength / 3).color, location: 0.55),
            .init(color: .clear, location: 1),
        ]))
    }
}

/// The glow of a lamp on a dark ground: an ellipse whose middle and radii are parts of the size.
private struct Lamp: View {
    let place: Surroundings.Place

    var body: some View {
        let look = look
        Canvas { context, size in
            let whole = CGRect(origin: .zero, size: size)
            context.fill(Path(whole), with: .color(look.stops.last!.color))
            context.translateBy(x: look.centre.x * size.width, y: look.centre.y * size.height)
            context.scaleBy(x: look.radius.width * size.width, y: look.radius.height * size.height)
            context.fill(
                Path(CGRect(x: -3, y: -3, width: 6, height: 6)),
                with: .radialGradient(
                    Gradient(stops: look.stops), center: .zero, startRadius: 0, endRadius: 1))
        }
    }

    private var look: (centre: CGPoint, radius: CGSize, stops: [Gradient.Stop]) {
        func stop(_ hex: UInt32, _ at: Double) -> Gradient.Stop {
            Gradient.Stop(color: RGBA(hex).color, location: at)
        }
        return switch place {
        case .library:
            (CGPoint(x: 0.62, y: 0.12), CGSize(width: 1.1, height: 0.7),
             [stop(0x6B2A48, 0), stop(0x421A33, 0.42), stop(0x260F20, 0.78), stop(0x1C0A18, 1)])
        case .page:
            (CGPoint(x: 0.5, y: 0.18), CGSize(width: 1.2, height: 0.5),
             [stop(0x6B2A48, 0), stop(0x421A33, 0.6), stop(0x2C1225, 1)])
        case .table:
            (CGPoint(x: 0.5, y: 0.34), CGSize(width: 1.2, height: 0.6),
             [stop(0x7A3150, 0), stop(0x4A1D38, 0.42), stop(0x2A1123, 0.72)])
        }
    }
}
