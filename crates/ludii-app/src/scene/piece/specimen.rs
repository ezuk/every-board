//! One picture of every kind of piece of a game, for the check that they can be told apart.

use ludii_core::equipment::{Component, ComponentKind};
use ludii_core::game::Game;
use ludii_core::site::SiteType;

use super::alike::looks;
use super::face::{self, Name};
use super::tags::Tags;
use super::{Site, ground, large, site_colours, tag_shapes};
use crate::scene::art;
use crate::scene::board::Form;
use crate::scene::look::{Look, Style, Subject};
use crate::scene::seen::Seen;
use crate::scene::shape::{Shape, pos};

/// One kind of piece as it looks in a fresh game.
#[derive(Clone, Debug)]
pub struct Specimen {
    /// The number of the component.
    pub component: usize,
    /// What its picture is looked up by.
    pub name: String,
    /// Whether that name finds a picture, or the piece needs none.
    pub pictured: bool,
    /// What is painted.
    pub shapes: Vec<Shape>,
    /// The same for pictures that nobody can tell apart.
    pub looks: String,
}

/// For every kind of piece whose picture has another name than the piece: its number, and the name of
/// that picture, or nothing if the name of the piece is written on it instead.
pub fn borrowed_pictures(game: &Game, look: &Look) -> Vec<(usize, Option<String>)> {
    let borrowed = |specimen: Specimen| {
        let found = face::found_name(&specimen.name);
        let is_own = match &found {
            Some(found) => found.eq_ignore_ascii_case(&specimen.name),
            None => specimen.pictured,
        };
        (!is_own).then_some((specimen.component, found))
    };
    specimens_of(game, look).into_iter().filter_map(borrowed).collect()
}

/// Every kind of piece of a game as it is drawn, seen by someone who may see all of it.
pub fn specimens_of(game: &Game, look: &Look) -> Vec<Specimen> {
    specimens(game, look, &super::tags(game, look))
}

/// Every kind of piece with these letters on it.
pub(super) fn specimens(game: &Game, look: &Look, tags: &Tags) -> Vec<Specimen> {
    let form = Form::of(&game.equipment.board, look);
    let board = form.frame(&game.equipment.board, look);
    let backdrop = crate::scene::empty(game, look, form, &board);
    let under = ground(site_colours(&backdrop, &board, game.equipment.board.default_site));
    // Beside the board, so that nothing depends on where it is.
    let place =
        Site { kind: SiteType::Cell, site: 0, container: 1, frame: &board, at: pos(0.0, 0.0) };
    let components = game.equipment.components.iter().enumerate().skip(1);
    let specimen = |(number, component): (usize, &Component)| {
        let piece = Seen {
            what: Some(number),
            who: Some(component.owner),
            state: Some(0),
            value: Some(component.value.max(0)),
            rotation: Some(0),
        };
        let (name, pictured) = pictured(look, component, &place.subject(Some(component), piece));
        // A die differs from another by any of its faces, so all of them are looked at.
        let faces = match &component.kind {
            ComponentKind::Die { faces, .. } => faces.len().clamp(1, 20),
            _ => 1,
        };
        let draw = |face: usize| {
            let piece = Seen { state: Some(face as i32), ..piece };
            let portrait = if large::covers_cells(component) {
                large::portrait(game, look, &board, component, piece, &place)
            } else {
                let subject = place.subject(Some(component), piece);
                face::portrait(game, look, Some(component), piece, &subject, under)
            };
            let tag = tags.get(&number).into_iter().flat_map(|tag| tag_shapes(tag));
            portrait.shapes.into_iter().chain(tag)
        };
        let shapes: Vec<Shape> = (0..faces).flat_map(draw).collect();
        let looks = looks(&shapes);
        Specimen { component: number, name, pictured, shapes, looks }
    };
    components.map(specimen).collect()
}

/// What the picture of a piece is looked up by, and whether that finds one or none is needed.
fn pictured(look: &Look, component: &Component, subject: &Subject<'_>) -> (String, bool) {
    let Name::Of(name) = face::picture_name(look, Some(component), subject) else {
        return (String::new(), true);
    };
    let found = match look.pieces.style(subject) {
        _ if large::covers_cells(component) => true,
        Some(Style::Text | Style::ExtendedXiangqi | Style::NativeAmericanDice) => true,
        Some(Style::ExtendedShogi) if art::shogi(&name).is_some() => true,
        _ => face::picture(&name, face::Paint::PLAIN).is_some(),
    };
    (name, found)
}
