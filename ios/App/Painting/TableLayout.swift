import CoreGraphics

/// Where the panels of a scene and the lines about the players go, in one coordinate space.
///
/// `point(of:on:)` and `locate(_:)` are the only ways between the screen and a panel, and each is
/// the other's inverse.
struct TableLayout: Equatable, Sendable {
    /// Where the screen has room.
    enum Room: Equatable, Sendable {
        /// Everything in one column: others above the board, player 1 below.
        case stacked(CGRect)
        /// The board on one side, everything else on the other.
        case beside(board: CGRect, side: CGRect)
    }

    struct Piece: Equatable, Sendable {
        var width: Double
        var height: Double
        var kind: PanelKind
        var owner: Int
        /// How far stacks reach above and below the panel, in its own units.
        var over: Double = 0
        var under: Double = 0
        /// How wide its smallest place is, in its own units, or 0 without places.
        var place: Double = 0

        init(
            width: Double, height: Double, kind: PanelKind, owner: Int, over: Double = 0,
            under: Double = 0, place: Double = 0
        ) {
            (self.width, self.height, self.kind, self.owner) = (width, height, kind, owner)
            (self.over, self.under, self.place) = (over, under, place)
        }

        init(_ panel: Panel) {
            let tops = panel.pieces.map { Double($0.at.point.y) - Double($0.size) / 2 }
            let bottoms = panel.pieces.map { Double($0.at.point.y) + Double($0.size) / 2 }
            self.init(
                width: panel.width, height: panel.height, kind: panel.kind, owner: panel.owner,
                over: max(0, -(tops.min() ?? 0)), under: max(0, (bottoms.max() ?? 0) - panel.height),
                place: 2 * (panel.spots.map(\.reach).min() ?? 0))
        }
    }

    /// Where the lines about some players go.
    struct Names: Equatable, Sendable, Identifiable {
        var players: [Int]
        var frame: CGRect
        var id: Int { players.first ?? 0 }
    }

    /// What a finger touches.
    struct Touch: Equatable, Sendable {
        var panel: Int
        /// Where it is on the panel, and how far around that it reaches, in the units of the panel.
        var position: CGPoint
        var reach: Double
    }

    /// How the board has been zoomed and moved.
    struct Zoom: Equatable, Sendable {
        var scale: CGFloat = 1
        var offset: CGSize = .zero
    }

    /// The place of each panel before any zoom, by panel number.
    private(set) var panels: [CGRect] = []
    private(set) var names: [Names] = []
    /// The part of the screen that the board is painted in.
    private(set) var boardArea: CGRect = .zero
    var zoom = Zoom()

    private let sizes: [CGSize]

    static let gap: CGFloat = 6
    /// How far a finger reaches, in points.
    static let finger: CGFloat = 22
    /// How wide a place beside the board is made if there is room, and what it gets at the cost of
    /// the board.
    static let wide: CGFloat = 44
    static let least: CGFloat = 24
    /// Players without pieces of their own share a line, at most this many.
    static let inLine = 3

    /// Lays out panels for `players` players, whose lines are `line` points high.
    init(scene: TableScene, players: Int, room: Room, line: CGFloat) {
        self.init(panels: scene.panels.map(Piece.init), players: players, room: room, line: line)
    }

    init(panels pieces: [Piece], players: Int, room: Room, line: CGFloat) {
        sizes = pieces.map { CGSize(width: $0.width, height: $0.height) }
        panels = Array(repeating: .zero, count: pieces.count)
        let parts = Parts(pieces, players: players, line: line)
        switch room {
        case .stacked(let area): stack(parts, in: area)
        case .beside(let board, let side): spread(parts, board: board, side: side)
        }
    }

    /// Everything in one column.
    private mutating func stack(_ parts: Parts, in area: CGRect) {
        let board = parts.board
        let below = parts.first + parts.shared
        let widest = area.width / max(board.width, 1)
        // Players share lines and columns until their part leaves the board enough room.
        let (columns, need) = parts.columns(for: [parts.others, below], within: area.height * 0.3)
        // Hands take at most a quarter of the height besides, so that the board stays large. They
        // get more if their places would be too small, or if a wide board leaves room.
        let units = max(need.units, .ulpOfOne)
        let small = min(parts.scale(forPlaces: Self.least), area.height * 0.4 / units)
        let left = (area.height - need.fixed - board.height * widest) / units
        let handScale = max(
            min(widest, area.height * 0.25 / units), small,
            min(left, parts.scale(forPlaces: Self.wide)))
        let taken = need.fixed + need.units * handScale
        let boardScale = max(0, min(widest, (area.height - taken) / max(board.height, 1)))
        let hands = [parts.others, below].reduce(0) {
            $0 + parts.height(of: $1, columns, in: area.width, scale: handScale)
        }
        let used = hands + board.height * boardScale
        let top = place(
            parts.others, of: parts, columns, in: area,
            from: area.minY + max(0, (area.height - used) / 2), scale: handScale)
        let width = board.width * boardScale
        let frame = CGRect(
            x: area.midX - width / 2, y: top, width: width, height: board.height * boardScale)
        placeBoard(of: parts, in: frame)
        boardArea = CGRect(x: area.minX, y: frame.minY, width: area.width, height: frame.height)
        _ = place(below, of: parts, columns, in: area, from: frame.maxY + Self.gap, scale: handScale)
    }

    /// The board in one room and everything else in the other.
    private mutating func spread(_ parts: Parts, board room: CGRect, side: CGRect) {
        let board = parts.board
        let boardScale = max(
            0, min(room.width / max(board.width, 1), room.height / max(board.height, 1)))
        let size = CGSize(width: board.width * boardScale, height: board.height * boardScale)
        placeBoard(
            of: parts,
            in: CGRect(
                origin: CGPoint(x: room.midX - size.width / 2, y: room.midY - size.height / 2),
                size: size))
        boardArea = room
        let all = parts.others + parts.first + parts.shared
        let (columns, need) = parts.columns(for: [all], within: side.height * 0.6)
        let widest = max(side.width / max(board.width, 1), parts.scale(forPlaces: Self.wide))
        let scale = need.units > 0
            ? max(0, min(widest, (side.height - need.fixed) / need.units)) : widest
        _ = place(all, of: parts, columns, in: side, from: side.minY, scale: scale)
    }

    /// Puts the board into a frame that has room for its stacks too.
    private mutating func placeBoard(of parts: Parts, in frame: CGRect) {
        guard !panels.isEmpty else { return }
        let scale = frame.width / max(parts.board.width, 1)
        panels[0] = CGRect(
            x: frame.minX, y: frame.minY + parts.over[0] * scale,
            width: frame.width, height: sizes[0].height * scale)
    }

    /// Places blocks in rows from `top`, with panels at `scale`, and returns where they end.
    private mutating func place(
        _ blocks: [Parts.Block], of parts: Parts, _ columns: Int, in area: CGRect,
        from top: CGFloat, scale: CGFloat
    ) -> CGFloat {
        var y = top
        for row in Parts.rows(blocks, columns) {
            let width = area.width / CGFloat(row.count)
            let below = y + parts.heading(of: row)
            var lowest = below
            for (column, block) in row.enumerated() {
                let left = area.minX + CGFloat(column) * width
                if !block.players.isEmpty {
                    names.append(Names(
                        players: block.players,
                        frame: CGRect(x: left, y: y, width: width, height: parts.line)))
                }
                var under = below
                for index in block.panels {
                    let fit = parts.fit(index, in: width, scale: scale)
                    let size = CGSize(
                        width: sizes[index].width * fit, height: sizes[index].height * fit)
                    panels[index] = CGRect(
                        origin: CGPoint(
                            x: left + (width - size.width) / 2, y: under + parts.over[index] * fit),
                        size: size)
                    under += parts.tall[index] * fit + Self.gap
                }
                lowest = max(lowest, under)
            }
            y = lowest
        }
        return y
    }

    /// The frame of a panel on the screen.
    func frame(of panel: Int) -> CGRect {
        guard panel < panels.count else { return .zero }
        let base = panels[panel]
        guard panel == 0 else { return base }
        let centre = CGPoint(x: boardArea.midX, y: boardArea.midY)
        return CGRect(
            x: centre.x + (base.minX - centre.x) * zoom.scale + zoom.offset.width,
            y: centre.y + (base.minY - centre.y) * zoom.scale + zoom.offset.height,
            width: base.width * zoom.scale, height: base.height * zoom.scale)
    }

    /// Takes positions of a panel to the screen.
    func transform(of panel: Int) -> CGAffineTransform {
        let frame = frame(of: panel)
        let scale = scale(of: panel)
        return CGAffineTransform(a: scale, b: 0, c: 0, d: scale, tx: frame.minX, ty: frame.minY)
    }

    /// Points on the screen for one unit of a panel.
    func scale(of panel: Int) -> CGFloat {
        guard panel < sizes.count, sizes[panel].width > 0 else { return 1 }
        return frame(of: panel).width / sizes[panel].width
    }

    /// Where a position of a panel is on the screen.
    func point(of position: CGPoint, on panel: Int) -> CGPoint {
        position.applying(transform(of: panel))
    }

    /// The panel at a point of the screen, and the position on it.
    func locate(_ point: CGPoint) -> (panel: Int, position: CGPoint)? {
        for panel in panels.indices {
            let shown = panel == 0 ? frame(of: panel).intersection(boardArea) : frame(of: panel)
            guard shown.contains(point), scale(of: panel) > 0 else { continue }
            return (panel, point.applying(transform(of: panel).inverted()))
        }
        return nil
    }

    /// What a finger at a point of the screen touches.
    func touch(at point: CGPoint) -> Touch {
        if let (panel, position) = locate(point) {
            return Touch(panel: panel, position: position, reach: Self.finger / scale(of: panel))
        }
        // A touch beside every panel lets go of what was picked.
        return Touch(panel: 0, position: CGPoint(x: -1000, y: -1000), reach: 0)
    }

    /// How far the board can be enlarged, from the zoom that the engine gives for a board that fills
    /// a small phone. A board that is shown smaller can be enlarged further.
    func mostZoom(_ zoom: Double) -> CGFloat {
        guard let size = sizes.first, size.width > 0, size.height > 0 else { return 1 }
        let phone = min(375 / size.width, 500 / size.height)
        let whole = scale(of: 0) / self.zoom.scale
        return zoom * (whole > 0 ? max(phone / whole, 1) : 1)
    }

    /// Keeps the zoom in bounds: no smaller than the whole board, and no part of the area left
    /// empty that the board could fill.
    func clamped(_ zoom: Zoom, to most: CGFloat) -> Zoom {
        guard let base = panels.first else { return Zoom() }
        let scale = min(max(zoom.scale, 1), max(most, 1))
        func bound(_ offset: CGFloat, _ low: CGFloat, _ high: CGFloat, _ start: CGFloat, _ end: CGFloat) -> CGFloat {
            // The zoomed board may move until its edge meets the edge of the area.
            let least = min(end - high, start - low)
            let greatest = max(end - high, start - low)
            if high - low <= end - start { return (start + end) / 2 - (low + high) / 2 }
            return min(max(offset, least), greatest)
        }
        let centre = CGPoint(x: boardArea.midX, y: boardArea.midY)
        let low = CGPoint(
            x: centre.x + (base.minX - centre.x) * scale, y: centre.y + (base.minY - centre.y) * scale)
        let high = CGPoint(x: low.x + base.width * scale, y: low.y + base.height * scale)
        if scale <= 1 { return Zoom() }
        return Zoom(
            scale: scale,
            offset: CGSize(
                width: bound(zoom.offset.width, low.x, high.x, boardArea.minX, boardArea.maxX),
                height: bound(zoom.offset.height, low.y, high.y, boardArea.minY, boardArea.maxY)))
    }

    /// The zoom after the board has been moved by so many points.
    func moved(by distance: CGSize, to most: CGFloat) -> Zoom {
        var moved = zoom
        moved.offset.width += distance.width
        moved.offset.height += distance.height
        return clamped(moved, to: most)
    }

    /// The zoom after the fingers have moved apart by `factor` around a point of the screen.
    func zoomed(by factor: CGFloat, around point: CGPoint, to most: CGFloat) -> Zoom {
        let scale = min(max(zoom.scale * factor, 1), max(most, 1))
        let change = scale / zoom.scale
        let centre = CGPoint(x: boardArea.midX, y: boardArea.midY)
        let offset = CGSize(
            width: (point.x - centre.x) * (1 - change) + zoom.offset.width * change,
            height: (point.y - centre.y) * (1 - change) + zoom.offset.height * change)
        return clamped(Zoom(scale: scale, offset: offset), to: most)
    }
}

/// The panels of a table, sorted by whose they are.
private struct Parts {
    /// Players with what is theirs, or a panel of nobody.
    struct Block {
        var players: [Int] = []
        var panels: [Int] = []
    }

    let others: [Block]
    let first: [Block]
    let shared: [Block]
    /// The size of the board with its stacks.
    let board: CGSize
    /// How far stacks reach above each panel, and how high each is with them.
    let over: [CGFloat]
    let tall: [CGFloat]
    let wide: [CGFloat]
    /// How wide the smallest place beside the board is, in units.
    let place: CGFloat?
    let line: CGFloat

    init(_ pieces: [TableLayout.Piece], players: Int, line: CGFloat) {
        self.line = line
        over = pieces.map { CGFloat($0.over) }
        tall = pieces.map { CGFloat($0.height + $0.over + $0.under) }
        wide = pieces.map { CGFloat($0.width) }
        place = pieces.dropFirst().map(\.place).filter { $0 > 0 }.min().map { CGFloat($0) }
        board = CGSize(width: pieces.first?.width ?? 1, height: tall.first ?? 1)
        others = players >= 2 ? Self.blocks(of: 2...players, pieces) : []
        first = players >= 1 ? Self.blocks(of: 1...1, pieces) : []
        shared = pieces.indices.dropFirst()
            .filter { pieces[$0].kind == .dice || !(1...max(players, 1)).contains(pieces[$0].owner) }
            .map { Block(panels: [$0]) }
    }

    /// A block for each player with panels, and one for every few without.
    private static func blocks(of group: ClosedRange<Int>, _ pieces: [TableLayout.Piece]) -> [Block] {
        var blocks: [Block] = []
        var bare = Block()
        for player in group {
            let own = pieces.indices.dropFirst()
                .filter { pieces[$0].owner == player && pieces[$0].kind != .dice }
            guard own.isEmpty else {
                blocks.append(Block(players: [player], panels: own))
                continue
            }
            bare.players.append(player)
            if bare.players.count == TableLayout.inLine {
                blocks.append(bare)
                bare = Block()
            }
        }
        if !bare.players.isEmpty { blocks.append(bare) }
        return blocks
    }

    static func rows(_ blocks: [Block], _ columns: Int) -> [ArraySlice<Block>] {
        stride(from: 0, to: blocks.count, by: columns).map {
            blocks[$0..<min($0 + columns, blocks.count)]
        }
    }

    /// The height of the lines about players at the top of a row.
    func heading(of row: ArraySlice<Block>) -> CGFloat {
        row.contains { !$0.players.isEmpty } ? line + TableLayout.gap : 0
    }

    /// The scale at which every place beside the board is at least so many points wide.
    func scale(forPlaces points: CGFloat) -> CGFloat {
        place.map { points / $0 } ?? 0
    }

    /// The scale of a panel in a column, which it never leaves.
    func fit(_ panel: Int, in width: CGFloat, scale: CGFloat) -> CGFloat {
        min(scale, width / max(wide[panel], 1))
    }

    /// The height of blocks in rows, as they are placed.
    func height(of blocks: [Block], _ columns: Int, in width: CGFloat, scale: CGFloat) -> CGFloat {
        Self.rows(blocks, columns).reduce(0) { total, row in
            let width = width / CGFloat(row.count)
            let panels = row.map { block in
                block.panels.reduce(0) {
                    $0 + tall[$1] * fit($1, in: width, scale: scale) + TableLayout.gap
                }
            }
            return total + heading(of: row) + (panels.max() ?? 0)
        }
    }

    /// How many columns the blocks need for their fixed height to stay `within` a limit, at most
    /// six, and their height then: what is fixed, and what grows with the scale.
    func columns(for groups: [[Block]], within limit: CGFloat)
        -> (Int, (fixed: CGFloat, units: CGFloat))
    {
        for columns in 1..<6 {
            let need = height(of: groups, columns)
            if need.fixed <= limit { return (columns, need) }
        }
        return (6, height(of: groups, 6))
    }

    private func height(of groups: [[Block]], _ columns: Int) -> (fixed: CGFloat, units: CGFloat) {
        groups.flatMap { Self.rows($0, columns) }.reduce((0, 0)) { total, row in
            let units = row.map { $0.panels.reduce(0) { $0 + tall[$1] } }.max() ?? 0
            let gaps = CGFloat(row.map(\.panels.count).max() ?? 0) * TableLayout.gap
            return (total.0 + heading(of: row) + gaps, total.1 + units)
        }
    }
}
