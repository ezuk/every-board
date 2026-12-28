//! Square grids, with their kinds of diagonal.

use super::{Generated, Points, extra, join_neighbours, span};
use crate::board::geometry::Point;
use crate::board::graph::Graph;
use crate::board::kinds::{Basis, Shape};
use crate::board::polygon::{Polygon, from_sides};
use crate::board::value::{
    dimension, flag, given, needed, optional_size, polygon, size, sizes, word,
};
use crate::board::work::{MAX_ELEMENTS, Work, invalid, too_large, unsupported};
use crate::error::Error;
use crate::language::Call;
use crate::site::SiteType;

/// `(square ...)`.
pub(super) fn square(call: &Call, site: SiteType, work: Work) -> Result<Generated, Error> {
    let diagonals = word(call, "diagonals");
    if given(call, "poly").is_some() || given(call, "sides").is_some() {
        let outline = match given(call, "poly") {
            Some(arg) => polygon(arg, work)?,
            None => {
                const STEPS: [(f64, f64); 4] = [(0.0, 1.0), (1.0, 0.0), (0.0, -1.0), (-1.0, 0.0)];
                from_sides(&sizes(needed(call, "sides")?, work)?, &STEPS)
            }
        };
        return custom(&outline, diagonals, work);
    }
    let pyramidal = flag(call, "pyramidal", false)?;
    if diagonals.is_some() && pyramidal {
        return Err(invalid("A square board cannot have both diagonals and a pyramid"));
    }
    let dim = size(call, "dim", work)?;
    match word(call, "shape").unwrap_or("Square") {
        "Square" => {
            let graph = rectangle(dim, dim, Shape::Rectangle, diagonals, pyramidal, site, work)?;
            Ok(Generated::new(graph, [dim, dim]))
        }
        "Limping" => {
            let graph =
                rectangle(dim, dim + 1, Shape::Rectangle, diagonals, pyramidal, site, work)?;
            Ok(Generated::new(graph, [dim, dim + 1]))
        }
        "Diamond" => diamond(dim, diagonals, work),
        other => Err(unsupported(other)),
    }
}

/// `(rectangle ...)`.
pub(super) fn named_rectangle(call: &Call, site: SiteType, work: Work) -> Result<Generated, Error> {
    let rows = dimension(needed(call, "dimA")?, work)?;
    let cols = optional_size(call, "dimB", work)?.unwrap_or(rows);
    let diagonals = word(call, "diagonals");
    let graph = rectangle(rows, cols, Shape::Rectangle, diagonals, false, site, work)?;
    Ok(Generated::new(graph, [rows, cols]))
}

/// A grid of `rows` by `cols` sites, reporting `shape`.
pub(crate) fn rectangle(
    rows: i32,
    cols: i32,
    shape: Shape,
    diagonals: Option<&str>,
    pyramidal: bool,
    site: SiteType,
    work: Work,
) -> Result<Graph, Error> {
    let count = |n: i32| (n + extra(site)).max(0) as usize;
    let (rows, cols) = (count(rows), count(cols));
    if rows.saturating_mul(cols) > MAX_ELEMENTS {
        return Err(too_large("The board has too many vertices"));
    }
    let mut graph = Graph::default();
    for row in 0..rows {
        for col in 0..cols {
            work.charge(1)?;
            graph.add_vertex(Point::flat(col as f64, row as f64))?;
        }
    }
    for row in 0..rows {
        for col in 0..cols {
            work.charge(1)?;
            let here = row * cols + col;
            if row + 1 < rows {
                graph.find_or_add_edge(here, here + cols)?;
            }
            if col + 1 < cols {
                graph.find_or_add_edge(here, here + 1)?;
            }
        }
    }
    if pyramidal {
        add_pyramid(&mut graph, rows, cols, work)?;
    }
    add_diagonals(&mut graph, (0, rows as i32), (0, cols as i32), diagonals, work)?;
    graph.make_faces(false, work)?;
    graph.set_style(Basis::Square, shape);
    graph.reorder(work)?;
    Ok(graph)
}

/// Stacks ever smaller layers on a grid and joins the vertices one unit apart.
fn add_pyramid(graph: &mut Graph, rows: usize, cols: usize, work: Work) -> Result<(), Error> {
    let rise = 1.0 / 2.0_f64.sqrt();
    for layer in 1..rows {
        let offset = layer as f64 * 0.5;
        for row in 0..rows - layer {
            for col in 0..cols.saturating_sub(layer) {
                let at = Point::new(offset + col as f64, offset + row as f64, layer as f64 * rise);
                graph.find_or_add_vertex(at, work)?;
            }
        }
    }
    join_neighbours(graph, work)
}

fn diamond(dim: i32, diagonals: Option<&str>, work: Work) -> Result<Generated, Error> {
    let span = dim.saturating_mul(2);
    let mut points = Points::default();
    for row in 0..span {
        for col in 0..span {
            work.charge(1)?;
            let outside =
                row + col < dim - 1 || col - row > dim || row - col > dim || row + col >= 3 * dim;
            if !outside {
                points.push(f64::from(col), f64::from(row))?;
            }
        }
    }
    let mut graph = points.joined(Basis::Square, Shape::Diamond, work)?;
    add_diagonals(&mut graph, (0, span), (0, span), diagonals, work)?;
    graph.make_faces(false, work)?;
    graph.reorder(work)?;
    Ok(Generated::new(graph, [dim]))
}

fn custom(outline: &Polygon, diagonals: Option<&str>, work: Work) -> Result<Generated, Error> {
    let outline = outline.inflated();
    let bounds = outline.bounds();
    let cols = span(bounds.min_x, bounds.max_x, 2);
    let rows = span(bounds.min_y, bounds.max_y, 2);
    let mut points = Points::default();
    for row in rows.clone() {
        for col in cols.clone() {
            work.charge(outline.len())?;
            if outline.contains(Point::flat(f64::from(col), f64::from(row))) {
                points.push(f64::from(col), f64::from(row))?;
            }
        }
    }
    let mut graph = points.joined(Basis::Square, Shape::Custom, work)?;
    let rows = (*rows.start(), *rows.end());
    let cols = (*cols.start(), *cols.end());
    add_diagonals(&mut graph, rows, cols, diagonals, work)?;
    graph.make_faces(false, work)?;
    graph.set_style(Basis::Square, Shape::Custom);
    graph.reorder(work)?;
    Ok(Generated::new(graph, []))
}

/// Adds diagonals to the unit squares whose lower left corners lie in the inclusive ranges.
fn add_diagonals(
    graph: &mut Graph,
    (from_row, to_row): (i32, i32),
    (from_col, to_col): (i32, i32),
    diagonals: Option<&str>,
    work: Work,
) -> Result<(), Error> {
    let Some(diagonals) = diagonals.filter(|&kind| kind != "Implied") else { return Ok(()) };
    if diagonals == "Radiating" {
        return add_radiating(graph, (from_row, to_row), (from_col, to_col), work);
    }
    let middle = ((to_row + from_row) / 2, (to_col + from_col) / 2);
    for r in from_row..=to_row {
        for c in from_col..=to_col {
            work.charge(graph.vertices.len())?;
            let corner = |dc: i32, dr: i32| {
                graph.find_vertex(Point::flat(f64::from(c + dc), f64::from(r + dr)))
            };
            let corners = (corner(0, 0), corner(0, 1), corner(1, 1), corner(1, 0));
            let (Some(a), Some(b), Some(cc), Some(d)) = corners else { continue };
            match diagonals {
                "Alternating" if (r + c) % 2 == 0 => _ = graph.find_or_add_edge(a, cc)?,
                "Alternating" => _ = graph.find_or_add_edge(b, d)?,
                "Solid" => {
                    let at = Point::flat(f64::from(c) + 0.5, f64::from(r) + 0.5);
                    let x = graph.find_or_add_vertex(at, work)?;
                    for end in [a, b, cc, d] {
                        graph.find_or_add_edge(end, x)?;
                    }
                }
                "SolidNoSplit" => {
                    graph.find_or_add_edge(a, cc)?;
                    graph.find_or_add_edge(b, d)?;
                }
                "Concentric" => {
                    let (mid_row, mid_col) = middle;
                    if r < mid_row && c < mid_col || r >= mid_row && c >= mid_col {
                        graph.find_or_add_edge(b, d)?;
                    } else {
                        graph.find_or_add_edge(a, cc)?;
                    }
                }
                other => return Err(unsupported(other)),
            }
        }
    }
    Ok(())
}

fn add_radiating(
    graph: &mut Graph,
    (from_row, to_row): (i32, i32),
    (from_col, to_col): (i32, i32),
    work: Work,
) -> Result<(), Error> {
    let middle = ((to_row + from_row) / 2, (to_col + from_col) / 2);
    let steps = ((to_row - from_row) / 2).max((to_col - from_col) / 2) + 1;
    for n in 0..steps {
        for (dx, dy) in [(1, 1), (1, -1), (-1, -1), (-1, 1)] {
            work.charge(graph.vertices.len())?;
            // Java passes the middle row as x and the middle column as y.
            let at = |n: i32| {
                let (x, y) = (middle.0 + n * dx, middle.1 + n * dy);
                graph.find_vertex(Point::flat(f64::from(x), f64::from(y)))
            };
            if let (Some(a), Some(b)) = (at(n), at(n + 1)) {
                graph.find_or_add_edge(a, b)?;
            }
        }
    }
    Ok(())
}
