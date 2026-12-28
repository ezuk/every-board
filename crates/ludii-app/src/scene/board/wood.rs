//! The wooden boards: Go, Shogi, Xiangqi, Janggi and Tafl.

use ludii_core::board::property;
use ludii_core::site::SiteType;

use super::pen::{Surface, dots, segments, sine_cosine, visible};
use crate::scene::look::{BoardPart, BoardStyle};
use crate::scene::palette;
use crate::scene::shape::{Colour, Path, Pos, Shape, Step, pos};

pub(super) fn draw(surface: &Surface<'_>, style: BoardStyle) -> Vec<Shape> {
    let wood = match style {
        BoardStyle::Janggi => palette::AMBER_WOOD,
        _ => palette::WOOD,
    };
    let wood = surface.colour(BoardPart::Phase(0), wood);
    // Boards where pieces stand on the lines have room around the outermost ones.
    let on_lines = surface.board.default_site != SiteType::Cell;
    let margin = surface.margin(if on_lines { 1.05 } else { 0.25 });
    let mut shapes = vec![];
    if let Some(wood) = wood {
        shapes.extend(surface.slab(wood, margin));
    }
    let grain = wood.map_or_else(|| surface.lines(), |wood| visible(palette::GRAIN, wood));
    shapes.extend(lines(surface, style, grain));
    let marks = surface.colour(BoardPart::Symbols, grain);
    shapes.extend(marks.and_then(|colour| match style {
        BoardStyle::Go => stars(surface, colour),
        BoardStyle::Shogi => corners(surface, colour),
        BoardStyle::Xiangqi => points(surface, colour),
        BoardStyle::Tafl => knots(surface, colour),
        _ => None,
    }));
    shapes
}

/// The lines, then the palaces of the Chinese and Korean boards.
fn lines(surface: &Surface<'_>, style: BoardStyle, grain: Colour) -> Vec<Shape> {
    let thin = surface.thin() * 1.2;
    let (low, high) = surface.frame.bounds;
    let river = (low.y + high.y) / 2.0;
    // A Xiangqi board has a river across its middle, which only the sides go over.
    let crosses = |edge: usize| {
        let ends = surface.board.graph.edges[edge].ends;
        let y = |end: usize| surface.at(SiteType::Vertex, end).map_or(river, |at| at.y);
        style == BoardStyle::Xiangqi && (y(ends[0]) - river) * (y(ends[1]) - river) < 0.0
    };
    let inner = surface.edges(|edge| !surface.outer(edge) && !crosses(edge));
    let outer = surface.edges(|edge| surface.outer(edge));
    let palaces = matches!(style, BoardStyle::Xiangqi | BoardStyle::Janggi)
        .then(|| palaces(surface))
        .unwrap_or_default();
    [
        surface.stroke(inner.and(palaces), BoardPart::InnerEdges, grain, thin),
        surface.stroke(outer, BoardPart::OuterEdges, grain, thin * 1.6),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// The diagonals of the two palaces of a board nine wide and ten high.
fn palaces(surface: &Surface<'_>) -> Path {
    if surface.size() != (10, 9) {
        return Path::default();
    }
    let lines = [0, 7].into_iter().flat_map(|row| {
        let diagonal =
            |from: i32, to: i32| surface.vertex(row, from).zip(surface.vertex(row + 2, to));
        [diagonal(3, 5), diagonal(5, 3)]
    });
    segments(lines.flatten())
}

/// Dots where lines cross.
fn marked(
    surface: &Surface<'_>,
    places: impl Iterator<Item = Pos>,
    colour: Colour,
) -> Option<Shape> {
    dots(places, (surface.frame.radius * 0.2).clamp(0.35, 1.2), colour)
}

/// The star points of a square Go board.
fn stars(surface: &Surface<'_>, colour: Colour) -> Option<Shape> {
    let (rows, columns) = surface.size();
    if rows != columns {
        return None;
    }
    let places =
        star_points(columns).into_iter().filter_map(|(row, column)| surface.vertex(row, column));
    marked(surface, places, colour)
}

/// The rows and columns of the star points of a board with `size` lines each way.
fn star_points(size: i32) -> Vec<(i32, i32)> {
    let far = |near: i32| size - 1 - near;
    let middle = size / 2;
    let near = match size {
        ..=4 => return vec![],
        5..=9 => 2,
        _ => 3,
    };
    let mut points =
        vec![(near, near), (near, far(near)), (far(near), near), (far(near), far(near))];
    // Only an odd number of lines has one in the middle.
    if size % 2 == 1 {
        points.push((middle, middle));
    }
    if size % 2 == 1 && size > 13 {
        points.extend([(near, middle), (middle, near), (middle, far(near)), (far(near), middle)]);
    }
    points.sort_unstable();
    points.dedup();
    points
}

/// The four dots of a Shogi board, which mark where the promotion zones end.
fn corners(surface: &Surface<'_>, colour: Colour) -> Option<Shape> {
    let (rows, columns) = surface.size();
    if surface.board.graph.faces.iter().any(|face| face.vertices.len() != 4) || rows < 7 {
        return None;
    }
    // Taikyoku Shogi's board of 36 by 36 has deeper zones than a third of its side.
    let (down, across) =
        if (rows, columns) == (37, 37) { (11, 11) } else { (rows / 3, columns / 3) };
    let places = [down, rows - 1 - down].into_iter().flat_map(|row| {
        [across, columns - 1 - across].into_iter().map(move |column| (row, column))
    });
    let places = places.filter_map(|(row, column)| surface.vertex(row, column));
    marked(surface, places, colour)
}

/// The corner brackets where cannons and soldiers start on a Xiangqi board.
fn points(surface: &Surface<'_>, colour: Colour) -> Option<Shape> {
    if surface.size() != (10, 9) {
        return None;
    }
    let cannons = [2, 7].into_iter().flat_map(|row| [1, 7].map(|column| (row, column)));
    let soldiers = [3, 6].into_iter().flat_map(|row| [0, 2, 4, 6, 8].map(|column| (row, column)));
    let unit = surface.frame.radius;
    let (gap, arm) = (unit * 0.2, unit * 0.45);
    let brackets = cannons.chain(soldiers).flat_map(|(row, column)| {
        let at = surface.vertex(row, column);
        let sides = [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)];
        let inside = move |x: f32| !(column == 0 && x < 0.0 || column == 8 && x > 0.0);
        sides.into_iter().filter(move |side| inside(side.0)).filter_map(move |(x, y)| {
            let corner = at?.moved(x * gap, y * gap);
            Some(Path::line([corner.moved(x * arm, 0.0), corner, corner.moved(0.0, y * arm)]))
        })
    });
    let path = brackets.fold(Path::default(), Path::and);
    Some(Shape::lined(path, colour, surface.width(BoardPart::Symbols, surface.thin())))
}

/// A knot on the middle space of a Tafl board.
fn knots(surface: &Surface<'_>, colour: Colour) -> Option<Shape> {
    let cells = surface.board.topology.cells.iter().enumerate();
    let centre = cells.filter(|(_, cell)| cell.properties & property::CENTRE != 0);
    let knots = centre.filter_map(|(site, cell)| {
        let at = surface.at(SiteType::Cell, site)?;
        Some(knot(at, surface.frame.radius * 0.62, cell.vertices.len() % 3 == 0))
    });
    let path = knots.fold(Path::default(), Path::and);
    let width = (surface.frame.radius * 0.12).max(0.3);
    (!path.0.is_empty()).then(|| Shape::lined(path, colour, width))
}

/// A loop through itself with three corners or four.
fn knot(at: Pos, size: f32, three: bool) -> Path {
    let sides = if three { 3 } else { 4 };
    let turn = |number: f32| {
        let angle = (number / sides as f32 - 0.25) * std::f32::consts::TAU;
        let (sin, cos) = sine_cosine(angle);
        pos(cos, sin)
    };
    let reach = |number: f32, far: f32| {
        let side = turn(number);
        at.moved(side.x * size * far, side.y * size * far)
    };
    let loops = (0..sides).map(|number| {
        let number = number as f32;
        let (from, to) = (reach(number - 0.5, 0.35), reach(number + 0.5, 0.35));
        Path(vec![
            Step::Move(from),
            Step::Cubic(reach(number - 0.35, 1.45), reach(number + 0.35, 1.45), to),
        ])
    });
    let ring = Path::polygon((0..sides).map(|number| reach(number as f32, 0.65)));
    loops.fold(ring, Path::and)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn star_points_follow_the_size_of_the_board() {
        assert_eq!(star_points(19).len(), 9);
        assert!(star_points(19).contains(&(3, 15)));
        assert_eq!(star_points(13).len(), 5);
        assert!(star_points(9).contains(&(2, 6)));
        assert_eq!(star_points(5), [(2, 2)]);
        assert!(star_points(3).is_empty());
        assert_eq!(star_points(10), [(3, 3), (3, 6), (6, 3), (6, 6)]);
    }
}
