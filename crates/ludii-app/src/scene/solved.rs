//! What is written into a deduction puzzle: its given numbers and the player's answers.

use ludii_core::play::Place;
use ludii_core::site::SiteType;

use super::board::clue;
use super::look::BoardStyle;
use super::piece::Drawings;
use super::seen::Sight;
use super::shape::{Path, Pos, Shape, pos};
use super::{Sprite, palette, piece};

/// How large the square of a number is, compared with the radius of a cell, and of a point, which
/// has only a small box or nothing around it.
const IN_CELL: f32 = 1.8;
const ON_POINT: f32 = 1.05;

/// What is written on a site, or `None` if the game is no such puzzle or a stroke says it.
pub(super) fn mark(
    sight: &Sight<'_>,
    drawings: &mut Drawings<'_>,
    place: Place,
    at: Pos,
    radius: f32,
) -> Option<Vec<Sprite>> {
    if !sight.is_puzzle() {
        return None;
    }
    let Some(value) = sight.answer(place) else { return Some(vec![]) };
    let strokes = drawings.look.board.style == Some(BoardStyle::PenAndPaper);
    if strokes && place.kind == SiteType::Edge {
        return (value == 0).then(|| vec![cross(drawings, at, radius)]);
    }
    let size = radius * if place.kind == SiteType::Cell { IN_CELL } else { ON_POINT };
    let answer = piece::value(drawings, value, place, at, radius).unwrap_or_else(|| {
        let given = sight.is_given(place);
        let name = format!("{} {value}", if given { "given" } else { "answer" });
        drawings.plain(&name, || vec![number(value, given)]);
        Sprite::new(name, 0, at, size)
    });
    let Some(clue) = clue(sight.game, place) else { return Some(vec![answer]) };
    // The clue printed on the site moves to a corner.
    let blank = Sprite::new("blank".to_owned(), 0, at, size);
    drawings.plain("blank", || {
        let square = Path::rounded(pos(-0.5, -0.5), 1.0, 1.0, 0.15);
        vec![Shape::filled(square, palette::PAPER)]
    });
    let name = format!("clue {clue}");
    drawings.plain(&name, || {
        vec![Shape::sign(clue.to_string(), pos(0.0, 0.0), 0.8, palette::EDGE).within(0.95)]
    });
    let corner = at.moved(-radius * 0.6, -radius * 0.6);
    Some(vec![blank, answer, Sprite::new(name, 0, corner, radius * 0.7)])
}

/// A number: bold in black if it is given, and in blue ink if the player wrote it.
fn number(value: u32, given: bool) -> Shape {
    let text = value.to_string();
    let size = if text.len() > 1 { 0.62 } else { 0.8 };
    let ink = if given { palette::EDGE } else { palette::PEN };
    let mut shape = Shape::text(text, pos(0.0, 0.0), size, ink).within(0.95);
    if let Shape::Text { bold, .. } = &mut shape {
        *bold = given;
    }
    shape
}

/// A cross on an edge that is known to have no line.
fn cross(drawings: &mut Drawings<'_>, at: Pos, radius: f32) -> Sprite {
    let line = |x: f32| Path::line([pos(-x, -0.4), pos(x, 0.4)]);
    let shape = Shape::lined(line(0.4).and(line(-0.4)), palette::PEN, 0.16);
    drawings.plain("cross", || vec![shape]);
    Sprite::new("cross".to_owned(), 0, at, (radius * 0.55).clamp(1.5, 5.0))
}
