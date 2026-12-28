//! Boards of bricks.

use super::Generated;
use crate::board::geometry::Point;
use crate::board::graph::Graph;
use crate::board::kinds::{Basis, Shape};
use crate::board::value::{flag, optional_size, size, word};
use crate::board::work::{MAX_ELEMENTS, Work, too_large, unsupported};
use crate::error::Error;
use crate::language::Call;
use crate::site::SiteType;

/// The corners of each kind of brick, as steps from its lower left corner.
const LEVEL: &[(i32, i32)] = &[(0, 0), (0, 1), (1, 1), (2, 1), (2, 0), (1, 0)];
const HALF: &[(i32, i32)] = &[(0, 0), (0, 1), (1, 1), (1, 0)];
const UPRIGHT: &[(i32, i32)] = &[(0, 0), (0, 1), (0, 2), (1, 2), (1, 1), (1, 0)];

fn lay(
    graph: &mut Graph,
    row: i32,
    col: i32,
    brick: &[(i32, i32)],
    work: Work,
) -> Result<(), Error> {
    let mut ids = Vec::with_capacity(brick.len());
    for &(dx, dy) in brick {
        let at = Point::flat(f64::from(col + dx), f64::from(row + dy));
        ids.push(graph.find_or_add_vertex(at, work)?);
    }
    for (i, &from) in ids.iter().enumerate() {
        graph.find_or_add_edge(from, ids[(i + 1) % ids.len()])?;
    }
    graph.find_or_add_face(&ids)?;
    Ok(())
}

/// `(brick ...)`.
pub(super) fn brick(call: &Call, _: SiteType, work: Work) -> Result<Generated, Error> {
    let a = size(call, "dimA", work)?;
    let b = optional_size(call, "dimB", work)?;
    let trim = flag(call, "trim", false)?;
    let shape = word(call, "shape").unwrap_or(if b.is_none() { "Square" } else { "Rectangle" });
    let side = i64::from(a.max(b.unwrap_or(0)));
    if side.saturating_mul(side) > MAX_ELEMENTS as i64 {
        return Err(too_large("The board has too many bricks"));
    }
    match shape {
        "Square" | "Rectangle" => {
            let outline = if b.is_none() { Shape::Square } else { Shape::Rectangle };
            rectangle(a, b.unwrap_or(a), outline, trim, work)
        }
        "Limping" => rectangle(a, a + 1, Shape::Rectangle, trim, work),
        "Diamond" => diamond(a, None, trim, work),
        "Prism" => diamond(a, Some(b.unwrap_or(a)), trim, work),
        "Spiral" => spiral(a, work),
        other => Err(unsupported(other)),
    }
}

/// A brick at the edge of a trimmed board is cut in half.
fn lay_trimmed(
    graph: &mut Graph,
    (row, col): (i32, i32),
    cols: i32,
    trim: bool,
    work: Work,
) -> Result<(), Error> {
    if trim && col == 0 {
        lay(graph, row, col + 1, HALF, work)
    } else if trim && col >= cols - 1 {
        lay(graph, row, col, HALF, work)
    } else {
        lay(graph, row, col, LEVEL, work)
    }
}

fn finish(mut graph: Graph, shape: Shape, dim: Vec<i32>, work: Work) -> Result<Generated, Error> {
    graph.set_style(Basis::Brick, shape);
    graph.reorder(work)?;
    Ok(Generated::new(graph, dim))
}

fn rectangle(
    rows: i32,
    wide: i32,
    shape: Shape,
    trim: bool,
    work: Work,
) -> Result<Generated, Error> {
    let cols = wide * 2 + 1;
    let mut graph = Graph::default();
    for row in 0..rows {
        for col in (row % 2..cols).step_by(2) {
            lay_trimmed(&mut graph, (row, col), cols, trim, work)?;
        }
    }
    let dim = if shape == Shape::Square { vec![rows, rows] } else { vec![rows, wide] };
    finish(graph, shape, dim, work)
}

fn diamond(side: i32, extra: Option<i32>, trim: bool, work: Work) -> Result<Generated, Error> {
    let rows = 2 * side + 2 * extra.unwrap_or(0);
    let cols = 2 * side;
    let mut graph = Graph::default();
    for row in 0..rows {
        for col in ((row + 1) % 2..cols).step_by(2) {
            let outside = row + col < side - 1
                || col - row >= side
                || row + col >= 3 * side - 1
                || row - col > side;
            if !outside {
                lay_trimmed(&mut graph, (row, col), cols, trim, work)?;
            }
        }
    }
    let shape = if extra.is_none() { Shape::Diamond } else { Shape::Prism };
    finish(graph, shape, vec![side, extra.unwrap_or(side)], work)
}

/// Rings of bricks around a half brick in the middle.
fn spiral(rings: i32, work: Work) -> Result<Generated, Error> {
    let mut graph = Graph::default();
    let middle = rings - 1;
    if rings > 0 {
        lay(&mut graph, middle, middle, HALF, work)?;
    }
    for ring in 1..rings {
        let (low, high) = (rings - ring - 1, rings + ring - 1);
        for n in (0..2 * ring).step_by(2) {
            lay(&mut graph, low + 1 + n, low, UPRIGHT, work)?;
            lay(&mut graph, high, low + 1 + n, LEVEL, work)?;
            lay(&mut graph, low + n, high, UPRIGHT, work)?;
            lay(&mut graph, low, low + n, LEVEL, work)?;
        }
    }
    finish(graph, Shape::Spiral, vec![rings], work)
}
