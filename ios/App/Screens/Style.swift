import SwiftUI

/// The settings the player can change, as they are kept.
enum Setting {
    static let appearance = "appearance"
    static let targets = "showTargets"
    static let coordinates = "coordinates"
    static let animation = "animation"
    static let haptics = "haptics"
}

enum Appearance: String, CaseIterable {
    case system, light, dark

    var title: String { rawValue.capitalized }

    var scheme: ColorScheme? {
        switch self {
        case .system: nil
        case .light: .light
        case .dark: .dark
        }
    }
}

/// The name of the app, which is set in one place: `Config.xcconfig`.
var appName: String {
    Bundle.main.object(forInfoDictionaryKey: "CFBundleDisplayName") as? String ?? ""
}

/// The one main button of a screen.
struct MainButtonStyle: ButtonStyle {
    @Environment(\.isEnabled) private var enabled

    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .mainLook()
            .opacity(configuration.isPressed || !enabled ? 0.6 : 1)
            .contentShape(.capsule)
    }
}

/// The look of the main button, also for what only looks like one inside a larger button.
private struct MainLook: ViewModifier {
    @Environment(\.controlSize) private var size
    @Environment(\.colorScheme) private var scheme

    func body(content: Content) -> some View {
        content
            .type(.body, weight: 700)
            .multilineTextAlignment(.center)
            .padding(.horizontal, 22)
            .padding(.vertical, 8)
            .frame(minHeight: size == .large ? 54 : 46)
            .background {
                if scheme == .dark {
                    // Lit from above.
                    Capsule()
                        .fill(LinearGradient(
                            colors: [RGBA(0xFFB5A0).color, RGBA(0xFF8F78).color], startPoint: .top,
                            endPoint: .bottom))
                        .overlay(Capsule().strokeBorder(
                            LinearGradient(
                                colors: [.white.opacity(0.5), .clear], startPoint: .top,
                                endPoint: .center)))
                } else {
                    Capsule().fill(Palette.act.color)
                }
            }
            .foregroundStyle(Palette.onAct.color)
    }
}

extension View {
    func mainLook() -> some View { modifier(MainLook()) }
}

/// Every other button.
struct QuietButtonStyle: ButtonStyle {
    @Environment(\.isEnabled) private var enabled
    var ink = Palette.ink.color
    var ground = Palette.soft.color

    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .type(.body, weight: 600)
            .multilineTextAlignment(.center)
            .padding(.horizontal, 16)
            .padding(.vertical, 8)
            .frame(minWidth: 44, minHeight: 44)
            .background(ground, in: .rect(cornerRadius: 22))
            .foregroundStyle(ink)
            .opacity(configuration.isPressed ? 0.6 : enabled ? 1 : 0.4)
            .contentShape(.rect(cornerRadius: 22))
    }
}

/// A round button with a sign alone.
struct RoundButtonStyle: ButtonStyle {
    @Environment(\.isEnabled) private var enabled

    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .labelStyle(.iconOnly)
            .font(.system(size: 18, weight: .semibold))
            .frame(width: 44, height: 44)
            .background(Palette.floating.color, in: .circle)
            .foregroundStyle(Palette.ink.color)
            .opacity(configuration.isPressed ? 0.6 : enabled ? 1 : 0.4)
            .contentShape(.circle)
    }
}

/// A button of the bar under the board: a sign with its word below.
struct BarButtonStyle: ButtonStyle {
    @Environment(\.isEnabled) private var enabled

    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .labelStyle(StackedLabel())
            .frame(maxWidth: .infinity, minHeight: 48)
            .foregroundStyle(Palette.ink.color)
            .opacity(configuration.isPressed ? 0.6 : enabled ? 1 : 0.35)
            .contentShape(.rect)
    }
}

private struct StackedLabel: LabelStyle {
    func makeBody(configuration: Configuration) -> some View {
        VStack(spacing: 2) {
            configuration.icon
                .font(.system(size: 19, weight: .semibold))
                .frame(height: 22)
            configuration.title
                .type(.small, weight: 600)
                .dynamicTypeSize(...DynamicTypeSize.xxLarge)
        }
    }
}

extension ButtonStyle where Self == MainButtonStyle {
    static var main: MainButtonStyle { MainButtonStyle() }
}

extension ButtonStyle where Self == QuietButtonStyle {
    static var quiet: QuietButtonStyle { QuietButtonStyle() }
    static var choice: QuietButtonStyle {
        QuietButtonStyle(ink: Palette.act.color, ground: Palette.floating.color)
    }
    /// A chip that is switched on.
    static var selected: QuietButtonStyle {
        QuietButtonStyle(ink: Palette.onAct.color, ground: Palette.act.color)
    }
    /// A quiet button on the colours of a world.
    static var floating: QuietButtonStyle { QuietButtonStyle(ground: Palette.floating.color) }
}

extension ButtonStyle where Self == RoundButtonStyle {
    static var round: RoundButtonStyle { RoundButtonStyle() }
}

extension ButtonStyle where Self == BarButtonStyle {
    static var bar: BarButtonStyle { BarButtonStyle() }
}

/// Scrolls what is higher than a limit.
struct Limited<Content: View>: View {
    let limit: CGFloat
    let content: Content

    init(to limit: CGFloat, @ViewBuilder content: () -> Content) {
        (self.limit, self.content) = (limit, content())
    }

    var body: some View {
        AtMost(height: limit) {
            ScrollView { content }.scrollBounceBehavior(.basedOnSize)
        }
    }
}

/// Gives a view the height that it asks for, up to a limit.
private struct AtMost: Layout {
    var height: CGFloat

    func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) -> CGSize {
        let whole = subviews.first?.sizeThatFits(ProposedViewSize(width: proposal.width, height: nil))
        return CGSize(width: whole?.width ?? 0, height: min(whole?.height ?? 0, height))
    }

    func placeSubviews(
        in bounds: CGRect, proposal: ProposedViewSize, subviews: Subviews, cache: inout ()
    ) {
        subviews.first?.place(at: bounds.origin, proposal: ProposedViewSize(bounds.size))
    }
}

/// Puts views of one width side by side, as many as there is room for: short names share a row, and
/// long ones have one each.
struct EvenGrid: Layout {
    private static let gap: CGFloat = 6

    /// How many of `count` views fit side by side, if each is as wide as the widest.
    static func columns(_ count: Int, widest: CGFloat, width: CGFloat) -> Int {
        let fit = (width + gap) / (max(widest, 1) + gap)
        return max(1, Int(min(CGFloat(count), fit)))
    }

    /// The width of the widest view when nothing makes it wrap.
    func makeCache(subviews: Subviews) -> CGFloat {
        subviews.map { $0.sizeThatFits(.unspecified).width }.max() ?? 0
    }

    func sizeThatFits(
        proposal: ProposedViewSize, subviews: Subviews, cache widest: inout CGFloat
    ) -> CGSize {
        let width = proposal.width.flatMap { $0.isFinite ? $0 : nil } ?? widest
        let rows = rows(subviews, widest: widest, width: width)
        let gaps = Self.gap * CGFloat(max(rows.count - 1, 0))
        return CGSize(width: width, height: rows.map(\.height).reduce(gaps, +))
    }

    func placeSubviews(
        in bounds: CGRect, proposal: ProposedViewSize, subviews: Subviews, cache widest: inout CGFloat
    ) {
        var y = bounds.minY
        for row in rows(subviews, widest: widest, width: bounds.width) {
            for (column, view) in row.views.enumerated() {
                let x = bounds.minX + (row.width + Self.gap) * CGFloat(column)
                view.place(
                    at: CGPoint(x: x, y: y),
                    proposal: ProposedViewSize(width: row.width, height: row.height))
            }
            y += row.height + Self.gap
        }
    }

    private struct Row {
        var views: ArraySlice<LayoutSubview>
        /// The width of each view.
        var width: CGFloat
        var height: CGFloat
    }

    private func rows(_ subviews: Subviews, widest: CGFloat, width: CGFloat) -> [Row] {
        let columns = Self.columns(subviews.count, widest: widest, width: width)
        let each = (width - Self.gap * CGFloat(columns - 1)) / CGFloat(columns)
        let all = Array(subviews)
        return stride(from: 0, to: all.count, by: columns).map { start in
            let views = all[start..<min(start + columns, all.count)]
            let heights = views.map {
                $0.sizeThatFits(ProposedViewSize(width: each, height: nil)).height
            }
            return Row(views: views, width: each, height: heights.max() ?? 0)
        }
    }
}

func playerCount(_ players: Int) -> String {
    switch players {
    case 0: "runs by itself"
    case 1: "1 player"
    default: "\(players) players"
    }
}

/// The quiet line under a game's name.
func line(of game: Listing) -> String {
    [game.kind, playerCount(game.players)].filter { !$0.isEmpty }.joined(separator: " · ")
}

extension View {
    /// The title of a sheet, in the typeface of the look.
    func sheetTitle(_ title: String) -> some View {
        navigationTitle(title)
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .principal) {
                    Text(title)
                        .type(.heading)
                        .dynamicTypeSize(...DynamicTypeSize.xLarge)
                        .accessibilityAddTraits(.isHeader)
                }
            }
    }
}
