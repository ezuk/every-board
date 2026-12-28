#if DEBUG
import Foundation

/// What UI tests can ask of a test build when they start it.
@MainActor enum TestHooks {
    private static func value(of name: String) -> String? {
        let arguments = ProcessInfo.processInfo.arguments
        guard let at = arguments.firstIndex(of: name), at + 1 < arguments.count else { return nil }
        return arguments[at + 1]
    }

    static func model() -> AppModel {
        if ProcessInfo.processInfo.arguments.contains("-resetData") {
            try? FileManager.default.removeItem(at: SaveStore.standard)
        }
        if let seconds = value(of: "-thinkSeconds").flatMap(Double.init) {
            TableModel.thinkTime = .seconds(seconds)
        }
        return AppModel()
    }

    /// Opens a file as if another app had handed it over.
    static func start(_ model: AppModel) async {
        if let path = value(of: "-openFile") {
            let wait = value(of: "-openAfter").flatMap(Double.init) ?? 0
            try? await Task.sleep(for: .seconds(wait))
            await model.open(path.split(separator: ":").map { URL(filePath: String($0)) })
        }
    }
}
#endif
