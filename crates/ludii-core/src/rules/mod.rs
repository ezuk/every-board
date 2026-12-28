//! The rules of a game: values that can be evaluated against a position.

mod build;
mod census;
mod condition;
mod context;
mod directions;
mod end;
mod float;
mod groups;
mod hints;
mod int;
mod kept;
mod moves;
mod named;
mod numbers;
mod phase;
mod range;
mod rehearsal;
mod role;
mod sites;
mod start;
mod steps;
#[cfg(test)]
mod tests;
mod traces;
mod walk;
mod watch;
mod words;

pub(crate) use build::{Args, Build, Builder, Result};
pub use census::Census;
pub(crate) use condition::is_attacked;
pub use condition::{Bool, Comparison};
pub use context::{Context, Vars};
pub use directions::{Directions, View};
pub use end::End;
pub use float::Float;
pub use hints::{Hint, Hints};
pub use int::{Int, Var};
pub(crate) use moves::Satisfy;
pub use moves::{Moves, Then};
pub use named::{Map, NamedRegion};
pub use numbers::{Ends, Numbers};
pub use phase::{NextPhase, Phase};
pub use range::Range;
pub use role::{Role, Who};
pub use sites::Sites;
pub use start::{Needs, Start};
pub(crate) use traces::leaves_traces;
#[cfg(feature = "watch")]
pub use watch::Probe;
pub use watch::{Probes, Watched};
pub use words::*;
