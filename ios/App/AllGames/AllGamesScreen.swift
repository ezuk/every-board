#if ALL_GAMES
import SwiftUI

/// The first screen of the test build.
struct AllGamesScreen: View {
    @Environment(\.scenePhase) private var scene
    @Environment(\.dynamicTypeSize) private var textSize
    @Environment(\.colorScheme) private var scheme
    let model: AllGamesModel
    @State private var deleting = false
    /// How many failures are listed. The report holds all of them.
    private static let listed = 20

    var body: some View {
        GeometryReader { geometry in
            content
                .onChange(of: screen(geometry.size), initial: true) { model.screen = $1 }
        }
        .background(Palette.felt.color.ignoresSafeArea())
        .tint(Palette.ink.color)
        .task { await model.load() }
        .onChange(of: scene) { _, scene in
            if scene == .background { model.suspend() }
            if scene == .active { model.resume() }
        }
        .onReceive(
            NotificationCenter.default.publisher(for: UIApplication.willTerminateNotification)
        ) { _ in model.suspend() }
        .onReceive(
            NotificationCenter.default.publisher(
                for: UIApplication.didReceiveMemoryWarningNotification)
        ) { _ in Lettering.forget() }
        .confirmationDialog(
            "Delete the report and start over?", isPresented: $deleting, titleVisibility: .visible
        ) {
            Button("Delete report", role: .destructive) { model.deleteReport() }
        }
    }

    private func screen(_ size: CGSize) -> TestScreen {
        TestScreen(size: size, textSize: textSize, dark: scheme == .dark)
    }

    private var content: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 16) {
                Text("Test all games")
                    .font(.title.weight(.semibold))
                    .accessibilityAddTraits(.isHeader)
                Text(state)
                    .accessibilityIdentifier("test state")
                if let trouble = model.trouble {
                    Text(trouble).foregroundStyle(Palette.danger.color)
                }
                if let tally = model.tally {
                    progress(tally)
                    buttons(tally)
                    numbers(tally)
                    failures(tally)
                }
            }
            .padding(20)
            .frame(maxWidth: 560, alignment: .leading)
            .frame(maxWidth: .infinity)
        }
    }

    private var state: String {
        switch model.phase {
        case .reading: "Checking the test pack"
        case .refused(let why): why
        case .stopped: "Ready. Plug the phone in: a full test takes hours."
        case .running: "Running. Leave the app in front."
        case .cooling: "Waiting for the phone to cool down"
        case .done:
            finished
        }
    }

    /// A pass is a pass of all games, and a test pack can hold fewer.
    private var finished: String {
        guard let tally = model.tally, tally.passed else { return "Finished, and not everything passed" }
        let games = tally.passedGames.min() ?? 0
        return games == tally.games
            ? "Passed"
            : "Every recording passed, but this test pack holds only \(games) of \(tally.games) games"
    }

    private func progress(_ tally: Tally) -> some View {
        VStack(alignment: .leading, spacing: 6) {
            ProgressView(value: Double(tally.run), total: Double(tally.recordings))
                .accessibilityLabel("Recordings run")
            Text("\(tally.run) of \(tally.recordings) recordings run")
                .monospacedDigit()
                .accessibilityIdentifier("test progress")
            if let current = model.current, model.running {
                Text(name(current.game))
                    .font(.headline)
                Text("\(current.recording), move \(model.move) of \(model.moves)")
                    .font(.subheadline)
                    .foregroundStyle(Palette.quiet.color)
                    .monospacedDigit()
                Text(remaining)
                    .font(.subheadline)
                    .foregroundStyle(Palette.quiet.color)
            }
        }
    }

    private func name(_ game: String) -> String {
        String(game.split(separator: "/").last ?? "")
    }

    private var remaining: String {
        guard let left = model.left else { return "Time left: not known yet" }
        let format = Duration.UnitsFormatStyle(
            allowedUnits: left < 60 ? [.seconds] : [.hours, .minutes], width: .wide)
        return "About \(Duration.seconds(left.rounded()).formatted(format)) left"
    }

    private func buttons(_ tally: Tally) -> some View {
        VStack(spacing: 10) {
            if model.running {
                Button("Stop") { model.stop() }.buttonStyle(.main)
            } else if model.phase == .stopped {
                Button(tally.run == 0 ? "Start" : "Go on") { model.start() }.buttonStyle(.main)
            }
            if FileManager.default.fileExists(atPath: model.reportURL.path), !model.running {
                ShareLink("Share report", item: model.reportURL)
                    .buttonStyle(.quiet)
                Button("Delete report") { deleting = true }.buttonStyle(.quiet)
            }
        }
        .frame(maxWidth: .infinity)
    }

    private func numbers(_ tally: Tally) -> some View {
        VStack(alignment: .leading, spacing: 8) {
            ForEach(Tally.Test.allCases, id: \.self) { test in
                let games = tally.passedGames[test.rawValue]
                let recordings = tally.passedRecordings[test.rawValue]
                VStack(alignment: .leading, spacing: 2) {
                    Text(test.name).font(.headline)
                    Text("\(games) of \(tally.games) games")
                    Text("\(recordings) of \(tally.recordings) recordings")
                        .font(.subheadline)
                        .foregroundStyle(Palette.quiet.color)
                }
                .monospacedDigit()
                .accessibilityElement(children: .combine)
                .accessibilityIdentifier("test \(test.name)")
            }
        }
    }

    @ViewBuilder private func failures(_ tally: Tally) -> some View {
        if !tally.failures.isEmpty {
            VStack(alignment: .leading, spacing: 8) {
                Text("Failures: \(tally.failures.count)")
                    .font(.headline)
                    .monospacedDigit()
                ForEach(tally.failures.prefix(Self.listed), id: \.key) { outcome in
                    VStack(alignment: .leading) {
                        Text("\(name(outcome.game)), \(outcome.recording)")
                        Text(outcome.problem)
                            .font(.subheadline)
                            .foregroundStyle(Palette.quiet.color)
                    }
                }
            }
        }
    }
}
#endif
