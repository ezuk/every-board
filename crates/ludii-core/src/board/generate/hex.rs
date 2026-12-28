//! Boards of hexagons.

use super::{Generated, Points, in_slanted_rectangle, six_way_outline, span};
use crate::board::geometry::Point;
use crate::board::graph::Graph;
use crate::board::kinds::{Basis, Shape};
use crate::board::polygon::Polygon;
use crate::board::value::{given, optional_size, polygon, size, sizes, word};
use crate::board::work::{MAX_ELEMENTS, Work, too_large, unsupported};
use crate::error::Error;
use crate::language::Call;
use crate::site::SiteType;

/// The centre of the hexagon at a row and column.
fn xy(row: i32, col: i32) -> (f64, f64) {
    let across = 3.0_f64.sqrt();
    (across * (f64::from(col) - 0.5 * f64::from(row)), 1.5 * f64::from(row))
}

/// The corners of a hexagon around its centre, clockwise from the top.
fn corners() -> [(f64, f64); 6] {
    let ux = 3.0_f64.sqrt() / 2.0;
    [(0.0, 1.0), (ux, 0.5), (ux, -0.5), (0.0, -1.0), (-ux, -0.5), (-ux, 0.5)]
}

/// `(hex ...)`. Hexagonal boards are the same whatever they are played on.
pub(super) fn hex(call: &Call, _: SiteType, work: Work) -> Result<Generated, Error> {
    if let Some(arg) = given(call, "poly") {
        return custom(&polygon(arg, work)?, Shape::Custom, work);
    }
    if let Some(arg) = given(call, "sides") {
        return custom_sides(&sizes(arg, work)?, work);
    }
    let a = size(call, "dimA", work)?;
    let b = optional_size(call, "dimB", work)?;
    match word(call, "shape").unwrap_or("Hexagon") {
        "Hexagon" => match b {
            Some(b) => custom_sides(&[a, b], work),
            None => Ok(Generated::new(hexagon(a, work)?, [a])),
        },
        "Triangle" => triangle(a, work),
        "Diamond" => diamond(a, None, work),
        "Prism" => diamond(a, Some(b.unwrap_or(a)), work),
        "Star" => star(a, work),
        "Limping" => custom_sides(&[a, a + 1], work),
        "Square" => rectangle(a, a, work),
        "Rectangle" => rectangle(a, b.unwrap_or(a), work),
        other => Err(unsupported(other)),
    }
}

fn custom_sides(sides: &[i32], work: Work) -> Result<Generated, Error> {
    let limping = matches!(sides, [a, b] if *a == b - 1);
    let shape = if limping { Shape::Limping } else { Shape::Custom };
    custom(&six_way_outline(sides, xy, work)?, shape, work)
}

fn custom(outline: &Polygon, shape: Shape, work: Work) -> Result<Generated, Error> {
    let outline = outline.inflated();
    let bounds = outline.bounds();
    let mut points = Points::default();
    for row in span(bounds.min_y, bounds.max_y, 3) {
        for col in span(bounds.min_x, bounds.max_x, 3) {
            work.charge(outline.len())?;
            let (x, y) = xy(row, col);
            if outline.contains(Point::flat(x, y)) {
                points.add_tile((x, y), &corners(), work)?;
            }
        }
    }
    Ok(Generated::new(points.tiled(Basis::Hexagonal, shape, work)?, []))
}

/// A hexagon of hexagons with `dim` on each side.
///
/// Built directly, row by row, so none of its elements has a basis or shape.
pub(crate) fn hexagon(dim: i32, work: Work) -> Result<Graph, Error> {
    let size = 2 * i64::from(dim) - 1;
    if size.saturating_mul(size) > MAX_ELEMENTS as i64 {
        return Err(too_large("The board has too many vertices"));
    }
    let size = size.max(0) as i32;
    let middle = size / 2;
    let valid = |row: i32, col: i32| !(col > size / 2 + row || row - col > size / 2);
    let points = corners();
    let mut graph = Graph::default();
    let add = |graph: &mut Graph, (row, col): (i32, i32), corner: usize| {
        let (x, y) = xy(row, col);
        graph.add_vertex(Point::flat(x + points[corner].0, y + points[corner].1))
    };
    if size == 0 {
        return Ok(graph);
    }
    for row in 0..=middle {
        for col in (0..size).filter(|&col| valid(row, col)) {
            work.charge(1)?;
            add(&mut graph, (row, col), 4)?;
            add(&mut graph, (row, col), 3)?;
            if col + 1 > size / 2 + row {
                add(&mut graph, (row, col), 2)?;
            }
        }
    }
    for row in middle..size {
        for col in (0..size).filter(|&col| valid(row, col)) {
            work.charge(1)?;
            add(&mut graph, (row, col), 5)?;
            add(&mut graph, (row, col), 0)?;
            if col == size - 1 {
                add(&mut graph, (row, col), 1)?;
            }
        }
    }
    join_hexagon_rows(&mut graph, size, work)?;
    graph.make_faces(false, work)?;
    graph.reorder(work)?;
    Ok(graph)
}

/// Joins the vertices of [`hexagon`], first along each zigzag row and then between rows.
fn join_hexagon_rows(graph: &mut Graph, size: i32, work: Work) -> Result<(), Error> {
    let (rows, cols) = (size as usize, size as usize);
    let middle = rows / 2;
    let mut join = |a: usize, b: usize| {
        work.charge(1)?;
        graph.add_edge(a, b).map(|_| ())
    };
    let lower = (0..=middle).map(|row| cols / 2 + 1 + row);
    let upper = (middle..rows).map(|row| cols + middle - row);
    let mut v = 0;
    for hexagons in lower.chain(upper) {
        for _ in 0..2 * hexagons {
            join(v, v + 1)?;
            v += 1;
        }
        v += 1;
    }
    let mut v = 0;
    for row in 0..middle {
        let up = rows + 2 * row + 3;
        for _ in 0..=cols / 2 + 1 + row {
            join(v, v + up)?;
            v += 2;
        }
        v -= 1;
    }
    for _ in 0..=cols {
        join(v, v + 2 * rows + 1)?;
        v += 2;
    }
    for row in middle..rows {
        let up = 3 * rows - 1 - 2 * row;
        for _ in 0..cols + middle - row {
            join(v, v + up)?;
            v += 2;
        }
        v += 1;
    }
    Ok(())
}

/// Tiles every row and column below `limit` for which `keep` holds.
fn tiled(
    rows: i32,
    cols: i32,
    keep: impl Fn(i32, i32) -> bool,
    work: Work,
) -> Result<Points, Error> {
    let mut points = Points::default();
    for row in 0..rows {
        for col in 0..cols {
            work.charge(1)?;
            if keep(row, col) {
                points.add_tile(xy(row, col), &corners(), work)?;
            }
        }
    }
    Ok(points)
}

fn triangle(dim: i32, work: Work) -> Result<Generated, Error> {
    let points = tiled(dim, dim, |row, col| row <= col, work)?;
    let graph = points.tiled(Basis::Hexagonal, Shape::Triangle, work)?;
    Ok(Generated::new(graph, [dim]))
}

pub(crate) fn rectangle(rows: i32, cols: i32, work: Work) -> Result<Generated, Error> {
    let within = |row, col| in_slanted_rectangle(cols, row, col);
    let points = tiled(rows, cols.saturating_add(rows.max(0)), within, work)?;
    let shape = if rows == cols { Shape::Square } else { Shape::Rectangle };
    let graph = points.tiled(Basis::Hexagonal, shape, work)?;
    Ok(Generated::new(graph, [rows, cols]))
}

fn diamond(a: i32, b: Option<i32>, work: Work) -> Result<Generated, Error> {
    let cols = b.unwrap_or(a);
    let (max_rows, max_cols) = match b {
        Some(_) => (a + cols - 1, a + cols - 1),
        None => (a, cols),
    };
    let mut points = Points::default();
    for row in 0..max_rows {
        for col in 0..max_cols {
            work.charge(1)?;
            if b.is_some() && (row - col).abs() >= a {
                continue;
            }
            let x = 1.5 * f64::from(col - row);
            let y = 3.0_f64.sqrt() * f64::from(row + col) * 0.5;
            // The hexagons lie on their sides, so each corner is mirrored in the diagonal.
            points.add_tile((x, y), &corners().map(|(dx, dy)| (dy, dx)), work)?;
        }
    }
    let (shape, dim) = match b {
        Some(b) => (Shape::Prism, vec![a, b]),
        None => (Shape::Diamond, vec![a]),
    };
    Ok(Generated::new(points.tiled(Basis::Hexagonal, shape, work)?, dim))
}

fn star(dim: i32, work: Work) -> Result<Generated, Error> {
    let size = dim.saturating_mul(4).saturating_add(1);
    let points = tiled(size, size, |row, col| super::in_star(dim, row, col), work)?;
    let graph = points.tiled(Basis::Hexagonal, Shape::Star, work)?;
    Ok(Generated::new(graph, [dim]))
}
