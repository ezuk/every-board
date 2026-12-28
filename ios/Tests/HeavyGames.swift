import Foundation

/// Games made to take long, so that stopping them can be tried.
enum HeavyGames {
    /// Every definition uses the next one and is followed by a long line, four hundred times over.
    /// Writing that out takes longer than anyone would wait.
    static let endlessText = "(game \"Endless Text\" (\"D0\"))" + definitions(400)

    /// The same with so few of them that it is read in a moment, but not at once. The long lines are
    /// not words of the language.
    static let longText = "(game \"Second\" (players 2) (\"D0\"))" + definitions(40)
        + "(define \"D40\" {})"

    private static func definitions(_ count: Int) -> String {
        let line = String(repeating: "x ", count: 1000)
        return (0..<count).map { "(define \"D\($0)\" { (\"D\($0 + 1)\") \(line)})" }.joined()
    }

    /// Setting it up means listing the first moves, which never ends.
    static let endlessSetup = """
        (game "Endless Setup" (players 2)
            (equipment {(board (square 3)) (piece "Disc" Each)})
            (rules
                (play (forEach Value min:0 max:100000 (forEach Value min:0 max:100000
                    (move Add (to (sites Empty) if:False)))))
                (end (if (is Full) (result Mover Win)))))
        """

    /// Every turn takes a moment, so that playing many of them again takes long.
    static let slowTurns = """
        (game "Slow Turns" (players 2)
            (equipment {(board (square 19)) (piece "Disc" Each)})
            (rules
                (play (or
                    (forEach Value min:0 max:20000 (move Add (to (sites Empty) if:False)))
                    (move Add (to (sites Empty)))))
                (end (if (is Full) (result Mover Win)))))
        """
}
