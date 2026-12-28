import SwiftUI

/// A sheet with a title and a way out.
private struct TitledSheet<Content: View>: View {
    @Environment(\.dismiss) private var dismiss
    let title: String
    @ViewBuilder let content: Content

    var body: some View {
        NavigationStack {
            ScrollView {
                VStack(alignment: .leading, spacing: 16) { content }
                    .padding(20)
                    .frame(maxWidth: .infinity, alignment: .leading)
            }
            .background(Palette.sheet.color)
            .sheetTitle(title)
            .toolbar {
                ToolbarItem(placement: .confirmationAction) { Button("Done") { dismiss() } }
            }
        }
        .presentationDetents([.medium, .large])
        .presentationBackground(Palette.sheet.color)
    }
}

struct MovesSheet: View {
    @Environment(\.dismiss) private var dismiss
    let table: TableModel
    let show: (TableScreen.Recalled) -> Void
    @State private var turns: [Turn]?

    var body: some View {
        TitledSheet(title: "Moves so far") {
            if let turns {
                if turns.isEmpty {
                    Text(
                        table.view?.decisions == 0
                            ? "No moves have been made yet."
                            : "Moves are not listed while the players keep secrets.")
                } else {
                    LazyVStack(alignment: .leading, spacing: 16) {
                        row(0, "Start")
                        ForEach(Array(turns.enumerated()), id: \.offset) { index, turn in
                            row(index + 1, table.label(of: turn))
                        }
                    }
                }
            } else {
                ProgressView()
            }
        }
        .task { turns = await table.history() }
    }

    private func row(_ number: Int, _ label: String) -> some View {
        Button {
            Task {
                guard let recalled = await table.recall(number) else { return }
                show(recalled)
                dismiss()
            }
        } label: {
            HStack(alignment: .firstTextBaseline, spacing: 12) {
                Text("\(number)")
                    .monospacedDigit()
                    .foregroundStyle(Palette.quiet.color)
                    .frame(minWidth: 28, alignment: .trailing)
                Text(label)
                    .multilineTextAlignment(.leading)
                Spacer(minLength: 0)
            }
            .frame(minHeight: 44)
            .contentShape(.rect)
        }
        .buttonStyle(.plain)
        .accessibilityIdentifier("move \(number)")
    }
}

struct RulesSheet: View {
    let table: TableModel
    @State private var page: GamePage?
    @State private var failed = false

    var body: some View {
        TitledSheet(title: "Rules") {
            if let about = page?.about {
                Text(about.rules.isEmpty ? about.description : about.rules)
                if about.rules.isEmpty && about.description.isEmpty {
                    Text("The file of this game does not say how to play it.")
                }
            } else if failed {
                Text("The rules cannot be read.")
            } else {
                ProgressView()
            }
        }
        .task {
            page = await table.rules()
            failed = page == nil
        }
    }
}

struct PlayersSheet: View {
    let table: TableModel
    @State private var seats: [Seat] = []

    var body: some View {
        TitledSheet(title: "Players") {
            if let refusal = table.view?.computerRefusal {
                Text(refusal)
            } else {
                ForEach(seats.indices, id: \.self) { index in
                    SeatRow(
                        title: table.view?.players[index].name ?? "Player \(index + 1)",
                        seat: $seats[index])
                }
            }
        }
        .onAppear { seats = table.view?.players.map(\.seat) ?? [] }
        .onChange(of: seats) { old, new in
            if !old.isEmpty { table.set(seats: new) }
        }
    }
}

/// Where a player says what went wrong and shares the report. The app itself sends nothing.
struct ReportSheet: View {
    /// Writes the report with these words into a file.
    let write: (String) async -> URL?
    @State private var words = ""
    @State private var report: URL?
    @State private var failed = false

    var body: some View {
        TitledSheet(title: "Report a problem") {
            TextField("What went wrong?", text: $words, axis: .vertical)
                .lineLimit(4...10)
                .padding(12)
                .background(Palette.soft.color, in: .rect(cornerRadius: 14))
            Text(
                """
                The report holds the game with its options and moves, the version of this app and \
                of iOS. Nothing is sent until you send it.
                """
            )
            .type(.small, weight: 400)
            .foregroundStyle(Palette.quiet.color)
            Text("Please send it to \(reportsTo).")
                .type(.small, weight: 400)
                .textSelection(.enabled)
            if let report {
                ShareLink("Share", item: report).buttonStyle(.main)
            } else if failed {
                Text("The report cannot be written.")
            } else {
                ProgressView()
            }
        }
        // It is written again with every change of the words.
        .task(id: words) {
            let url = await write(words)
            guard !Task.isCancelled else { return }
            report = url
            failed = url == nil
        }
    }
}
