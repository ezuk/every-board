//! Settings of the holes of a mancala board.

use ludii_core::language::{Arg, Call};

use super::word;

/// What the author asks to have shown about holes.
#[derive(Clone, Debug, Default)]
pub(crate) struct Holes {
    /// Ring the hole whose number a player holds as their value.
    pub(crate) players: bool,
    /// Ring the holes whose local state is a player's number.
    pub(crate) states: bool,
    shaped: Vec<(i32, HoleShape)>,
}

/// The shape of a hole that is not round.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum HoleShape {
    Square,
    Oval,
}

impl TryFrom<&str> for HoleShape {
    type Error = ();

    fn try_from(name: &str) -> Result<Self, ()> {
        match name {
            "Square" => Ok(Self::Square),
            "Oval" => Ok(Self::Oval),
            _ => Err(()),
        }
    }
}

impl Holes {
    /// Reads `(show AsHoles ...)`, `(show PlayerHoles ...)` or `(show LocalStateHoles ...)`.
    pub(super) fn read(&mut self, item: &Call) {
        let is_on = *item.arg("value") != Arg::Bool(false);
        match item.word() {
            "PlayerHoles" => self.players = is_on,
            "LocalStateHoles" => self.states = is_on,
            "AsHoles" => {
                let (Arg::List(sites), Some(shape)) = (item.arg("indices"), word(item.arg("type")))
                else {
                    return;
                };
                let sites = sites.iter().filter_map(|site| match site {
                    Arg::Int(site) => Some((*site, shape)),
                    _ => None,
                });
                self.shaped.extend(sites);
            }
            _ => {}
        }
    }

    /// The shape of a hole, if it is not round.
    pub(crate) fn shape(&self, site: i32) -> Option<HoleShape> {
        self.shaped.iter().find(|(shaped, _)| *shaped == site).map(|(_, shape)| *shape)
    }
}
