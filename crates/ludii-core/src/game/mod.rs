//! A game: its equipment and its rules.

mod carried;
mod compile;
mod display;
mod flags;
mod gaps;
mod matches;
mod meta;
mod start;
mod storage;
#[cfg(test)]
mod tests;
mod turn;

use std::sync::Arc;

pub use carried::{Carried, Meaning};
pub(crate) use compile::{ModeOf, PlayRule};
pub use display::{Shown, ShownNumber};
pub use flags::{Flags, players};
pub use matches::{Match, MatchTrial, RoundName};
pub use turn::Trial;

use crate::board::Relation;
use crate::direction::Direction;
use crate::equipment::Equipment;
use crate::play::DiceSet;
use crate::rules::{End, Hints, Map, Mode, Moves, NamedRegion, Phase, Repetition, Start};
use crate::site::SiteType;
use crate::state::Layout;

/// Everything about a game that never changes while it is played.
#[derive(Clone, Debug)]
pub struct Game {
    /// What it is played with.
    pub equipment: Arc<Equipment>,
    /// How the position is stored.
    pub layout: Arc<Layout>,
    /// How players take turns.
    pub mode: Mode,
    /// The kind of site that rules mean when they do not say.
    pub default_site: SiteType,
    /// The dice.
    pub dice: DiceSet,
    /// The side that each player looks from, if the author gave one. Nobody comes first.
    pub facing: Vec<Option<Direction>>,
    /// The parts of the board that have a name or an owner.
    pub regions: Vec<NamedRegion>,
    /// The numbers that a puzzle shows.
    pub hints: Hints,
    /// Tables that lead from one number to another.
    pub maps: Vec<Map>,
    /// Which neighbours count as one step apart when rules ask how far sites are, if any rule does.
    pub step_relation: Option<Relation>,
    /// How each component moves, if it has a rule of its own.
    pub piece_moves: Vec<Option<Moves>>,
    /// The phases. There is always at least one.
    pub phases: Vec<Phase>,
    /// How the game is set up.
    pub start: Start,
    /// How the game ends in any phase.
    pub end: Option<End>,
    /// Rules that apply to every move.
    pub meta: Meta,
    /// Which earlier positions the rules need to know about.
    pub history: History,
    /// What the rules need, as Java works it out.
    pub flags: Flags,
    /// What the rules do with the local state of pieces.
    pub states: Carried,
    /// What the rules do with the value of pieces.
    pub values: Carried,
    /// Whether chance plays a part, so that legal moves use up random numbers.
    pub random: bool,
    /// Whether the game is drawn once everyone passes.
    pub pass_ends: bool,
    /// How many turns each player gets.
    pub turn_limit: i32,
    /// How many moves the game may take.
    pub move_limit: i32,
    /// How often each rule came into effect.
    #[cfg(feature = "watch")]
    pub probes: Vec<Arc<crate::rules::Probe>>,
}

/// Rules that apply to every move.
#[derive(Clone, Debug, Default)]
pub struct Meta {
    /// The last player can take over the first move instead of moving.
    pub swap: bool,
    /// Which positions no move may repeat.
    pub no_repeat: Option<Repetition>,
    /// No piece that holds up two others can be taken away.
    pub pin: bool,
    /// No piece can be put on top of the stack that it comes from.
    pub no_stack_on: bool,
    /// Moves that are the only ones to their site are made at once.
    pub automove: bool,
    /// Pieces fall into gaps below them.
    pub gravity: bool,
}

/// Which earlier positions are kept.
#[derive(Clone, Copy, Debug, Default)]
pub struct History {
    /// Positions of the whole game.
    pub positional: bool,
    /// Positions of the whole game, with whose turn it was and so on.
    pub situational: bool,
    /// Positions of this turn.
    pub positional_in_turn: bool,
    /// Positions of this turn, with whose turn it was and so on.
    pub situational_in_turn: bool,
    /// Positions after every single move.
    pub cycles: bool,
}

impl History {
    /// What Java keeps of the position that a game starts with.
    fn at_start(self) -> Self {
        let Self { positional, positional_in_turn, .. } = self;
        Self { positional, positional_in_turn, ..Self::default() }
    }
}
