//! A game in progress: moves, turns and results.

mod action;
mod change;
mod log;
mod made;
mod moves;
pub mod notation;
mod shift;
mod standing;
mod take_back;
mod turn;

pub use action::{Action, Effect, Place, Shift};
pub use change::{DiceSet, Play, StartNumbers, Tally};
pub use log::Log;
pub(crate) use made::Made;
pub use moves::Move;
pub use standing::{Ending, Outcome, Standing, Verdict};
pub(crate) use take_back::Notes;
