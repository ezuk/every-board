#if ALL_GAMES
import SwiftUI

/// The screen that the table is laid out and painted for.
struct TestScreen: Equatable, Sendable {
    /// Without the edges that the system keeps to itself.
    var size: CGSize
    var textSize: DynamicTypeSize = .large
    var dark = false
}

/// A position as the table screen lays it out.
struct TestLayout {
    var layout: TableLayout
    /// The parts of the screen in which nothing lies over the board view.
    var rooms: [CGRect]
}

extension TestLayout {
    /// What a finger touches at the point of the screen where a position of a panel is. Nothing if
    /// no finger gets there.
    func touch(_ position: CGPoint, on panel: Int) -> TableLayout.Touch? {
        let point = layout.point(of: position, on: panel)
        return rooms.contains { $0.contains(point) } ? layout.touch(at: point) : nil
    }

    /// The same position after a player has zoomed in on a place of the board as far as it goes, which
    /// the engine says as `zoom`.
    func zoomed(on position: CGPoint, of panel: Int, zoom: Double) -> TestLayout {
        guard panel == 0 else { return self }
        var close = self
        let most = layout.mostZoom(zoom)
        close.layout.zoom = layout.zoomed(
            by: most, around: layout.point(of: position, on: panel), to: most)
        return close
    }

    /// What is wrong with a scene that the painter would pass over.
    func fault(in scene: TableScene) -> String? {
        if scene.panels.isEmpty { return "there is nothing to paint" }
        for (number, panel) in scene.panels.enumerated() {
            if !(panel.width > 0 && panel.height > 0) { return "panel \(number) has no size" }
            if panel.backdrop == nil { return "panel \(number) has no backdrop" }
            let frame = layout.frame(of: number)
            if !(frame.width > 0 && frame.height > 0) { return "panel \(number) gets no room" }
            // A point more or less is not seen.
            if !rooms.contains(where: { $0.insetBy(dx: -1, dy: -1).contains(frame) }) {
                return "panel \(number) is not all on the screen"
            }
            if panel.pieces.contains(where: { !($0.size > 0) }) {
                return "a piece of panel \(number) has no size"
            }
            if panel.spots.contains(where: { $0.label.isEmpty }) {
                return "a spot of panel \(number) has no label"
            }
        }
        return nil
    }
}

extension TableLayout.Touch {
    /// Whether it is where it was meant to be.
    fileprivate func isAt(_ position: CGPoint, on panel: Int) -> Bool {
        self.panel == panel
            && hypot(self.position.x - position.x, self.position.y - position.y) <= 0.5
    }
}

/// Lays positions out as the table screen does on a screen of some size.
@MainActor final class TableMeasure {
    private let screen: TestScreen
    private let host = UIHostingController(rootView: AnyView(EmptyView()))
    private var heights: [String: CGFloat] = [:]
    /// The most that the choices have needed. The table screen keeps it free.
    private var choiceRoom: CGFloat = 0

    init(_ screen: TestScreen) {
        self.screen = screen
    }

    /// Lets go of what was measured for one game.
    func forget() {
        (heights, choiceRoom) = ([:], 0)
    }

    func layout(_ scene: TableScene, of table: TableModel, view: GameView) -> TestLayout {
        let top = height(of: TableTopBar(name: table.name), named: "top")
        let room = TableScreen.room(
            in: screen.size, top: top, controls: controls(of: table, view: view))
        let rooms =
            switch room {
            case .stacked(let room): [room]
            case .beside(let board, let side): [board, side]
            }
        let line = UIFontMetrics(forTextStyle: .subheadline).scaledValue(
            for: TableScreen.nameHeight,
            compatibleWith: UITraitCollection(
                preferredContentSizeCategory: UIContentSizeCategory(screen.textSize)))
        let layout = TableLayout(
            scene: scene, players: view.players.count, room: room, line: min(line, TableScreen.highestLine))
        return TestLayout(layout: layout, rooms: rooms)
    }

    /// The height of what is under or beside the board.
    private func controls(of table: TableModel, view: GameView) -> CGFloat {
        let labels = view.choices.map(\.label)
        if !beside, !view.over, !labels.isEmpty {
            let choices = height(
                of: TableChoices(table: table, view: view, screen: screen.size),
                named: (["choices"] + labels).joined(separator: "\n"),
                margin: TableControls.margin)
            choiceRoom = max(choiceRoom, choices)
        }
        return height(
            of: TableControls(
                table: table, view: view, screen: screen.size, choiceRoom: choiceRoom),
            named: (["controls", "\(choiceRoom)", view.status, table.notice ?? ""]
                + [view.over ? "over" : ""] + view.notes + labels).joined(separator: "\n"))
    }

    /// The height of a part of the screen. It is measured once for each name.
    private func height(of part: some View, named name: String, margin: CGFloat = 0) -> CGFloat {
        if let kept = heights[name] { return kept }
        let width = beside ? TableScreen.column(beside: screen.size.width) : screen.size.width
        // Held sideways a phone has little height, so the largest text sizes stop earlier.
        let most: DynamicTypeSize =
            screen.size.height < 500 && beside ? .xxxLarge : .accessibility3
        host.rootView = AnyView(part.environment(\.dynamicTypeSize, min(screen.textSize, most)))
        let size = CGSize(width: width - 2 * margin, height: screen.size.height)
        let measured = host.sizeThatFits(in: size).height
        heights[name] = measured
        return measured
    }

    private var beside: Bool { screen.size.width > screen.size.height }
}

/// Passes everything on to a bitmap, and keeps where on the screen something was painted.
private struct WatchedBrush: Brush {
    let context: CGContext
    var marks: [CGRect] = []

    mutating func paint(
        _ path: Path, at transform: CGAffineTransform, fill: RGBA?, line: (RGBA, StrokeStyle)?
    ) {
        context.paint(path, at: transform, fill: fill, line: line)
        guard fill != nil || line != nil else { return }
        // A straight line has no width of its own.
        marks.append(path.boundingRect.applying(transform).insetBy(dx: -0.5, dy: -0.5))
    }
}

/// The bitmap that every position is painted into, away from the main thread. It has one pixel for
/// each point of the screen. More of them would only make the phone hot.
actor Easel {
    private let screen: TestScreen
    private var context: CGContext?

    init(_ screen: TestScreen) {
        self.screen = screen
    }

    /// Paints a position as the table lays it out, and says what could not be painted.
    func paint(
        _ scene: TableScene, of drawings: [String: [Shape]], layout: TableLayout
    ) -> String? {
        let (width, height) = (Int(screen.size.width), Int(screen.size.height))
        context = context ?? CGContext(
            data: nil, width: width, height: height, bitsPerComponent: 8, bytesPerRow: 0,
            space: CGColorSpace(name: CGColorSpace.sRGB)!,
            bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)
        guard let context else { return "there is no room for a picture of the screen" }
        let faults = PaintFaults()
        var painter = Painter(dark: screen.dark, night: scene.night)
        painter.faults = faults
        autoreleasepool {
            context.saveGState()
            defer { context.restoreGState() }
            context.clear(CGRect(x: 0, y: 0, width: width, height: height))
            context.translateBy(x: 0, y: CGFloat(height))
            context.scaleBy(x: 1, y: -1)
            var brush = WatchedBrush(context: context)
            for (index, panel) in scene.panels.enumerated() {
                let transform = layout.transform(of: index)
                brush.marks = []
                painter.paintBase(of: panel, on: &brush, at: transform)
                // A panel without any area of its own lies on a ground.
                let ground = panel.bare == true ? 1 : 0
                if brush.marks.count < ground + ((panel.backdrop ?? []) + panel.under).inked {
                    faults.note("something under the pieces of panel \(index) was not painted")
                }
                brush.marks = []
                painter.paintPieces(of: panel, from: drawings, on: &brush, at: transform)
                let pieces = panel.pieces.map { (drawings[$0.drawing] ?? []).inked }.reduce(0, +)
                if let piece = Self.unpainted(panel, brush.marks, transform) {
                    faults.note("the piece \"\(piece.drawing)\" was not painted where it is")
                } else if brush.marks.count < pieces + panel.over.inked {
                    faults.note("something on or over the pieces of panel \(index) was not painted")
                }
            }
        }
        return faults.first
    }

    /// The first piece of which nothing was painted in its place. The marks are in the order of the
    /// pieces.
    private static func unpainted(
        _ panel: Panel, _ marks: [CGRect], _ transform: CGAffineTransform
    ) -> Sprite? {
        var left = marks[...]
        return panel.pieces.first { piece in
            let corner = CGPoint(x: piece.at.x - piece.size / 2, y: piece.at.y - piece.size / 2)
            let place = CGRect(origin: corner, size: CGSize(width: piece.size, height: piece.size))
                .applying(transform)
            guard let mark = left.firstIndex(where: place.intersects) else { return true }
            left = left[(mark + 1)...]
            return false
        }
    }
}

extension [Shape] {
    /// How many of them leave something to see when they are painted.
    fileprivate var inked: Int {
        count { if case .outline(_, nil, nil) = $0 { false } else { true } }
    }
}

/// Gives an engine up when it takes too long for one command. One task watches a whole recording: a
/// task for each command would be kept in memory until its time is over, even if it is cancelled.
@MainActor private final class Watchdog {
    private var asked: SuspendingClock.Instant?
    private var task: Task<Void, Never>?

    /// The time that the phone sleeps does not count.
    init(patience: Duration, giveUp: @escaping @MainActor () async -> Void) {
        task = Task { [weak self] in
            while (try? await Task.sleep(for: patience / 10, clock: .suspending)) != nil {
                guard let self else { return }
                guard let asked, .now - asked > patience else { continue }
                self.asked = nil
                await giveUp()
            }
        }
    }

    func stop() {
        task?.cancel()
    }

    /// Waits for the engine. If it is given up, what it was asked fails.
    func wait<Answer>(for ask: () async throws -> Answer) async rethrows -> Answer {
        asked = .now
        defer { asked = nil }
        return try await ask()
    }
}

/// Plays one recording at the table that players use, by touching points of the screen, and judges
/// it as `docs/TESTING.md` says.
@MainActor struct RecordingPlayer {
    let client: EngineClient
    let measure: TableMeasure
    let easel: Easel
    /// How long the engine may take for one command before it counts as one that has failed.
    var patience: Duration = .seconds(300)

    /// Why a recording stops before its end.
    private struct Stop: Error {
        var reason: String
    }

    /// One recording at the table.
    @MainActor private final class Run {
        let table: TableModel
        let watchdog: Watchdog
        var outcome: Outcome
        /// The position that is shown, if there is one.
        var shown: TestLayout?
        /// How far the recording has got, in words.
        var stage = "open"

        init(_ table: TableModel, _ watchdog: Watchdog, _ key: RecordingKey) {
            (self.table, self.watchdog) = (table, watchdog)
            outcome = Outcome(key)
        }

        func note(_ problem: String) {
            outcome.note("\(stage): \(problem)")
        }
    }

    /// Plays a recording, and calls `before` with the number of each move. `losingDrawings` puts in
    /// the fault of that name. Throws only if the task is cancelled, and then there is no outcome.
    func play(
        _ test: TestCase, losingDrawings: Bool = false,
        before: (Int) async throws -> Void = { _ in }
    ) async throws -> Outcome {
        let table = TableModel(name: test.game, pack: test.game, client: client, store: nil)
        table.losesDrawings = losingDrawings
        let watchdog = Watchdog(patience: patience) { [client] in await client.abandon() }
        defer { watchdog.stop() }
        let run = Run(table, watchdog, test.key)
        measure.forget()
        var broken = false
        do {
            try await open(test, run)
            for (number, turn) in test.turns.enumerated() {
                try await before(number + 1)
                try Task.checkCancellation()
                run.stage = "move \(number + 1)"
                try await make(turn, number: number + 1, run)
            }
            try Task.checkCancellation()
            run.stage = "the end"
            if let problem = test.problem {
                run.outcome.note(problem)
                throw Stop(reason: problem)
            }
            let view = table.view
            if view?.over != test.end.over || view?.status != test.end.status {
                run.outcome.matches = false
                run.note("it says \"\(view?.status ?? "")\", expected \"\(test.end.status)\"")
            }
        } catch is CancellationError {
            await table.leave()
            throw CancellationError()
        } catch let stop as Stop {
            broken = table.lastProblem?.kind == .broken
            // A recording that stops early has been shown, matched and touched no further. An
            // engine that failed, or an answer that cannot be read, fails all three.
            (run.outcome.matches, run.outcome.touch) = (false, false)
            run.outcome.display = run.outcome.display && run.shown != nil && !broken
            run.note(stop.reason)
        }
        table.lastProblem = nil
        await watchdog.wait { await table.leave() }
        // What a cancelled command left behind is no outcome.
        try Task.checkCancellation()
        if let problem = table.lastProblem {
            (run.outcome.matches, run.outcome.touch) = (false, false)
            broken = broken || problem.kind == .broken
            run.outcome.display = run.outcome.display && !broken
            run.note("close: \(problem.message)")
        }
        if broken { await client.restart() }
        Lettering.forget()
        return run.outcome
    }

    private func open(_ test: TestCase, _ run: Run) async throws {
        do {
            try await run.watchdog.wait {
                try await run.table.open(
                    listed: test.chance, game: test.game, options: test.options)
            }
        } catch {
            let problem = error as? Problem
                ?? Problem(kind: .broken, message: error.localizedDescription)
            run.table.lastProblem = problem
            throw Stop(reason: problem.message)
        }
        run.stage = "the opening"
        try await show(run)
        try await compare(test.start, run)
    }

    private func make(_ turn: TestCase.Turn, number: Int, _ run: Run) async throws {
        for step in turn.steps { try await take(step, run) }
        guard run.table.view?.decisions == number else {
            throw Stop(reason: "the touches did not make one move")
        }
        try await compare(turn.digest, run)
    }

    /// Does one step of a turn.
    private func take(_ step: TestStep, _ run: Run) async throws {
        if run.table.view?.passTo != nil {
            // The button for passing the device on.
            run.table.look()
            try await answered("look", run)
        }
        guard let view = run.table.view else { throw Stop(reason: "there is no game") }
        switch step {
        case .touch(let panel, let x, let y):
            try touch(panel: panel, at: CGPoint(x: x, y: y), view, run)
            try await answered("touch", run)
        case .choose(let number):
            guard !view.over, let choice = view.choices.first(where: { $0.number == number })
            else { throw Stop(reason: "choice \(number) is not offered") }
            run.table.play(choice)
            try await answered("play", run)
        }
    }

    /// Touches the point of the screen where a position of a panel is. The board is shown whole, so
    /// nothing has to be moved first.
    private func touch(panel: Int, at position: CGPoint, _ view: GameView, _ run: Run) throws {
        guard view.passTo == nil, run.table.takesTouches, let shown = run.shown else {
            throw Stop(reason: "the board takes no touch now")
        }
        guard shown.layout.panels.indices.contains(panel) else {
            throw Stop(reason: "there is no panel \(panel)")
        }
        guard let touch = shown.touch(position, on: panel) else {
            throw Stop(reason: "the point to touch cannot be brought onto the screen")
        }
        // A player may as well have zoomed in on the place before.
        let close = shown.zoomed(on: position, of: panel, zoom: run.table.scene?.zoom ?? 1)
        for found in [touch, close.touch(position, on: panel)]
        where found?.isAt(position, on: panel) != true {
            run.outcome.touch = false
            run.note("a touch on the screen lands somewhere else")
        }
        run.table.touch(touch)
    }

    /// Waits for the answer to what was just done, and shows it.
    private func answered(_ command: String, _ run: Run) async throws {
        await run.watchdog.wait { await run.table.settle() }
        try Task.checkCancellation()
        if let problem = run.table.lastProblem {
            throw Stop(reason: "\(command): \(problem.message)")
        }
        try await show(run)
    }

    /// Lays the position out and paints it, and notes what cannot be painted.
    private func show(_ run: Run) async throws {
        guard let view = run.table.view, let scene = run.table.scene else {
            throw Stop(reason: "there is nothing to show")
        }
        let shown = measure.layout(scene, of: run.table, view: view)
        run.shown = shown
        var fault = shown.fault(in: scene)
        if fault == nil {
            fault = await easel.paint(scene, of: run.table.drawings, layout: shown.layout)
        }
        if let fault {
            run.outcome.display = false
            run.note(fault)
        }
    }

    private func compare(_ wanted: String, _ run: Run) async throws {
        let digest: String
        do {
            digest = try await run.watchdog.wait { try await run.table.digest() }
        } catch {
            run.table.lastProblem = error as? Problem
                ?? Problem(kind: .broken, message: error.localizedDescription)
            throw Stop(reason: "digest: \(error.localizedDescription)")
        }
        if digest.prefix(8) != wanted.prefix(8) {
            run.outcome.touch = false
            run.note("another move was made")
        }
        if digest != wanted {
            run.outcome.matches = false
            run.note("the position has another digest")
        }
    }
}
#endif
