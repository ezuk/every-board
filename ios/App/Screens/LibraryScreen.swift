import SwiftUI
import UniformTypeIdentifiers

struct LibraryScreen: View {
    @Environment(AppModel.self) private var model
    @Environment(\.horizontalSizeClass) private var width
    @Environment(\.dynamicTypeSize) private var textSize
    @State private var search = ""
    @State private var scrolled = ScrollPosition()
    @State private var kind: String?
    @State private var players: Int?
    @State private var index = SearchIndex([])
    @State private var picking = false
    @State private var pasting = false
    @State private var doomed: SavedGame?
    /// The place in the library of the game offered as something new, taken at random.
    @State private var surprise = Int.random(in: 0..<1_000_000)
    /// The width of what is listed.
    @State private var room: CGFloat = 0
    @FocusState private var searching: Bool
    /// Whether a game's page stands beside the library. Otherwise it is a sheet over it.
    @State private var beside = false

    var body: some View {
        @Bindable var model = model
        // The sheet reports that it has gone when the page only moves beside the library.
        let sheet = Binding(
            get: { beside ? nil : model.page },
            set: { if !beside { model.page = $0 } })
        GeometryReader { geometry in
            HStack(spacing: 0) {
                library
                if beside, let page = model.page {
                    Divider()
                    PageScreen(page: page)
                        .id(page.id)
                        .frame(width: min(420, geometry.size.width * 0.42))
                }
            }
            .sheet(item: sheet) { page in
                PageScreen(page: page)
                    .environment(model)
            }
            .onChange(of: width == .regular && geometry.size.width >= 760, initial: true) {
                place(beside: $1)
            }
        }
        .background(Surroundings())
        .fileImporter(
            isPresented: $picking, allowedContentTypes: [.ludGame, .ludDefinition, .ludSave, .json],
            allowsMultipleSelection: true
        ) { result in
            switch result {
            case .success(let urls): Task { await model.open(urls) }
            case .failure(let error): model.alert = error.localizedDescription
            }
        }
        .sheet(isPresented: $pasting) {
            PasteSheet { text in Task { await model.open(pasted: text) } }
        }
        .sheet(isPresented: $model.settings) {
            SettingsScreen().environment(model)
        }
        .confirmationDialog(
            "Delete this saved game?", isPresented: Binding(present: $doomed),
            titleVisibility: .visible, presenting: doomed
        ) { game in
            Button("Delete \(game.name)", role: .destructive) { Task { await model.delete(game) } }
        }
        .onChange(of: model.games) { _, games in index = SearchIndex(games) }
        .onAppear { if index.games != model.games { index = SearchIndex(model.games) } }
        // The keyboard does not follow to a game's page or to the table.
        .onChange(of: model.page?.id) { searching = false }
        .onChange(of: model.table?.id) { searching = false }
    }

    /// Moves the page. A sheet comes and goes at once and does not slide while the device turns.
    private func place(beside: Bool) {
        var turn = Transaction()
        turn.disablesAnimations = true
        withTransaction(turn) { self.beside = beside }
    }

    private var library: some View {
        NavigationStack {
            ScrollView {
                content
                    .padding(.horizontal, 16)
                    .padding(.bottom, 32)
            }
            .scrollDismissesKeyboard(.immediately)
            .scrollPosition($scrolled)
            // What a search finds is read from its start.
            .onChange(of: search) { scrolled.scrollTo(edge: .top) }
            .modifier(FirmTopEdge())
            .background(Surroundings())
            .navigationTitle(appName)
            // The name stands at the start of the bar, in the typeface of the look.
            .toolbarTitleDisplayMode(.inline)
            .toolbar(removing: .title)
            .searchable(
                text: $search, placement: .navigationBarDrawer(displayMode: .always),
                prompt: "Search games"
            )
            .searchFocused($searching)
            .autocorrectionDisabled()
            .toolbar {
                name
                ToolbarItem(placement: .topBarTrailing) {
                    Button("Paste a game", systemImage: "doc.on.clipboard") { pasting = true }
                }
                ToolbarItem(placement: .topBarTrailing) {
                    Button("Open a file", systemImage: "folder") { picking = true }
                }
                ToolbarItem(placement: .topBarTrailing) {
                    Button("Settings", systemImage: "gearshape") { model.settings = true }
                }
            }
        }
    }

    @ToolbarContentBuilder private var name: some ToolbarContent {
        let name = ToolbarItem(placement: .topBarLeading) {
            Text(appName)
                .type(.large)
                .fixedSize()
                .dynamicTypeSize(...DynamicTypeSize.xLarge)
                .accessibilityAddTraits(.isHeader)
        }
        // It is words and not a button, so it has no glass behind it.
        if #available(iOS 26.0, *) {
            name.sharedBackgroundVisibility(.hidden)
        } else {
            name
        }
    }

    private var columns: [GridItem] {
        // In the largest sizes a card takes the whole width, so that words are not cut in two.
        let large = textSize.isAccessibilitySize
        return [
            GridItem(
                .adaptive(minimum: large ? 260 : 150, maximum: large ? .infinity : 260),
                spacing: 14, alignment: .top)
        ]
    }

    private var found: [Listing] {
        index.find(search, kind: kind, players: players)
    }

    /// Whether only the games that fit are shown.
    private var narrowed: Bool { !search.isEmpty || kind != nil || players != nil }

    @ViewBuilder private var content: some View {
        if let failure = model.loadFailure {
            Text(failure)
                .type(.body)
                .foregroundStyle(Palette.danger.color)
                .padding(.vertical)
        } else if model.loading {
            ProgressView("Getting the games ready")
                .frame(maxWidth: .infinity)
                .padding(.top, 80)
        } else {
            LazyVStack(alignment: .leading, spacing: 18) {
                if !narrowed {
                    damaged
                    heroes
                    others
                }
                kinds
                if !narrowed && !model.known.isEmpty {
                    heading("Well known")
                    cards(model.known, as: "known ")
                }
                all
            }
            .padding(.top, 4)
            .onGeometryChange(for: CGFloat.self) { $0.size.width } action: { room = $0 }
        }
    }

    private func heading(_ text: String) -> some View {
        Text(text)
            .type(.heading)
            .accessibilityAddTraits(.isHeader)
            .padding(.top, 6)
    }

    @ViewBuilder private var damaged: some View {
        if !model.damaged.isEmpty {
            VStack(alignment: .leading, spacing: 8) {
                Text("A saved game is damaged and cannot be opened.")
                    .type(.body)
                Button("Delete it") { Task { await model.deleteDamaged() } }
                    .buttonStyle(.quiet)
            }
        }
    }

    /// Where to begin: the latest game in progress or a good first game, and one that nobody would
    /// look for.
    @ViewBuilder private var heroes: some View {
        let wide = room >= 700
        let cards = Group {
            if let latest = model.unfinished.first {
                resume(latest, beside: wide)
            } else if let first = model.first.flatMap(model.listing) {
                begin(first, beside: wide)
            }
            if model.games.count > 1 {
                something(model.games[surprise % model.games.count])
            }
        }
        if wide {
            Split { cards }
        } else {
            VStack(spacing: 14) { cards }
        }
    }

    private func resume(_ game: SavedGame, beside: Bool) -> some View {
        Button { model.resume(game) } label: {
            Hero(world: world(of: game), subject: subject(of: game), beside: beside) {
                Text("Continue").type(.body, weight: 600)
                Text(game.name).heroName()
                Text(game.status)
                    .type(.body)
                    .foregroundStyle(Palette.quiet.color)
                Label("Resume", systemImage: "play.fill")
                    .mainLook()
                    .padding(.top, 10)
            }
        }
        .buttonStyle(.plain)
        .contextMenu {
            Button("Delete", systemImage: "trash", role: .destructive) { doomed = game }
        }
        .accessibilityAction(named: "Delete") { doomed = game }
    }

    private func begin(_ game: Listing, beside: Bool) -> some View {
        Hero(world: game.world, subject: opening(game), beside: beside) {
            Text("New here? Begin with").type(.body, weight: 600)
            Text(game.name).heroName()
            Button { Task { await model.tryGame() } } label: {
                Label("Try a game", systemImage: "play.fill")
            }
            .buttonStyle(.main)
            .controlSize(.large)
            .padding(.top, 10)
        }
        // The board starts the game too.
        .onTapGesture { Task { await model.tryGame() } }
    }

    private func something(_ game: Listing) -> some View {
        Button { model.show(game) } label: {
            Hero(world: game.world, subject: opening(game)) {
                Group {
                    Text("Something new").type(.body, weight: 600)
                    Text(game.name).heroName()
                    Text(line(of: game))
                        .type(.body)
                        .foregroundStyle(Palette.quiet.color)
                }
                // Room for the round button beside the words.
                .padding(.trailing, 56)
            }
        }
        .buttonStyle(.plain)
        .overlay(alignment: .bottomTrailing) {
            Button("Another game", systemImage: "shuffle") {
                surprise = Int.random(in: 0..<1_000_000)
            }
            .buttonStyle(.round)
            .padding(18)
        }
    }

    /// The other games in progress, beside each other.
    @ViewBuilder private var others: some View {
        if model.unfinished.count > 1 {
            ScrollView(.horizontal) {
                LazyHStack(alignment: .top, spacing: 14) {
                    ForEach(model.unfinished.dropFirst()) { game in
                        Button { model.resume(game) } label: {
                            Card(
                                subject: subject(of: game), world: world(of: game), name: game.name,
                                line: game.status)
                        }
                        .buttonStyle(.plain)
                        .frame(width: textSize.isAccessibilitySize ? 220 : 130)
                        .contextMenu {
                            Button("Delete", systemImage: "trash", role: .destructive) {
                                doomed = game
                            }
                        }
                        .accessibilityAction(named: "Delete") { doomed = game }
                    }
                }
            }
            .scrollIndicators(.hidden)
            .scrollClipDisabled()
            .fixedSize(horizontal: false, vertical: true)
        }
    }

    /// The kinds of game in a row that can be pushed, and the numbers of players.
    private var kinds: some View {
        ScrollView(.horizontal) {
            HStack(spacing: 8) {
                chip("All kinds", chosen: kind == nil) { kind = nil }
                ForEach(index.kinds, id: \.self) { each in
                    chip(each, chosen: kind == each) { kind = kind == each ? nil : each }
                }
                Menu {
                    Picker("Players", selection: $players) {
                        Text("Any players").tag(Int?.none)
                        ForEach(index.players, id: \.self) { Text(playerCount($0)).tag(Int?.some($0)) }
                    }
                } label: {
                    Label(players.map(playerCount) ?? "Any players", systemImage: "chevron.down")
                        .labelStyle(TrailingIcon())
                }
                .buttonStyle(players == nil ? .quiet : .selected)
                .accessibilityLabel("Players")
                .accessibilityValue(players.map(playerCount) ?? "Any players")
            }
            .padding(.horizontal, 16)
        }
        .scrollIndicators(.hidden)
        .padding(.horizontal, -16)
    }

    private func chip(_ name: String, chosen: Bool, choose: @escaping () -> Void) -> some View {
        Button(name, action: choose)
            .buttonStyle(chosen ? .selected : .quiet)
            .accessibilityAddTraits(chosen ? .isSelected : [])
    }

    @ViewBuilder private var all: some View {
        let found = found
        HStack(alignment: .firstTextBaseline, spacing: 10) {
            heading(narrowed ? "Found" : "All games")
            Text(found.count == 1 ? "1 game" : "\(found.count.formatted()) games")
                .type(.small)
                .foregroundStyle(Palette.quiet.color)
        }
        if found.isEmpty {
            VStack(alignment: .leading, spacing: 10) {
                Text("No game matches.").type(.body)
                Button("Show all games") { (search, kind, players) = ("", nil, nil) }
                    .buttonStyle(.quiet)
            }
        } else {
            cards(found, as: "game ")
        }
    }

    private func cards(_ games: [Listing], as prefix: String) -> some View {
        LazyVGrid(columns: columns, alignment: .leading, spacing: 22) {
            ForEach(games) { game in
                Button { model.show(game) } label: {
                    Card(
                        subject: opening(game), world: game.world, name: game.name,
                        line: line(of: game))
                }
                .buttonStyle(.plain)
                .accessibilityIdentifier(prefix + game.id)
            }
        }
    }

    private func opening(_ game: Listing) -> Pictures.Subject? {
        model.places[game.id].map { .opening($0) }
    }

    /// A saved game as it stands, or how it began if an older version saved it.
    private func subject(of game: SavedGame) -> Pictures.Subject? {
        if game.picture != nil { return .standing(game) }
        return game.pack.flatMap { model.places[$0] }.map { .opening($0) }
    }

    private func world(of game: SavedGame) -> World? {
        game.pack.flatMap(model.listing)?.world ?? game.board?.world
    }
}

extension View {
    /// A name on a large card, which gets smaller rather than take a third line.
    fileprivate func heroName() -> some View {
        modifier(HeroName())
    }
}

/// The name of a game on a large card: two lines, or as many as it needs in the largest sizes.
private struct HeroName: ViewModifier {
    @Environment(\.dynamicTypeSize) private var textSize

    func body(content: Content) -> some View {
        content
            .type(.huge)
            .lineLimit(textSize.isAccessibilitySize ? nil : 2)
            .minimumScaleFactor(0.6)
    }
}

/// A large card: a board that lies on the colours of its world, with words below it, or beside it
/// where the card is wide. By night there is no card, only the board in the light of the lamp.
private struct Hero<Words: View>: View {
    @Environment(\.colorScheme) private var scheme
    let world: World?
    let subject: Pictures.Subject?
    var beside = false
    @ViewBuilder let words: Words

    var body: some View {
        Group {
            if beside {
                HStack(spacing: 0) {
                    text.frame(maxWidth: .infinity, alignment: .leading)
                    board.frame(maxWidth: .infinity, minHeight: 240)
                }
            } else {
                VStack(spacing: 0) {
                    board.frame(height: 196)
                    text
                }
            }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .bottom)
        .background {
            if scheme != .dark { Ground(world: world, radius: 30) }
        }
        .contentShape(.rect(cornerRadius: 30))
    }

    private var board: some View {
        BoardPicture(subject: subject, shape: .lying, world: world)
            .padding(.horizontal, 18)
            .padding(.top, 14)
            .background { if scheme == .dark { Glow(strength: 0.3) } }
    }

    private var text: some View {
        VStack(alignment: .leading, spacing: 2) { words }
            .frame(maxWidth: .infinity, alignment: .leading)
            .padding(.horizontal, 22)
            .padding(.top, 22)
            .padding(.bottom, 22)
    }
}

/// The first of two views side by side gets the larger part, and both are as high as the higher.
private struct Split: Layout {
    private static let gap: CGFloat = 14

    private func widths(_ width: CGFloat, _ count: Int) -> [CGFloat] {
        guard count == 2 else { return Array(repeating: width, count: count) }
        let room = width - Self.gap
        return [(room * 0.62).rounded(), room - (room * 0.62).rounded()]
    }

    func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) -> CGSize {
        let width = proposal.width.flatMap { $0.isFinite ? $0 : nil } ?? 700
        let heights = zip(subviews, widths(width, subviews.count)).map {
            $0.sizeThatFits(ProposedViewSize(width: $1, height: nil)).height
        }
        return CGSize(width: width, height: heights.max() ?? 0)
    }

    func placeSubviews(
        in bounds: CGRect, proposal: ProposedViewSize, subviews: Subviews, cache: inout ()
    ) {
        var x = bounds.minX
        for (view, width) in zip(subviews, widths(bounds.width, subviews.count)) {
            view.place(
                at: CGPoint(x: x, y: bounds.minY),
                proposal: ProposedViewSize(width: width, height: bounds.height))
            x += width + Self.gap
        }
    }
}

/// A board with its name and one quiet line: by day on a tile in the colours of its world, by night
/// in a glow with the words in the middle.
private struct Card: View {
    @Environment(\.dynamicTypeSize) private var textSize
    @Environment(\.colorScheme) private var scheme
    let subject: Pictures.Subject?
    let world: World?
    let name: String
    let line: String

    var body: some View {
        let dark = scheme == .dark
        VStack(alignment: dark ? .center : .leading, spacing: 3) {
            BoardPicture(subject: subject)
                .slab(world, thickness: 4)
                .padding(dark ? 10 : 18)
                .background {
                    if dark {
                        Glow(strength: 0.18)
                    } else {
                        Ground(world: world, radius: 22)
                    }
                }
                .padding(.bottom, 8)
            Text(name)
                .type(.body, weight: 700, title: true)
                .lineLimit(lines)
            Text(line)
                .type(.small)
                .foregroundStyle(Palette.quiet.color)
                .lineLimit(lines)
        }
        .multilineTextAlignment(dark ? .center : .leading)
        .frame(maxWidth: .infinity, alignment: dark ? .center : .leading)
        .contentShape(.rect)
        .accessibilityElement(children: .combine)
    }

    /// With the largest text a name takes the lines that it needs.
    private var lines: Int? { textSize.isAccessibilitySize ? nil : 2 }
}

struct TrailingIcon: LabelStyle {
    func makeBody(configuration: Configuration) -> some View {
        HStack(spacing: 5) {
            configuration.title
            configuration.icon.imageScale(.small)
        }
    }
}

/// What scrolls under the name and the search field does not show through them.
private struct FirmTopEdge: ViewModifier {
    func body(content: Content) -> some View {
        if #available(iOS 26.0, *) {
            content.scrollEdgeEffectStyle(.hard, for: .top)
        } else {
            content
        }
    }
}
