import SwiftUI
import UniformTypeIdentifiers

/// Where a game is played.
struct TableScreen: View {
    nonisolated static let space = "table"

    @Environment(AppModel.self) private var model
    @Environment(\.dynamicTypeSize) private var textSize
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @AppStorage(Setting.haptics) private var haptics = true
    @ScaledMetric(relativeTo: .subheadline) private var nameLine = TableScreen.nameHeight
    @Bindable var table: TableModel
    #if ALL_GAMES
    /// Told how the table is laid out, to compare it with what the test works out.
    var onLayout: (TableLayout) -> Void = { _ in }
    #endif

    private enum Sheet: Identifiable {
        case moves, rules, players, report
        var id: Self { self }
    }

    @State private var sheet: Sheet?
    @State private var recalled: Recalled?
    @State private var zoom = TableLayout.Zoom()
    // The board has a room for each arrangement: after a rotation the one that goes away still
    // reports its frame, which must not replace that of the new one.
    @State private var boardRoom = CGRect.zero
    @State private var wideRoom = CGRect.zero
    @State private var sideRoom = CGRect.zero
    /// The most that the choices under the board have needed. It is kept free, so that the board
    /// stays where it is when they come and go.
    @State private var choiceRoom: CGFloat = 0
    @State private var exporting = false
    @State private var deleting = false
    @State private var restarting = false

    /// A position of the past, shown instead of the game.
    struct Recalled {
        var scene: TableScene
        var drawings: [String: [Shape]]
        var bodies: [String: Int]
        var after: Int
    }

    var body: some View {
        GeometryReader { geometry in
            let beside = geometry.size.width > geometry.size.height
            content(beside: beside, size: geometry.size)
                // Held sideways a phone has little height, so the largest text sizes stop earlier.
                .dynamicTypeSize(
                    ...(geometry.size.height < 500 && beside ? .xxxLarge : .accessibility3))
        }
        .background {
            Surroundings(world: table.scene?.world, place: .table).ignoresSafeArea()
        }
        .sheet(item: $sheet, onDismiss: { table.covered = recalled != nil }) { which in
            switch which {
            case .moves: MovesSheet(table: table) { recalled = $0 }
            case .rules: RulesSheet(table: table)
            case .players: PlayersSheet(table: table)
            case .report: ReportSheet { await table.report($0) }
            }
        }
        .fileExporter(
            isPresented: $exporting,
            document: exporting ? table.exported().map(SaveDocument.init) : nil,
            contentType: .ludSave, defaultFilename: fileName
        ) { result in
            if case .failure(let error) = result { table.notice = error.localizedDescription }
        }
        .confirmationDialog(
            "Delete this game?", isPresented: $deleting, titleVisibility: .visible
        ) {
            Button("Delete game", role: .destructive) { Task { await model.deleteTable() } }
        }
        .confirmationDialog(
            "Start this game again?", isPresented: $restarting, titleVisibility: .visible
        ) {
            Button("Restart", role: .destructive) { table.restart() }
        } message: {
            Text("The moves so far will be lost.")
        }
        // The computer waits while a position of the past is looked at.
        .onChange(of: recalled == nil) { _, back in table.covered = !back }
        .sensoryFeedback(trigger: table.view?.revision) { old, _ in
            haptics && old != nil ? .impact(weight: .light, intensity: 0.7) : nil
        }
        .onChange(of: heard) { before, now in
            guard UIAccessibility.isVoiceOverRunning, let now else { return }
            let moved = now.decisions > before?.decisions ?? now.decisions
            Task {
                guard let text = await table.spoken(moved: moved) else { return }
                AccessibilityNotification.Announcement(text).post()
            }
        }
        .onChange(of: textSize) { choiceRoom = 0 }
        .onChange(of: table.view?.scene.complete) { _, complete in
            if complete == true { zoom = TableLayout.Zoom() }
        }
        // Screen readers stay on the table and do not go through the library behind it.
        .accessibilityElement(children: .contain)
        .accessibilityAddTraits(.isModal)
    }

    /// What a screen reader speaks about of its own accord when it changes.
    private struct Heard: Equatable {
        var decisions: Int
        var said: [String]
    }

    private var heard: Heard? {
        table.view.map { Heard(decisions: $0.decisions, said: $0.notes + [$0.status]) }
    }

    private var fileName: String {
        table.name.replacingOccurrences(of: "/", with: "-")
    }

    @ViewBuilder private func content(beside: Bool, size: CGSize) -> some View {
        if let failure = table.failure {
            message {
                Text(table.name).type(.large)
                FailureText(problem: failure, origin: nil)
                Text("The saved game is still here. You can delete it if it no longer opens.")
                    .foregroundStyle(Palette.quiet.color)
                Button("Library") { Task { await model.leaveTable() } }.buttonStyle(.main)
                Button("Report a problem") { open(.report) }.buttonStyle(.floating)
                Button("Delete saved game") { deleting = true }.buttonStyle(.floating)
            }
        } else if let view = table.view, let scene = table.scene {
            if let player = view.passTo, recalled == nil {
                pass(to: player, view)
            } else {
                play(view, scene, beside: beside, size: size)
            }
        } else {
            message {
                ProgressView("Setting up \(table.name)")
                Button("Cancel") { Task { await model.leaveTable() } }.buttonStyle(.floating)
            }
        }
    }

    private func message(@ViewBuilder _ content: () -> some View) -> some View {
        VStack(spacing: 16, content: content)
            .multilineTextAlignment(.center)
            .padding(24)
            .frame(maxWidth: .infinity, maxHeight: .infinity)
    }

    private func pass(to player: Int, _ view: GameView) -> some View {
        let name = view.players.first { $0.number == player }?.name ?? "Player \(player)"
        return VStack(spacing: 0) {
            topBar
            Spacer()
            VStack(spacing: 24) {
                Text("\(name)'s turn")
                    .type(.large)
                    .accessibilityAddTraits(.isHeader)
                Button("I am \(name)") { table.look() }.buttonStyle(.main)
            }
            .padding(24)
            Spacer()
        }
    }

    private var topBar: some View {
        TableTopBar(
            name: table.name, leave: { Task { await model.leaveTable() } },
            rules: table.view == nil ? nil : { open(.rules) })
    }

    /// The parts of a screen of some size that the panels are laid out in, given how high the bar
    /// above the board and the controls under it are. It says what the stacks in `play` do.
    nonisolated static func room(in size: CGSize, top: CGFloat, controls: CGFloat) -> TableLayout.Room {
        let left = size.height - top - controls - 12
        guard size.width > size.height else {
            return .stacked(CGRect(x: 6, y: top + 6, width: size.width - 12, height: left))
        }
        let column = column(beside: size.width)
        return .beside(
            board: CGRect(x: 6, y: 6, width: size.width - column - 18, height: size.height - 12),
            side: CGRect(x: size.width - column + 8, y: top + 6, width: column - 16, height: left))
    }

    /// How wide the column beside the board is.
    nonisolated static func column(beside width: CGFloat) -> CGFloat {
        min(max(width * 0.34, 240), 380)
    }

    /// The lines about players stop growing where their text does.
    nonisolated static let highestLine: CGFloat = 40
    /// The height of a player's name in the usual text size.
    nonisolated static let nameHeight: CGFloat = 32

    private func layout(_ scene: TableScene, players: Int, beside: Bool) -> TableLayout {
        let room: TableLayout.Room = beside
            ? .beside(board: wideRoom, side: sideRoom) : .stacked(boardRoom)
        var layout = TableLayout(
            scene: scene, players: players, room: room, line: min(nameLine, Self.highestLine))
        layout.zoom = layout.clamped(zoom, to: layout.mostZoom(scene.zoom))
        return layout
    }

    /// A part of the screen that the table is laid out in.
    private func room(_ frame: Binding<CGRect>) -> some View {
        Color.clear
            .onGeometryChange(for: CGRect.self) { $0.frame(in: .named(Self.space)) } action: {
                frame.wrappedValue = $0
            }
    }

    private func play(_ view: GameView, _ scene: TableScene, beside: Bool, size: CGSize) -> some View {
        let shown = recalled?.scene ?? scene
        let layout = layout(shown, players: view.players.count, beside: beside)
        return ZStack(alignment: .topLeading) {
            BoardView(
                scene: shown, drawings: recalled?.drawings ?? table.drawings,
                bodies: recalled?.bodies ?? table.bodies,
                players: view.players, mover: recalled == nil ? view.mover : nil, you: view.you,
                layout: layout, moves: recalled == nil ? table.moves : 0,
                onTouch: recalled == nil && table.takesTouches ? { table.touch($0) } : nil,
                onPick: { table.pick(panel: $0, spot: $1) },
                onZoom: { change in
                    var current = layout
                    current.zoom = layout.clamped(zoom, to: layout.mostZoom(shown.zoom))
                    zoom = change(current)
                })
            if beside {
                let column = Self.column(beside: size.width)
                HStack(spacing: 12) {
                    room($wideRoom).padding([.vertical, .leading], 6)
                    VStack(spacing: 6) {
                        topBar
                        room($sideRoom).padding(.horizontal, 8)
                        controls(view, size: size)
                    }
                    .frame(width: column)
                }
            } else {
                VStack(spacing: 6) {
                    topBar
                    room($boardRoom).padding(.horizontal, 6)
                    controls(view, size: size)
                }
            }
        }
        .coordinateSpace(.named(Self.space))
        #if ALL_GAMES
        .onChange(of: layout, initial: true) { onLayout($1) }
        #endif
    }

    // MARK: Under the board

    private func controls(_ view: GameView, size: CGSize) -> some View {
        let beside = size.width > size.height
        return TableControls(
            table: table, view: view, screen: size, choiceRoom: beside ? 0 : choiceRoom,
            recalled: recalled?.after,
            onChoices: { if !beside { choiceRoom = max(choiceRoom, $0) } }
        ) { action in
            switch action {
            case .back: recalled = nil
            case .library: Task { await model.leaveTable() }
            case .moves: open(.moves)
            case .rules: open(.rules)
            case .players: open(.players)
            case .restart:
                if view.over || view.decisions == 0 { table.restart() } else { restarting = true }
            case .save: export()
            case .report: open(.report)
            case .delete: deleting = true
            }
        }
        // The board gives way, so that no words are cut.
        .fixedSize(horizontal: false, vertical: true)
    }

    private func export() {
        if table.save == nil {
            table.notice = "There is nothing to save yet"
        } else {
            exporting = true
        }
    }

    private func open(_ which: Sheet) {
        table.covered = true
        sheet = which
    }
}

/// The way back and the name of the game.
/// The way back, the name of the game and its rules.
struct TableTopBar: View {
    @Environment(\.dynamicTypeSize) private var textSize
    let name: String
    var leave: () -> Void = {}
    /// Nothing while there are no rules to show, and then room is kept for the button.
    var rules: (() -> Void)?

    var body: some View {
        HStack(spacing: 8) {
            Button("Library", systemImage: "chevron.left", action: leave)
                .buttonStyle(.round)
            Text(name)
                .type(.heading)
                .lineLimit(textSize.isAccessibilitySize ? 2 : 1)
                .minimumScaleFactor(0.7)
                // The board needs the room more than a title in the largest sizes does.
                .dynamicTypeSize(...DynamicTypeSize.accessibility1)
                .accessibilityAddTraits(.isHeader)
                .frame(maxWidth: .infinity)
            Button("Rules", systemImage: "book") { rules?() }
                .buttonStyle(.round)
                .opacity(rules == nil ? 0 : 1)
                .accessibilityHidden(rules == nil)
                .disabled(rules == nil)
        }
        .padding(.horizontal, TableControls.margin)
    }
}

/// What is under the board: what the game says, the choices it offers and the bar.
struct TableControls: View {
    enum Action {
        case back, library, moves, rules, players, restart, save, report, delete
    }

    /// The room to the left and to the right.
    static let margin: CGFloat = 12

    let table: TableModel
    let view: GameView
    /// The size of the whole screen.
    let screen: CGSize
    /// The height that is kept free for choices, even while there are none.
    var choiceRoom: CGFloat = 0
    /// The number of moves of the past position that is shown, if one is.
    var recalled: Int?
    /// Told how high the choices are.
    var onChoices: (CGFloat) -> Void = { _ in }
    var act: (Action) -> Void = { _ in }

    var body: some View {
        VStack(spacing: 8) {
            if let notice = table.notice {
                Button { table.notice = nil } label: {
                    Label(notice, systemImage: "xmark").labelStyle(TrailingIcon()).type(.small)
                }
                .buttonStyle(.floating)
            }
            if let recalled {
                Text("After move \(recalled)")
                    .monospacedDigit()
                Button("Back to the game") { act(.back) }.buttonStyle(.main)
            } else {
                if !view.notes.isEmpty {
                    Text(view.notes.joined(separator: " · "))
                        .type(.small)
                        .multilineTextAlignment(.center)
                }
                StatusLine(table: table, status: view.status)
                if view.over {
                    ViewThatFits {
                        HStack(spacing: 10) { endButtons }
                        VStack(spacing: 8) { endButtons }
                    }
                } else if !view.choices.isEmpty || choiceRoom > 0 {
                    VStack(spacing: 0) { TableChoices(table: table, view: view, screen: screen) }
                        .onGeometryChange(for: CGFloat.self) { $0.size.height } action: {
                            onChoices($0)
                        }
                        .frame(minHeight: choiceRoom > 0 ? choiceRoom : nil, alignment: .top)
                }
                bar
            }
        }
        .padding(.horizontal, Self.margin)
        .padding(.bottom, 4)
    }

    @ViewBuilder private var endButtons: some View {
        Button("Play again") { table.restart() }.buttonStyle(.main)
        Button("Library") { act(.library) }.buttonStyle(.floating)
    }

    private var bar: some View {
        HStack(spacing: 0) {
            Button("Undo", systemImage: "arrow.uturn.backward") { table.undo() }
                .disabled(!view.canUndo)
            Button("Redo", systemImage: "arrow.uturn.forward") { table.redo() }
                .disabled(!view.canRedo)
            Menu {
                Button("Moves so far", systemImage: "list.number") { act(.moves) }
                Button("Players", systemImage: "person.2") { act(.players) }
                Button("Restart", systemImage: "arrow.counterclockwise") { act(.restart) }
                Button("Save as a file", systemImage: "square.and.arrow.up") { act(.save) }
                Button("Report a problem", systemImage: "exclamationmark.bubble") { act(.report) }
                Button("Delete", systemImage: "trash", role: .destructive) { act(.delete) }
            } label: {
                Label("More", systemImage: "ellipsis")
            }
            .menuOrder(.fixed)
        }
        .buttonStyle(.bar)
        .padding(4)
        .background(Palette.floating.color, in: .capsule)
        // Held sideways the column is narrow, and the bar fills it.
        .frame(maxWidth: 460)
    }
}

/// The choices that the game offers. More of them scroll, so that the board and the hands keep
/// their room.
struct TableChoices: View {
    @Environment(\.dynamicTypeSize) private var textSize
    let table: TableModel
    let view: GameView
    /// The size of the whole screen.
    let screen: CGSize

    var body: some View {
        let buttons = ForEach(view.choices) { choice in
            Button { table.play(choice) } label: {
                // Long labels often differ only at their end, so they wrap and are never cut.
                Text(choice.label)
                    .fixedSize(horizontal: false, vertical: true)
                    .frame(maxWidth: view.choices.count > 4 ? .infinity : nil)
            }
            .buttonStyle(.choice)
            .accessibilityIdentifier("choice \(choice.number)")
        }
        if view.choices.count > 4 {
            Limited(to: limit) { EvenGrid { buttons } }
                .id(view.revision)
        } else if !view.choices.isEmpty {
            ViewThatFits(in: .horizontal) {
                HStack(spacing: 8) { buttons }
                Limited(to: max(limit, min(200, screen.height * 0.3))) {
                    VStack(spacing: 6) { buttons }
                }
            }
        }
    }

    /// How high a list of choices may be. Half a row shows that there is more.
    private var limit: CGFloat {
        let beside = screen.width > screen.height
        let rows = max(2, Int(screen.height / (beside ? 160 : 250)))
        return max(CGFloat(rows) * 50 + (beside ? 12 : 22), textSize.isAccessibilitySize ? 150 : 0)
    }
}

/// Whose turn it is or how the game ended, and whether something is going on. A view of its own, so
/// that the board is not painted again when the computer starts or stops thinking.
private struct StatusLine: View {
    let table: TableModel
    let status: String

    var body: some View {
        HStack(spacing: 8) {
            Text(status)
                .type(.heading)
                .multilineTextAlignment(.center)
                .fixedSize(horizontal: false, vertical: true)
                .accessibilityIdentifier("status")
            if table.thinking {
                ProgressView()
                    .accessibilityLabel("The computer is thinking")
            } else if table.slow {
                ProgressView()
                    .accessibilityLabel("Working")
                Button("Stop") { table.cancel() }.buttonStyle(.floating)
            }
        }
        .frame(maxWidth: .infinity, minHeight: 28)
    }
}

/// A save as a file that can be written anywhere.
struct SaveDocument: FileDocument {
    static let readableContentTypes: [UTType] = [.ludSave]
    var data: Data

    init(data: Data) {
        self.data = data
    }

    init(configuration: ReadConfiguration) throws {
        data = configuration.file.regularFileContents ?? Data()
    }

    func fileWrapper(configuration: WriteConfiguration) throws -> FileWrapper {
        FileWrapper(regularFileWithContents: data)
    }
}
