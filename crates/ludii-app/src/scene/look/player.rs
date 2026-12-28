//! Settings of the players.

use ludii_core::language::{Arg, Call};
use ludii_core::rules::Role;

use super::colour::colour;
use crate::scene::palette;
use crate::scene::shape::Colour;

/// What the author calls the players, and their colours.
#[derive(Clone, Debug, Default)]
pub(crate) struct Players {
    /// How many there are.
    count: i32,
    names: Vec<(i32, String)>,
    colours: Vec<(i32, Colour)>,
}

impl Players {
    pub(super) fn new(count: i32) -> Self {
        Self { count, ..Self::default() }
    }

    /// Reads one setting. The first of a kind for a player wins, as in Java.
    pub(super) fn read(&mut self, item: &Call) {
        let Some(number) = owner(item.arg("roleType"), self.count) else { return };
        if let Arg::Text(name) = item.arg("name") {
            self.names.push((number, name.clone()));
        }
        if let Some(colour) = colour(item.arg("colour")) {
            self.colours.push((number, colour));
        }
    }

    /// What a player is called.
    pub(crate) fn name(&self, number: i32) -> String {
        let given = self.names.iter().find(|(whose, _)| *whose == number);
        given.map_or_else(|| format!("Player {number}"), |(_, name)| name.clone())
    }

    /// The colour of a player's things. 0 stands for nobody, and numbers above the last player for
    /// everybody.
    pub(crate) fn colour(&self, number: i32) -> Colour {
        let given = self.colours.iter().find(|(whose, _)| *whose == number);
        given.map_or_else(|| palette::player(number, self.count), |(_, colour)| *colour)
    }
}

/// The number of the player that a word such as `P2` or `Shared` always means.
pub(super) fn owner(arg: &Arg, players: i32) -> Option<i32> {
    let Arg::Word(word) = arg else { return None };
    match Role::from_name(word.name)? {
        Role::Neutral => Some(0),
        Role::Number(number) => Some(number),
        Role::Shared | Role::All => Some(players + 1),
        _ => None,
    }
}
