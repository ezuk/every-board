//! The single changes that moves are made of.

use std::sync::Arc;

use super::Move;
use crate::site::{OFF, SiteType};
use crate::state::Secret;

/// One change to the position.
#[derive(Clone, Debug, PartialEq)]
pub struct Action {
    /// What it does.
    pub effect: Effect,
    /// Whether it is part of what the player chose, rather than something that follows from it.
    pub decision: bool,
}

/// A site, and the level in its stack if one is given.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place {
    /// What kind of site it is.
    pub kind: SiteType,
    /// Its number.
    pub site: i32,
    /// The level, counted from the bottom, or [`OFF`] for the top.
    pub level: i32,
}

/// A piece going from one place to another. Numbers are [`OFF`] when they stay as they are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shift {
    /// Where it leaves.
    pub from: Place,
    /// Where it arrives.
    pub to: Place,
    /// Local state on arrival.
    pub state: i32,
    /// Rotation on arrival.
    pub rotation: i32,
    /// Value on arrival.
    pub value: i32,
    /// Whether the whole stack goes.
    pub stack: bool,
}

/// What an [`Action`] does.
///
/// Numbers are [`OFF`] when they are not given.
#[derive(Clone, Debug, PartialEq)]
#[expect(missing_docs, reason = "the names of the fields say what they are")]
pub enum Effect {
    /// Several changes that were generated together. Moves that were joined can share them.
    Moves(Arc<Move>),

    /// Moves one piece, or a whole stack.
    Shift(Shift),
    /// Moves some of the pieces counted at a site.
    ShiftCount { from: Place, to: Place, count: i32 },
    /// Moves the top pieces of a stack. The levels are the lowest that they leave and reach.
    ShiftLevels { from: Place, to: Place, levels: i32 },
    /// Puts a copy of a piece somewhere else.
    Copy(Shift),
    /// Puts a component somewhere.
    Add { at: Place, what: i32, count: i32, state: i32, rotation: i32, value: i32, stack: bool },
    /// Puts a component into a stack.
    Insert { at: Place, what: i32, state: i32 },
    /// Takes a piece away.
    Remove(Place),
    /// Marks a site of the board to be cleared when the turn ends. The kind of site is a note only.
    RemoveLater { kind: Option<SiteType>, site: i32 },
    /// Turns a piece into another component.
    Promote { at: Place, what: i32 },
    /// Chooses one or two places without changing anything.
    Select { from: Place, to: Option<Place> },

    /// Sets the local state of a site.
    SetState { at: Place, state: i32 },
    /// Sets the value of a site.
    SetValue { at: Place, value: i32 },
    /// Sets the rotation of a site.
    SetRotation { at: Place, rotation: i32 },
    /// Sets how many pieces of a component a site has.
    SetCount { at: Place, what: i32, count: i32 },
    /// Sets the cost of a part of the board.
    SetCost { at: Place, cost: i32 },
    /// Sets the phase of a part of the board.
    SetPhase { at: Place, phase: i32 },
    /// Hides something from a player, or shows it again.
    Hide { secret: Secret, at: Place, player: i32, hidden: bool },

    /// Gives a puzzle site its value.
    Solve { at: Place, value: i32 },
    /// Allows or excludes one value for a puzzle site.
    Toggle { at: Place, value: i32 },
    /// Makes the first `values` values of a puzzle site possible again.
    Reset { at: Place, values: i32 },

    /// Does nothing.
    Pass { forced: bool },
    /// Goes on to the next game of a match.
    NextInstance,
    /// Shows a player a message.
    Note { message: Arc<str>, player: i32 },
    /// Suggests something for the players to vote on.
    Propose { text: Arc<str>, number: i32 },
    /// Votes for a proposal.
    Vote { text: Arc<str>, number: i32 },
    /// Bets an amount.
    Bet { player: i32, amount: i32 },
    /// Two players change places.
    SwapPlayers { first: i32, second: i32 },

    /// Says who moves next.
    SetNextPlayer(i32),
    /// Sets the counter.
    SetCounter(i32),
    /// Sets the temporary value.
    SetTemp(i32),
    /// Sets the pot.
    SetPot(i32),
    /// Marks the next turn as waiting for something, with a value if one is given.
    SetPending(i32),
    /// Sets the trump suit.
    SetTrump(i32),
    /// Sets how much a player has to bet with.
    SetAmount { player: i32, amount: i32 },
    /// Sets a player's score, or adds to it.
    SetScore { player: i32, score: i32, add: bool },
    /// Sets the value attached to a player.
    SetPlayerValue { player: i32, value: i32 },
    /// Puts a player in a team.
    JoinTeam { team: i32, player: i32 },
    /// Sets a named value.
    SetVar { name: Arc<str>, value: i32 },
    /// Adds a value to a list, which may have a name.
    Remember { name: Option<Arc<str>>, value: i32 },
    /// Takes a value off a list, which may have a name.
    Forget { name: Option<Arc<str>>, value: i32 },
    /// Keeps the current position for a later comparison.
    StorePosition,
    /// Records that something has happened to a player.
    Trigger { event: Arc<str>, player: i32 },

    /// Shows the face `state` on the die at `site`.
    RollDie { site: i32, state: i32 },
    /// Uses up a die.
    UseDie { hand: i32, die: i32, site: i32 },
    /// Records whether all dice show the same.
    SetDiceEqual(bool),
}

impl Place {
    /// The top of the site, or the whole site.
    pub fn new(kind: SiteType, site: i32) -> Self {
        Self { kind, site, level: OFF }
    }

    /// One level of the site. Any negative level means the top.
    pub fn at_level(kind: SiteType, site: i32, level: i32) -> Self {
        Self { kind, site, level }
    }

    /// The level that rules can ask for afterwards. It is 0 if none was named.
    pub fn told_level(self) -> i32 {
        if self.level == OFF { 0 } else { self.level }
    }
}

impl Shift {
    /// Moves the top piece and keeps its state, rotation and value.
    pub fn new(from: Place, to: Place) -> Self {
        Self { from, to, state: OFF, rotation: OFF, value: OFF, stack: false }
    }
}

impl Action {
    /// Whether it stands for another whole move.
    pub fn is_nested(&self) -> bool {
        matches!(self.effect, Effect::Moves(_))
    }
}

impl Effect {
    /// Makes this an action that the player did not choose.
    pub fn follows(self) -> Action {
        Action { effect: self, decision: false }
    }

    /// Makes this an action that the player chose.
    pub fn chosen(self) -> Action {
        Action { effect: self, decision: true }
    }

    /// The places it goes from and to. Both are the same for a change at one site.
    pub fn places(&self) -> Option<(Place, Place)> {
        match *self {
            Self::Shift(Shift { from, to, .. }) | Self::Copy(Shift { from, to, .. }) => {
                Some((from, to))
            }
            Self::ShiftCount { from, to, .. } | Self::ShiftLevels { from, to, .. } => {
                Some((from, to))
            }
            Self::Select { from, to } => Some((from, to.unwrap_or(from))),
            Self::Add { at, .. }
            | Self::Insert { at, .. }
            | Self::Remove(at)
            | Self::Promote { at, .. }
            | Self::SetState { at, .. }
            | Self::SetValue { at, .. }
            | Self::SetRotation { at, .. }
            | Self::SetCount { at, .. }
            | Self::SetCost { at, .. }
            | Self::SetPhase { at, .. }
            | Self::Hide { at, .. }
            | Self::Solve { at, .. }
            | Self::Toggle { at, .. }
            | Self::Reset { at, .. } => Some((at, at)),
            Self::RemoveLater { kind, site } => {
                let at = Place::new(kind.unwrap_or(SiteType::Cell), site);
                Some((at, at))
            }
            Self::RollDie { site, .. } | Self::UseDie { site, .. } => {
                let at = Place::new(SiteType::Cell, site);
                Some((at, at))
            }
            _ => None,
        }
    }

    /// The site it goes from, or [`OFF`].
    pub fn from(&self) -> i32 {
        match self {
            Self::Moves(inner) => inner.chosen_from(),
            effect => effect.places().map_or(OFF, |(from, _)| from.site),
        }
    }

    /// The site it goes to, or [`OFF`].
    pub fn to(&self) -> i32 {
        match self {
            Self::Moves(inner) => inner.chosen_to(),
            effect => effect.places().map_or(OFF, |(_, to)| to.site),
        }
    }
}
