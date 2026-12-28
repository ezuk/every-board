import SwiftUI

/// The panels of a position with the lines about the players, in the coordinate space of the table.
///
/// Touches are reported as `TableLayout` reads them. Nothing here knows what they mean.
struct BoardView: View {
    @Environment(\.colorScheme) private var scheme
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @AppStorage(Setting.targets) private var targets = true
    @AppStorage(Setting.animation) private var animation = true

    let scene: TableScene
    let drawings: [String: [Shape]]
    var bodies: [String: Int] = [:]
    let players: [GameView.Player]
    let mover: Int?
    var you: Int? = nil
    let layout: TableLayout
    /// Goes up when pieces have moved.
    let moves: Int
    /// Nothing when the position is only shown.
    var onTouch: ((TableLayout.Touch) -> Void)?
    var onPick: ((Int, Int) -> Void)?
    /// Asks for another zoom, worked out from the layout as it is now.
    var onZoom: ((TableLayout) -> TableLayout.Zoom) -> Void = { _ in }

    static let duration = 0.2
    /// How wide the image is that stands in for the board while fingers move it, in pixels.
    static let stillSide: CGFloat = 2048

    /// The move whose slide is running, and when it began.
    @State private var sliding: (moves: Int, since: Date)?
    /// The last move whose pieces have arrived.
    @State private var arrived = 0
    private enum Hold { case pan, pinch }

    /// The gestures that are moving the board, and what the board looks like meanwhile.
    @State private var holds: Set<Hold> = []
    @State private var still: Still?

    private var painter: Painter {
        var painter = Painter(dark: scheme == .dark, night: scene.night, targets: targets)
        painter.finishes = Painter.Finishes(bodies: bodies)
        return painter
    }

    var body: some View {
        ZStack(alignment: .topLeading) {
            backdrops
            pieces
            movers
            held
            names
            touches
            if still == nil { spots }
        }
        .onChange(of: moves) { if still != nil { still = picture() } }
        .task(id: moves) {
            guard running else { return }
            sliding = (moves, .now)
            try? await Task.sleep(for: .seconds(Self.duration + 0.05))
            if !Task.isCancelled { arrived = moves }
        }
    }

    /// Whether pieces are on their way.
    private var running: Bool { animation && !reduceMotion && moves != arrived }

    private var backdrops: some View {
        let edge = World.edge(of: scene.world, dark: scheme == .dark).color
        return Canvas(rendersAsynchronously: false) { [painter, scene, layout, still] context, _ in
            for (index, panel) in scene.panels.enumerated() where index > 0 || still == nil {
                var context = context
                if index == 0, layout.zoom.scale > 1 { context.clip(to: Path(layout.boardArea)) }
                let transform = layout.transform(of: index)
                // Boards are slabs with a thick edge, hands are thin boards.
                if panel.kind == .board {
                    context.addFilter(.shadow(color: edge, radius: 0, x: 0, y: 2))
                    context.addFilter(.shadow(color: edge, radius: 0, x: 0, y: 4))
                    context.addFilter(.shadow(color: edge.opacity(0.45), radius: 9, x: 0, y: 12))
                } else if panel.kind == .hand {
                    context.addFilter(.shadow(color: edge, radius: 0, x: 0, y: 2))
                }
                context.drawLayer { layer in
                    painter.paintBase(of: panel, on: &layer, at: transform)
                }
            }
        }
        .allowsHitTesting(false)
        .accessibilityHidden(true)
    }

    /// The pieces that stay where they are, and the marks over them. They are painted once, so that
    /// a slide on a full board only paints what moves.
    private var pieces: some View {
        Canvas { [painter, scene, drawings, layout, running, still] context, _ in
            for (index, panel) in scene.panels.enumerated() where index > 0 || still == nil {
                var context = context
                // A zoomed board stays in its area. Otherwise tall stacks may rise above it.
                if index == 0, layout.zoom.scale > 1 { context.clip(to: Path(layout.boardArea)) }
                let transform = layout.transform(of: index)
                painter.paintPieces(of: panel, from: drawings, on: &context, at: transform) {
                    running && $0.from.map { $0.panel < scene.panels.count } == true
                }
            }
        }
        .allowsHitTesting(false)
        .accessibilityHidden(true)
    }

    /// The pieces on their way, between where they were and where they are.
    @ViewBuilder private var movers: some View {
        if running {
            TimelineView(.animation) { timeline in
                let elapsed = sliding.map { $0.moves == moves ? timeline.date.timeIntervalSince($0.since) : 0 }
                let progress = min(max((elapsed ?? 0) / Self.duration, 0), 1)
                Canvas { [painter, scene, drawings, layout] context, _ in
                    Self.paintMoving(
                        scene, drawings: drawings, layout: layout, progress: progress,
                        painter: painter, on: context)
                }
            }
            .allowsHitTesting(false)
            .accessibilityHidden(true)
        }
    }

    nonisolated static func paintMoving(
        _ scene: TableScene, drawings: [String: [Shape]], layout: TableLayout, progress: Double,
        painter: Painter, on context: GraphicsContext
    ) {
        let eased = progress * progress * (3 - 2 * progress)
        for (index, panel) in scene.panels.enumerated() {
            for piece in panel.pieces {
                guard let from = piece.from, from.panel < scene.panels.count else { continue }
                let start = layout.point(of: from.at.point, on: from.panel)
                let end = layout.point(of: piece.at.point, on: index)
                let at = CGPoint(
                    x: start.x + (end.x - start.x) * eased, y: start.y + (end.y - start.y) * eased)
                let scale = layout.scale(of: from.panel)
                    + (layout.scale(of: index) - layout.scale(of: from.panel)) * eased
                var context = context
                let transform = CGAffineTransform(a: scale, b: 0, c: 0, d: scale, tx: at.x, ty: at.y)
                painter.paint(piece, of: drawings, at: .zero, on: &context, at: transform)
            }
        }
    }

    /// The board while fingers zoom or move it.
    @ViewBuilder private var held: some View {
        if let still {
            let frame = still.area.applying(layout.transform(of: 0))
            Image(uiImage: still.image)
                .resizable()
                .frame(width: frame.width, height: frame.height)
                .position(x: frame.midX, y: frame.midY)
                .mask(Path(layout.boardArea))
                .allowsHitTesting(false)
                .accessibilityHidden(true)
        }
    }

    // MARK: Players

    private var names: some View {
        ForEach(layout.names) { line in
            HStack(spacing: 8) {
                ForEach(players.filter { line.players.contains($0.number) }) { player in
                    // Of names that do not all fit, the one whose turn it is stays whole.
                    PlayerName(
                        player: player, turn: player.number == mover, night: scene.night,
                        note: note(of: player))
                        .layoutPriority(player.number == mover ? 1 : 0)
                }
            }
            // Several names share a line, so their size stops growing while they still fit.
            .dynamicTypeSize(...DynamicTypeSize.xxLarge)
            .frame(width: line.frame.width, height: line.frame.height)
            .position(x: line.frame.midX, y: line.frame.midY)
        }
        .allowsHitTesting(false)
    }

    /// Who makes the moves of a player, where that is worth saying.
    private func note(of player: GameView.Player) -> String? {
        if player.number == you, players.count > 1 { return "You" }
        // Among computers alone it goes without saying.
        return player.seat == .computer && players.contains { $0.seat == .human } ? "Computer" : nil
    }

    // MARK: Touch

    private var zoomed: Bool { layout.zoom.scale > 1 }

    private var mostZoom: CGFloat { layout.mostZoom(scene.zoom) }

    private var touches: some View {
        let table = CoordinateSpace.named(TableScreen.space)
        let tap = SpatialTapGesture(coordinateSpace: table).onEnded { onTouch?(layout.touch(at: $0.location)) }
        let twice = SpatialTapGesture(count: 2, coordinateSpace: table)
            .onEnded { _ in onZoom { _ in TableLayout.Zoom() } }
        return Color.clear
            .contentShape(.rect)
            // A second tap is only waited for when there is a zoom to leave.
            .gesture(twice.exclusively(before: tap), isEnabled: zoomed)
            .gesture(tap, isEnabled: !zoomed)
            .gesture(BoardPan(onHold: { hold(.pan, $0 && zoomed) }) { distance in
                onZoom { $0.moved(by: distance, to: mostZoom) }
            })
            .gesture(BoardPinch(onHold: { hold(.pinch, $0) }) { factor, point in
                onZoom { $0.zoomed(by: factor, around: point, to: mostZoom) }
            })
            .accessibilityHidden(true)
    }

    /// Fingers have begun to move the board or have left it.
    private func hold(_ what: Hold, _ begins: Bool) {
        if begins { holds.insert(what) } else { holds.remove(what) }
        if holds.isEmpty {
            still = nil
        } else if still == nil {
            still = picture()
        }
    }

    private func picture() -> Still? {
        scene.panels.first.map { Still($0, of: drawings, by: painter, side: Self.stillSide) }
    }

    // MARK: Screen readers

    /// Every place that can be used or that has a piece, with the label that the engine gives.
    private var spots: some View {
        ForEach(Array(scene.panels.enumerated()), id: \.offset) { index, panel in
            ZStack(alignment: .topLeading) {
                Color.clear
                ForEach(occupied(panel), id: \.self) { at in
                    let spot = panel.spots[at]
                    let centre = layout.point(of: spot.at.point, on: index)
                    let side = max(2 * spot.reach * layout.scale(of: index), 8)
                    Color.clear
                        .frame(width: side, height: side)
                        .accessibilityElement()
                        .accessibilityLabel(spot.label)
                        .accessibilityValue(value(of: spot.use))
                        .accessibilityAddTraits(spot.use == .none ? [] : .isButton)
                        .accessibilityAddTraits(spot.use == .picked ? .isSelected : [])
                        .accessibilityAction { onPick?(index, at) }
                        .accessibilityIdentifier("spot \(index) \(at)")
                        .position(centre)
                }
            }
            .accessibilityElement(children: .contain)
            .accessibilityLabel(panel.label)
        }
        .allowsHitTesting(false)
    }

    private func occupied(_ panel: Panel) -> [Int] {
        panel.spots.indices.filter {
            panel.spots[$0].use != .none || panel.spots[$0].occupied == true
        }
    }

    private func value(of use: Spot.Use) -> String {
        switch use {
        case .none, .picked: ""
        case .open: "can be chosen"
        case .instead: "can be chosen instead"
        }
    }
}

/// A player's name with the colour of their pieces, their score, and a mark when it is their turn.
/// A player's name with the colour of their pieces and their score, on a chip. The chip of the player
/// whose turn it is has a ring around it.
struct PlayerName: View {
    @Environment(\.colorScheme) private var scheme
    let player: GameView.Player
    let turn: Bool
    let night: Night?
    var note: String?

    var body: some View {
        let dark = scheme == .dark
        // Short of room, the note goes first, and then the name is cut to its number.
        ViewThatFits(in: .horizontal) {
            words(noted: note)
            words(noted: nil)
            words(noted: nil, as: "P\(player.number)")
        }
        .lineLimit(1)
        .minimumScaleFactor(0.6)
        .padding(.leading, 5)
        .padding(.trailing, 11)
        .frame(maxHeight: .infinity)
        .background {
            Capsule().fill(
                dark ? Color.white.opacity(turn ? 0.14 : 0.07) : .white.opacity(turn ? 1 : 0.6))
        }
        .overlay {
            if turn { Capsule().strokeBorder(Palette.act.color, lineWidth: 1.5) }
        }
        .accessibilityElement(children: .combine)
        .accessibilityValue(turn ? "to move" : "")
    }

    private func words(noted note: String?, as short: String? = nil) -> some View {
        HStack(spacing: 6) {
            swatch
                .accessibilityHidden(true)
            Text(short ?? player.name)
                .accessibilityLabel(player.name)
                .type(.small, weight: turn ? 700 : 500)
                .strikethrough(!player.playing && player.rank == nil)
            if let score = player.scoreText {
                Text(score)
                    .type(.small, weight: 700)
                    .monospacedDigit()
                    .accessibilityLabel("score \(score)")
            }
            if let note {
                Text(note)
                    .type(.small)
                    .foregroundStyle(Palette.quiet.color)
            }
        }
    }

    /// A dot in the player's colour, or a piece of theirs where another player has the same colour.
    @ViewBuilder private var swatch: some View {
        if let token = player.token {
            Canvas { context, size in
                let middle = CGAffineTransform(translationX: size.width / 2, y: size.height / 2)
                let place = middle.scaledBy(x: size.width, y: size.height)
                Painter(dark: scheme == .dark, night: night).paint(token, on: &context, at: place)
            }
            .frame(width: 20, height: 20)
            .background(Palette.bare.color, in: .rect(cornerRadius: 4))
        } else {
            Circle()
                .fill(colour)
                .overlay(Circle().strokeBorder(Palette.ink.color.opacity(0.35)))
                .frame(width: 20, height: 20)
        }
    }

    private var colour: Color {
        guard case .colour(let colour) = player.colour else { return Palette.quiet.color }
        return (scheme == .dark ? night?[colour] ?? colour : colour).color
    }
}
