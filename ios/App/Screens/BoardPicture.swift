import SwiftUI

/// The picture of a board, painted when it comes into view.
struct BoardPicture: View {
    /// How much room it takes.
    enum Shape {
        /// The same for every game, so that rows of pictures line up.
        case square
        /// No more height than the board needs.
        case fitted
        /// Seen from the side, as large as fits into the room it is given.
        case lying
    }

    @Environment(AppModel.self) private var model
    @Environment(\.colorScheme) private var scheme
    @Environment(\.displayScale) private var displayScale
    let subject: Pictures.Subject?
    var shape = Shape.square
    /// The colours of the edge below a lying board.
    var world: World?
    @State private var image: UIImage?
    @State private var missing = false

    /// Width over height.
    private var ratio: CGFloat {
        guard shape == .fitted, let size = image?.size, size.height > 0 else { return 1 }
        return max(size.width / size.height, 1)
    }

    var body: some View {
        Group {
            if shape == .lying {
                pictured
            } else {
                pictured.aspectRatio(ratio, contentMode: .fit)
            }
        }
        .accessibilityHidden(true)
    }

    private var pictured: some View {
        GeometryReader { geometry in
            // Wide boards fill the width whatever their height.
            let side: CGFloat = switch shape {
            case .square: min(geometry.size.width, geometry.size.height).rounded()
            case .fitted:
                (image != nil
                    ? geometry.size.width : min(geometry.size.width, geometry.size.height)).rounded()
            case .lying: max(geometry.size.width, geometry.size.height).rounded()
            }
            ZStack {
                if let image {
                    if shape == .lying, image.size.height > 0 {
                        Lying(ratio: image.size.width / image.size.height) {
                            Image(uiImage: image).resizable()
                        }
                        .slab(world, thickness: 10)
                    } else {
                        Image(uiImage: image)
                            .resizable()
                            .scaledToFit()
                    }
                } else if missing {
                    RoundedRectangle(cornerRadius: 8)
                        .strokeBorder(Palette.line.color)
                        .overlay {
                            Text("No picture yet")
                                .type(.small)
                                .foregroundStyle(Palette.quiet.color)
                                .multilineTextAlignment(.center)
                                .padding(4)
                        }
                }
            }
            .frame(width: geometry.size.width, height: geometry.size.height)
            .task(id: Key(subject: subject, side: side, dark: scheme == .dark)) {
                await load(side: side)
            }
        }
    }

    private struct Key: Equatable {
        var subject: Pictures.Subject?
        var side: CGFloat
        var dark: Bool
    }

    private func load(side: CGFloat) async {
        guard side > 0 else { return }
        guard let subject else {
            missing = true
            return
        }
        let dark = scheme == .dark
        let tilted = shape == .lying
        if let painted = model.pictures.painted(subject, side: side, dark: dark, tilted: tilted) {
            image = painted
            return
        }
        let painted = await model.pictures.image(
            subject, side: side, scale: displayScale, dark: dark, tilted: tilted)
        // The size may have changed meanwhile, and then the picture of that size has come first.
        guard !Task.isCancelled else { return }
        image = painted
        missing = painted == nil
    }
}
