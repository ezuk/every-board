//! The boards of puzzles: paper, the boxes of Sudoku, and the clues that are printed on them.

use std::collections::HashSet;

use ludii_core::game::Game;
use ludii_core::language::{Arg, Call};
use ludii_core::play::Place;
use ludii_core::site::SiteType;

use super::pen::{Surface, dots, middle, segments};
use crate::scene::look::{BoardPart, BoardStyle};
use crate::scene::palette;
use crate::scene::shape::{Colour, Dash, Path, Pos, Shape};

/// The colour of printed numbers and signs.
const PRINT: Colour = palette::EDGE;
/// The squares of a Kakuro board that take no number.
const BLOCKED: Colour = Colour::hex(0x3A4038);

pub(super) fn draw(surface: &Surface<'_>, style: BoardStyle) -> Vec<Shape> {
    let clues = clues(surface.game);
    match style {
        BoardStyle::Futoshiki => futoshiki(surface, &clues),
        BoardStyle::Hashi => islands(surface, &clues),
        BoardStyle::Kakuro => kakuro(surface, &clues),
        _ if surface.board.default_site != SiteType::Cell => dotted(surface, &clues),
        _ => {
            let mut shapes = paper(surface);
            let boxed = matches!(style, BoardStyle::Sudoku | BoardStyle::UltimateTicTacToe);
            if boxed {
                shapes.extend(boxes(surface));
            }
            if style == BoardStyle::Sudoku {
                shapes.extend(groups(surface));
            }
            shapes.extend(printed(surface, &clues));
            shapes
        }
    }
}

/// The clues of a puzzle whose board is drawn some other way.
pub(super) fn clues_of(surface: &Surface<'_>) -> Vec<Shape> {
    printed(surface, &clues(surface.game))
}

/// A printed clue: the sites it speaks about and its number.
struct Clue {
    kind: SiteType,
    sites: Vec<usize>,
    number: Option<i32>,
}

/// The clues of a puzzle, as its equipment lists them.
fn clues(game: &Game) -> Vec<Clue> {
    game.equipment.hints.iter().flat_map(read).collect()
}

/// The clue that is printed in the middle of a site.
pub(crate) fn clue(game: &Game, at: Place) -> Option<i32> {
    let site = usize::try_from(at.site).ok()?;
    let clues = clues(game).into_iter();
    clues.filter(|clue| clue.kind == at.kind && clue.sites == [site]).find_map(|clue| clue.number)
}

fn read(item: &Call) -> Vec<Clue> {
    let kind = match item.arg("type") {
        Arg::Word(word) => SiteType::from_name(word.name),
        _ => None,
    };
    let kind = kind.unwrap_or(SiteType::Cell);
    let site = |arg: &Arg| match arg {
        Arg::Int(site) => usize::try_from(*site).ok(),
        _ => None,
    };
    let clue = |hint: &Call| {
        let sites = match hint.arg("region") {
            Arg::List(sites) => sites.iter().filter_map(site).collect(),
            _ => site(hint.arg("site")).into_iter().collect(),
        };
        let number = match hint.arg("hint") {
            Arg::Int(number) => Some(*number),
            _ => None,
        };
        Clue { kind, sites, number }
    };
    item.arg("records").calls().map(clue).collect()
}

/// White squares with fine lines.
fn paper(surface: &Surface<'_>) -> Vec<Shape> {
    let mut shapes = vec![];
    let fill = surface.colour(BoardPart::Phase(0), palette::PAPER);
    if let Some(fill) = fill {
        shapes.push(Shape::filled(surface.area(), fill));
    }
    let lines = surface.edges(|edge| !surface.outer(edge));
    shapes.extend(surface.stroke(lines, BoardPart::InnerEdges, palette::LINES, surface.thin()));
    let rim = surface.edges(|edge| surface.outer(edge));
    let width = surface.thin() * 3.0;
    shapes.extend(surface.stroke(rim, BoardPart::OuterEdges, PRINT, width));
    shapes
}

/// The heavy lines between the boxes of a Sudoku.
fn boxes(surface: &Surface<'_>) -> Option<Shape> {
    let topology = &surface.board.topology;
    if !square_spaces(surface) {
        return None;
    }
    let columns = topology.cells.iter().map(|cell| cell.column + 1).max().unwrap_or(0);
    let side = box_side(columns);
    let place = |cell: usize| {
        let cell = &topology.cells[cell];
        (cell.row / side, cell.column / side)
    };
    let between = surface.edges(|edge| match topology.edges[edge].cells[..] {
        [a, b] => place(a) != place(b),
        _ => false,
    });
    surface.stroke(between, BoardPart::OuterEdges, PRINT, surface.thin() * 3.0)
}

fn square_spaces(surface: &Surface<'_>) -> bool {
    surface.board.topology.cells.iter().all(|cell| cell.vertices.len() == 4)
}

/// The heavy outlines of the groups of a Sudoku whose spaces are not squares, such as Hoshi's
/// triangles: the first of the game's regions that share no space.
fn groups(surface: &Surface<'_>) -> Option<Shape> {
    if square_spaces(surface) {
        return None;
    }
    let cells = &surface.board.topology.cells;
    let mut group = vec![None; cells.len()];
    for (number, region) in surface.game.regions.iter().enumerate() {
        let Some(sites) = region.first_sites() else { continue };
        let sites: Vec<usize> =
            sites.iter().filter_map(|site| usize::try_from(site).ok()).collect();
        if sites.iter().all(|&site| group.get(site) == Some(&None)) {
            sites.iter().for_each(|&site| group[site] = Some(number));
        }
    }
    let between = surface.edges(|edge| match surface.board.topology.edges[edge].cells[..] {
        [a, b] => group[a] != group[b],
        _ => false,
    });
    surface.stroke(between, BoardPart::OuterEdges, PRINT, surface.thin() * 3.0)
}

/// How many spaces the side of a box has on a board this wide: its square root if that is whole, and
/// otherwise three, as on boards of several grids laid over each other.
fn box_side(columns: i32) -> i32 {
    (2..=6).find(|side| side * side == columns).unwrap_or(3)
}

/// The dashed outlines of the groups that have a number, and the numbers.
fn printed(surface: &Surface<'_>, clues: &[Clue]) -> Vec<Shape> {
    let topology = &surface.board.topology;
    let radius = surface.frame.radius;
    let mut shapes = vec![];
    let mut outlines = vec![];
    let mut numbers = vec![];
    for clue in clues {
        let sites = &clue.sites;
        let places: Vec<Pos> =
            sites.iter().filter_map(|&site| surface.at(clue.kind, site)).collect();
        if places.len() > 1 && clue.kind == SiteType::Cell {
            outlines.extend(cage(surface, sites));
        }
        let Some(number) = clue.number else { continue };
        let top = places.iter().copied().min_by(|a, b| {
            (a.y.round(), a.x).partial_cmp(&(b.y.round(), b.x)).unwrap_or(std::cmp::Ordering::Equal)
        });
        match (places.len(), top) {
            (1, Some(at)) => numbers
                .push(Shape::text(number.to_string(), at, radius, PRINT).within(radius * 1.8)),
            (_, Some(at)) => {
                let corner = at.moved(-radius * 0.45, -radius * 0.55);
                let text = number.to_string();
                numbers.push(Shape::text(text, corner, radius * 0.55, PRINT).within(radius));
            }
            _ => {}
        }
    }
    if !outlines.is_empty() && !topology.cells.is_empty() {
        let path = segments(outlines);
        shapes.push(Shape::lined(path, palette::LINES, surface.thin() * 1.2).broken(Dash::Dashed));
    }
    shapes.extend(numbers);
    shapes
}

/// The outline of a group of cells, a little inside them.
fn cage(surface: &Surface<'_>, sites: &[usize]) -> Vec<(Pos, Pos)> {
    let topology = &surface.board.topology;
    let inside = |cell: &usize| sites.contains(cell);
    let mut lines = vec![];
    for &site in sites {
        let Some(cell) = topology.cells.get(site) else { continue };
        let Some(centre) = surface.at(SiteType::Cell, site) else { continue };
        let rim = cell.edges.iter().filter(|&&edge| {
            topology.edges[edge].cells.iter().filter(|other| inside(other)).count() == 1
        });
        for &edge in rim {
            let ends = surface.board.graph.edges[edge].ends;
            let [a, b] = ends.map(|end| surface.at(SiteType::Vertex, end));
            if let (Some(a), Some(b)) = (a, b) {
                lines.push((a.towards(centre, 0.14), b.towards(centre, 0.14)));
            }
        }
    }
    lines
}

/// Dots with faint lines between them, on which the player draws.
fn dotted(surface: &Surface<'_>, clues: &[Clue]) -> Vec<Shape> {
    let mut shapes = vec![];
    let lines = surface.edges(|_| true);
    let faint = palette::PAPER_RIM;
    let width = surface.thin() * 1.5;
    shapes.extend(
        surface.stroke(lines, BoardPart::InnerEdges, faint, width).map(|s| s.broken(Dash::Dotted)),
    );
    let places = surface.frame.sites(SiteType::Vertex).map(|(_, at)| at);
    shapes.extend(dots(places, width * 1.5, PRINT));
    shapes.extend(printed(surface, clues));
    shapes
}

/// Kakuro: white squares to fill, dark ones between them, and sums in the dark ones.
fn kakuro(surface: &Surface<'_>, clues: &[Clue]) -> Vec<Shape> {
    let open: HashSet<usize> = clues.iter().flat_map(|clue| clue.sites.iter().copied()).collect();
    let mut shapes = vec![];
    if let Some(fill) = surface.colour(BoardPart::Phase(0), palette::PAPER) {
        shapes.push(Shape::filled(surface.cells(|cell| open.contains(&cell)), fill));
    }
    shapes.push(Shape::filled(surface.cells(|cell| !open.contains(&cell)), BLOCKED));
    let lines = surface.edges(|_| true);
    shapes.extend(surface.stroke(lines, BoardPart::InnerEdges, palette::LINES, surface.thin()));
    let radius = surface.frame.radius;
    let blocked = surface.frame.sites(SiteType::Cell);
    let blocked = blocked.filter(|(cell, _)| !open.contains(&(*cell as usize)));
    let reach = radius * 0.95;
    let diagonals = blocked.map(|(_, at)| (at.moved(-reach, -reach), at.moved(reach, reach)));
    shapes.push(Shape::lined(segments(diagonals), palette::LINES, surface.thin()));
    shapes.extend(clues.iter().filter_map(|clue| sum(surface, clue)));
    shapes
}

/// The sum of a run of squares, in the square to its left or above it.
fn sum(surface: &Surface<'_>, clue: &Clue) -> Option<Shape> {
    let cells = &surface.board.topology.cells;
    let run = || clue.sites.iter().filter_map(|&site| cells.get(site));
    let (left, top) = (run().map(|c| c.column).min()?, run().map(|c| c.row).max()?);
    let across = clue.sites.len() > 1 && run().all(|cell| cell.row == top);
    let (row, column) = if across { (top, left - 1) } else { (top + 1, left) };
    let square = |row: i32, column: i32| {
        let cell = cells.iter().position(|cell| (cell.row, cell.column) == (row, column))?;
        surface.at(SiteType::Cell, cell)
    };
    let radius = surface.frame.radius;
    let (at, ink) = match (square(row, column), across) {
        (Some(at), true) => (at.moved(radius * 0.4, radius * -0.35), palette::PAPER),
        (Some(at), false) => (at.moved(radius * -0.4, radius * 0.4), palette::PAPER),
        // The run starts at the side of the board.
        (None, true) => (square(top, left)?.moved(radius * -1.7, 0.0), PRINT),
        (None, false) => (square(top, left)?.moved(0.0, radius * -1.7), PRINT),
    };
    Some(Shape::text(clue.number?.to_string(), at, radius * 0.8, ink).within(radius))
}

/// Futoshiki: a box for every number and a sign between boxes that must differ one way.
fn futoshiki(surface: &Surface<'_>, clues: &[Clue]) -> Vec<Shape> {
    let radius = surface.frame.radius;
    let sites = surface.frame.sites(SiteType::Vertex);
    let boxes = sites.flat_map(|(_, at)| number_box(at, radius).0);
    let boxes = Shape::filled(Path(boxes.collect()), palette::PAPER);
    let mut shapes = vec![boxes.edged(PRINT, surface.thin() * 1.2)];
    let signs = clues.iter().filter_map(|clue| {
        let [less, more] = clue.sites[..] else { return None };
        let (less, more) = (surface.at(clue.kind, less)?, surface.at(clue.kind, more)?);
        Some(sign(less, more, radius * 0.22))
    });
    let signs = signs.fold(Path::default(), Path::and);
    if !signs.0.is_empty() {
        shapes.push(Shape::lined(signs, PRINT, surface.thin() * 1.6));
    }
    shapes
}

/// The box of a number in Futoshiki.
pub(super) fn number_box(at: Pos, radius: f32) -> Path {
    let half = radius * 0.6;
    Path::rounded(at.moved(-half, -half), 2.0 * half, 2.0 * half, half * 0.24)
}

/// A chevron between two places whose point is towards the one with the smaller number.
fn sign(less: Pos, more: Pos, size: f32) -> Path {
    let centre = less.towards(more, 0.5);
    let length = less.distance(more).max(0.001);
    let (x, y) = ((less.x - more.x) / length, (less.y - more.y) / length);
    let at = |along: f32, aside: f32| {
        centre.moved((x * along - y * aside) * size, (y * along + x * aside) * size)
    };
    Path::line([at(-0.5, 1.0), at(0.5, 0.0), at(-0.5, -1.0)])
}

/// Hashi: islands with the number of bridges each needs.
fn islands(surface: &Surface<'_>, clues: &[Clue]) -> Vec<Shape> {
    let radius = surface.frame.radius * 0.8;
    let places: Vec<(Pos, i32)> = clues
        .iter()
        .filter_map(|clue| {
            let at: Vec<Pos> =
                clue.sites.iter().filter_map(|&site| surface.at(clue.kind, site)).collect();
            Some((middle(&at), clue.number?))
        })
        .collect();
    let crossings = surface.frame.sites(SiteType::Vertex).map(|(_, at)| at);
    let mut shapes: Vec<Shape> =
        dots(crossings, surface.thin(), palette::PAPER_RIM).into_iter().collect();
    let rings = places.iter().flat_map(|&(at, _)| Path::circle(at, radius).0);
    let rings = Shape::filled(Path(rings.collect()), palette::PAPER);
    shapes.push(rings.edged(PRINT, surface.thin() * 1.6));
    let numbers = places
        .iter()
        .map(|&(at, n)| Shape::text(n.to_string(), at, radius * 1.1, PRINT).within(radius * 1.6));
    shapes.extend(numbers);
    shapes
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::shape::pos;

    #[test]
    fn boxes_are_as_wide_as_the_root_of_the_board() {
        assert_eq!([4, 9, 16, 21].map(box_side), [2, 3, 4, 3]);
    }

    #[test]
    fn the_point_of_a_sign_is_towards_the_smaller_number() {
        let path = sign(pos(0.0, 0.0), pos(4.0, 0.0), 1.0);
        assert_eq!(path.to_string(), "M2.5 -1L1.5 0L2.5 1");
    }
}
