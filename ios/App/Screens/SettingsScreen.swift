import SwiftUI

struct SettingsScreen: View {
    @Environment(AppModel.self) private var model
    @Environment(\.dismiss) private var dismiss
    @AppStorage(Setting.appearance) private var appearance = Appearance.system
    @AppStorage(Setting.targets) private var targets = true
    @AppStorage(Setting.coordinates) private var coordinates = false
    @AppStorage(Setting.animation) private var animation = true
    @AppStorage(Setting.haptics) private var haptics = true

    @State private var bytes = 0
    @State private var deleting = false

    var body: some View {
        NavigationStack {
            Form {
                Section {
                    MenuRow(title: "Appearance", value: appearance.title) {
                        Picker("Appearance", selection: $appearance) {
                            ForEach(Appearance.allCases, id: \.self) { Text($0.title).tag($0) }
                        }
                    }
                    Group {
                        Toggle("Show where pieces can go", isOn: $targets)
                        Toggle("Show coordinates", isOn: $coordinates)
                        Toggle("Animation", isOn: $animation)
                        Toggle("Haptics", isOn: $haptics)
                    }
                    .tint(Palette.switchedOn.color)
                } footer: {
                    Text("Undo takes back your last move. Against the computer, its reply goes too.")
                        .foregroundStyle(Palette.quiet.color)
                }
                .listRowBackground(Palette.sheet.color)
                Section {
                    LabeledContent("Saved games", value: "\(model.saved.count)")
                        .monospacedDigit()
                    LabeledContent("Space used", value: bytes.formatted(.byteCount(style: .file)))
                    Button("Delete all saved games") { deleting = true }
                        .foregroundStyle(Palette.danger.color)
                        .disabled(model.saved.isEmpty && model.damaged.isEmpty)
                } header: {
                    Text("On this device").foregroundStyle(Palette.quiet.color)
                } footer: {
                    Text("Nothing leaves this device.").foregroundStyle(Palette.quiet.color)
                }
                .listRowBackground(Palette.sheet.color)
                Section {
                    // The words of the website's settings.
                    Text(
                        """
                        \(appName) is for Ludii game files. Ludii is an initiative by Cameron \
                        Browne 2017-2023 ([ludii.games](http://ludii.games), \
                        [github.com/Ludeme/Ludii](http://github.com/Ludeme/Ludii)), developed as \
                        part of the ERC-funded Digital Ludeme Project \
                        ([ludeme.eu](http://ludeme.eu)). The authors of Ludii have not made or \
                        endorsed this app.

                        This app and its games are shared under the Creative Commons \
                        Attribution-NonCommercial-NoDerivatives 4.0 licence. Each game names its \
                        own authors and sources.
                        """)
                    Link(destination: URL(string: "https://creativecommons.org/licenses/by-nc-nd/4.0/")!) {
                        Text("Read the licence").underline()
                    }
                    NavigationLink("Software licences") { SoftwareLicences() }
                } header: {
                    Text("Credits and licence").foregroundStyle(Palette.quiet.color)
                }
                .listRowBackground(Palette.sheet.color)
            }
            .scrollContentBackground(.hidden)
            .background(Palette.felt.color)
            .sheetTitle("Settings")
            .toolbar {
                ToolbarItem(placement: .confirmationAction) { Button("Done") { dismiss() } }
            }
            .confirmationDialog(
                "Delete all saved games?", isPresented: $deleting, titleVisibility: .visible
            ) {
                Button("Delete all", role: .destructive) {
                    Task {
                        await model.deleteEverything()
                        bytes = await model.store.size()
                    }
                }
            } message: {
                Text("This cannot be undone.")
            }
        }
        .preferredColorScheme(appearance.scheme)
        .task {
            await model.refreshSaved()
            bytes = await model.store.size()
        }
    }
}

/// The licences of the libraries in the app, from the file that the build copies in.
private struct SoftwareLicences: View {
    @State private var text = ""

    var body: some View {
        ScrollView {
            Text(verbatim: text)
                .type(.small, weight: 400)
                .frame(maxWidth: .infinity, alignment: .leading)
                .padding()
        }
        .background(Palette.felt.color)
        .sheetTitle("Software licences")
        .task {
            let url = Bundle.main.url(forResource: "third-party", withExtension: "txt")
            text = url.flatMap { try? String(contentsOf: $0, encoding: .utf8) } ?? ""
        }
    }
}
