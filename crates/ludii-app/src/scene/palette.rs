//! The colours used where a game does not name its own.

use super::shape::Colour;

/// The spaces of a board, by the number of their colour. Boards that do not alternate use the first.
pub(crate) const CELLS: [Colour; 6] = [
    Colour::hex(0xC6CFB6),
    Colour::hex(0xA7B694),
    Colour::hex(0xD9DECD),
    Colour::hex(0x93A585),
    Colour::hex(0xB6BFA0),
    Colour::hex(0xE4E7DA),
];

/// Lines between spaces and around the board.
pub(crate) const LINES: Colour = Colour::hex(0x6F7F62);

/// The spaces of a chequered board, by the number of their colour.
pub(crate) const CHEQUERS: [Colour; 6] = [
    Colour::hex(0x98A886),
    Colour::hex(0xE0E3D3),
    Colour::hex(0xBDC8AC),
    Colour::hex(0x7F9070),
    Colour::hex(0xCFD6C1),
    Colour::hex(0xECEEE3),
];

/// What boards of lines are drawn on, and the spaces of puzzles.
pub(crate) const PAPER: Colour = Colour::hex(0xF2F1E6);

/// The rim of a sheet of paper.
pub(crate) const PAPER_RIM: Colour = Colour::hex(0xC9CFC0);

/// Wooden boards, such as those of Go and Shogi.
pub(crate) const WOOD: Colour = Colour::hex(0xE4C48A);

/// The warmer wood of a Janggi board.
pub(crate) const AMBER_WOOD: Colour = Colour::hex(0xE6B566);

/// Lines and marks cut into wood.
pub(crate) const GRAIN: Colour = Colour::hex(0x604A2E);

/// The loops of a board with curved tracks around its corners, from the inner one out.
pub(crate) const LOOPS: [Colour; 6] = [
    Colour::hex(0x3F7D50),
    Colour::hex(0xB4532F),
    Colour::hex(0x2F6193),
    Colour::hex(0x8F7A1F),
    Colour::hex(0x7E3F83),
    Colour::hex(0x1F7F80),
];

/// The outline of pieces.
pub(crate) const EDGE: Colour = Colour::hex(0x1B1C1F);

/// The outline and details of a dark piece, visible both on it and on a pale board.
pub(crate) const PALE: Colour = Colour::hex(0x8F929B);

/// Dice and dominoes of everybody, and writing on dark signs.
pub(crate) const IVORY: Colour = Colour::hex(0xFBF9F3);

/// The sign that holds the number of pieces on a site.
pub(crate) const BADGE: Colour = Colour::hex(0x26282E);

/// Flat dice of bone or wood, and the colours of the marks on them.
pub(crate) const BONE: Colour = Colour::hex(0xF0E6CD);
pub(crate) const RED: Colour = Colour::hex(0xB3261E);
pub(crate) const GREEN: Colour = Colour::hex(0x1F7A3D);

/// What a player writes into a puzzle.
pub(crate) const PEN: Colour = Colour::hex(0x2456A6);

/// Something whose owner may not be shown, or that belongs to nobody.
pub(crate) const NOBODY: Colour = Colour::hex(0x9A9CA3);

/// The players in order, with the same hues as in Java because rules sometimes name them.
/// Nobody comes first and everybody last.
const PLAYERS: [Colour; 18] = [
    NOBODY,
    Colour::hex(0xFBF9F3),
    Colour::hex(0x33353B),
    Colour::hex(0xC23A32),
    Colour::hex(0x3C9150),
    Colour::hex(0x2F5FB3),
    Colour::hex(0x9C3FA6),
    Colour::hex(0x2BA3A8),
    Colour::hex(0xEE9A2B),
    Colour::hex(0xF3E48A),
    Colour::hex(0x98C8EE),
    Colour::hex(0xF09BC2),
    Colour::hex(0xBFA0E6),
    Colour::hex(0xEFC59B),
    Colour::hex(0x9CC63B),
    Colour::hex(0xF1CB2E),
    Colour::hex(0xE4682A),
    Colour::hex(0xF1EFE8),
];

/// The colour of a player. Numbers above `players` stand for everybody.
pub(crate) fn player(number: i32, players: i32) -> Colour {
    match usize::try_from(number) {
        Ok(number) if number <= players as usize && number < 17 => PLAYERS[number],
        Ok(_) => PLAYERS[17],
        Err(_) => NOBODY,
    }
}
