//! What has to be told about the state and the value of a piece: only what makes a difference to the
//! rules, and in the picture only what sets the piece apart from how its kind began.

use std::collections::{BTreeMap, BTreeSet};

use ludii_core::game::{Carried, Meaning};

use super::position::{Piece, Position};

/// The states and values that each component started a round with, by its number.
#[derive(Clone, Debug, Default)]
pub(super) struct Start {
    states: BTreeMap<usize, BTreeSet<i32>>,
    values: BTreeMap<usize, BTreeSet<i32>>,
}

impl Start {
    /// Those of a position before the first move.
    pub(super) fn of(position: &Position<'_>) -> Self {
        let mut start = Self::default();
        for piece in position.pieces.values().flatten() {
            start.states.entry(piece.what).or_default().insert(piece.state);
            start.values.entry(piece.what).or_default().insert(piece.value);
        }
        start
    }

    /// The number that all pieces of a kind had, or else 0.
    fn usual(numbers: &BTreeMap<usize, BTreeSet<i32>>, what: usize) -> Option<i32> {
        let numbers = numbers.get(&what)?;
        Some(numbers.first().copied().filter(|_| numbers.len() == 1).unwrap_or(0))
    }
}

/// The state or value of a piece, and what there is to know about it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Number {
    pub(super) number: i32,
    pub(super) usual: i32,
    /// Whether the picture has to show it.
    pub(super) is_shown: bool,
    pub(super) meaning: Meaning,
}

impl Position<'_> {
    /// The state of a piece, if the rules ask for it. That of a die or a large piece is part of what
    /// it is.
    ///
    /// Falling back to 0 only says that a right is gone, such as that to castle, and has to be shown
    /// only where a player started with one kind of piece.
    pub(super) fn state(&self, piece: &Piece, start: &Start) -> Option<Number> {
        let states = &self.game.states;
        let usual = Start::usual(&start.states, piece.what).unwrap_or(0);
        let mut number = self.number(piece, states, piece.state, usual)?;
        number.is_shown &= piece.state != 0 || self.is_alone(piece, start);
        Some(number)
    }

    /// The value of a piece, if the rules ask for it. Kinds of piece that come later are used to the
    /// value that they always come with.
    pub(super) fn value(&self, piece: &Piece, start: &Start) -> Option<Number> {
        let values = &self.game.values;
        let born = || values.born.get(&piece.what).copied().unwrap_or(0);
        let usual = Start::usual(&start.values, piece.what).unwrap_or_else(born);
        let mut number = self.number(piece, values, piece.value, usual)?;
        number.is_shown &= piece.value != 0;
        Some(number)
    }

    fn number(&self, piece: &Piece, uses: &Carried, number: i32, usual: i32) -> Option<Number> {
        let component = self.component(piece).filter(|_| uses.is_read && !self.is_puzzle())?;
        // A site is only named, as its coordinate does not fit on a piece.
        let is_shown = number != usual && uses.meaning != Meaning::Site;
        (!component.is_die() && !component.is_large()).then_some(Number {
            number,
            usual,
            is_shown,
            meaning: uses.meaning,
        })
    }

    /// Whether the owner of a piece started with no other kind of piece.
    fn is_alone(&self, piece: &Piece, start: &Start) -> bool {
        let components = &self.game.equipment.components;
        let owner = |what: usize| components.get(what).map(|component| component.owner);
        let is_other = |&&what: &&usize| {
            what != piece.what
                && owner(what) == owner(piece.what)
                && !components.get(what).is_some_and(ludii_core::equipment::Component::is_die)
        };
        !start.states.keys().any(|what| is_other(&what))
    }
}
