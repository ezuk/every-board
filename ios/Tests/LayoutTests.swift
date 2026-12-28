import SwiftUI
import Testing

@testable import LudiiPlayer

struct LayoutTests {
    static let board = TableLayout.Piece(width: 104, height: 104, kind: .board, owner: 0)
    static func hand(_ owner: Int) -> TableLayout.Piece {
        TableLayout.Piece(width: 100, height: 14, kind: .hand, owner: owner)
    }
    static let dice = TableLayout.Piece(width: 36, height: 12, kind: .dice, owner: 0)

    static let rooms: [TableLayout.Room] = [
        .stacked(CGRect(x: 6, y: 60, width: 363, height: 420)),
        .stacked(CGRect(x: 0, y: 80, width: 390, height: 560)),
        .stacked(CGRect(x: 0, y: 40, width: 1000, height: 900)),
        .beside(
            board: CGRect(x: 60, y: 6, width: 300, height: 330),
            side: CGRect(x: 420, y: 50, width: 260, height: 180)),
    ]

    @Test(arguments: rooms, [1, 2, 4, 8])
    func panelsStayInTheirRoomWithoutCovering(room: TableLayout.Room, players: Int) {
        let pieces = [Self.board] + (1...players).map(Self.hand) + [Self.dice]
        let layout = TableLayout(panels: pieces, players: players, room: room, line: 24)
        let whole: CGRect =
            switch room {
            case .stacked(let area): area
            case .beside(let board, let side): board.union(side)
            }
        for (index, frame) in layout.panels.enumerated() {
            #expect(frame.width > 0 && frame.height > 0, "panel \(index)")
            if players <= 4 {
                #expect(whole.insetBy(dx: -1, dy: -1).contains(frame), "panel \(index) \(frame)")
            }
            for other in layout.panels.indices where other > index {
                let overlap = frame.intersection(layout.panels[other])
                #expect(overlap.isNull || overlap.width < 1 || overlap.height < 1)
            }
        }
        #expect(layout.names.flatMap(\.players).sorted() == Array(1...players))
    }

    /// The room that the smallest iPhone leaves with the largest text, upright and sideways.
    @Test(arguments: [
        TableLayout.Room.stacked(CGRect(x: 6, y: 96, width: 363, height: 330)),
        .beside(
            board: CGRect(x: 6, y: 6, width: 409, height: 363),
            side: CGRect(x: 435, y: 50, width: 224, height: 170)),
    ])
    func sixteenPlayersLeaveRoomForTheBoardAndTheirHands(room: TableLayout.Room) {
        var pieces = [Self.board, Self.dice]
        pieces += (1...16).map {
            TableLayout.Piece(width: 25, height: 25, kind: .hand, owner: $0, place: 24)
        }
        let layout = TableLayout(panels: pieces, players: 16, room: room, line: 30)
        #expect(layout.panels.allSatisfy { $0.width >= 14 && $0.height >= 7 }, "\(layout.panels)")
    }

    /// Choices with long names scroll, whatever the size of the text.
    @Test(arguments: [CGSize(width: 375, height: 647), CGSize(width: 667, height: 375)], 1...12)
    @MainActor func choicesLeaveTheBoardItsRoom(screen: CGSize, count: Int) async throws {
        let table = TableModel(
            name: "Chess", pack: "board/war/replacement/checkmate/chess/Chess", client: .bundled(),
            store: nil)
        try await table.open(
            game: .pack("board/war/replacement/checkmate/chess/Chess"), options: [], ruleset: nil,
            seats: [])
        var view = try #require(table.view)
        view.choices = (1...count).map {
            GameView.Choice(number: $0, label: "Move place \($0) in the hand of Player 1 to D10 and E10")
        }
        let beside = screen.width > screen.height
        let controls = TableControls(table: table, view: view, screen: screen)
        let host = UIHostingController(
            rootView: controls.environment(\.dynamicTypeSize, beside ? .xxxLarge : .accessibility3))
        let width = beside ? TableScreen.column(beside: screen.width) : screen.width
        let height = host.sizeThatFits(in: CGSize(width: width, height: 2000)).height
        #expect(height <= screen.height * 0.6)
        let room = TableScreen.room(in: screen, top: 44, controls: height)
        let layout = TableLayout(scene: view.scene, players: 2, room: room, line: 30)
        #expect(layout.panels[0].height > 100)
    }

    @Test func playerOneIsBelowTheBoardAndOthersAbove() {
        let pieces = [Self.board, Self.hand(1), Self.hand(2)]
        let layout = TableLayout(panels: pieces, players: 2, room: Self.rooms[1], line: 24)
        #expect(layout.panels[2].maxY <= layout.panels[0].minY)
        #expect(layout.panels[1].minY >= layout.panels[0].maxY)
    }

    @Test(arguments: rooms) func theScreenAndThePanelsAgree(room: TableLayout.Room) throws {
        let pieces = [Self.board, Self.hand(1), Self.hand(2), Self.dice]
        var layout = TableLayout(panels: pieces, players: 2, room: room, line: 24)
        for zoom in [TableLayout.Zoom(), .init(scale: 3, offset: .init(width: 40, height: -15))] {
            layout.zoom = layout.clamped(zoom, to: 8)
            for (panel, piece) in pieces.enumerated() {
                for x in [0.1, 0.5, 0.9] {
                    for y in [0.2, 0.5, 0.8] {
                        let position = CGPoint(x: x * piece.width, y: y * piece.height)
                        let point = layout.point(of: position, on: panel)
                        guard panel != 0 || layout.boardArea.contains(point) else { continue }
                        let found = try #require(layout.locate(point))
                        #expect(found.panel == panel)
                        #expect(abs(found.position.x - position.x) < 0.001)
                        #expect(abs(found.position.y - position.y) < 0.001)
                    }
                }
            }
        }
    }

    @Test func zoomStaysWithinBounds() {
        var layout = TableLayout(panels: [Self.board], players: 2, room: Self.rooms[0], line: 24)
        #expect(layout.clamped(.init(scale: 0.2, offset: .init(width: 50, height: 50)), to: 8) == .init())
        layout.zoom = layout.clamped(.init(scale: 99, offset: .init(width: 1e6, height: -1e6)), to: 8)
        #expect(layout.zoom.scale == 8)
        let frame = layout.frame(of: 0)
        #expect(frame.minX <= layout.boardArea.minX + 0.5 && frame.maxX >= layout.boardArea.maxX - 0.5)
        #expect(frame.minY <= layout.boardArea.minY + 0.5 && frame.maxY >= layout.boardArea.maxY - 0.5)
        // Zooming about a point keeps it where it is.
        layout.zoom = .init()
        let point = CGPoint(x: layout.boardArea.midX + 30, y: layout.boardArea.midY - 40)
        let under = layout.locate(point)!.position
        layout.zoom = layout.zoomed(by: 2, around: point, to: 8)
        let after = layout.locate(point)!.position
        #expect(abs(after.x - under.x) < 0.01 && abs(after.y - under.y) < 0.01)
    }

    /// A finger has as much room on a board that is shown smaller than on a small phone.
    @Test func smallerBoardsCanBeEnlargedFurther() {
        let phone = min(375 / Self.board.width, 500 / Self.board.height)
        for width in [750.0, 375, 150] {
            let room = TableLayout.Room.stacked(CGRect(x: 0, y: 0, width: width, height: 2000))
            var layout = TableLayout(panels: [Self.board], players: 2, room: room, line: 24)
            let (scale, most) = (layout.scale(of: 0), layout.mostZoom(5))
            #expect(most >= 5 && most * scale >= 5 * phone - 0.001)
            #expect(scale < phone || most == 5)
            layout.zoom = layout.clamped(.init(scale: 3), to: most)
            #expect(abs(layout.mostZoom(5) - most) < 0.001)
        }
    }

    /// Two fingers that spread and wander take the board with them.
    @Test func aZoomedBoardFollowsTheFingers() {
        var layout = TableLayout(panels: [Self.board], players: 2, room: Self.rooms[0], line: 24)
        var middle = CGPoint(x: layout.boardArea.midX + 20, y: layout.boardArea.midY + 10)
        layout.zoom = layout.zoomed(by: 3, around: middle, to: 8)
        let under = layout.locate(middle)!.position
        for _ in 0..<5 {
            layout.zoom = layout.moved(by: CGSize(width: 4, height: -3), to: 8)
            middle.x += 4
            middle.y -= 3
            layout.zoom = layout.zoomed(by: 1.05, around: middle, to: 8)
        }
        let after = layout.locate(middle)!.position
        #expect(abs(after.x - under.x) < 0.01 && abs(after.y - under.y) < 0.01)
        // The whole board stays where it is.
        layout.zoom = .init()
        #expect(layout.moved(by: CGSize(width: 40, height: 40), to: 8) == .init())
    }

    /// Hands with many small places get more room than others, also at the cost of the board.
    @Test func smallPlacesBesideTheBoardGrow() {
        func layout(rows: Double, board: TableLayout.Piece) -> TableLayout {
            let hands = [1, 2].map {
                TableLayout.Piece(width: 90, height: 18 * rows, kind: .hand, owner: $0, place: 18)
            }
            let room = CGRect(x: 6, y: 50, width: 363, height: 480)
            return TableLayout(panels: [board] + hands, players: 2, room: .stacked(room), line: 24)
        }
        let many = layout(rows: 5, board: Self.board)
        #expect(many.scale(of: 1) * 18 > 18 && many.frame(of: 0).width > 200)
        // A board that is wide leaves room for places that a finger fits, if they fit the screen.
        var wide = Self.board
        wide.height = 20
        let one = layout(rows: 1, board: wide)
        #expect(one.scale(of: 1) * 18 >= 44 && one.frame(of: 0).width == 363)
        for table in [many, one, layout(rows: 3, board: wide)] {
            #expect(table.panels.allSatisfy { $0.minY >= 49 && $0.maxY <= 531 })
            #expect(table.panels[1].minY >= table.panels[0].maxY)
        }
    }

    @Test func stacksThatStickOutOfTheBoardGetRoom() {
        var tall = Self.board
        tall.over = tall.height / 2
        for room in Self.rooms {
            let layout = TableLayout(panels: [tall], players: 2, room: room, line: 24)
            let frame = layout.frame(of: 0)
            let above = frame.minY - tall.over * layout.scale(of: 0)
            #expect(above >= layout.boardArea.minY - 0.5)
            #expect(layout.names.allSatisfy { $0.frame.maxY <= above + 0.5 || $0.frame.minX >= frame.maxX || $0.frame.minY >= frame.maxY })
        }
    }
}

@MainActor struct GridTests {
    /// The size of a grid of buttons on a phone, and that of the highest button on its own.
    private func size(_ labels: [String]) -> (grid: CGSize, button: CGSize) {
        func button(_ label: String) -> some View {
            Button {} label: {
                Text(label).fixedSize(horizontal: false, vertical: true).frame(maxWidth: .infinity)
            }
            .buttonStyle(.choice)
        }
        let room = CGSize(width: 351, height: CGFloat.infinity)
        let grid = UIHostingController(
            rootView: EvenGrid { ForEach(labels, id: \.self) { button($0) } })
        let sizes = labels.map { UIHostingController(rootView: button($0)).sizeThatFits(in: room) }
        return (grid.sizeThatFits(in: room), sizes.max { $0.height < $1.height } ?? .zero)
    }

    @Test func shortNamesShareRows() {
        let (grid, button) = size((1...9).map { "Bet \($0)" })
        #expect(abs(grid.width - 351) < 0.5 && abs(button.height - 44) < 0.5)
        #expect(abs(grid.height - (3 * 44 + 2 * 6)) < 0.5)
    }

    @Test func longNamesHaveARowEachAndAreNeverCut() {
        let names = (1...5).map {
            "Move the stack from the hand of Player 1, place 12, to the far corner, option \($0)"
        }
        let (grid, button) = size(names)
        #expect(button.height > 44)
        #expect(abs(grid.height - (5 * button.height + 4 * 6)) < 0.5)
    }

    @Test(arguments: [
        (0, 100.0, 351.0, 1), (18, 100, 351, 3), (2, 10, 351, 2), (9, 400, 351, 1), (9, 0, 351, 9),
        (9, 100, .infinity, 9),
    ])
    func columnsFitTheRoom(count: Int, widest: Double, width: Double, columns: Int) {
        #expect(EvenGrid.columns(count, widest: widest, width: width) == columns)
    }
}
