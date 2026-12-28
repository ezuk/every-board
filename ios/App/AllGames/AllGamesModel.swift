#if ALL_GAMES
import LudiiC
import MachO
import Observation
import SwiftUI

/// What a command line can ask of the test build.
struct TestRequest: Equatable, Sendable {
    /// Start at once.
    var run = false
    /// End the app when the test has run to its end.
    var exit = false
    /// Which share of the recordings to run, of how many.
    var part = 0
    var parts = 1
    var fault: Fault?
    /// Forget the report first.
    var reset = false

    init(_ arguments: [String] = []) {
        func value(_ name: String) -> String? {
            guard let at = arguments.firstIndex(of: name), at + 1 < arguments.count else { return nil }
            return arguments[at + 1]
        }
        run = arguments.contains("-games.run")
        exit = arguments.contains("-games.exit")
        reset = arguments.contains("-games.reset")
        part = value("-games.part").flatMap(Int.init) ?? 0
        parts = max(value("-games.parts").flatMap(Int.init) ?? 1, 1)
        fault = value("-games.break").flatMap(Fault.init)
    }
}

/// The all-games test as the screen shows it: reading the test pack, running what has not run yet,
/// and counting.
@MainActor @Observable final class AllGamesModel {
    enum Phase: Equatable {
        /// The test pack is being checked.
        case reading
        /// The test cannot run.
        case refused(String)
        case stopped, running
        /// Waiting for the phone to cool down.
        case cooling
        /// Every recording of this device has an outcome.
        case done
    }

    private(set) var phase = Phase.reading
    private(set) var tally: Tally?
    /// The recording being played, and its move.
    private(set) var current: RecordingKey?
    private(set) var move = 0
    private(set) var moves = 0
    /// Seconds that the rest will take, once there is something to go by.
    private(set) var left: TimeInterval?
    /// Something that went wrong with the report.
    private(set) var trouble: String?

    let reportURL: URL
    let request: TestRequest
    private let folder: URL
    private let client: EngineClient
    private var pack: TestPack?
    private var header: Report.Header?
    private var task: Task<Void, Never>?
    private var report: Report?
    /// The recording that has been started and has no outcome yet.
    private var open: RecordingKey?
    /// Set when the app had to stop a running test, so that it goes on when the app is back.
    private var suspended = false
    /// Stopping the engine, which has to be over before it is asked anything else.
    private var stopping: Task<Void, Never>?

    init(
        folder: URL = Bundle.main.bundleURL.appending(path: "tests"),
        reports: URL = .documentsDirectory.appending(path: "AllGames"),
        client: EngineClient = .bundled(),
        request: TestRequest = TestRequest(ProcessInfo.processInfo.arguments)
    ) {
        self.folder = folder
        self.client = client
        self.request = request
        let name = request.fault.map { "report-broken-\($0.rawValue).jsonl" } ?? "report.jsonl"
        reportURL = reports.appending(path: name)
    }

    /// Checks the test pack and counts what the report already holds.
    func load() async {
        guard pack == nil else { return }
        phase = .reading
        // Only an engine built for this test has it, so that no other one can be linked.
        ludii_engine_for_testing()
        let folder = folder
        do {
            let pack = try await Task.detached {
                guard let url = Bundle.main.url(forResource: "pack", withExtension: "json") else {
                    throw Refusal("The games are missing from this build")
                }
                return try TestPack(folder: folder, pack: Data(contentsOf: url, options: .mappedIfSafe))
            }.value
            guard case .hello(let hello) = try await client.send(.hello), hello.games == pack.games
            else { throw Refusal("The test pack counts another number of games. Write it again") }
            if let fault = request.fault, pack.broken(by: fault) == nil {
                throw Refusal("No recording can be broken in this way")
            }
            header = Report.Header(
                tests: pack.tests, build: Self.build, fault: request.fault?.rawValue)
            if request.reset { try? FileManager.default.removeItem(at: reportURL) }
            self.pack = pack
            try count()
            if request.run { start() }
        } catch {
            phase = .refused(error.localizedDescription)
            giveUp(error.localizedDescription)
        }
    }

    /// Ends an app that the command line runs, which cannot go on.
    private func giveUp(_ why: String) {
        guard request.exit else { return }
        print("The test cannot run: \(why)")
        Foundation.exit(1)
    }

    /// Counts from the report alone.
    private func count() throws {
        guard let pack, let header else { return }
        let earlier = try Report.read(reportURL, header: header)
        var tally = Tally(pack)
        for outcome in earlier.done { tally.add(outcome) }
        self.tally = tally
        let done = Set(earlier.done.map(\.key))
        let share = pack.share(of: request.part, in: request.parts)
        phase = share.allSatisfy { done.contains(pack.entries[$0].key) } ? .done : .stopped
    }

    func deleteReport() {
        guard !running else { return }
        do {
            try FileManager.default.removeItem(at: reportURL)
            trouble = nil
            try count()
        } catch {
            trouble = error.localizedDescription
        }
    }

    var running: Bool { phase == .running || phase == .cooling }

    /// The screen that the test paints for, as the screen of this test reports it.
    var screen = TestScreen(size: CGSize(width: 390, height: 763))

    func start() {
        guard pack != nil, !running else { return }
        phase = .running
        trouble = nil
        keepAwake(true)
        let before = (task, stopping)
        task = Task {
            await before.0?.value
            await before.1?.value
            guard !Task.isCancelled else { return }
            do {
                try await run()
            } catch is CancellationError {
                return
            } catch {
                trouble = "The test stopped: \(error.localizedDescription)"
                abandon()
                phase = .stopped
            }
            finished()
        }
    }

    /// Stops at once. The recording that was running starts again the next time.
    func stop() {
        guard running else { return }
        task?.cancel()
        abandon()
        current = nil
        report = nil
        phase = .stopped
        keepAwake(false)
        stopping = Task { await client.stop() }
    }

    /// Notes in the report that the running recording was stopped, and did not end the app.
    private func abandon() {
        if let open { try? report?.abandon(open) }
        open = nil
    }

    /// The system is about to suspend or end the app.
    func suspend() {
        if running { suspended = true }
        stop()
    }

    /// The app is in front again.
    func resume() {
        if suspended { start() }
        suspended = false
    }

    private func finished() {
        current = nil
        report = nil
        keepAwake(false)
        task = nil
        guard phase == .done else { return giveUp(trouble ?? "it stopped") }
        guard request.exit else { return }
        // The command line waits for this.
        let marker = reportURL.deletingLastPathComponent()
            .appending(path: "done-\(request.part)")
        try? Data().write(to: marker)
        Foundation.exit(0)
    }

    private func keepAwake(_ awake: Bool) {
        UIApplication.shared.isIdleTimerDisabled = awake
    }

    /// Waits until everything asked for has been done. For tests.
    func settle() async {
        await task?.value
    }

    private func run() async throws {
        guard let pack, let header else { return }
        let (report, earlier) = try Report.open(reportURL, header: header)
        self.report = report
        var tally = Tally(pack)
        for outcome in earlier.done { tally.add(outcome) }
        self.tally = tally
        let done = Set(earlier.done.map(\.key))
        let todo = pack.share(of: request.part, in: request.parts)
            .filter { !done.contains(pack.entries[$0].key) }
        let broken = request.fault.flatMap(pack.broken(by:))
        let screen = screen
        let player = RecordingPlayer(
            client: client, measure: TableMeasure(screen), easel: Easel(screen))

        // The longer a line, the longer its recording takes, roughly.
        var bytesLeft = todo.reduce(0) { $0 + pack.entries[$1].length }
        var bytesDone = 0
        let began = ContinuousClock.now
        for index in todo {
            try Task.checkCancellation()
            let entry = pack.entries[index]
            current = entry.key
            move = 0
            let started = ContinuousClock.now
            var turns = 0
            var outcome: Outcome
            if earlier.hasCrashed(entry.key) {
                outcome = .failed(entry.key, "the app has ended twice while this recording ran")
            } else {
                var test = try pack.test(entry)
                if index == broken, let fault = request.fault { test.put(fault) }
                turns = test.turns.count
                moves = turns
                try report.start(entry.key)
                open = entry.key
                var shown = ContinuousClock.now
                outcome = try await player.play(
                    test, losingDrawings: index == broken && request.fault == .drawing
                ) { number in
                    try await coolDown()
                    // The screen is redrawn no more often than someone can read it.
                    if ContinuousClock.now - shown > .seconds(0.5) {
                        move = number
                        shown = .now
                    }
                }
            }
            // Nothing is written for a recording that was stopped.
            try Task.checkCancellation()
            try report.append(outcome)
            open = nil
            // For whoever watches the console, to see what takes long and whether memory grows.
            let took = (ContinuousClock.now - started) / .seconds(1)
            print("ran \(turns) turns in \(took) s, \(Self.memory >> 20) MB: \(entry.key.game)")
            tally.add(outcome)
            self.tally = tally
            bytesDone += entry.length
            bytesLeft -= entry.length
            left = (ContinuousClock.now - began) / .seconds(1)
                * Double(bytesLeft) / Double(max(bytesDone, 1))
        }
        phase = .done
    }

    /// Waits while the phone is too hot, rather than let the system slow it down or end the app.
    private func coolDown() async throws {
        while [.serious, .critical].contains(ProcessInfo.processInfo.thermalState) {
            phase = .cooling
            try await Task.sleep(for: .seconds(10))
        }
        if phase == .cooling { phase = .running }
    }

    /// The memory that the system counts against the app, in bytes.
    private static var memory: UInt64 {
        var info = task_vm_info_data_t()
        var count = mach_msg_type_number_t(
            MemoryLayout<task_vm_info_data_t>.size / MemoryLayout<integer_t>.size)
        let result = withUnsafeMutablePointer(to: &info) {
            $0.withMemoryRebound(to: integer_t.self, capacity: Int(count)) {
                task_info(mach_task_self_, task_flavor_t(TASK_VM_INFO), $0, &count)
            }
        }
        return result == KERN_SUCCESS ? info.phys_footprint : 0
    }

    /// Changes whenever the engine or the app does: the identifier that the linker gives the
    /// program, which signing it again leaves as it is.
    static let build: String = {
        for image in 0..<_dyld_image_count() {
            guard let header = _dyld_get_image_header(image), header.pointee.filetype == MH_EXECUTE
            else { continue }
            var command = UnsafeRawPointer(header) + MemoryLayout<mach_header_64>.size
            for _ in 0..<header.pointee.ncmds {
                let load = command.load(as: load_command.self)
                if load.cmd == LC_UUID {
                    let uuid = command.load(as: uuid_command.self).uuid
                    return withUnsafeBytes(of: uuid) { Fingerprint(of: $0).text }
                }
                command += Int(load.cmdsize)
            }
        }
        // Without one the report is started again every time the app starts.
        return Fingerprint(of: UUID().uuidString.utf8).text
    }()
}
#endif
