import SwiftUI

#if ALL_GAMES
/// The test build begins with its test, and keeps the games for that alone.
@main struct LudiiApp: App {
    @State private var model = AllGamesModel()

    var body: some Scene {
        WindowGroup {
            AllGamesScreen(model: model)
        }
    }
}
#else
@main struct LudiiApp: App {
    @State private var model: AppModel

    init() {
        #if DEBUG
        _model = State(initialValue: TestHooks.model())
        #else
        _model = State(initialValue: AppModel())
        #endif
    }

    var body: some Scene {
        WindowGroup {
            RootView()
                .environment(model)
        }
    }
}

#endif

struct RootView: View {
    @Environment(AppModel.self) private var model
    @Environment(\.scenePhase) private var phase
    @AppStorage(Setting.appearance) private var appearance = Appearance.system

    var body: some View {
        @Bindable var model = model
        ZStack {
            LibraryScreen()
                .accessibilityHidden(model.table != nil)
            if let table = model.table {
                TableScreen(table: table)
                    .id(table.id)
                    .transition(.opacity)
                    .zIndex(1)
            }
        }
        .animation(.easeOut(duration: 0.15), value: model.table?.id)
        // Text without a size of its own is set in the typeface of the look.
        .type(.body, weight: 400)
        .tint(Palette.ink.color)
        .preferredColorScheme(appearance.scheme)
        .alert(
            "That did not work", isPresented: Binding(present: $model.alert),
            presenting: model.alert
        ) { _ in
            Button("OK", role: .cancel) {}
        } message: {
            Text($0)
        }
        .onOpenURL { url in Task { await model.open([url]) } }
        .onChange(of: phase) { _, phase in model.table?.active = phase == .active }
        .onReceive(
            NotificationCenter.default.publisher(
                for: UIApplication.didReceiveMemoryWarningNotification)
        ) { _ in model.lowMemory() }
        .task {
            await model.start()
            #if DEBUG
            await TestHooks.start(model)
            #endif
        }
    }
}

extension Binding where Value == Bool {
    /// Whether something is there, to present it. Dismissing it takes it away.
    init<T: Sendable>(present value: Binding<T?>) {
        self.init(
            get: { value.wrappedValue != nil },
            set: { if !$0 { value.wrappedValue = nil } })
    }
}
