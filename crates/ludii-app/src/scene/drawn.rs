//! What is drawn on a board instead of put on it: strokes along edges, dots on points and filled
//! cells.

use ludii_core::maths;
use ludii_core::play::Place;
use ludii_core::site::SiteType;

use super::frame::Frame;
use super::look::BoardStyle;
use super::piece::Drawings;
use super::seen::{Seen, Sight};
use super::shape::{Colour, Path, Pos, Shape, pos};
use super::{Sprite, palette};

/// How wide a stroke is, and how large a dot, compared with the radius of a site.
const STROKE: f32 = 0.22;
const DOT: f32 = 0.75;
/// The widest a stroke gets, on boards with very long edges.
const WIDEST: f32 = 1.7;
/// How much of a cell is filled. What is left shows the lines and marks under it.
const FILLED: f32 = 0.94;

/// The mark for the piece on a site, or `None` if the game has pieces on such sites like any other.
pub(super) fn mark(
    sight: &Sight<'_>,
    drawings: &mut Drawings<'_>,
    frame: &Frame,
    place: Place,
) -> Option<Vec<Sprite>> {
    let Place { kind, site, .. } = place;
    let board = &drawings.look.board;
    let is_drawn = match kind {
        SiteType::Cell => board.fills_cells(),
        SiteType::Edge | SiteType::Vertex => board.style == Some(BoardStyle::PenAndPaper),
    };
    if !is_drawn {
        return None;
    }
    let level = sight.height(kind, site).checked_sub(1);
    let piece = level.and_then(|level| Some((level, sight.piece(kind, site, level)?)));
    let Some((level, piece)) = piece else { return Some(vec![]) };
    let ink = Ink::new(sight, drawings, piece);
    let mut sprite = match kind {
        SiteType::Cell => filling(drawings, frame, site, &ink),
        SiteType::Edge => stroke(drawings, frame, site, &ink),
        SiteType::Vertex => dot(drawings, frame, site, &ink),
    }?;
    sprite.level = level;
    Some(vec![sprite])
}

/// The colour of the player who drew something, and a name for it.
struct Ink {
    name: String,
    colour: Colour,
}

impl Ink {
    fn new(sight: &Sight<'_>, drawings: &Drawings<'_>, piece: Seen) -> Self {
        // One player draws everything in a puzzle.
        let owner = if sight.is_puzzle() { Some(1) } else { owner(sight, piece) };
        Self {
            name: owner.map_or("?".to_owned(), |owner| owner.to_string()),
            colour: owner.map_or(palette::NOBODY, |owner| drawings.look.players.colour(owner)),
        }
    }
}

/// The player whose piece this is, if the viewer may know.
fn owner(sight: &Sight<'_>, piece: Seen) -> Option<i32> {
    piece.who?;
    let component = sight.game.equipment.components.get(piece.what?)?;
    Some(component.owner)
}

/// A dot on a point.
fn dot(drawings: &mut Drawings<'_>, frame: &Frame, site: i32, ink: &Ink) -> Option<Sprite> {
    let at = frame.centre(SiteType::Vertex, site)?;
    let name = format!("dot {}", ink.name);
    let circle = Path::circle(pos(0.0, 0.0), 0.45);
    drawings.plain(&name, || vec![Shape::filled(circle, ink.colour).edged(palette::EDGE, 0.08)]);
    Some(Sprite::new(name, 0, at, (frame.radius * DOT).clamp(1.2, 6.0)))
}

/// A stroke along an edge, with a dark line around it. It bends the way the edge does.
fn stroke(drawings: &mut Drawings<'_>, frame: &Frame, site: i32, ink: &Ink) -> Option<Sprite> {
    let edge = frame.edge(usize::try_from(site).ok()?)?;
    let (from, to) = (edge.positions().next()?, edge.positions().last()?);
    let length = from.distance(to).max(0.01);
    // Strokes of the same shape share a picture.
    let width = (frame.radius * STROKE).clamp(0.5, WIDEST) / length;
    let part = (width * 200.0).round().max(1.0);
    let level = levelled(edge, from, to);
    let bend = if level.is_curved() { level.to_string() } else { String::new() };
    let name = format!("stroke {} {part}{bend}", ink.name);
    let width = part / 200.0;
    drawings.plain(&name, || {
        let rim = Shape::lined(level.clone(), palette::EDGE, width * 1.5);
        vec![rim, Shape::lined(level, ink.colour, width)]
    });
    let mut sprite = Sprite::new(name, 0, from.towards(to, 0.5), length);
    sprite.turn = direction(from, to);
    Some(sprite)
}

/// A line turned and scaled so that it runs from the left to the right of a square of one by one.
fn levelled(line: &Path, from: Pos, to: Pos) -> Path {
    let length = from.distance(to).max(0.01);
    let middle = from.towards(to, 0.5);
    let along = pos((to.x - from.x) / length, (to.y - from.y) / length);
    let short = |number: f32| (number / length * 100.0).round() / 100.0;
    line.map(|p| {
        let (x, y) = (p.x - middle.x, p.y - middle.y);
        pos(short(x * along.x + y * along.y), short(y * along.x - x * along.y))
    })
}

/// The way from one position to another, in degrees clockwise from the right.
fn direction(from: Pos, to: Pos) -> f32 {
    let angle = maths::atan2(f64::from(to.y - from.y), f64::from(to.x - from.x));
    maths::to_degrees(angle) as f32
}

/// A cell filled almost to its lines.
fn filling(drawings: &mut Drawings<'_>, frame: &Frame, site: i32, ink: &Ink) -> Option<Sprite> {
    let at = frame.centre(SiteType::Cell, site)?;
    let outline = around(frame, site, at)?;
    let size = reach(&outline);
    // Cells with the same outline share the picture of the first of them.
    let same = |&(other, centre): &(i32, Pos)| {
        around(frame, other, centre).is_some_and(|other| alike(&outline, &other))
    };
    let first = frame.sites(SiteType::Cell).find(same);
    let first = first.and_then(|(first, centre)| Some((first, around(frame, first, centre)?)));
    let (first, drawn) = first.unwrap_or_else(|| (site, outline.clone()));
    let name = format!("cell {} {first}", ink.name);
    drawings.plain(&name, || {
        let part = FILLED / reach(&drawn);
        vec![Shape::filled(drawn.map(|p| pos(p.x * part, p.y * part)), ink.colour)]
    });
    Some(Sprite::new(name, 0, at, size))
}

/// The width of the square around its middle that just holds an outline.
fn reach(outline: &Path) -> f32 {
    outline.positions().map(|p| p.x.abs().max(p.y.abs())).fold(0.01, f32::max) * 2.0
}

/// The outline of a cell, measured from its centre.
fn around(frame: &Frame, cell: i32, centre: Pos) -> Option<Path> {
    Some(frame.outline(cell)?.map(|p| p.moved(-centre.x, -centre.y)))
}

/// Whether two outlines are the same as far as anyone can see.
fn alike(a: &Path, b: &Path) -> bool {
    let near = |(a, b): (Pos, Pos)| a.distance(b) < 0.02;
    a.0.len() == b.0.len()
        && a.positions().count() == b.positions().count()
        && a.positions().zip(b.positions()).all(near)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::shape::Step;

    #[test]
    fn a_stroke_turns_the_way_its_edge_runs() {
        let origin = pos(0.0, 0.0);
        assert!((direction(origin, pos(1.0, 0.0))).abs() < 1e-3);
        assert!((direction(origin, pos(0.0, 1.0)) - 90.0).abs() < 1e-3);
    }

    #[test]
    fn a_stroke_bends_the_way_its_edge_does() {
        let (from, to) = (pos(2.0, 2.0), pos(2.0, 6.0));
        let edge = Path(vec![Step::Move(from), Step::Cubic(pos(3.0, 3.0), pos(3.0, 5.0), to)]);
        // Going down, the right is where the top is in the level picture.
        assert_eq!(levelled(&edge, from, to).to_string(), "M-0.5 0C-0.25 -0.25 0.25 -0.25 0.5 0");
    }
}
