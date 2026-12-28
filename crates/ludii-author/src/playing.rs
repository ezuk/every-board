//! One game in progress, as the checks of this crate play it.

use ludii_app::chance::Dice;
use ludii_app::load::Loaded;
use ludii_app::words::Words;
use ludii_core::budget::Budget;
use ludii_core::chance::Chance;
use ludii_core::error::Error;
use ludii_core::game::{Flags, Game, MatchTrial};
use ludii_core::play::{Effect, Move};
use ludii_core::site::SiteType;

use crate::names::Names;

/// Dice that follow from a number, so that every run gives the same games.
pub fn dice(seed: u64) -> Dice {
    // SplitMix64 makes all 32 bytes depend on the number, and so does the first throw.
    let (mut state, mut bytes) = (seed, [0; 32]);
    for word in bytes.as_chunks_mut::<8>().0 {
        state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut mixed = state;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        *word = (mixed ^ (mixed >> 31)).to_le_bytes();
    }
    Dice::new(bytes)
}

/// How many play a game.
pub fn players(loaded: &Loaded) -> usize {
    loaded.game.games().next().map_or(0, |game| game.layout.features().players)
}

/// A game in progress with its dice.
#[derive(Clone, Debug)]
pub struct Playing<'a> {
    /// The game.
    pub loaded: &'a Loaded,
    /// The position and what can be done in it.
    pub trial: MatchTrial,
    /// Where all chance comes from.
    pub dice: Dice,
}

impl<'a> Playing<'a> {
    /// Sets a game up.
    pub fn start(loaded: &'a Loaded, mut dice: Dice, budget: &Budget) -> Result<Self, Error> {
        let trial = loaded.game.start(&mut dice, budget)?;
        Ok(Self { loaded, trial, dice })
    }

    /// The game of the current round.
    pub fn game(&self) -> &'a Game {
        // The game lives as long as what was loaded, not as this trial.
        let round = self.trial.round();
        self.loaded.game.games().nth(round).unwrap_or_else(|| self.loaded.game.game(&self.trial))
    }

    /// Names for the things of the current round.
    pub fn names(&self) -> Names<'a> {
        let looks = &self.loaded.looks;
        let look = looks.get(self.trial.round()).unwrap_or(&looks[0]);
        Names { words: Words { game: self.game(), look } }
    }

    /// The moves that can be made.
    pub fn legal(&self) -> &[Move] {
        self.trial.legal()
    }

    /// Whether every player chooses a move before any is made.
    pub fn is_together(&self) -> bool {
        let next_round = matches!(self.legal(), [m] if is_next_round(m));
        self.game().flags.has(Flags::SIMULTANEOUS) && !next_round
    }

    /// The players who choose now.
    pub fn movers(&self) -> Vec<i32> {
        let play = self.trial.play();
        if self.trial.is_over() {
            vec![]
        } else if self.is_together() {
            play.standing.active_players().collect()
        } else {
            vec![i32::try_from(play.state.turn.mover).unwrap_or(0)]
        }
    }

    /// The numbers of the moves among which each of the choosing players has to choose.
    pub fn choices(&self) -> Vec<Vec<usize>> {
        let all = || 0..self.legal().len();
        if !self.is_together() {
            return vec![all().collect()];
        }
        let own = |mover: i32| all().filter(|&at| self.legal()[at].mover == mover).collect();
        self.movers().into_iter().map(own).collect()
    }

    /// Makes one move, or one for each player who chooses. Returns all that it led to.
    pub fn make(&mut self, choices: &[usize], budget: &Budget) -> Result<Move, Error> {
        let game = &self.loaded.game;
        let before = self.questions();
        let made = match *choices {
            [choice] if !self.is_together() => {
                game.apply(&mut self.trial, choice, &mut self.dice, budget)
            }
            _ => game.apply_together(&mut self.trial, choices, &mut self.dice, budget),
        }?;
        // Conditions within conditions can take long without counting as work of their own.
        let asked = self.questions().saturating_sub(before);
        let _ = budget.spend(u32::try_from(asked).unwrap_or(u32::MAX));
        Ok(made)
    }

    /// How often any rule of the game has been asked for something so far.
    fn questions(&self) -> u64 {
        let probes = self.loaded.game.games().flat_map(|game| &game.probes);
        probes.map(|probe| probe.asked()).sum()
    }

    /// The numbers on the dice for the coming move, without those that are used up.
    pub fn thrown(&self) -> Vec<i32> {
        fn collect(m: &Move, found: &mut Vec<(i32, i32)>) {
            for action in &m.actions {
                match &action.effect {
                    Effect::Moves(inner) => collect(inner, found),
                    Effect::RollDie { site, state } => found.push((*site, *state)),
                    _ => {}
                }
            }
        }
        // Dice that have just been thrown are part of every move that can be made.
        let mut fresh = vec![];
        self.legal().iter().take(1).for_each(|m| collect(m, &mut fresh));
        let state = &self.trial.play().state;
        if fresh.is_empty() {
            return state.dice.current.iter().flatten().copied().filter(|&n| n != 0).collect();
        }
        let faces = &self.game().equipment.components;
        let shown = |(site, face): (i32, i32)| {
            let index = state.container_index(SiteType::Cell, site);
            let what = state.container(index)?.what(SiteType::Cell, site);
            faces
                .get(usize::try_from(what).ok()?)?
                .faces()
                .get(usize::try_from(face).ok()?)
                .copied()
        };
        fresh.into_iter().filter_map(shown).collect()
    }

    /// Whether the only thing to do is to pass, because there is no other move.
    pub fn must_pass(&self) -> bool {
        matches!(self.legal(), [m] if is_forced_pass(m))
    }

    /// Any number below another one, from dice that are not those of the game.
    pub fn pick(dice: &mut Dice, below: usize) -> usize {
        dice.below(u32::try_from(below).unwrap_or(u32::MAX)) as usize
    }
}

fn is_forced_pass(m: &Move) -> bool {
    matches!(m.actions[..], [ref action] if matches!(action.effect, Effect::Pass { forced: true }))
}

fn is_next_round(m: &Move) -> bool {
    matches!(m.actions[..], [ref action] if action.effect == Effect::NextInstance)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    #[test]
    fn every_seed_begins_differently() {
        let first: BTreeSet<u32> = (0..100).map(|seed| dice(seed).below(6)).collect();
        assert_eq!(first.len(), 6);
    }
}
