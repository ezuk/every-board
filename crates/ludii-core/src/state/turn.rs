//! Whose turn it is, and the dice.

use super::layout::Features;

/// Whose turn it is and how the game has gone so far.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Turn {
    /// The player to move.
    pub mover: usize,
    /// The player to move after that.
    pub next: usize,
    /// The player who moved last.
    pub prev: usize,
    /// How many moves in a row the mover has already made.
    pub same_player_turns: u32,
    /// The number of the turn, counted from 1.
    pub number: u32,
    /// How many passes have just been made in a row.
    pub passes: u32,
    /// Java's counter, -1 before the first move.
    pub counter: i32,
}

impl Turn {
    pub(crate) fn first(features: &Features) -> Self {
        let (mover, next) = match features.players {
            _ if features.flags.simulation => (0, 0),
            0 | 1 => (1, 1),
            _ => (1, 2),
        };
        Self { mover, next, prev: 0, same_player_turns: 0, number: 1, passes: 0, counter: -1 }
    }

    /// Records that the mover is to move again.
    pub fn same_player_again(&mut self) {
        self.same_player_turns = self.same_player_turns.saturating_add(1);
    }

    /// Starts the next turn.
    pub fn new_turn(&mut self) {
        self.same_player_turns = 0;
        self.number = self.number.saturating_add(1);
    }

    /// Counts a move towards the run of passes, or ends the run.
    pub fn count_pass(&mut self, passed: bool) {
        self.passes = if passed { self.passes.saturating_add(1) } else { 0 };
    }
}

/// The dice of each dice hand.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dice {
    /// The total of each hand.
    pub sum: Vec<i32>,
    /// The face of each die of each hand, 0 once used.
    pub current: Vec<Vec<i32>>,
    /// Whether the last throw showed equal faces.
    pub all_equal: bool,
}
