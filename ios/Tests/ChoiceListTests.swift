import Foundation
import Testing

@testable import LudiiPlayer

/// Passing, swapping, promoting and removing are offered to the player, and none is done for them.
@MainActor struct ChoiceListTests {
    private func start(_ rules: String) async throws -> TableModel {
        let text = """
            (game "Choices" (players 2)
                (equipment {(board (square 3)) (piece "Disc" Each) (piece "Queen" Each) (piece "Rook" Each)})
                (rules \(rules) (end (if (is Full) (result Mover Win)))))
            """
        return try await table(own("Choices", text))
    }

    private func labels(_ table: TableModel) -> [String] {
        table.view?.choices.map(\.label) ?? []
    }

    private func pieces(_ table: TableModel) -> [String] {
        table.board?.spots.map { $0.label }.filter { $0.contains("Player") } ?? []
    }

    @Test func passingIsOfferedEvenWhenItIsAllThereIs() async throws {
        let table = try await start("(play (move Pass))")
        #expect(labels(table) == ["Pass"] && table.view?.decisions == 0)
        table.play(try #require(table.view?.choices.first))
        await table.settle()
        #expect(table.view?.decisions == 1)
        await table.delete()
    }

    @Test func theSwapIsOffered() async throws {
        let table = try await start("(meta (swap)) (play (move Add (to (sites Empty))))")
        try await table.moveOnce()
        #expect(labels(table) == ["Swap sides"])
        #expect(!table.openSpots.isEmpty && table.view?.decisions == 1)
        await table.delete()
    }

    @Test func eachPromotionIsNamed() async throws {
        let table = try await start(
            """
            (start (place "Disc1" 0))
            (play (move Promote 0 (piece {"Queen1" "Rook1"}) P1))
            """)
        let piece = try #require(table.openSpots.first)
        await table.pickAndSettle(piece)
        #expect(labels(table) == ["Promote to queen", "Promote to rook"])
        #expect(table.view?.decisions == 0)
        table.play(try #require(table.view?.choices.last))
        await table.settle()
        #expect(pieces(table) == ["Player 1 rook on A1"])
        await table.delete()
    }

    @Test func aPieceIsRemovedOnlyWhenItIsTouched() async throws {
        let table = try await start(
            """
            (start (place "Disc1" 0))
            (play (move Remove (sites Occupied by:All)))
            """)
        #expect(table.openSpots.count == 1 && table.view?.decisions == 0)
        #expect(pieces(table) == ["Player 1 disc on A1"])
        await table.pickAndSettle(try #require(table.openSpots.first))
        #expect(pieces(table).isEmpty && table.view?.decisions == 1)
        await table.delete()
    }
}
