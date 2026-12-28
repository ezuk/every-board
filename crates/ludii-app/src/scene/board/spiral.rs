//! Boards whose route winds from the rim to the middle.

use ludii_core::board::Board;
use ludii_core::site::SiteType;

use super::geometry::{all, hull, smooth};
use crate::scene::frame::Frame;
use crate::scene::look::{BoardPart, Look};
use crate::scene::shape::{Colour, Path, Pos, Shape, Step, pos};

const BAND: Colour = Colour::hex(0xEBDDBA);
const LINE: Colour = Colour::hex(0x8B6B3C);

/// A winding band on a round board, with a cross line between neighbouring places.
pub(super) fn draw(board: &Board, frame: &Frame, look: &Look) -> Vec<Shape> {
    let kind = board.default_site;
    let places: Vec<Pos> = frame.sites(kind).map(|(_, at)| at).collect();
    let fill = look.board.colour(BoardPart::Phase(0)).unwrap_or(BAND);
    let line = look.board.colour(BoardPart::InnerEdges).unwrap_or(LINE);
    let sides = sides(&places, frame.radius * 1.15);
    let (left, right): (Vec<Pos>, Vec<Pos>) = sides.iter().copied().unzip();
    let ground = fill.mixed(line, 0.45);
    let mut shapes = vec![
        Shape::filled(hull(&[&left[..], &right].concat()), ground).edged(line, 0.45),
        Shape::filled(band(&left, &right), fill).edged(line, 0.45),
    ];
    let cuts = (1..places.len()).map(|at| Path::line([halfway(&left, at), halfway(&right, at)]));
    shapes.push(Shape::lined(all(cuts), line, 0.45));
    if kind == SiteType::Vertex {
        // The route starts and ends in places of their own.
        let ends = [places.first(), places.last()].into_iter().flatten();
        let ends = ends.map(|&at| Path::circle(at, frame.radius * 1.15));
        shapes.push(Shape::filled(all(ends), fill).edged(line, 0.45));
    }
    shapes
}

/// The points to the left and right of each place, so far out that the turns do not overlap.
fn sides(places: &[Pos], half: f32) -> Vec<(Pos, Pos)> {
    let last = places.len().saturating_sub(1);
    let side = |(at, &place): (usize, &Pos)| {
        // The nearest place of another turn limits the width.
        let others = places.iter().enumerate().filter(|(other, _)| other.abs_diff(at) > 3);
        let room = others.map(|(_, &p)| place.distance(p) * 0.48).fold(half, f32::min);
        let (from, to) = (places[at.saturating_sub(1)], places[(at + 1).min(last)]);
        let length = from.distance(to).max(0.001);
        let (dx, dy) = ((to.x - from.x) / length * room, (to.y - from.y) / length * room);
        (pos(place.x - dy, place.y + dx), pos(place.x + dy, place.y - dx))
    };
    places.iter().enumerate().map(side).collect()
}

/// The point in the middle of the smooth line between a point and the one before it.
fn halfway(points: &[Pos], at: usize) -> Pos {
    let p = |index: usize| points[index.min(points.len() - 1)];
    let (a, b, c, d) = (p(at.saturating_sub(2)), p(at - 1), p(at), p(at + 1));
    let middle = |a: f32, b: f32, c: f32, d: f32| (9.0 * (b + c) - a - d) / 16.0;
    pos(middle(a.x, b.x, c.x, d.x), middle(a.y, b.y, c.y, d.y))
}

/// The outline between two smooth sides.
fn band(left: &[Pos], right: &[Pos]) -> Path {
    let back: Vec<Pos> = right.iter().rev().copied().collect();
    let mut steps = smooth(left).0;
    let return_side = smooth(&back).0.into_iter().map(|step| match step {
        Step::Move(at) => Step::Line(at),
        step => step,
    });
    steps.extend(return_side);
    steps.push(Step::Close);
    Path(steps)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_band_is_narrower_where_turns_are_close() {
        let mut places: Vec<Pos> = (0..6).map(|i| pos(i as f32 * 4.0, 0.0)).collect();
        places.extend((0..6).rev().map(|i| pos(i as f32 * 4.0, 2.0)));
        let wide = |(a, b): (Pos, Pos)| a.distance(b);
        let sides = sides(&places, 3.0);
        assert!(wide(sides[1]) < 2.0);
        assert!(wide(sides[5]) > 0.0);
    }
}
