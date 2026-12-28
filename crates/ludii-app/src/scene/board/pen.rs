//! What the board styles share: the author's colours, and lines, dots and slabs.

use std::collections::HashMap;

use ludii_core::board::{Board, property};
use ludii_core::game::Game;
use ludii_core::maths;
use ludii_core::site::SiteType;

use crate::scene::frame::Frame;
use crate::scene::look::{BoardPart, BoardStyle, Ground, Look};
use crate::scene::marks::Decor;
use crate::scene::palette;
use crate::scene::shape::{Colour, Path, Pos, Shape, Step, join, pos};

/// The width of the finest line that can still be seen.
const FINEST: f32 = 0.25;

/// A board that is about to be drawn.
pub(super) struct Surface<'a> {
    pub(super) game: &'a Game,
    pub(super) board: &'a Board,
    pub(super) frame: &'a Frame,
    pub(super) look: &'a Look,
    /// What the author adds to it.
    pub(super) decor: &'a Decor,
}

impl Surface<'_> {
    /// The width of a usual line.
    pub(super) fn thin(&self) -> f32 {
        (self.frame.radius * 0.08).clamp(0.2, 0.6)
    }

    /// The width of a line of a part, as thick as the author wants it. 0 leaves it out.
    pub(super) fn width(&self, part: BoardPart, usual: f32) -> f32 {
        let thickness = self.look.board.thickness(part);
        if thickness > 0.0 { (usual * thickness).max(FINEST) } else { 0.0 }
    }

    /// Our colour for lines, one that stands out from the paper or picture under them.
    pub(super) fn lines(&self) -> Colour {
        let grounds = self.look.board.grounds.iter().rev();
        let under = grounds.filter(|ground| covers(ground)).find_map(|ground| ground.fill);
        visible(palette::LINES, under.unwrap_or(palette::PAPER))
    }

    /// The colour of a part, the author's or ours. Nothing if it is not to be seen.
    pub(super) fn colour(&self, part: BoardPart, ours: Colour) -> Option<Colour> {
        Some(self.look.board.colour(part).unwrap_or(ours)).filter(|colour| colour.alpha > 0)
    }

    /// Lines along a path in the colour and width of a part.
    pub(super) fn stroke(
        &self,
        path: Path,
        part: BoardPart,
        ours: Colour,
        width: f32,
    ) -> Option<Shape> {
        let width = self.width(part, width);
        let colour = self.colour(part, ours).filter(|_| width > 0.0 && !path.0.is_empty())?;
        Some(Shape::lined(path, colour, width))
    }

    /// Whether an edge is on the outline of the board.
    pub(super) fn outer(&self, edge: usize) -> bool {
        let edges = &self.board.topology.edges;
        edges.get(edge).is_some_and(|edge| edge.properties & property::OUTER != 0)
    }

    /// The edges that `wanted` picks, as one path, without those that the author hides or draws in
    /// another way.
    pub(super) fn edges(&self, wanted: impl Fn(usize) -> bool) -> Path {
        let edges = 0..self.board.topology.edges.len();
        let own = edges.filter(|&edge| wanted(edge) && !self.decor.replaces(edge));
        let lines = own.filter_map(|edge| self.frame.edge(edge));
        joined(lines.filter(|line| self.look.board.shows(line.is_curved())))
    }

    /// The area of all cells: the outline of the board, or every cell if there are holes between
    /// them.
    pub(super) fn area(&self) -> Path {
        let cells = self.cells(|_| true);
        let edges = (0..self.board.topology.edges.len()).filter(|&edge| self.outer(edge));
        let outline = joined(edges.filter_map(|edge| self.frame.edge(edge)));
        let (whole, parts) = (outline.area(), cells.area());
        if (whole - parts).abs() <= parts * 0.001 { outline } else { cells }
    }

    /// The outlines of the cells that `wanted` picks, as one path.
    pub(super) fn cells(&self, wanted: impl Fn(usize) -> bool) -> Path {
        let cells = (0..self.board.topology.cells.len()).filter(|&cell| wanted(cell));
        let outlines = cells.filter_map(|cell| self.frame.outline(cell as i32));
        Path(outlines.flat_map(|outline| outline.0.iter().copied()).collect())
    }

    /// Where a site is.
    pub(super) fn at(&self, kind: SiteType, site: usize) -> Option<Pos> {
        self.frame.centre(kind, site as i32)
    }

    /// The vertex in a row and column, counted from the bottom left.
    pub(super) fn vertex(&self, row: i32, column: i32) -> Option<Pos> {
        let vertices = &self.board.topology.vertices;
        let site = vertices.iter().position(|v| (v.row, v.column) == (row, column))?;
        self.at(SiteType::Vertex, site)
    }

    /// The numbers of rows and columns of vertices.
    pub(super) fn size(&self) -> (i32, i32) {
        let vertices = &self.board.topology.vertices;
        let rows = vertices.iter().map(|v| v.row + 1).max().unwrap_or(0);
        let columns = vertices.iter().map(|v| v.column + 1).max().unwrap_or(0);
        (rows, columns)
    }

    /// The sheet of paper that a board of lines is drawn on. Without it the lines would be lost on a
    /// dark background. A large picture of the author's takes its place.
    pub(super) fn sheet(&self) -> Option<Shape> {
        let edges = (0..self.board.topology.edges.len()).filter_map(|edge| self.frame.edge(edge));
        let bulges = edges.flat_map(bulge).map(|at| (at, at));
        self.sheet_around(bulges.fold(self.frame.bounds, join))
    }

    /// A sheet of paper with a margin around a box.
    pub(super) fn sheet_around(&self, (low, high): (Pos, Pos)) -> Option<Shape> {
        if self.look.board.grounds.iter().any(covers) {
            return None;
        }
        let margin = self.margin(1.15);
        let corner = low.moved(-margin, -margin);
        let (width, height) = (high.x - low.x + 2.0 * margin, high.y - low.y + 2.0 * margin);
        let sheet = Path::rounded(corner, width, height, margin.min(3.0));
        Some(Shape::filled(sheet, palette::PAPER).edged(palette::PAPER_RIM, 0.4))
    }

    /// Room around the outermost sites, compared with their radius. Pieces that stand on them stay
    /// inside.
    pub(super) fn margin(&self, part: f32) -> f32 {
        let radius = self.frame.radius;
        let drawn = self.look.board.style == Some(BoardStyle::PenAndPaper);
        let least = if drawn || self.board.default_site == SiteType::Cell { 0.0 } else { radius };
        (radius * part).min(9.0).max(least)
    }

    /// A slab that follows the outline of the cells, a margin wider than them, with a rim.
    pub(super) fn slab(&self, colour: Colour, margin: f32) -> [Shape; 2] {
        let area = self.area();
        let rim = colour.mixed(palette::GRAIN, 0.45);
        let wide = Shape::filled(area.clone(), rim).edged(rim, margin * 2.0 + 0.8);
        [wide, Shape::filled(area, colour).edged(colour, margin * 2.0)]
    }
}

/// The sine and cosine of an angle in radians, the same on every platform.
pub(super) fn sine_cosine(angle: f32) -> (f32, f32) {
    let angle = f64::from(angle);
    (maths::sin(angle) as f32, maths::cos(angle) as f32)
}

/// Some points that a curved line passes through between its ends.
fn bulge(line: &Path) -> Vec<Pos> {
    let [Step::Move(from), Step::Cubic(a, b, to)] = line.0[..] else { return vec![] };
    let at = |part: f32| {
        let [first, middle, last] = [(from, a), (a, b), (b, to)].map(|(p, q)| p.towards(q, part));
        first.towards(middle, part).towards(middle.towards(last, part), part)
    };
    [0.25, 0.5, 0.75].map(at).to_vec()
}

/// Whether a picture of the author's is large enough to draw a board on.
fn covers(ground: &Ground) -> bool {
    let filled = ground.fill.is_some_and(|fill| fill.alpha > 127);
    !ground.front && filled && ground.scale.0.min(ground.scale.1) >= 0.9
}

/// A colour for lines, made darker or lighter if it could hardly be seen on another one.
pub(super) fn visible(line: Colour, under: Colour) -> Colour {
    if (line.brightness() - under.brightness()).abs() >= 0.3 {
        line
    } else if under.brightness() > 0.42 {
        line.mixed(palette::EDGE, 0.75)
    } else {
        line.mixed(palette::PAPER, 0.75)
    }
}

/// The length of the line under a dot, long enough to be there after rounding.
const SPECK: f32 = 0.12;

/// A dot at every position, as the round ends of lines that are hardly longer than nothing.
pub(super) fn dots(
    places: impl IntoIterator<Item = Pos>,
    radius: f32,
    colour: Colour,
) -> Option<Shape> {
    let end = |at: Pos, side: f32| at.moved(side * SPECK / 2.0, 0.0);
    let dot = |at: Pos| [Step::Move(end(at, -1.0)), Step::Line(end(at, 1.0))];
    let path = Path(places.into_iter().flat_map(dot).collect());
    (radius > 0.0 && !path.0.is_empty()).then(|| Shape::lined(path, colour, radius * 2.0))
}

/// Lines from one point to another, as one path.
pub(super) fn segments(lines: impl IntoIterator<Item = (Pos, Pos)>) -> Path {
    let paths: Vec<Path> = lines.into_iter().map(|(a, b)| Path::line([a, b])).collect();
    joined(paths.iter())
}

/// A position as something that can be looked up.
fn key(at: Pos) -> (i32, i32) {
    ((at.x * 100.0).round() as i32, (at.y * 100.0).round() as i32)
}

/// One step between two points, either way round.
#[derive(Clone, Copy)]
struct Link {
    from: Pos,
    step: Step,
}

impl Link {
    fn end(self) -> Pos {
        match self.step {
            Step::Line(to) | Step::Quad(_, to) | Step::Cubic(_, _, to) => to,
            Step::Move(_) | Step::Close => self.from,
        }
    }

    /// The same line walked from its other end.
    fn reversed(self) -> Self {
        let step = match self.step {
            Step::Quad(a, _) => Step::Quad(a, self.from),
            Step::Cubic(a, b, _) => Step::Cubic(b, a, self.from),
            _ => Step::Line(self.from),
        };
        Self { from: self.end(), step }
    }

    /// The direction it leaves its start in, one long.
    fn way(self) -> Pos {
        let next = match self.step {
            Step::Quad(next, _) | Step::Cubic(next, ..) => next,
            _ => self.end(),
        };
        let length = self.from.distance(next).max(1e-6);
        pos((next.x - self.from.x) / length, (next.y - self.from.y) / length)
    }

    /// How straight another line goes on from the end of this one, from -1 to 1.
    fn onward(self, next: Self) -> f32 {
        let (back, way) = (self.reversed().way(), next.way());
        -(back.x * way.x + back.y * way.y)
    }
}

/// Lines that meet at their ends.
struct Web {
    links: Vec<Link>,
    /// The lines at every end.
    at: HashMap<(i32, i32), Vec<usize>>,
    used: Vec<bool>,
}

impl Web {
    fn new(links: Vec<Link>) -> Self {
        let mut at: HashMap<_, Vec<usize>> = HashMap::new();
        for (number, link) in links.iter().enumerate() {
            at.entry(key(link.from)).or_default().push(number);
            at.entry(key(link.end())).or_default().push(number);
        }
        Self { used: vec![false; links.len()], links, at }
    }

    /// The line left that goes on straightest from the end of another.
    fn next(&self, after: Link) -> Option<(usize, Link)> {
        let end = key(after.end());
        let left = self.at.get(&end)?.iter().filter(|&&number| !self.used[number]);
        let turned = left.map(|&number| {
            let link = self.links[number];
            (number, if key(link.from) == end { link } else { link.reversed() })
        });
        turned.max_by(|a, b| after.onward(a.1).total_cmp(&after.onward(b.1)))
    }

    /// Every line with the end first where it does not go straight on, if it has one.
    fn starts(&self) -> Vec<(usize, Link)> {
        let links = || self.links.iter().copied().enumerate();
        let ends = links().flat_map(|(number, link)| [(number, link), (number, link.reversed())]);
        let ends = ends.filter(|(_, link)| {
            let back = link.reversed();
            self.next(back).is_none_or(|(_, next)| back.onward(next) < STRAIGHT)
        });
        ends.chain(links()).collect()
    }
}

/// How straight two lines have to be to count as one.
const STRAIGHT: f32 = 0.999_999;

/// Lines of one step each, chained where their ends meet, so that the path is short.
pub(super) fn joined<'a>(paths: impl Iterator<Item = &'a Path>) -> Path {
    let links = paths.filter_map(|path| match path.0[..] {
        [Step::Move(from), step] => Some(Link { from, step }),
        _ => None,
    });
    let mut web = Web::new(links.collect());
    let mut steps = vec![];
    for (first, link) in web.starts() {
        if std::mem::replace(&mut web.used[first], true) {
            continue;
        }
        steps.extend([Step::Move(link.from), link.step]);
        let mut last = link;
        while let Some((number, next)) = web.next(last) {
            web.used[number] = true;
            match (steps.last_mut(), next.step) {
                (Some(Step::Line(end)), Step::Line(to)) if last.onward(next) >= STRAIGHT => {
                    *end = to;
                }
                _ => steps.push(next.step),
            }
            last = next;
        }
    }
    Path(steps)
}

/// The middle of some positions.
pub(super) fn middle(places: &[Pos]) -> Pos {
    let count = places.len().max(1) as f32;
    let (x, y) = places.iter().fold((0.0, 0.0), |(x, y), at| (x + at.x, y + at.y));
    pos(x / count, y / count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_that_meet_become_one() {
        let corner = [pos(0.0, 0.0), pos(1.0, 0.0), pos(1.0, 1.0), pos(0.0, 1.0)];
        let sides = [(0, 1), (2, 1), (2, 3), (0, 3)];
        let path = segments(sides.map(|(a, b)| (corner[a], corner[b])));
        assert_eq!(path.to_string(), "M0 0L1 0L1 1L0 1L0 0");
    }

    #[test]
    fn a_grid_is_drawn_with_one_line_for_each_row_and_column() {
        // The middle steps of two rows and two columns that cross come first.
        let at = |x: f32, y: f32| pos(x, y);
        let rows = [1.0, 2.0].map(|y| [1.0, 0.0, 2.0].map(|x| (at(x, y), at(x + 1.0, y))));
        let columns = [1.0, 2.0].map(|x| [1.0, 0.0, 2.0].map(|y| (at(x, y), at(x, y + 1.0))));
        let path = segments(rows.into_iter().chain(columns).flatten()).to_string();
        assert_eq!(path.matches('M').count(), 4, "{path}");
        assert_eq!(path.matches('L').count(), 4, "{path}");
    }

    #[test]
    fn our_lines_can_be_seen_on_any_background() {
        for under in [0x00_00_00, 0x4F_7A_3A, 0x6F_7F_62, 0xA0_A0_A0, 0xFF_FF_FF] {
            let under = Colour::hex(under);
            let line = visible(palette::LINES, under);
            assert!((line.brightness() - under.brightness()).abs() >= 0.25, "{under:?}");
        }
    }

    #[test]
    fn a_dot_is_a_line_with_round_ends() {
        let shape = dots([pos(1.0, 2.0)], 0.5, palette::LINES);
        let bounds = shape.and_then(|shape| shape.bounds());
        assert_eq!(bounds, Some((pos(0.44, 1.5), pos(1.56, 2.5))));
        assert_eq!(dots([pos(1.0, 2.0)], 0.0, palette::LINES), None);
        assert_eq!(dots([], 0.5, palette::LINES), None);
    }
}
