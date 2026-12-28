//! The board, hands, dice and decks, and the numbers of their sites.

use crate::board::Point;
use crate::rules::Role;
use crate::site::SiteType;

/// What a container is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ContainerKind {
    /// The board.
    #[default]
    Board,
    /// A place next to the board for pieces that are not in play.
    Hand,
    /// Dice with this many faces each.
    Dice {
        /// The number of faces.
        faces: i32,
    },
    /// A deck of cards.
    Deck,
}

/// Something that pieces can be put on or in.
#[derive(Clone, Debug, Default)]
pub struct Container {
    /// Its name.
    pub name: String,
    /// What it is.
    pub kind: ContainerKind,
    /// The player who owns it, 0 for nobody, or one more than the number of players for everyone.
    pub owner: i32,
    /// The role it was given.
    pub role: Role,
    /// The number of its first site.
    pub first_site: usize,
    /// How many sites it has.
    pub sites: usize,
    /// The kind of site that pieces go on.
    pub default_site: SiteType,
    /// Where each cell of a hand, dice or deck is. Empty for the board.
    pub cells: Vec<Point>,
}

impl Container {
    /// The numbers of its sites.
    pub fn numbers(&self) -> std::ops::Range<i32> {
        self.first_site as i32..(self.first_site + self.sites) as i32
    }
}
