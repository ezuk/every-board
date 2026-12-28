// The smallest Swift program that plays a game: the engine against itself, printed as text.
//
// Run from the top of the repository:
//   tools/build.sh ios-sim
//   swift run --package-path examples/swift ferry fixtures/games/Ferry.lud
import Foundation
import LudiiEngine

/// Starts without any games. The iPhone app gives the file with all games here.
let engine = EngineClient(pack: {
    Data(#"{"version": 1, "origin": "none", "definitions": [], "games": []}"#.utf8)
})

do {
    guard CommandLine.arguments.count > 1 else {
        throw Problem(kind: .request, message: "Give a .lud file")
    }
    let path = CommandLine.arguments[1]
    let file = TextFile(name: path, text: try String(contentsOfFile: path, encoding: .utf8))
    var result = try await engine.send(
        .open(
            game: .own(file: file, definitions: []), options: [], ruleset: nil,
            seats: [.computer, .computer], seed: randomSeed()))
    var session = 0
    while true {
        if case .view(let number, _, let view) = result {
            session = number
            print(view.status)
            if view.over { break }
        }
        result = try await engine.send(
            .think(Which(session: session), seed: randomSeed(), work: 100_000, finish: true))
    }
} catch {
    print(error.localizedDescription)
    exit(1)
}
