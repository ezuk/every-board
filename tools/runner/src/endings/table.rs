//! A game on the way to an ending, and the line of play that led there.

use std::rc::Rc;

use ludii_core::game::{Match, MatchTrial};
use ludii_core::rules::Mode;
use ludii_core::text::Library;

use super::Need;
use super::play::{End, Play, apply, budget, built};
use crate::chance::JavaChance;

/// The game being searched and the ending that is wanted.
pub(super) struct Table {
    name: String,
    pub(super) game: Match,
    pub(super) need: Need,
}

/// The choices of one turn, after those of the turns before.
struct Line {
    choices: Vec<usize>,
    before: Option<Rc<Line>>,
}

/// A position that a line of play has reached.
#[derive(Clone)]
pub(super) struct Node {
    pub(super) trial: MatchTrial,
    chance: JavaChance,
    start: [u8; 8],
    line: Option<Rc<Line>>,
    pub(super) turns: usize,
}

impl Node {
    /// The state of the dice, which stays as it was while nothing is left to chance.
    pub(super) fn dice(&self) -> [u8; 8] {
        self.chance.state()
    }

    /// The choices of every turn that led here.
    pub(super) fn choices(&self) -> Vec<Vec<usize>> {
        let mut turns = vec![];
        let mut line = self.line.as_deref();
        while let Some(turn) = line {
            turns.push(turn.choices.clone());
            line = turn.before.as_deref();
        }
        turns.reverse();
        turns
    }
}

impl Table {
    /// A game as it is without any choice, with the ending that its recordings miss.
    pub(super) fn of(game: &str, library: &Library) -> Result<Self, String> {
        let need = Need::of(game)?.ok_or("its recordings miss no ending")?;
        Ok(Self { name: game.into(), game: built(game, "default", library)?, need })
    }

    pub(super) fn players(&self) -> i32 {
        self.game.games().next().map_or(0, |game| game.layout.features().players as i32)
    }

    /// The first position, with the dice that start from this state.
    pub(super) fn start(&self, state: [u8; 8]) -> Result<Node, String> {
        let mut chance = JavaChance::restore(state);
        let trial = self.game.start(&mut chance, &budget()).map_err(|e| e.to_string())?;
        Ok(Node { trial, chance, start: state, line: None, turns: 0 })
    }

    /// Whether everyone moves at once, so that a turn takes a choice of each.
    pub(super) fn is_together(&self, node: &Node) -> bool {
        self.game.game(&node.trial).mode == Mode::Simultaneous
    }

    /// The position after these choices, or none if the rules cannot carry them out.
    pub(super) fn after(&self, node: &Node, choices: Vec<usize>) -> Option<Node> {
        let mut next = node.clone();
        apply(&self.game, &mut next.trial, &mut next.chance, &choices).ok()?;
        next.line = Some(Rc::new(Line { choices, before: next.line.take() }));
        next.turns += 1;
        Some(next)
    }

    /// Whether the game has ended the way that is wanted.
    pub(super) fn is_met(&self, node: &Node) -> bool {
        End::reached(&node.trial, &node.chance).is_some_and(|end| self.need.is_met(&end))
    }

    /// The whole play that led to a node where the game is over.
    pub(super) fn play(&self, node: &Node) -> Result<Play, String> {
        Play::made(&self.name, "default", &self.game, node.start, node.choices())
    }
}
