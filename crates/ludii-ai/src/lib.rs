//! A casual computer opponent for any Ludii game.
//!
//! A Monte Carlo tree search: it plays on from the position many times, mostly with random moves,
//! and goes back most often to the moves that did well. It needs to know nothing about the game, and
//! learns no more than its player may know.
//!
//! The same calls with the same chance give the same move on every platform: the arithmetic on
//! numbers that are compared is exact or comes from `ludii_core::maths`, and work is counted in the
//! units of a [`Budget`](ludii_core::budget::Budget).

mod guard;
mod guess;
mod moves;
mod ply;
mod root;
#[cfg(test)]
mod tests;
mod tree;
mod walk;
mod worth;

use std::fmt;

use ludii_core::budget::CancelFlag;
use ludii_core::chance::Chance;
use ludii_core::game::{Flags, Match, MatchTrial};

use guard::Guard;
use ply::Plies;
use root::Root;
use tree::Tree;
use walk::Walk;

/// Why the computer does not play a game, in words for the player.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reason(&'static str);

impl fmt::Display for Reason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

/// Whether the computer can take a seat in a game.
pub fn can_play(game: &Match) -> Result<(), Reason> {
    let any = |test: fn(Flags) -> bool| game.games().any(|game| test(game.flags));
    if game.games().any(|game| game.layout.features().players == 0) {
        return Err(Reason("Nobody takes turns in this game"));
    }
    // What the others may choose would give away what they hold.
    if any(|flags| flags.has(Flags::HIDDEN) && flags.has(Flags::SIMULTANEOUS)) {
        return Err(Reason(
            "The computer cannot play fairly where players hide pieces and move at the same time",
        ));
    }
    Ok(())
}

/// A position that looks the same to a player, with what is hidden from them dealt out again. The
/// computer must not play the two differently. None if the rules cannot go on from it.
pub fn look_alike(
    game: &Match,
    trial: &MatchTrial,
    player: i32,
    chance: &mut dyn Chance,
) -> Option<MatchTrial> {
    let mut other = trial.clone();
    let cancel = CancelFlag::new();
    Plies::new(game, chance, &cancel).imagine(&mut other, player).then_some(other)
}

/// What one player has found out about the current position.
///
/// It thinks in steps, so that its caller can stop between any two of them. A new position needs a
/// new search.
#[derive(Clone, Debug)]
pub struct Search {
    player: i32,
    playouts: u32,
    /// Chooses among moves that nothing tells apart.
    salt: Option<u32>,
    /// Work that has been allowed and not yet done. A step can overdraw it by one move.
    credit: i64,
    tree: Tree,
    /// The game being played on at the moment, which a step may leave half way.
    walk: Option<Walk>,
    guard: Guard,
    /// For a puzzle: the moves that solve it, as numbers in the lists of legal moves.
    solution: Vec<usize>,
}

impl Search {
    /// A search for the best move of a player, who has to be one of those to move.
    pub fn new(player: i32) -> Self {
        Self {
            player,
            playouts: 0,
            salt: None,
            credit: 0,
            tree: Tree::default(),
            walk: None,
            guard: Guard::default(),
            solution: vec![],
        }
    }

    /// How many times the game has been played on to an end or a cut.
    pub fn playouts(&self) -> u32 {
        self.playouts
    }

    /// Searches for `work` more units, or until `cancel` is pressed. `chance` has to be apart from
    /// the dice of the real game, so that nothing can be foreseen.
    pub fn think(
        &mut self,
        game: &Match,
        trial: &MatchTrial,
        chance: &mut dyn Chance,
        work: u64,
        cancel: &CancelFlag,
    ) {
        let work = i64::try_from(work).unwrap_or(i64::MAX);
        self.credit = self.credit.saturating_add(work);
        self.salt.get_or_insert_with(|| chance.below(u32::MAX));
        let mut plies = Plies::new(game, chance, cancel);
        let root = Root::new(game, trial, self.player);
        let has_choice = root.mine().len() > 1;
        while self.credit > 0 && !cancel.is_cancelled() {
            if !has_choice || self.is_settled() {
                self.credit = 0;
                break;
            }
            let before = plies.spent();
            if !self.guard.step(&mut plies, &root, &self.tree) {
                self.walk_step(&mut plies, &root);
                self.guard.let_tree_work(plies.spent() - before);
            }
            self.credit = self.credit.saturating_sub_unsigned(plies.spent() - before);
        }
    }

    /// Whether more thinking cannot lead to another move: there is only one, or a win or the
    /// solution of a puzzle has been found. The caller can then wait without asking for more.
    pub fn is_done(&self, game: &Match, trial: &MatchTrial) -> bool {
        self.is_settled() || Root::new(game, trial, self.player).mine().len() <= 1
    }

    fn is_settled(&self) -> bool {
        !self.solution.is_empty() || self.tree.is_exhausted() || self.guard.has_won()
    }

    /// The best move found so far, as a number in the list of legal moves. There is always one
    /// while the player has a move, except in a puzzle that the search has not solved.
    pub fn best(&self, game: &Match, trial: &MatchTrial) -> Option<usize> {
        let root = Root::new(game, trial, self.player);
        let mine = root.mine();
        if mine.len() > 1 && walk::is_puzzle(game.game(trial)) {
            return self.solution.first().copied();
        }
        if let Some(winning) = self.guard.winning() {
            return Some(winning);
        }
        let stats = self.tree.root_stats(&root.ids);
        // With few games behind each move, how often one was tried says little, and a move that
        // was never tried counts as even.
        let thin = (self.playouts as usize) < 2 * mine.len();
        let salt = u64::from(self.salt.unwrap_or(0));
        // A move that lets an opponent win at once comes last. Where the games tell no difference,
        // the pieces that are taken and lost do.
        let rank = |at: usize| {
            let (visits, mean) = stats[at];
            let visits = f64::from(visits);
            let gain = f64::from(self.guard.gain(at));
            let found = if thin {
                [(mean * visits + 0.5) / (visits + 1.0), gain, visits]
            } else {
                [visits, mean, gain]
            };
            // Any order that the salt decides, and that is the same on every platform.
            let lot = (salt ^ at as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
            (!self.guard.is_unsafe(at), found, lot)
        };
        mine.into_iter().reduce(|best, at| if rank(at) > rank(best) { at } else { best })
    }

    /// Call after making the [`best`](Self::best) move. Says whether this search knows the next one
    /// too, as it does in a puzzle that it has solved.
    pub fn go_on(&mut self) -> bool {
        if !self.solution.is_empty() {
            self.solution.remove(0);
        }
        !self.solution.is_empty()
    }

    /// Takes the game that is being played on one move further.
    fn walk_step(&mut self, plies: &mut Plies<'_>, root: &Root<'_>) {
        let Some(mut walk) = self.walk.take().or_else(|| Walk::new(plies, root)) else { return };
        match walk.step(plies, &mut self.tree, root.seat) {
            walk::Step::On => self.walk = Some(walk),
            walk::Step::Done => {
                self.playouts = self.playouts.saturating_add(1);
                if let Some(solution) = walk.finish(plies.game, &mut self.tree) {
                    self.solution = solution;
                }
            }
            walk::Step::Dropped => {}
        }
    }
}
