import Foundation
import LudiiC

/// The Rust engine on a thread of its own, which carries out one command at a time.
///
/// Rules of large games recurse deeply, so the thread has a large stack.
final class EngineThread: @unchecked Sendable {
    static let stackSize = 64 << 20

    /// Guards everything below, and wakes the thread when there is work.
    private let condition = NSCondition()
    private var queue: [Job] = []
    /// What is being carried out, until it has an answer.
    private var current: Job?
    private var closing = false
    /// Set while the engine exists, so that `stop` can reach it from another thread.
    private var engine: OpaquePointer?

    private struct Job {
        let request: Data
        /// Who asked, if they may want to stop it.
        let owner: UUID?
        let reply: CheckedContinuation<Data, any Error>
    }

    /// Why the engine could not be started or asked.
    struct Failure: LocalizedError {
        let message: String
        var errorDescription: String? { message }
    }

    /// Starts the thread. It reads the pack with all games before the first command.
    init(pack: @escaping @Sendable () throws -> Data) {
        let thread = Thread { self.run(pack) }
        thread.stackSize = Self.stackSize
        thread.name = "Ludii engine"
        thread.qualityOfService = .userInitiated
        thread.start()
    }

    /// Sends a command and waits for the answer, behind the commands sent before.
    func answer(_ request: Data, for owner: UUID? = nil) async throws -> Data {
        try await withCheckedThrowingContinuation { reply in
            condition.lock()
            defer { condition.unlock() }
            if closing {
                reply.resume(throwing: Failure(message: "The engine has been closed"))
                return
            }
            queue.append(Job(request: request, owner: owner, reply: reply))
            condition.signal()
        }
    }

    /// Stops the command that is being carried out. Does nothing between commands.
    func stop() {
        condition.lock()
        defer { condition.unlock() }
        if let engine { ludii_engine_stop(engine) }
    }

    /// Stops the command that is being carried out if `owner` asked for it. Says whether anything of
    /// theirs is left.
    func stop(_ owner: UUID) -> Bool {
        condition.lock()
        defer { condition.unlock() }
        guard current?.owner == owner else { return queue.contains { $0.owner == owner } }
        if let engine { ludii_engine_stop(engine) }
        return true
    }

    /// Ends the thread after what it is doing now. Commands that wait are refused.
    func close() {
        condition.lock()
        closing = true
        if let engine { ludii_engine_stop(engine) }
        condition.signal()
        condition.unlock()
    }

    /// Ends the thread, and refuses every command without waiting for one that will not stop.
    func abandon() {
        close()
        let left = condition.withLock {
            defer { (current, queue) = (nil, []) }
            return [current].compactMap(\.self) + queue
        }
        left.forEach { $0.reply.resume(throwing: Failure(message: "The engine does not answer")) }
    }

    /// Answers what is being carried out, unless that has been given up.
    private func finish(with result: Result<Data, any Error>) {
        let job = condition.withLock {
            defer { current = nil }
            return current
        }
        job?.reply.resume(with: result)
    }

    private func run(_ pack: () throws -> Data) {
        let started = Result { try Self.start(pack()) }
        if case .success(let engine) = started {
            condition.withLock { self.engine = engine }
        }
        while let job = next() {
            finish(with: started.map { Self.ask($0, job.request) })
        }
        condition.withLock {
            ludii_engine_free(engine)
            engine = nil
        }
    }

    /// Waits for the next command. Nothing once the engine is closing.
    private func next() -> Job? {
        condition.lock()
        defer { condition.unlock() }
        while queue.isEmpty && !closing { condition.wait() }
        if closing {
            let refused = Failure(message: "The engine has been closed")
            queue.forEach { $0.reply.resume(throwing: refused) }
            queue = []
            return nil
        }
        let job = queue.removeFirst()
        current = job
        return job
    }

    private static func start(_ pack: Data) throws -> OpaquePointer {
        var error = LudiiBytes(start: nil, length: 0)
        let engine = pack.withUnsafeBytes { bytes in
            ludii_engine_new(bytes.bindMemory(to: UInt8.self).baseAddress, bytes.count, &error)
        }
        let message = String(decoding: take(error), as: UTF8.self)
        guard let engine else { throw Failure(message: message) }
        return engine
    }

    private static func ask(_ engine: OpaquePointer, _ request: Data) -> Data {
        take(request.withUnsafeBytes { bytes in
            ludii_engine_answer(engine, bytes.bindMemory(to: UInt8.self).baseAddress, bytes.count)
        })
    }

    /// Copies bytes that the engine returned, and gives them back to it.
    private static func take(_ bytes: LudiiBytes) -> Data {
        defer { ludii_bytes_free(bytes) }
        guard let start = bytes.start else { return Data() }
        return Data(bytes: start, count: bytes.length)
    }
}
