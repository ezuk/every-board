//! What tells players apart whose colours do not: a piece of each of them, as it is drawn.

use std::sync::Arc;

use ludii_core::game::Game;

use crate::scene::shape::{Colour, Shape};
use crate::scene::{Look, Specimen, specimens};

/// How far apart two colours can be, over red, green and blue together, and still look the same in a
/// small dot.
const ALIKE: u16 = 48;

/// The picture of a piece, in a square from -0.5 to 0.5.
pub(super) type Token = Arc<Vec<Shape>>;

/// A piece for each player whose colour looks like that of another, the first player first. It is of
/// a kind that those with the same colour have too and that looks different for each, if there is one.
pub(super) fn tokens(game: &Game, look: &Look) -> Vec<Option<Token>> {
    let players = 1..=game.layout.features().players as i32;
    let colour = |player| look.players.colour(player);
    let rivals = |player: i32| {
        let is_rival = move |&other: &i32| other != player && alike(colour(other), colour(player));
        players.clone().filter(is_rival)
    };
    if players.clone().all(|player| rivals(player).next().is_none()) {
        return vec![None; players.count()];
    }
    let pieces = specimens(game, look);
    let of = |player: i32| {
        let owner = move |piece: &&Specimen| {
            let component = game.equipment.components.get(piece.component);
            component.is_some_and(|component| component.owner == player)
        };
        pieces.iter().filter(owner).filter(|piece| !piece.shapes.is_empty())
    };
    let kind = |piece: &Specimen| {
        let component = game.equipment.components.get(piece.component);
        component.map(|component| component.name.trim_end_matches(|c: char| c.is_ascii_digit()))
    };
    let token = |player: i32| {
        rivals(player).next()?;
        let is_matched = |piece: &&Specimen| {
            rivals(player).all(|rival| {
                of(rival).any(|other| kind(other) == kind(piece) && other.looks != piece.looks)
            })
        };
        let is_own = |piece: &&Specimen| {
            rivals(player).all(|rival| of(rival).all(|other| other.looks != piece.looks))
        };
        let piece = of(player).find(is_matched).or_else(|| of(player).find(is_own))?;
        Some(Arc::new(piece.shapes.clone()))
    };
    players.clone().map(token).collect()
}

fn alike(a: Colour, b: Colour) -> bool {
    let apart = a.rgb.iter().zip(b.rgb).map(|(a, b)| u16::from(a.abs_diff(b)));
    apart.sum::<u16>() < ALIKE
}
