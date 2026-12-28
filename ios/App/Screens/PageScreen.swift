import SwiftUI

/// Everything about a game, what can be chosen, and the button that starts it.
struct PageScreen: View {
    @Environment(AppModel.self) private var model
    @Environment(\.colorScheme) private var scheme
    @Environment(\.verticalSizeClass) private var height
    @Bindable var page: PageModel
    @State private var showingFile = false
    @State private var picking = false
    @State private var reporting = false
    /// Whether each player is chosen one by one.
    @State private var everySeat = false
    @Environment(\.dynamicTypeSize) private var textSize

    var body: some View {
        NavigationStack {
            GeometryReader { geometry in
                if height == .compact {
                    // A phone held sideways shows the board beside everything else.
                    HStack(spacing: 0) {
                        preview.frame(width: page.listing == nil ? 0 : geometry.size.width * 0.4)
                        ScrollView {
                            details.padding(22).background { sheet }
                        }
                    }
                } else {
                    ScrollView {
                        VStack(spacing: 0) {
                            if page.listing != nil {
                                preview.frame(height: min(300, geometry.size.height * 0.36))
                            }
                            details
                                .padding(.horizontal, 22)
                                .padding(.top, 24)
                                .padding(.bottom, 40)
                                .frame(maxWidth: 640, alignment: .leading)
                                .frame(maxWidth: .infinity)
                                .background { sheet }
                        }
                    }
                }
            }
            .background(Surroundings(world: page.listing?.world, place: .page))
            // The keyboard belongs to the library that this may stand beside.
            .ignoresSafeArea(.keyboard)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Close", systemImage: "xmark") { model.page = nil }
                        .accessibilityIdentifier("close page")
                }
            }
            .navigationBarTitleDisplayMode(.inline)
            .toolbarBackground(.hidden, for: .navigationBar)
        }
        .presentationBackground {
            Surroundings(world: page.listing?.world, place: .page)
        }
        .sheet(isPresented: $showingFile) { GameFile(text: page.page?.text ?? "") }
        .sheet(isPresented: $reporting) { ReportSheet { await page.report($0) } }
        .fileImporter(
            isPresented: $picking, allowedContentTypes: [.ludDefinition],
            allowsMultipleSelection: true
        ) { result in
            if case .success(let urls) = result { Task { await model.open(urls) } }
        }
    }

    /// The board as it lies on a table.
    @ViewBuilder private var preview: some View {
        if let listing = page.listing {
            BoardPicture(
                subject: model.places[listing.id].map { .opening($0) }, shape: .lying,
                world: listing.world
            )
            .padding(.horizontal, 20)
            .padding(.bottom, 26)
            .background { if scheme == .dark { Glow(strength: 0.3) } }
        }
    }

    /// The sheet by day, under everything that is read. It reaches below the end of the page.
    @ViewBuilder private var sheet: some View {
        if scheme != .dark {
            UnevenRoundedRectangle(topLeadingRadius: 34, topTrailingRadius: 34, style: .continuous)
                .fill(Palette.sheet.color)
                .padding(.bottom, -1000)
        }
    }

    private var details: some View {
        VStack(alignment: .leading, spacing: 20) {
            title
            if let failure = page.failure { trouble(failure) }
            if page.page != nil { seats }
            play
            if let read = page.page {
                choices(read)
                if !read.about.aliases.isEmpty {
                    Text("Also called " + read.about.aliases.formatted(.list(type: .and)))
                        .foregroundStyle(Palette.quiet.color)
                }
                story(read)
                facts(read)
            } else if page.failure == nil {
                ProgressView().frame(maxWidth: .infinity)
            }
        }
        .type(.body, weight: 400)
    }

    /// The name and the kind, in the middle by night.
    private var title: some View {
        let dark = scheme == .dark
        return VStack(alignment: dark ? .center : .leading, spacing: 6) {
            Text(page.name)
                .type(.huge)
                .accessibilityAddTraits(.isHeader)
            if let listing = page.listing {
                Text(line(of: listing))
                    .foregroundStyle(Palette.quiet.color)
            }
        }
        .multilineTextAlignment(dark ? .center : .leading)
        .frame(maxWidth: .infinity, alignment: dark ? .center : .leading)
    }

    @ViewBuilder private func trouble(_ failure: Problem) -> some View {
        FailureText(problem: failure, origin: page.origin)
        if case .own = page.origin, failure.definition != nil {
            Button("Add definition files") { picking = true }
                .buttonStyle(.quiet)
        }
        Button("Report a problem") { reporting = true }.buttonStyle(.quiet)
    }

    @ViewBuilder private var play: some View {
        if page.opening {
            HStack(spacing: 12) {
                ProgressView()
                Text("Setting up")
                Button("Cancel") { page.cancel() }.buttonStyle(.quiet)
            }
            .frame(maxWidth: .infinity, minHeight: 54)
        } else if page.page?.problem == nil && (page.page != nil || page.failure == nil) {
            Button { Task { await model.play() } } label: {
                Label("Play", systemImage: "play.fill").frame(maxWidth: .infinity)
            }
            .buttonStyle(.main)
            .controlSize(.large)
            .disabled(page.page == nil)
        }
    }

    @ViewBuilder private func story(_ read: GamePage) -> some View {
        if !read.about.description.isEmpty {
            Text(read.about.description)
        }
        if !read.about.rules.isEmpty {
            PageSection(title: "How to play") { Text(read.about.rules) }
        }
    }

    @ViewBuilder private func choices(_ read: GamePage) -> some View {
        if !read.options.isEmpty || !read.rulesets.isEmpty {
            PageSection(title: "Options") {
                if !read.rulesets.isEmpty {
                    let current = read.rulesets.first { $0.number == read.ruleset }?.name ?? "Custom"
                    MenuRow(title: "Ruleset", value: current) {
                        ForEach(read.rulesets, id: \.self) { set in
                            Toggle(set.name, isOn: .init(
                                get: { set.number == read.ruleset },
                                set: { _ in Task { await page.choose(ruleset: set.number) } }))
                        }
                    }
                }
                ForEach(Array(read.options.enumerated()), id: \.offset) { index, group in
                    let chosen = group.items.indices.contains(group.chosen)
                        ? group.items[group.chosen] : nil
                    VStack(alignment: .leading, spacing: 4) {
                        MenuRow(title: group.heading, value: chosen?.label ?? "") {
                            ForEach(Array(group.items.enumerated()), id: \.offset) { at, item in
                                Toggle(item.label, isOn: .init(
                                    get: { at == group.chosen },
                                    set: { _ in Task { await page.choose(group: index, item: at) } }))
                            }
                        }
                        if let note = chosen?.description, !note.isEmpty {
                            Text(note)
                                .type(.small)
                                .foregroundStyle(Palette.quiet.color)
                        }
                    }
                }
            }
        }
    }

    /// The usual ways to play at a glance, and each player one by one for those who want more.
    @ViewBuilder private var seats: some View {
        let count = page.seats.count
        if count > 1 {
            PageSection(title: "Who plays") {
                ways(count)
                DisclosureGroup(isExpanded: $everySeat) {
                    VStack(spacing: 8) { players }
                        .padding(.top, 8)
                } label: {
                    Text("Choose for each player").frame(minHeight: 44)
                }
                .tint(Palette.ink.color)
            }
        } else if count == 1 {
            PageSection(title: "Who plays") { players }
        }
    }

    /// One choice of three, the chosen one raised.
    private func ways(_ count: Int) -> some View {
        let layout = textSize.isAccessibilitySize
            ? AnyLayout(VStackLayout(spacing: 0)) : AnyLayout(HStackLayout(spacing: 0))
        let raised = scheme == .dark ? Color.white.opacity(0.17) : Palette.sheet.color
        return layout {
            ForEach(Way.allCases, id: \.self) { each in
                let chosen = way.wrappedValue == each
                Button { way.wrappedValue = each } label: {
                    Text(each.title(count))
                        .type(.body, weight: 600)
                        .multilineTextAlignment(.center)
                        .padding(.horizontal, 6)
                        .frame(maxWidth: .infinity, minHeight: 44)
                        .background {
                            if chosen {
                                RoundedRectangle(cornerRadius: 16)
                                    .fill(raised)
                                    .shadow(color: .black.opacity(0.14), radius: 4, y: 2)
                            }
                        }
                        .contentShape(.rect)
                }
                .buttonStyle(.plain)
                .accessibilityAddTraits(chosen ? .isSelected : [])
            }
        }
        .padding(5)
        .background(Palette.soft.color, in: .rect(cornerRadius: 20))
        .accessibilityElement(children: .contain)
        .accessibilityLabel("Who plays")
    }

    private var players: some View {
        ForEach(page.seats.indices, id: \.self) { index in
            SeatRow(title: "Player \(index + 1)", seat: $page.seats[index])
        }
    }

    /// Who plays as one choice. None of them if each player was chosen differently.
    private var way: Binding<Way?> {
        Binding(
            get: { Way.allCases.first { $0.seats(page.seats.count) == page.seats } },
            set: { if let way = $0 { page.seats = way.seats(page.seats.count) } })
    }

    private enum Way: CaseIterable {
        case computer, friends, watching

        func title(_ count: Int) -> String {
            switch self {
            case .computer: "Computer"
            case .friends: count > 2 ? "Friends" : "A friend"
            case .watching: "Just watch"
            }
        }

        @MainActor func seats(_ count: Int) -> [Seat] {
            switch self {
            case .computer: PageModel.seats(for: count)
            case .friends: Array(repeating: .human, count: count)
            case .watching: Array(repeating: .computer, count: count)
            }
        }
    }

    @ViewBuilder private func facts(_ read: GamePage) -> some View {
        let about = read.about
        let facts = [
            ("Origin", about.origin), ("Date", about.date), ("Author", about.author),
            ("Publisher", about.publisher), ("Described by", about.credit),
        ].filter { !$0.1.isEmpty }
        if !facts.isEmpty || !about.sources.isEmpty {
            PageSection(title: "About") {
                ForEach(facts, id: \.0) { name, value in
                    VStack(alignment: .leading, spacing: 2) {
                        Text(name).type(.small).foregroundStyle(Palette.quiet.color)
                        Text(value)
                    }
                    .accessibilityElement(children: .combine)
                }
                if !about.sources.isEmpty {
                    Text("Sources").type(.small).foregroundStyle(Palette.quiet.color)
                    ForEach(about.sources, id: \.self) { source in
                        if let link = source.link.flatMap(URL.init(string:)),
                            ["http", "https"].contains(link.scheme)
                        {
                            Link(destination: link) {
                                Text(source.text).underline().multilineTextAlignment(.leading)
                            }
                        } else {
                            Text(source.text)
                        }
                    }
                }
            }
        }
        Button("Show the game file") { showingFile = true }
            .buttonStyle(.quiet)
    }
}

/// A heading and what comes under it.
struct PageSection<Content: View>: View {
    let title: String
    @ViewBuilder let content: Content

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            Text(title)
                .type(.heading)
                .accessibilityAddTraits(.isHeader)
            content
        }
    }
}

/// A name, and a menu that shows and changes its value.
struct MenuRow<Content: View>: View {
    @Environment(\.dynamicTypeSize) private var textSize
    let title: String
    let value: String
    @ViewBuilder let content: Content

    var body: some View {
        let layout = textSize.isAccessibilitySize
            ? AnyLayout(VStackLayout(alignment: .leading)) : AnyLayout(HStackLayout())
        layout {
            Text(title)
            if !textSize.isAccessibilitySize { Spacer(minLength: 12) }
            Menu {
                content
            } label: {
                Label(value, systemImage: "chevron.up.chevron.down")
                    .labelStyle(TrailingIcon())
            }
            .buttonStyle(.quiet)
            .accessibilityLabel(title)
            .accessibilityValue(value)
        }
    }
}

struct SeatRow: View {
    let title: String
    @Binding var seat: Seat

    var body: some View {
        MenuRow(title: title, value: seat == .human ? "Person" : "Computer") {
            Picker(title, selection: $seat) {
                Text("Person").tag(Seat.human)
                Text("Computer").tag(Seat.computer)
            }
        }
    }
}

/// What went wrong and where.
struct FailureText: View {
    let problem: Problem
    let origin: Origin?

    var body: some View {
        VStack(alignment: .leading, spacing: 4) {
            Label(problem.message, systemImage: "exclamationmark.triangle")
                .foregroundStyle(Palette.danger.color)
            if let stage = problem.stage {
                Text(stage)
                    .type(.small)
                    .foregroundStyle(Palette.quiet.color)
            }
            if let file = problem.file {
                Text(problem.line.map { "\(file), line \($0)" } ?? file)
                    .type(.small)
                    .foregroundStyle(Palette.quiet.color)
            }
            if let origin, let line = OwnFiles.line(of: problem, in: origin) {
                Text(line)
                    .font(.subheadline.monospaced())
                    .lineLimit(3)
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .accessibilityElement(children: .combine)
        .accessibilityIdentifier("failure")
    }
}

/// The game as its author wrote it.
private struct GameFile: View {
    @Environment(\.dismiss) private var dismiss
    let text: String

    var body: some View {
        NavigationStack {
            ScrollView {
                // One view for each line, so that long files open at once.
                LazyVStack(alignment: .leading, spacing: 0) {
                    ForEach(Array(text.split(separator: "\n", omittingEmptySubsequences: false).enumerated()), id: \.offset) {
                        Text($0.element.isEmpty ? " " : String($0.element))
                    }
                }
                .font(.footnote.monospaced())
                .textSelection(.enabled)
                .padding()
                .frame(maxWidth: .infinity, alignment: .leading)
            }
            .background(Palette.sheet.color)
            .sheetTitle("Game file")
            .toolbar {
                ToolbarItem(placement: .confirmationAction) { Button("Done") { dismiss() } }
            }
        }
    }
}
