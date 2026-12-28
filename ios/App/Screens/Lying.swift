import SwiftUI

/// A board that lies on a table and is seen from the side, as large as fits into the room it is
/// given. `ratio` is its width over its height.
struct Lying<Content: View>: View {
    let ratio: CGFloat
    @ViewBuilder let content: Content

    var body: some View {
        GeometryReader { geometry in
            let cosine = cos(Tilt.turn * .pi / 180)
            let sine = sin(Tilt.turn * .pi / 180)
            let flat = cos(Tilt.lean * .pi / 180)
            // How much room a board of width 1 takes on the screen.
            let across = cosine + sine / ratio
            let down = (sine + cosine / ratio) * flat
            let width = min(geometry.size.width / across, geometry.size.height / down)
            content
                .frame(width: width, height: width / ratio)
                .rotationEffect(.degrees(-Tilt.turn))
                .rotation3DEffect(
                    .degrees(Tilt.lean), axis: (x: 1, y: 0, z: 0), perspective: 0.25)
                .frame(width: geometry.size.width, height: geometry.size.height)
        }
    }
}

/// The thick edge of a slab with its shadow below, in the colour of the world.
struct Slab: ViewModifier {
    @Environment(\.colorScheme) private var scheme
    var world: World?
    /// How thick, in points.
    var thickness: CGFloat = 6

    func body(content: Content) -> some View {
        let dark = scheme == .dark
        let edge = World.edge(of: world, dark: dark).color
        // Each shadow adds to what is there already: by one, two and three points and the rest
        // they leave no gap in the edge.
        content
            .shadow(color: dark ? .white.opacity(0.18) : edge, radius: 0, y: 1)
            .shadow(color: edge, radius: 0, y: 2)
            .shadow(color: edge, radius: 0, y: 3)
            .shadow(color: edge, radius: 0, y: max(thickness - 6, 0))
            .shadow(
                color: dark ? Color.black.opacity(0.65) : edge.opacity(0.45),
                radius: thickness * 1.6, y: thickness * 2)
    }
}

extension View {
    func slab(_ world: World?, thickness: CGFloat = 6) -> some View {
        modifier(Slab(world: world, thickness: thickness))
    }
}
