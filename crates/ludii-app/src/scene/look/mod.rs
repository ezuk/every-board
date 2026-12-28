//! What the author asks for in the `(graphics ...)` part of a game.
//!
//! Each group of settings is read once, when the game is loaded, into typed values. Settings that say
//! nothing to us are left alone: a game with a setting we do not know can still be played.

mod board;
mod colour;
mod holes;
mod marks;
mod piece;
mod player;

use ludii_core::game::Game;
use ludii_core::language::{Arg, Call};

pub(crate) use board::{BoardLook, BoardPart, BoardStyle, Ground, LineStyle, Lines, Side};
pub(crate) use holes::HoleShape;
use holes::Holes;
use marks::MarkLook;
pub(crate) use marks::{Curve, Line, RegionColour, Symbol, Weight, When, Which};
use piece::PieceLook;
pub(crate) use piece::{
    Colours, Column, Corner, Layer, Number, SCALE, Stack, StackShape, Style, Subject,
};
use player::Players;

use super::dye::World;

/// Everything an author has asked for about how a game looks.
#[derive(Clone, Debug, Default)]
pub struct Look {
    /// The world of colours that it is in.
    pub(crate) world: World,
    /// The board.
    pub(crate) board: BoardLook,
    /// The players.
    pub(crate) players: Players,
    /// The pieces and their stacks.
    pub(crate) pieces: PieceLook,
    /// The holes of a mancala board.
    pub(crate) holes: Holes,
    /// What else is drawn on the board.
    pub(crate) marks: MarkLook,
}

impl Look {
    /// Whether the author wants the board itself to be left out.
    pub fn hides_board(&self) -> bool {
        self.board.hidden()
    }

    /// Whether the author wants pieces to lie on one another somewhere, as they would on a table.
    pub fn nests_pieces(&self) -> bool {
        self.pieces.nests()
    }

    /// Reads the settings of a game from its metadata.
    pub fn new(metadata: Option<&Call>, game: &Game) -> Self {
        let players = game.layout.features().players as i32;
        let world = World::new(metadata);
        let mut look = Self { world, players: Players::new(players), ..Self::default() };
        for item in items(metadata) {
            match (item.name(), item.word()) {
                ("Show", "Piece") => look.pieces.read_number(item, players),
                ("No", "DicePips") => {
                    look.pieces.numbers_on_dice = *item.arg("value") != Arg::Bool(false);
                }
                ("Show", _) => {
                    look.board.read(item);
                    look.holes.read(item);
                    look.marks.read_show(item, game);
                }
                ("Board" | "No", _) => look.board.read(item),
                ("Region", _) => look.marks.read_region(item, game),
                ("Player", _) => look.players.read(item),
                ("Piece", _) => look.pieces.read(item, players),
                ("StackType", _) => look.pieces.read_stack(item, players),
                ("HiddenImage", _) => {
                    if let Arg::Text(image) = item.arg("image") {
                        look.pieces.hidden = Some(image.clone());
                    }
                }
                _ => {}
            }
        }
        look
    }
}

/// The settings, in the order the author wrote them.
fn items(metadata: Option<&Call>) -> impl Iterator<Item = &Call> {
    let graphics = metadata.and_then(|metadata| metadata.arg("graphics").call());
    graphics.into_iter().flat_map(|graphics| &graphics.args).flat_map(|arg| match arg {
        Arg::List(items) => items.iter().filter_map(Arg::call).collect::<Vec<_>>(),
        Arg::Call(item) => vec![item],
        _ => vec![],
    })
}

/// One of a set of words, as one of our values.
fn word<T: TryFrom<&'static str>>(arg: &Arg) -> Option<T> {
    match arg {
        Arg::Word(word) => T::try_from(word.name).ok(),
        _ => None,
    }
}
