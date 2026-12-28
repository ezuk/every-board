//! Names that people expect the language to have, and what it says instead.

/// What the language says instead of some names that it does not know.
#[derive(Debug)]
pub struct Instead {
    /// The names, in small letters.
    pub names: &'static [&'static str],
    /// What to do, as a sentence that an example completes.
    pub advice: &'static str,
    /// An example that can be used as it is.
    pub example: &'static str,
    /// Where the example can be written.
    pub place: Place,
}

/// Where something can be written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// After `(play`, as the moves of a turn.
    Play,
    /// In a piece, as the moves that it makes.
    Piece,
    /// In the `(apply ...)` of a move, as what else it does.
    Effect,
    /// In the condition of an `(if ...)`.
    Condition,
    /// In `(end (if <a condition> ...))`, as what happens then.
    Result,
    /// In `(end ...)`, as a whole ending.
    Ending,
    /// Wherever a set of sites is wanted.
    Sites,
    /// Wherever a number is wanted.
    Number,
    /// In the list of `(equipment ...)`.
    Equipment,
    /// As the shape in `(board ...)`.
    Board,
    /// In `(rules ...)`, before everything else.
    Meta,
}

/// All of them.
pub const INSTEAD: &[Instead] = &[
    Instead {
        names: &["capture", "captures", "kill", "eat", "destroy"],
        advice: "A piece is taken with (remove ...) among the effects of a move",
        example: "(remove (to))",
        place: Place::Effect,
    },
    Instead {
        names: &["jump", "jumpover", "hopover"],
        advice: "A move over a piece is (move Hop ...)",
        example: "(move Hop (between if:(is Enemy (who at:(between))) (apply (remove (between)))) \
                  (to if:(is Empty (to))))",
        place: Place::Piece,
    },
    Instead {
        names: &["drop", "put", "placepiece", "addpiece"],
        advice: "A piece from outside is put on the board with (move Add ...)",
        example: "(move Add (to (sites Empty)))",
        place: Place::Play,
    },
    Instead {
        names: &["movepiece", "movepieces", "allpieces"],
        advice: "(forEach Piece) makes the moves that the pieces of the player to move have in \
                 (piece ...)",
        example: "(forEach Piece)",
        place: Place::Play,
    },
    Instead {
        names: &["else", "elseif", "ifelse", "elif", "when", "cond", "switch"],
        advice: "What happens otherwise is the third part of (if ...)",
        example: "(if (is Even (count Moves)) (move Add (to (sites Empty))) (move Pass))",
        place: Place::Play,
    },
    Instead {
        names: &["==", "===", "eq", "same"],
        advice: "Two numbers are the same if (= ...)",
        example: "(= (count Moves) 5)",
        place: Place::Condition,
    },
    Instead {
        names: &["&&", "&"],
        advice: "Two conditions are true together with (and ...)",
        example: "(and (is Empty (to)) (is Even (to)))",
        place: Place::Condition,
    },
    Instead {
        names: &["||", "|"],
        advice: "One of two conditions is true with (or ...)",
        example: "(or (is Empty (to)) (is Even (to)))",
        place: Place::Condition,
    },
    Instead {
        names: &["unless"],
        advice: "The opposite of a condition is (not ...)",
        example: "(not (is Empty (to)))",
        place: Place::Condition,
    },
    Instead {
        names: &["extraturn", "anotherturn", "playagain", "again"],
        advice: "Another move for the same player is (moveAgain)",
        example: "(moveAgain)",
        place: Place::Effect,
    },
    Instead {
        names: &["win", "wins", "winner", "victory", "won"],
        advice: "Somebody wins with (result ... Win)",
        example: "(result Mover Win)",
        place: Place::Result,
    },
    Instead {
        names: &["lose", "loses", "loser", "loss", "lost", "defeat"],
        advice: "Somebody loses with (result ... Loss)",
        example: "(result Mover Loss)",
        place: Place::Result,
    },
    Instead {
        names: &["draw", "tie", "drawn"],
        advice: "Nobody wins with (result ... Draw)",
        example: "(result Mover Draw)",
        place: Place::Result,
    },
    Instead {
        names: &["line", "inarow", "inline", "nrow"],
        advice: "Some pieces of the mover in a row are (is Line ...)",
        example: "(is Line 3)",
        place: Place::Condition,
    },
    Instead {
        names: &["connected", "connect", "connects", "connection"],
        advice: "Regions that a group of the mover joins are in (is Connected ...)",
        example: "(is Connected {(sites Side N) (sites Side S)})",
        place: Place::Condition,
    },
    Instead {
        names: &["empty", "vacant", "free"],
        advice: "A site without a piece is (is Empty ...), and all of them are (sites Empty)",
        example: "(is Empty (to))",
        place: Place::Condition,
    },
    Instead {
        names: &["occupied"],
        advice: "A site with a piece is (is Occupied ...)",
        example: "(is Occupied (to))",
        place: Place::Condition,
    },
    Instead {
        names: &["enemy", "opponent", "foe"],
        advice: "Whether a piece belongs to an opponent is asked about its owner",
        example: "(is Enemy (who at:(to)))",
        place: Place::Condition,
    },
    Instead {
        names: &["friend", "friendly", "own", "ally"],
        advice: "Whether a piece belongs to the mover is asked about its owner",
        example: "(is Friend (who at:(to)))",
        place: Place::Condition,
    },
    Instead {
        names: &["owner", "ownerof"],
        advice: "The owner of the piece on a site is (who at:...)",
        example: "(who at:(to))",
        place: Place::Number,
    },
    Instead {
        names: &["blocked", "stalemate", "cannotmove", "stuck"],
        advice: "A player who cannot move is (no Moves ...)",
        example: "(no Moves Next)",
        place: Place::Condition,
    },
    Instead {
        names: &["check", "incheck", "threatened", "attacked", "threat"],
        advice: "A piece that could be taken is (is Threatened ...)",
        example: "(is Threatened (id \"King\" Next))",
        place: Place::Condition,
    },
    Instead {
        names: &["checkmate", "mate"],
        advice: "There is a ready-made ending for this",
        example: "(\"Checkmate\" \"King\")",
        place: Place::Ending,
    },
    Instead {
        names: &["scoring", "points", "addpoints", "givepoints", "increasescore"],
        advice: "Points are given with (addScore ...), and (byScore) ends the game for the player \
                 with the most",
        example: "(addScore Mover 1)",
        place: Place::Effect,
    },
    Instead {
        names: &["adjacent", "neighbours", "neighbors", "neighbour", "neighbor", "around"],
        advice: "The sites next to one are (sites Around ...)",
        example: "(sites Around (centrePoint))",
        place: Place::Sites,
    },
    Instead {
        names: &["corners", "corner"],
        advice: "The corners of the board are (sites Corners)",
        example: "(sites Corners)",
        place: Place::Sites,
    },
    Instead {
        names: &["center", "centre", "middle"],
        advice: "The middle of the board is (sites Centre), or (centrePoint) as one site",
        example: "(sites Centre)",
        place: Place::Sites,
    },
    Instead {
        names: &["both", "everyone", "everybody", "allplayers", "anyplayer"],
        advice: "A piece that every player has belongs to Each",
        example: "(piece \"Pawn\" Each)",
        place: Place::Equipment,
    },
    Instead {
        names: &["player1", "player2", "white", "black", "red", "blue", "first", "second"],
        advice: "Players are called P1, P2 and so on, in the order of their turns",
        example: "(result P1 Win)",
        place: Place::Result,
    },
    Instead {
        names: &["north", "south", "east", "west", "up", "down"],
        advice: "Directions are N, E, S, W and NE, or Forward and FL as the player sees it",
        example: "(move Step N (to if:(is Empty (to))))",
        place: Place::Piece,
    },
    Instead {
        names: &["grid", "squareboard", "chessboard", "checkerboard"],
        advice: "A board of squares is (square <rows>) or (rectangle <rows> <columns>)",
        example: "(rectangle 5 6)",
        place: Place::Board,
    },
    Instead {
        names: &["hexagon", "hexgrid", "hexagonal"],
        advice: "A board of hexagons is (hex <cells on a side>)",
        example: "(hex 4)",
        place: Place::Board,
    },
    Instead {
        names: &["swaprule", "pierule", "pie"],
        advice: "That the second player may take over the first move is a rule for the whole game",
        example: "(meta (swap))",
        place: Place::Meta,
    },
    Instead {
        names: &["turns", "turn", "alternate", "turnorder"],
        advice: "Players take turns without a rule for it. Only the opposite needs one",
        example: "(moveAgain)",
        place: Place::Effect,
    },
];

/// What to write instead of a name that the language does not know.
pub(super) fn instead(name: &str) -> Option<&'static Instead> {
    let name = name.to_ascii_lowercase();
    INSTEAD.iter().find(|instead| instead.names.contains(&name.as_str()))
}
