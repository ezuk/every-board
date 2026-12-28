//! Snakes and ladders: numbered squares, with the jumps that the game lists drawn between them.

use ludii_core::board::Topology;
use ludii_core::equipment::Equipment;
use ludii_core::language::Arg;
use ludii_core::site::SiteType;

use super::geometry::{all, smooth};
use crate::scene::frame::Frame;
use crate::scene::look::{BoardPart, Look};
use crate::scene::palette;
use crate::scene::shape::{Colour, Path, Pos, Shape, pos};

const SQUARES: [Colour; 2] = [Colour::hex(0xE4E7DA), Colour::hex(0xC9D6BC)];
const NUMBER: Colour = Colour::hex(0x55624A);
const LADDER: Colour = Colour::hex(0xB86A1F);
const SNAKE: Colour = Colour::hex(0x3E7D46);

/// The squares, numbered along the route, then the ladders and snakes over them.
pub(super) fn draw(equipment: &Equipment, frame: &Frame, look: &Look) -> Vec<Shape> {
    let board = &equipment.board;
    let numbers: Vec<i32> = match board.tracks.first() {
        Some(track) => track.stops.iter().map(|stop| stop.site).collect(),
        None => (0..board.topology.cells.len() as i32).collect(),
    };
    let shade = |site: i32| {
        let cell = usize::try_from(site).ok().and_then(|site| board.topology.cells.get(site));
        cell.map_or(0, |cell| (cell.row + cell.column).rem_euclid(2) as usize)
    };
    let mut colours = [vec![], vec![]];
    for (site, _) in frame.sites(SiteType::Cell) {
        colours[shade(site)].extend(frame.outline(site).cloned());
    }
    let given = |shade: usize| look.board.colour(BoardPart::Phase(shade)).unwrap_or(SQUARES[shade]);
    let line = look.board.colour(BoardPart::InnerEdges).unwrap_or(palette::LINES);
    let mut shapes: Vec<Shape> = colours
        .into_iter()
        .enumerate()
        .map(|(shade, squares)| Shape::filled(all(squares), given(shade)).edged(line, 0.3))
        .collect();
    let order = |site: i32| numbers.iter().position(|&other| other == site);
    let mut jumps = jumps(equipment, &board.topology);
    // Ladders lie under the snakes.
    jumps.sort_by_key(|&(from, to)| order(from) > order(to));
    for (from, to) in jumps {
        let ends = frame.centre(SiteType::Cell, from).zip(frame.centre(SiteType::Cell, to));
        let Some((start, end)) = ends else { continue };
        if order(from) < order(to) {
            shapes.extend(ladder(start, end, frame.radius));
        } else {
            shapes.extend(snake(start, end, frame.radius));
        }
    }
    // The numbers stay readable on top of the jumps.
    let size = frame.radius * 0.6;
    for (number, &site) in numbers.iter().enumerate() {
        if let Some(at) = frame.centre(SiteType::Cell, site) {
            let at = at.moved(0.0, -frame.radius * 0.5);
            shapes.push(Shape::Text {
                text: (number + 1).to_string(),
                at,
                size,
                ink: NUMBER.into(),
                rim: Some(given(shade(site)).into()),
                bold: true,
            });
        }
    }
    shapes
}

/// The pairs of squares that the game's maps join.
fn jumps(equipment: &Equipment, topology: &Topology) -> Vec<(i32, i32)> {
    let site = |arg: &Arg| match arg {
        Arg::Text(label) => topology.site_called(SiteType::Cell, label),
        Arg::Int(site) => Some(*site),
        _ => None,
    };
    let mut pairs = vec![];
    for map in &equipment.maps {
        map.visit(&mut |call| {
            if call.name() == "Pair" {
                let mut ends = call.args.iter().filter_map(&site);
                pairs.extend(ends.next().zip(ends.next()).filter(|(from, to)| from != to));
            }
        });
    }
    pairs
}

/// A point beside the line from `a` to `b`, so far along it and so far to its side.
fn beside(a: Pos, b: Pos, along: f32, side: f32) -> Pos {
    let length = a.distance(b).max(0.001);
    let (dx, dy) = ((b.x - a.x) / length, (b.y - a.y) / length);
    pos(a.x + dx * length * along - dy * side, a.y + dy * length * along + dx * side)
}

fn ladder(a: Pos, b: Pos, radius: f32) -> [Shape; 2] {
    let half = radius * 0.3;
    let rail = |side| Path::line([beside(a, b, 0.0, side), beside(a, b, 1.0, side)]);
    let rungs = (a.distance(b) / (radius * 0.6)).round().max(2.0);
    let rungs = (1..rungs as usize).map(|rung| {
        let along = rung as f32 / rungs;
        Path::line([beside(a, b, along, half), beside(a, b, along, -half)])
    });
    let ladder = all([rail(half), rail(-half)].into_iter().chain(rungs));
    [
        Shape::lined(ladder.clone(), palette::EDGE.faded(150), radius * 0.2),
        Shape::lined(ladder, LADDER, radius * 0.13),
    ]
}

/// A snake with its head at `head` and its tail at `tail`.
fn snake(head: Pos, tail: Pos, radius: f32) -> [Shape; 3] {
    let bends = (head.distance(tail) / (radius * 2.2)).round().max(2.0) as usize;
    let points: Vec<Pos> = (0..=bends)
        .map(|bend| {
            let sway = match bend {
                0 => 0.0,
                bend if bend == bends => 0.0,
                bend if bend % 2 == 1 => radius * 0.45,
                _ => -radius * 0.45,
            };
            beside(head, tail, bend as f32 / bends as f32, sway)
        })
        .collect();
    let body = smooth(&points);
    let skull = Path::circle(head, radius * 0.3);
    [
        Shape::lined(body.clone(), palette::EDGE, radius * 0.3),
        Shape::lined(body, SNAKE, radius * 0.2),
        Shape::filled(skull, SNAKE).edged(palette::EDGE, radius * 0.07),
    ]
}
