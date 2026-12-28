//! The position to find a move for, as its player sees it.

use ludii_core::game::{Flags, Match, MatchTrial};
use ludii_core::rules::Mode;

use crate::moves;
use crate::ply::Plies;

pub(crate) struct Root<'a> {
    pub(crate) trial: &'a MatchTrial,
    /// The player who has to move.
    player: i32,
    /// The seat that plays for them.
    pub(crate) seat: i32,
    /// The number of each legal move, by which the tree knows it.
    pub(crate) ids: Vec<u64>,
    /// Whether the game hides pieces.
    pub(crate) hides: bool,
    /// Whether everyone moves at once. If not, all moves are for the player whose turn it is, even
    /// those that name another one or nobody.
    together: bool,
}

impl<'a> Root<'a> {
    pub(crate) fn new(game: &Match, trial: &'a MatchTrial, player: i32) -> Self {
        let ids = moves::ids(game, trial);
        let game = game.game(trial);
        let together = game.mode == Mode::Simultaneous;
        let hides = game.flags.has(Flags::HIDDEN);
        Self { trial, player, seat: trial.seat_of(player), ids, hides, together }
    }

    /// The legal moves of the player.
    pub(crate) fn mine(&self) -> Vec<usize> {
        let legal = self.trial.legal();
        let mine = |&at: &usize| !self.together || legal[at].mover == self.player;
        (0..legal.len()).filter(mine).collect()
    }

    /// The position as it might be, with every move that can be made then and really can be made
    /// too: its number there and its number here. None if it cannot be made up.
    pub(crate) fn imagine(&self, plies: &mut Plies<'_>) -> Option<(MatchTrial, Vec<[usize; 2]>)> {
        let mut world = self.trial.clone();
        if !self.hides {
            return Some((world, (0..self.ids.len()).map(|at| [at, at]).collect()));
        }
        if !plies.imagine(&mut world, self.player) {
            return None;
        }
        let mut here: Vec<(u64, usize)> = self.ids.iter().copied().zip(0..).collect();
        here.sort_unstable();
        let there = moves::ids(plies.game, &world);
        let both = there.iter().enumerate().filter_map(|(at, id)| {
            let real = here.binary_search_by_key(id, |&(id, _)| id).ok()?;
            Some([at, here[real].1])
        });
        let both = both.collect();
        Some((world, both))
    }
}
