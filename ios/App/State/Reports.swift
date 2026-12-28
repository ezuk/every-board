import Foundation

/// Where players send reports of problems. It is written backwards and in parts, so that programs
/// that gather addresses do not find it in the files of this app.
var reportsTo: String {
    let parts = ["gro", "kuze", "klub"].map { String($0.reversed()) }
    return "\(parts[2])@\(parts[1]).\(parts[0])"
}

extension EngineClient {
    /// Writes a report of a problem into a file that can be shared. Nothing if that fails.
    func report(_ subject: Subject, words: String) async -> URL? {
        let info = Bundle.main.infoDictionary
        let version = info?["CFBundleShortVersionString"] as? String ?? "?"
        let build = info?["CFBundleVersion"] as? String ?? "?"
        let system = ProcessInfo.processInfo.operatingSystemVersionString
        let app = "\(appName) for iPhone \(version) (\(build)), iOS \(system)"
        guard case .report(let name, let text) = try? await send(
            .report(subject, app: app, words: words))
        else { return nil }
        let file = name.replacingOccurrences(of: "/", with: "-") + ".txt"
        let url = FileManager.default.temporaryDirectory.appending(path: file)
        do {
            try Data(text.utf8).write(to: url, options: .atomic)
            return url
        } catch {
            return nil
        }
    }
}
