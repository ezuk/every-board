//! Connection games: a board of spaces whose sides belong to the players who must join them.

use ludii_core::board::Relation;
use ludii_core::site::SiteType;

use super::grid;
use super::pen::{Surface, middle, segments};
use crate::scene::palette;
use crate::scene::shape::{Colour, Path, Pos, Shape, pos};

pub(super) fn draw(surface: &Surface<'_>) -> Vec<Shape> {
    let mut shapes =
        grid::spaces(surface, surface.look.board.chequered(), Some(grid::lines(surface)));
    let sides = sides(surface);
    let width = (surface.frame.radius * 0.45).clamp(0.8, 2.6);
    let borders = borders(surface, &sides);
    let colour = |border: &Border| surface.look.players.colour(border.owner);
    // The rims of all borders lie under every colour, so that none cuts into a colour.
    for border in &borders {
        shapes.extend(border.draw(colour(border).mixed(palette::EDGE, 0.55), width + 0.6));
    }
    for border in &borders {
        shapes.extend(border.draw(colour(border), width));
    }
    shapes
}

/// The outer edges of one stretch.
struct Border {
    owner: i32,
    lines: Vec<(Pos, Pos)>,
    cuts: Vec<Cut>,
}

/// The end of a line that is cut off straight, because the border of another player starts there.
struct Cut {
    line: usize,
    /// Whether it is the end that the line names first.
    first: bool,
    /// The direction of the cut, one long.
    way: Pos,
}

impl Border {
    /// Strokes along the border with round ends, except where they are cut.
    fn draw(&self, colour: Colour, width: f32) -> Vec<Shape> {
        let half = width / 2.0;
        let mut lines = self.lines.clone();
        let mut tips = vec![];
        for cut in &self.cuts {
            let (from, to) = &mut lines[cut.line];
            let (from, end) = if cut.first { (*to, from) } else { (*from, to) };
            let at = *end;
            let length = at.distance(from).max(0.001);
            let way = unit(from, at);
            let aside = pos(-way.y, way.x);
            let lean = cut.way.x * aside.x + cut.way.y * aside.y;
            // How far from its middle the cut meets the sides of the line.
            let reach = half / lean.abs().max(0.5) * lean.signum();
            // The round end stays behind the cut, and the tip covers it.
            let back = reach.abs().min(length * 0.45);
            *end = at.towards(from, back / length);
            let start = at.towards(from, ((back + half * 0.5) / length).min(0.95));
            let on = |middle: Pos, way: Pos, by: f32| middle.moved(way.x * by, way.y * by);
            tips.push(Path::polygon([
                on(start, aside, half),
                on(at, cut.way, reach),
                on(at, cut.way, -reach),
                on(start, aside, -half),
            ]));
        }
        let line = Shape::lined(segments(lines), colour, width);
        let tips = tips.into_iter().reduce(Path::and).map(|tips| Shape::filled(tips, colour));
        [line].into_iter().chain(tips).collect()
    }
}

/// The direction from one position to another, one long.
fn unit(from: Pos, to: Pos) -> Pos {
    let length = from.distance(to).max(0.001);
    pos((to.x - from.x) / length, (to.y - from.y) / length)
}

/// One stretch of the board that a player has to reach.
struct Stretch {
    owner: i32,
    cells: Vec<usize>,
}

/// The connected stretches of every player's regions.
fn sides(surface: &Surface<'_>) -> Vec<Stretch> {
    let topology = &surface.board.topology;
    let players = surface.game.layout.features().players as i32;
    let regions = surface.game.regions.iter().filter(|r| (1..=players).contains(&r.owner));
    let mut stretches = vec![];
    for region in regions {
        let Some(sites) = region.first_sites() else { continue };
        let mut left: Vec<bool> =
            (0..topology.cells.len() as i32).map(|c| sites.contains(c)).collect();
        for start in 0..left.len() {
            if !std::mem::replace(&mut left[start], false) {
                continue;
            }
            let mut cells = vec![start];
            let mut next = 0;
            while let Some(&cell) = cells.get(next) {
                next += 1;
                let around = topology.neighbours(SiteType::Cell, cell as i32, Relation::Adjacent);
                for other in around.iter().filter_map(|&other| usize::try_from(other).ok()) {
                    if left.get_mut(other).is_some_and(|left| std::mem::replace(left, false)) {
                        cells.push(other);
                    }
                }
            }
            stretches.push(Stretch { owner: region.owner, cells });
        }
    }
    stretches
}

/// How different the ways are that two stretches face, if an edge belongs to one of them only.
const EVEN: f32 = 0.01;

/// The outer edges of every stretch. A corner that two stretches share is split between them by the
/// way its edges face. An edge that faces both ways alike is split in its middle.
fn borders(surface: &Surface<'_>, stretches: &[Stretch]) -> Vec<Border> {
    let topology = &surface.board.topology;
    let mut claims = vec![0; topology.cells.len()];
    stretches.iter().flat_map(|s| &s.cells).for_each(|&cell| claims[cell] += 1);
    // Every outer edge of a cell, with the way it faces.
    let outward = |cell: usize| {
        let centre = surface.at(SiteType::Cell, cell);
        let edges = topology.cells[cell].edges.iter().filter(|&&edge| surface.outer(edge));
        edges.filter_map(move |&edge| {
            let at = surface.at(SiteType::Edge, edge)?;
            let centre = centre?;
            Some((edge, unit(centre, at)))
        })
    };
    let facing: Vec<Pos> = stretches
        .iter()
        .map(|stretch| {
            let own = stretch.cells.iter().filter(|&&cell| claims[cell] == 1);
            let ways: Vec<Pos> = own.flat_map(|&cell| outward(cell).map(|(_, way)| way)).collect();
            middle(&ways)
        })
        .collect();
    let mut lines: Vec<Vec<(Pos, Pos)>> = vec![vec![]; stretches.len()];
    for cell in (0..claims.len()).filter(|&cell| claims[cell] > 0) {
        for (edge, way) in outward(cell) {
            let ends = surface.board.graph.edges[edge].ends;
            let [Some(a), Some(b)] = ends.map(|end| surface.at(SiteType::Vertex, end)) else {
                continue;
            };
            let towards = |at: usize, way: Pos| facing[at].x * way.x + facing[at].y * way.y;
            let near = stretches.iter().enumerate().filter(|(_, s)| s.cells.contains(&cell));
            let mut near: Vec<usize> = near.map(|(at, _)| at).collect();
            near.sort_by(|&one, &other| towards(other, way).total_cmp(&towards(one, way)));
            match near[..] {
                [one, other, ..]
                    if towards(one, way) - towards(other, way) < EVEN
                        && facing[one].distance(facing[other]) > EVEN =>
                {
                    let middle = a.towards(b, 0.5);
                    let side = unit(middle, a);
                    let is_first = towards(one, side) >= towards(other, side);
                    let (one, other) = if is_first { (one, other) } else { (other, one) };
                    lines[one].push((a, middle));
                    lines[other].push((middle, b));
                }
                [one, ..] => lines[one].push((a, b)),
                [] => {}
            }
        }
    }
    let borders = stretches.iter().zip(lines);
    let mut borders: Vec<Border> = borders
        .map(|(stretch, lines)| Border { owner: stretch.owner, lines, cuts: vec![] })
        .collect();
    let cuts: Vec<Vec<Cut>> = borders.iter().map(|border| cuts(border, &borders)).collect();
    borders.iter_mut().zip(cuts).for_each(|(border, cuts)| border.cuts = cuts);
    borders
}

/// Where a border has to be cut: where one line of it meets one line of another player. The cut
/// goes halfway between the two.
fn cuts(border: &Border, all: &[Border]) -> Vec<Cut> {
    let ends = |border: &Border| {
        let lines = border.lines.iter().enumerate();
        let both = |(line, &(a, b))| [(line, true, a, b), (line, false, b, a)];
        lines.flat_map(both).collect::<Vec<(usize, bool, Pos, Pos)>>()
    };
    let own = ends(border);
    let others = all.iter().filter(|other| other.owner != border.owner);
    let others: Vec<_> = others.flat_map(ends).collect();
    let at = |ends: &[(usize, bool, Pos, Pos)], at: Pos| {
        let there = ends.iter().filter(|(_, _, end, _)| end.distance(at) < 0.01);
        there.map(|&(_, _, _, from)| from).collect::<Vec<Pos>>()
    };
    let cut = |&(line, first, end, from): &(usize, bool, Pos, Pos)| {
        let [other] = at(&others, end)[..] else { return None };
        if at(&own, end).len() > 1 {
            return None;
        }
        let (one, other) = (unit(end, from), unit(end, other));
        let between = pos(one.x + other.x, one.y + other.y);
        // Two lines that go straight on have no direction between them.
        let straight = between.distance(pos(0.0, 0.0)) < 0.1;
        let way = if straight { pos(-one.y, one.x) } else { unit(pos(0.0, 0.0), between) };
        Some(Cut { line, first, way })
    };
    own.iter().filter_map(cut).collect()
}
