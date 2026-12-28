//! Surakarta boards: a square grid with loops around its corners that captures travel along.

use ludii_core::site::SiteType;

use super::pen::{Surface, dots};
use crate::scene::look::BoardPart;
use crate::scene::palette;
use crate::scene::shape::{Path, Pos, Shape, Step, join};

/// How far the control points of a quarter circle are from its ends, for a radius of 1.
const QUARTER: f32 = 0.552_284_8;

pub(super) fn draw(surface: &Surface<'_>) -> Vec<Shape> {
    let mut shapes = vec![];
    if let Some(fill) = surface.look.board.colour(BoardPart::Phase(0)) {
        shapes.push(Shape::filled(surface.area(), fill));
    }
    let width = surface.thin() * 1.5;
    let grid = surface.edges(|_| true);
    shapes.extend(surface.stroke(grid, BoardPart::InnerEdges, surface.lines(), width));
    // Every loop is a track in both directions, so every second one is drawn.
    let tracks = surface.board.tracks.iter().step_by(2).enumerate();
    for (number, track) in tracks {
        let sites: Vec<Pos> = track
            .stops
            .iter()
            .filter_map(|stop| surface.frame.centre(SiteType::Vertex, stop.site))
            .collect();
        let loops = loops(surface, &sites);
        // As in Java, the colours after the one for the spaces are for the loops.
        let ours = palette::LOOPS[number % palette::LOOPS.len()];
        let colour = surface.colour(BoardPart::Phase(number + 1), ours);
        if let (Some(colour), false) = (colour, loops.0.is_empty()) {
            shapes.push(Shape::lined(loops, colour, width * 2.0));
        }
    }
    let places = surface.frame.sites(SiteType::Vertex).map(|(_, at)| at);
    let dot = surface.colour(BoardPart::InnerVertices, surface.lines());
    let radius = surface.width(BoardPart::InnerVertices, width * 1.5);
    shapes.extend(dot.and_then(|colour| dots(places, radius, colour)));
    // The loops reach beyond the grid, and the paper goes under all of it.
    let bounds = shapes.iter().filter_map(Shape::bounds).reduce(join);
    let sheet = surface.sheet_around(bounds.unwrap_or(surface.frame.bounds));
    sheet.into_iter().chain(shapes).collect()
}

/// The path of a track: straight along the grid, and three quarters of a circle round a corner where
/// it jumps.
fn loops(surface: &Surface<'_>, sites: &[Pos]) -> Path {
    let (low, high) = surface.frame.bounds;
    let corners = [low, high, Pos { x: low.x, y: high.y }, Pos { x: high.x, y: low.y }];
    let step = surface.frame.radius * 2.0;
    let mut steps = vec![];
    for (number, &from) in sites.iter().enumerate() {
        let to = sites[(number + 1) % sites.len()];
        if number == 0 {
            steps.push(Step::Move(from));
        }
        let around = |corner: &Pos| corner.distance(from) + corner.distance(to);
        let corner = corners.into_iter().min_by(|a, b| around(a).total_cmp(&around(b)));
        match corner {
            Some(corner) if from.distance(to) > step * 1.2 => steps.extend(arc(corner, from, to)),
            _ => steps.push(Step::Line(to)),
        }
    }
    Path(steps)
}

/// The long way from `from` to `to` round a centre that both are the same distance from.
fn arc(centre: Pos, from: Pos, to: Pos) -> [Step; 3] {
    let turn = |p: Pos, way: f32| centre.moved(-way * (p.y - centre.y), way * (p.x - centre.x));
    let thrice = |way: f32| turn(turn(turn(from, way), way), way);
    let way = if thrice(1.0).distance(to) < thrice(-1.0).distance(to) { 1.0 } else { -1.0 };
    let mut at = from;
    [0, 1, 2].map(|quarter| {
        let next = turn(at, way);
        // The tangent at a point is its radius turned a quarter the same way.
        let leave = at.moved((next.x - centre.x) * QUARTER, (next.y - centre.y) * QUARTER);
        let arrive = next.moved((at.x - centre.x) * QUARTER, (at.y - centre.y) * QUARTER);
        at = next;
        Step::Cubic(leave, arrive, if quarter == 2 { to } else { next })
    })
}

#[cfg(test)]
mod tests {
    use crate::scene::shape::pos;

    use super::*;

    #[test]
    fn a_loop_goes_the_long_way_round_its_corner() {
        let steps = arc(pos(0.0, 0.0), pos(1.0, 0.0), pos(0.0, 1.0));
        let Step::Cubic(_, _, first) = steps[0] else { panic!("not a curve") };
        assert_eq!(first, pos(0.0, -1.0));
        let Step::Cubic(_, _, last) = steps[2] else { panic!("not a curve") };
        assert_eq!(last, pos(0.0, 1.0));
    }
}
