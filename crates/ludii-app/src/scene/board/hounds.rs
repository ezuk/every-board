//! The peg board of Hounds and Jackals: two rows of holes for each player, joined at the top.

use ludii_core::site::SiteType;

use super::geometry::{all, hull};
use crate::scene::frame::Frame;
use crate::scene::look::{BoardPart, Look};
use crate::scene::shape::{Colour, Path, Pos, Shape, Step, pos};

const IVORY: Colour = Colour::hex(0xEFE0C2);
const EDGE: Colour = Colour::hex(0x7F6E58);
const MARK: Colour = Colour::hex(0x9A6A34);
const HOLE: Colour = Colour::hex(0x6B5236);
/// The holes with a second ring, as the style of the board has them.
const SPECIAL: [i32; 15] = [0, 5, 7, 9, 14, 19, 24, 29, 34, 36, 38, 43, 48, 53, 58];
/// The holes that lines join, two by two.
const JOINED: [(i32, i32); 4] = [(9, 7), (38, 36), (5, 19), (34, 48)];

pub(super) fn draw(frame: &Frame, look: &Look) -> Vec<Shape> {
    let holes: Vec<(i32, Pos)> = frame.sites(SiteType::Vertex).collect();
    let centres: Vec<Pos> = holes.iter().map(|&(_, at)| at).collect();
    let fill = look.board.colour(BoardPart::Phase(0)).unwrap_or(IVORY);
    let radius = frame.radius;
    let body = hull(&centres);
    let mut shapes = vec![
        Shape::filled(body.clone(), EDGE).edged(EDGE, radius * 4.0 + 1.0),
        Shape::filled(body, fill).edged(fill, radius * 4.0),
    ];
    let at = |site: i32| frame.centre(SiteType::Vertex, site);
    let middle = f32::midpoint(frame.bounds.0.x, frame.bounds.1.x);
    let joins =
        JOINED.iter().filter_map(|&(from, to)| Some(join(at(from)?, at(to)?, middle, radius)));
    shapes.push(Shape::lined(all(joins), MARK, radius * 0.3));
    let rings = holes.iter().filter(|(site, _)| SPECIAL.contains(site));
    let rings = rings.map(|&(_, at)| Path::circle(at, radius * 1.05));
    shapes.push(Shape::filled(all(rings), fill).edged(MARK, radius * 0.3));
    let pits = centres.iter().map(|&at| Path::circle(at, radius * 0.45));
    shapes.push(Shape::filled(all(pits), HOLE));
    shapes
}

/// The line between two joined holes. It crosses over to another column, or goes around the holes
/// between two of the same column on the side away from the middle.
fn join(a: Pos, b: Pos, middle: f32, radius: f32) -> Path {
    let out = if a.x < middle { radius * 3.0 } else { -radius * 3.0 };
    let (from, to) = if (a.x - b.x).abs() < 0.5 { (-out, -out) } else { (out, -out) };
    let curve = Step::Cubic(pos(a.x + from, a.y), pos(b.x + to, b.y), b);
    Path(vec![Step::Move(a), curve])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joins_are_mirrored_around_the_middle() {
        let mirror = |at: Pos| pos(60.0 - at.x, at.y);
        let ends = [(pos(10.0, 5.0), pos(20.0, 15.0)), (pos(20.0, 20.0), pos(20.0, 30.0))];
        for (a, b) in ends {
            let left = join(a, b, 30.0, 1.0);
            assert_eq!(join(mirror(a), mirror(b), 30.0, 1.0), left.map(mirror));
        }
    }
}
