//! Everything on and around a board that is neither the board itself nor a piece.

mod decor;
mod gaps;
mod pictures;
mod play;

pub(super) use decor::{Decor, checked, costs, decisive, line_width};
pub(super) use gaps::open;
pub(super) use play::{CORNERS, DOT, HIDDEN, Mark, RING, ROUND, WRITING, draw, taken};
