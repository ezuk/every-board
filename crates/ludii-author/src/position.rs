//! What is where in a position.

use std::fmt::Write;

use ludii_core::equipment::ContainerKind;
use ludii_core::game::Game;
use ludii_core::play::{Place, Play};
use ludii_core::site::SiteType;
use serde::Serialize;

use crate::names::Names;

/// One piece, or several that count as one, at a place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Item {
    /// Where it is, with its level in a stack.
    pub at: Place,
    /// The number of the component.
    pub what: i32,
    /// How many of them there are.
    pub count: i32,
    /// The local state.
    pub state: i32,
    /// How far it is turned.
    pub rotation: i32,
    /// The value.
    pub value: i32,
    /// Whether it belongs to the dice.
    pub is_die: bool,
}

/// Every piece in a position: on the board first, and then in hands and other places beside it.
pub fn items(game: &Game, play: &Play) -> Vec<Item> {
    let mut items = vec![];
    let features = game.layout.features();
    let on_board = [
        (SiteType::Cell, features.cells),
        (SiteType::Vertex, features.vertices),
        (SiteType::Edge, features.edges),
    ];
    for (index, container) in game.equipment.containers.iter().enumerate() {
        let Some(state) = play.state.container(index) else { continue };
        let kinds: Vec<(SiteType, usize, usize)> = match index {
            0 => on_board.iter().map(|&(kind, sites)| (kind, 0, sites)).collect(),
            _ => vec![(SiteType::Cell, container.first_site, container.sites)],
        };
        let is_die = matches!(container.kind, ContainerKind::Dice { .. });
        for (kind, first, sites) in kinds {
            if !state.kinds().any(|known| known == kind) {
                continue;
            }
            for site in (first..first + sites).filter_map(|site| i32::try_from(site).ok()) {
                let height =
                    if game.layout.is_stacking() { state.stack_size(kind, site) } else { 1 };
                for level in 0..height {
                    let what = state.what_at(kind, site, level);
                    if what == 0 {
                        continue;
                    }
                    let at = Place::at_level(kind, site, i32::try_from(level).unwrap_or(0));
                    items.push(Item {
                        at,
                        what,
                        count: state.count(kind, site),
                        state: state.state_at(kind, site, level),
                        rotation: state.rotation_at(kind, site, level),
                        value: state.value_at(kind, site, level),
                        is_die,
                    });
                }
            }
        }
    }
    items
}

/// The answers of a puzzle so far: the places that have a value, with it.
pub fn answers(game: &Game, play: &Play) -> Vec<(Place, i32)> {
    let ranges = &game.layout.features().ranges;
    let Some(board) = play.state.container(0) else { return vec![] };
    let mut answers = vec![];
    for kind in [SiteType::Cell, SiteType::Vertex, SiteType::Edge] {
        let (low, high) = ranges.of(kind);
        if low == high {
            continue;
        }
        let sites = game.equipment.board.topology.elements(kind).len();
        for site in (0..sites).filter_map(|site| i32::try_from(site).ok()) {
            if board.is_resolved(kind, site) {
                answers.push((Place::new(kind, site), board.what(kind, site)));
            }
        }
    }
    answers
}

/// Whether the game is a deduction puzzle, whose places get values instead of pieces.
pub fn is_puzzle(game: &Game) -> bool {
    game.layout.features().ranges != Default::default()
}

/// The pieces of one kind, and where they are.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Pieces {
    /// The name of the piece.
    pub piece: String,
    /// Its places, with `x3` behind one that has three of them.
    pub places: Vec<String>,
}

/// The pieces of a position by kind, in the order of the game's equipment.
pub fn by_piece(names: Names<'_>, play: &Play) -> Vec<Pieces> {
    let game = names.words.game;
    if is_puzzle(game) {
        let answers = answers(game, play).into_iter();
        let places = answers.map(|(at, value)| format!("{}={value}", names.place(at))).collect();
        return vec![Pieces { piece: "answers".to_owned(), places }];
    }
    let items = items(game, play);
    let kinds = 1..i32::try_from(names.components().len()).unwrap_or(0);
    let kinds = kinds.filter_map(|what| {
        let mut places: Vec<String> = vec![];
        for item in items.iter().filter(|item| item.what == what) {
            let mut place = names.place(Place::new(item.at.kind, item.at.site));
            if game.layout.is_stacking() && item.at.level > 0 {
                let _ = write!(place, "/{}", item.at.level + 1);
            }
            if item.count > 1 {
                let _ = write!(place, "x{}", item.count);
            }
            places.push(place);
        }
        (!places.is_empty()).then(|| Pieces { piece: names.piece(what), places })
    });
    kinds.collect()
}

/// The pieces of a position in one line.
pub fn in_words(names: Names<'_>, play: &Play) -> String {
    let kinds = by_piece(names, play);
    if kinds.iter().all(|kind| kind.places.is_empty()) {
        return "nothing is on the board".to_owned();
    }
    let kinds = kinds.iter().map(|kind| format!("{} on {}", kind.piece, kind.places.join(" ")));
    kinds.collect::<Vec<_>>().join("; ")
}
