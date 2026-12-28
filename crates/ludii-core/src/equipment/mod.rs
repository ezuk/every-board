//! What a game is played with: the board, hands, dice and decks, and the kinds of pieces.
//!
//! Everything is made in Java's order, which fixes the numbers of containers, components and sites.

mod component;
mod container;
mod items;
mod lookup;

use std::sync::Arc;

use crate::board::Board;
use crate::budget::Budget;
use crate::error::{Error, ErrorKind, Stage};
use crate::language::{Arg, Call};

pub use component::{Card, Component, ComponentKind, TilePath, Turn};
pub use container::{Container, ContainerKind};
pub(crate) use items::player_count;

/// The equipment of a game.
#[derive(Clone, Debug)]
pub struct Equipment {
    /// The board.
    pub board: Arc<Board>,
    /// The board, and then hands, decks and dice.
    pub containers: Vec<Container>,
    /// Kinds of pieces, cards, dice and dominoes. The first one stands for nothing.
    pub components: Vec<Component>,
    /// How many players the game has.
    pub players: i32,
    /// The `(regions ...)` items, for the rules to build.
    pub regions: Vec<Call>,
    /// The `(map ...)` items, for the rules to build.
    pub maps: Vec<Call>,
    /// The `(hints ...)` items, for the rules to build.
    pub hints: Vec<Call>,
    /// The container of each site.
    pub container_of: Vec<u32>,
    /// The place of each site within its container.
    pub offset: Vec<u32>,
}

impl Equipment {
    /// How many sites rules can name without saying what kind they are, over all containers.
    pub fn total_default_sites(&self) -> usize {
        self.containers.iter().map(|container| container.sites).sum()
    }

    /// Makes everything that a `game.Game` call lists.
    pub fn build(game: &Call, budget: &Budget) -> Result<Self, Error> {
        items::build(game, budget)
    }
}

fn invalid(message: impl Into<String>) -> Error {
    Error::new(ErrorKind::Invalid, Stage::Building, message)
}

fn unsupported(call: &Call) -> Error {
    Error::unsupported(call.name().to_owned())
}

fn charge(budget: &Budget, units: usize) -> Result<(), Error> {
    budget.charge(u32::try_from(units).unwrap_or(u32::MAX), Stage::Building)
}

/// The argument called `name` as a construct, if it was written.
fn call<'a>(of: &'a Call, name: &str) -> Option<&'a Call> {
    match of.arg(name) {
        Arg::Call(call) => Some(call),
        _ => None,
    }
}

/// The argument called `name` as a list, empty if it was not written.
fn list<'a>(of: &'a Call, name: &str) -> &'a [Arg] {
    match of.arg(name) {
        Arg::List(items) => items,
        _ => &[],
    }
}

/// The argument called `name` as a whole number written out, or `default` if left out.
fn number(of: &Call, name: &str, default: i32) -> Result<i32, Error> {
    match of.arg(name) {
        Arg::Missing => Ok(default),
        arg => whole(arg),
    }
}

fn whole(arg: &Arg) -> Result<i32, Error> {
    match arg {
        Arg::Int(value) => Ok(*value),
        Arg::Call(inner) => Err(unsupported(inner)),
        _ => Err(invalid("Expected a whole number")),
    }
}

fn numbers(of: &Call, name: &str) -> Result<Option<Vec<i32>>, Error> {
    match of.arg(name) {
        Arg::Missing => Ok(None),
        Arg::List(items) => items.iter().map(whole).collect::<Result<_, _>>().map(Some),
        _ => Err(invalid("Expected a list of numbers")),
    }
}

#[cfg(test)]
pub(crate) mod tests;
