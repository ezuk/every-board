//! Names for the moves that a player chooses from a list.

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use ludii_core::budget::{Budget, CancelFlag};
use ludii_core::chance::Chance;
use ludii_core::play::{Effect, Move, Shift};

use super::Session;
use super::view::Choice;
use crate::scene::Sight;

/// Enough to play all ordinary choices of one list ahead.
const WORK: u64 = 1 << 22;

/// Stands in for the dice, and notes whether anything was left to chance.
#[derive(Clone, Default)]
struct NoChance {
    asked: Rc<Cell<bool>>,
}

impl Chance for NoChance {
    fn below(&mut self, _: u32) -> u32 {
        self.asked.set(true);
        0
    }

    fn unit(&mut self) -> f64 {
        self.asked.set(true);
        0.0
    }

    fn fork(&self) -> Box<dyn Chance> {
        Box::new(self.clone())
    }
}

impl<C: Chance + Clone> Session<C> {
    /// The moves offered by name, with a different label for each.
    pub(super) fn choices(&self) -> Vec<Choice> {
        let legal = self.now.trial.legal();
        let words = self.words();
        let budget = Budget::new(WORK, CancelFlag::new());
        let label = |number| Choice { number, label: words.choice(&legal[number]) };
        let moves = answers_first(self.offer().moves, legal);
        let mut choices: Vec<Choice> = moves.into_iter().map(label).collect();
        let anywhere = |_| 0;
        let step = |at| at;
        tell_apart(&mut choices, |number| words.consequences(&legal[number]), anywhere);
        tell_apart(&mut choices, |number| self.details_of(&legal[number], &budget), anywhere);
        tell_apart(&mut choices, |number| self.outcome_of(number, &budget), step);
        number_the_rest(&mut choices);
        choices
    }

    /// Which piece a move uses and where a large one would lie, as far as the player may know.
    fn details_of(&self, m: &Move, budget: &Budget) -> Vec<String> {
        let trial = &self.now.trial;
        let sight = Sight {
            game: self.game(),
            play: trial.play(),
            legal: trial.legal(),
            viewer: self.viewer(),
        };
        let chosen = m.actions.iter().filter(|action| action.decision);
        chosen.flat_map(|action| self.details_of_effect(&sight, &action.effect, budget)).collect()
    }

    fn details_of_effect(
        &self,
        sight: &Sight<'_>,
        effect: &Effect,
        budget: &Budget,
    ) -> Vec<String> {
        let (words, equipment) = (self.words(), &self.game().equipment);
        let mut details = vec![];
        let (what, lies) = match *effect {
            Effect::Add { at, what, state, .. } => (usize::try_from(what).ok(), Some((at, state))),
            Effect::Shift(Shift { from, .. }) | Effect::Remove(from) => {
                let height = sight.height(from.kind, from.site);
                let level = usize::try_from(from.level).unwrap_or(height.saturating_sub(1));
                if height > 1 {
                    details.push(words.level(level, height));
                }
                let lies = match *effect {
                    Effect::Shift(Shift { to, state, .. }) => Some((to, state)),
                    _ => None,
                };
                let piece = sight.piece(from.kind, from.site, level);
                (piece.and_then(|piece| piece.what), lies)
            }
            _ => return details,
        };
        let Some(piece) = what.and_then(|what| equipment.components.get(what)) else {
            return details;
        };
        details.push(words.owned(piece));
        if let Some((at, state)) = lies.filter(|_| piece.is_large()) {
            let cells = piece.covers(&equipment.board.topology, at.site, state, budget);
            details.extend(words.covered(&cells));
        }
        details
    }

    /// What happens when a move is made, step by step. Nothing in a game with secrets, or if it
    /// is up to chance.
    fn outcome_of(&self, number: usize, budget: &Budget) -> Vec<String> {
        if self.has_secrets() {
            return vec![];
        }
        let mut dice = NoChance::default();
        let mut trial = self.now.trial.clone();
        match self.loaded.game.apply(&mut trial, number, &mut dice, budget) {
            Ok(done) if !dice.asked.get() => self.words().effects(&done),
            _ => vec![],
        }
    }
}

/// Puts moves that only note what could be the answer to a puzzle after those that answer it.
fn answers_first(mut moves: Vec<usize>, legal: &[Move]) -> Vec<usize> {
    let notes = |m: &Move| {
        let noted = |effect: &Effect| matches!(effect, Effect::Toggle { .. });
        m.actions.iter().any(|action| action.decision && noted(&action.effect))
    };
    moves.sort_by_key(|&number| legal.get(number).is_some_and(notes));
    moves
}

/// Adds to every label that several choices share the detail that the fewest of them have.
/// Details are the same if `place` gives the same for where they stand in their lists.
fn tell_apart(
    choices: &mut [Choice],
    details: impl Fn(usize) -> Vec<String>,
    place: impl Fn(usize) -> usize,
) {
    let mut alike: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (index, choice) in choices.iter().enumerate() {
        alike.entry(choice.label.clone()).or_default().push(index);
    }
    for (label, alike) in alike.into_iter().filter(|(_, alike)| alike.len() > 1) {
        let details: Vec<Vec<(usize, String)>> = alike
            .iter()
            .map(|&index| details(choices[index].number).into_iter().enumerate())
            .map(|own| own.map(|(at, detail)| (place(at), detail)).collect())
            .collect();
        let mut sharing: BTreeMap<&(usize, String), usize> = BTreeMap::new();
        for own in &details {
            for detail in own.iter().collect::<BTreeSet<_>>() {
                *sharing.entry(detail).or_default() += 1;
            }
        }
        for (own, &index) in details.iter().zip(&alike) {
            let named = own.iter().filter(|(_, detail)| !detail.is_empty());
            let rarest = named.min_by_key(|detail| sharing[detail]);
            if let Some(detail) = rarest.filter(|detail| sharing[detail] < alike.len()) {
                choices[index].label = format!("{label} ({})", detail.1);
            }
        }
    }
}

/// Tells choices that still look the same apart by a number.
fn number_the_rest(choices: &mut [Choice]) {
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    for choice in choices {
        let same = seen.entry(choice.label.clone()).or_default();
        *same += 1;
        if *same > 1 {
            choice.label += &format!(", option {same}");
        }
    }
}
