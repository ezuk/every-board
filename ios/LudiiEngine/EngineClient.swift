import Foundation

/// Sends commands to the engine in order and reads the answers.
///
/// If the engine fails, `restart` makes a new one. Its sessions are gone, so the app goes on from
/// its last save.
public actor EngineClient {
    private let pack: @Sendable () throws -> Data
    private var engine: EngineThread
    /// The number of the last command.
    private(set) var last = 0
    private let prepare: PrepareLabel?

    /// `pack` reads the file with all games. `prepare` is given each line of writing in an answer.
    public init(pack: @escaping @Sendable () throws -> Data, prepare: PrepareLabel? = nil) {
        self.pack = pack
        self.prepare = prepare
        engine = EngineThread(pack: pack)
    }

    /// The client of the pack that comes with the app.
    public static func bundled(prepare: PrepareLabel? = nil) -> EngineClient {
        EngineClient(pack: {
            guard let url = Bundle.main.url(forResource: "pack", withExtension: "json") else {
                throw EngineThread.Failure(message: "The games are missing from this build")
            }
            return try Data(contentsOf: url, options: .mappedIfSafe)
        }, prepare: prepare)
    }

    /// Carries out a command. Whatever is wrong with it is thrown as a `Problem`. With an `owner` it
    /// can be stopped without stopping what others have asked for.
    public func send(_ command: Command, for owner: UUID? = nil) async throws -> Payload {
        last += 1
        let number = last
        let request = try JSONEncoder().encode(Request(number: number, command: command))
        let answer: Data
        do {
            answer = try await engine.answer(request, for: owner)
        } catch {
            throw Problem(kind: .broken, message: error.localizedDescription)
        }
        let decoder = JSONDecoder()
        if let prepare { decoder.userInfo[.prepareLabel] = prepare }
        let reply: Reply
        do {
            reply = try decoder.decode(Reply.self, from: answer)
        } catch {
            throw Problem(kind: .broken, message: "The answer cannot be read: \(error)")
        }
        if let result = reply.result, reply.ok, reply.request == number {
            return result
        }
        throw reply.error ?? Problem(kind: .broken, message: "The engine gave no answer")
    }

    /// Stops whatever the engine is doing now.
    public func stop() {
        engine.stop()
    }

    /// Stops everything that `owner` has asked for, also what still waits for its turn.
    public func stop(_ owner: UUID) async {
        while engine.stop(owner) { try? await Task.sleep(for: .milliseconds(10)) }
    }

    /// Replaces the engine with a new one.
    public func restart() {
        engine.close()
        engine = EngineThread(pack: pack)
    }

    /// Replaces an engine that does not answer. What it was asked fails.
    func abandon() {
        engine.abandon()
        engine = EngineThread(pack: pack)
    }

    deinit {
        engine.close()
    }
}
