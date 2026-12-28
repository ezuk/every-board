//! What a tutorial knows about a game, all of it taken from the game's own rules and texts.

mod quotes;
mod rules;
mod told;

use ludii_core::game::Game;
use ludii_core::language::Call;
use ludii_core::site::SiteType;

pub(crate) use quotes::Quotes;
pub(crate) use rules::{Area, Result_ as Outcome, Terms, Told};
pub(crate) use told::{Change, Story, tell};

use crate::load::Loaded;
use crate::scene::Look;

/// The facts of one game, read once when its tutorial begins.
#[derive(Clone, Debug)]
pub(crate) struct Facts {
    pub(crate) title: String,
    /// The first sentence of the game's description, if it has one.
    pub(crate) summary: String,
    pub(crate) terms: Terms,
    pub(crate) told: Told,
    pub(crate) quotes: Quotes,
    /// How many games the match is made of, or 1.
    pub(crate) rounds: usize,
}

impl Facts {
    /// Reads them. `call` is the text of the game that is played first.
    pub(crate) fn new(loaded: &Loaded, call: &Call) -> Self {
        let mut games = loaded.game.games().zip(&loaded.looks);
        let (game, look) = games.next().expect("a match has a game");
        let terms = terms(game, look);
        let told = rules::read(call, &terms);
        Self {
            title: loaded.name.clone(),
            summary: loaded.about.summary().to_owned(),
            terms,
            told,
            quotes: Quotes::new(&loaded.about),
            rounds: loaded.game.games().count(),
        }
    }
}

fn terms(game: &Game, look: &Look) -> Terms {
    let board = &game.equipment.board;
    let players = game.layout.features().players as i32;
    let cells = &board.topology.cells;
    let square = !cells.is_empty() && cells.iter().all(|cell| cell.vertices.len() == 4);
    let (place, places) = match board.default_site {
        SiteType::Vertex => ("point", "points"),
        SiteType::Edge => ("line", "lines"),
        SiteType::Cell if square => ("square", "squares"),
        SiteType::Cell => ("space", "spaces"),
    };
    let names = (1..=players).map(|player| look.players.name(player)).collect();
    Terms { place, places, square, players, names }
}

#[cfg(test)]
mod tests;
