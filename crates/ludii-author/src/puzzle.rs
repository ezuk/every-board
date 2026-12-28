//! Deduction puzzles, whose places get values instead of pieces.
//!
//! Random moves say little about them, because an answer can be changed for ever. So this fills them
//! in place by place, and looks for all solutions.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::rc::Rc;

use ludii_app::load::Loaded;
use ludii_core::budget::{Budget, CancelFlag};
use ludii_core::play::{Effect, Move, Place};
use ludii_core::site::SiteType;
use serde::Serialize;

use crate::playing::{Playing, dice};
use crate::position::answers;

/// What came of looking for the solutions of a puzzle.
#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Solutions {
    /// How many were found. The search stops at the second one.
    pub found: usize,
    /// Whether everything was tried, so that there are no others.
    pub is_complete: bool,
    /// Whether an answer can become possible because of another one. The search cannot try every
    /// order, so it does not find everything then.
    pub has_order: bool,
    /// The first solution, as `A1=2`.
    pub first: Vec<String>,
}

type Site = (SiteType, i32);

/// The answer that a move gives, and whether it is only a note of what could be the answer.
pub(crate) fn answer(m: &Move) -> Option<(Place, i32, bool)> {
    match m.actions.first()?.effect {
        Effect::Solve { at, value } => Some((at, value, false)),
        Effect::Toggle { at, value } => Some((at, value, true)),
        _ => None,
    }
}

/// The moves that give an answer to a place that has none, by place.
pub(crate) fn open(playing: &Playing<'_>) -> BTreeMap<Site, Vec<usize>> {
    let known = known(playing);
    let mut open: BTreeMap<Site, Vec<usize>> = BTreeMap::new();
    for (index, m) in playing.legal().iter().enumerate() {
        if let Some((at, _, false)) = answer(m)
            && !known.contains(&(at.kind, at.site))
        {
            open.entry((at.kind, at.site)).or_default().push(index);
        }
    }
    open
}

fn known(playing: &Playing<'_>) -> BTreeSet<Site> {
    let answers = answers(playing.game(), playing.trial.play()).into_iter();
    answers.map(|(at, _)| (at.kind, at.site)).collect()
}

/// What the answers to the places without one can be.
type Values = BTreeMap<Site, BTreeSet<i32>>;

fn values(playing: &Playing<'_>, open: &BTreeMap<Site, Vec<usize>>) -> Values {
    let value = |&at: &usize| answer(&playing.legal()[at]).map(|(_, value, _)| value);
    open.iter().map(|(&site, own)| (site, own.iter().filter_map(value).collect())).collect()
}

/// Whether something can be an answer that could not be one before.
fn has_new(before: &Values, after: &Values) -> bool {
    let known = |(site, own): (&Site, &BTreeSet<i32>)| {
        before.get(site).is_some_and(|earlier| own.is_subset(earlier))
    };
    !after.iter().all(known)
}

/// Gives answers at random, to see whether one makes another one possible.
fn finds_new_answers(start: &Playing<'_>, budget: &Budget) -> bool {
    const TIMES: u64 = 8;
    /// The part of the work that all of this may take.
    const SHARE: u64 = 4;
    let least = budget.left() - budget.left() / SHARE;
    for seed in 0..TIMES {
        let (mut now, mut luck) = (start.clone(), dice(seed));
        let mut before = values(&now, &open(&now));
        while !now.trial.is_over() && budget.left() > least {
            let choices: Vec<usize> = open(&now).into_values().flatten().collect();
            if choices.is_empty() {
                break;
            }
            let choice = choices[Playing::pick(&mut luck, choices.len())];
            if now.make(&[choice], budget).is_err() {
                return false;
            }
            let after = values(&now, &open(&now));
            if has_new(&before, &after) {
                return true;
            }
            before = after;
        }
    }
    false
}

/// Looks for solutions, always at the place with the fewest possible answers.
pub fn solve(loaded: &Loaded, work: u64) -> Solutions {
    let budget = Budget::new(work, CancelFlag::new());
    let mut solutions = Solutions::default();
    let Ok(start) = Playing::start(loaded, dice(1), &budget) else { return solutions };
    let all: BTreeSet<Site> = open(&start).into_keys().collect();
    solutions.has_order = finds_new_answers(&start, &budget);
    // Positions with the answer to give next, and what the answers could be before it.
    let mut waiting = vec![(Rc::new((start, Values::new())), None)];
    while let Some((before, choice)) = waiting.pop() {
        let mut now = before.0.clone();
        if choice.is_some_and(|choice| now.make(&[choice], &budget).is_err()) {
            return solutions;
        }
        if let Some(outcome) = now.trial.standing().outcome {
            if outcome.winner > 0 {
                solutions.found += 1;
                if solutions.first.is_empty() {
                    let answers = answers(now.game(), now.trial.play()).into_iter();
                    let named = |(at, value)| format!("{}={value}", now.names().place(at));
                    solutions.first = answers.map(named).collect();
                }
            }
            if solutions.found == 2 {
                return solutions;
            }
            continue;
        }
        let (known, open) = (known(&now), open(&now));
        let values = values(&now, &open);
        solutions.has_order |= choice.is_some() && has_new(&before.1, &values);
        let choices = all.difference(&known).map(|site| open.get(site).map_or(&[][..], |own| own));
        let choices = choices.min_by_key(|own| own.len()).unwrap_or_default().to_vec();
        let now = Rc::new((now, values));
        waiting.extend(choices.into_iter().rev().map(|choice| (now.clone(), Some(choice))));
    }
    solutions.is_complete = !solutions.has_order;
    solutions
}

impl fmt::Display for Solutions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let why = if self.has_order {
            "some answers are only possible after others, and not every order was tried"
        } else {
            "the work ran out. Allow more with --work"
        };
        let what = match (self.found, self.is_complete) {
            (0, true) => "The puzzle has no solution".to_owned(),
            (0, false) => format!("No solution was found, but there may be one: {why}"),
            (1, true) => "The puzzle has exactly one solution".to_owned(),
            (1, false) => "The puzzle has a solution, and may have others".to_owned(),
            _ => "The puzzle has more than one solution".to_owned(),
        };
        match self.first.as_slice() {
            [] => writeln!(f, "{what}."),
            first => writeln!(f, "{what}: {}", first.join(" ")),
        }
    }
}
