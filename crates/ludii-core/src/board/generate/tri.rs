//! Boards of triangles.

use super::{Generated, Points, extra, in_slanted_rectangle, in_star, six_way_outline, span};
use crate::board::geometry::Point;
use crate::board::graph::Graph;
use crate::board::kinds::{Basis, Shape};
use crate::board::polygon::Polygon;
use crate::board::value::{given, optional_size, polygon, size, sizes, word};
use crate::board::work::{MAX_ELEMENTS, Work, too_large, unsupported};
use crate::error::Error;
use crate::language::Call;
use crate::site::SiteType;

/// The vertex at a row and column of the triangular grid.
fn xy(row: i32, col: i32) -> (f64, f64) {
    let up = 3.0_f64.sqrt() / 2.0;
    (f64::from(col) - 0.5 * f64::from(row), up * f64::from(row))
}

/// `(tri ...)`.
pub(super) fn tri(call: &Call, site: SiteType, work: Work) -> Result<Generated, Error> {
    if let Some(arg) = given(call, "poly") {
        return custom(&polygon(arg, work)?, Shape::Custom, 2, work);
    }
    if let Some(arg) = given(call, "sides") {
        return custom_sides(&sizes(arg, work)?, work);
    }
    let a = size(call, "dimA", work)?;
    let b = optional_size(call, "dimB", work)?;
    match word(call, "shape").unwrap_or("Triangle") {
        "Hexagon" => hexagon(a, site, work),
        "Triangle" => Ok(Generated::new(triangle(a, site, work)?, [a])),
        "Diamond" => diamond(a, None, site, work),
        "Prism" => diamond(a, Some(b.unwrap_or(a)), site, work),
        "Square" => rectangle(a, a, site, work),
        "Rectangle" => rectangle(a, b.unwrap_or(a), site, work),
        "Star" => star(a, work),
        "Limping" => custom_sides(&[a, a + 1], work),
        other => Err(unsupported(other)),
    }
}

fn custom_sides(sides: &[i32], work: Work) -> Result<Generated, Error> {
    let limping = matches!(sides, [a, b] if *a == b - 1);
    let (shape, margin) = match sides.first() {
        Some(&first) if limping => (Shape::Limping, first),
        _ => (Shape::Custom, 2),
    };
    custom(&six_way_outline(sides, xy, work)?, shape, margin, work)
}

fn custom(outline: &Polygon, shape: Shape, margin: i32, work: Work) -> Result<Generated, Error> {
    let outline = outline.inflated();
    let bounds = outline.bounds();
    let mut points = Points::default();
    for row in span(bounds.min_y, bounds.max_y, margin) {
        for col in span(bounds.min_x, bounds.max_x, margin) {
            work.charge(outline.len())?;
            let (x, y) = xy(row, col);
            if outline.contains(Point::flat(x, y)) {
                points.push(x, y)?;
            }
        }
    }
    Ok(Generated::new(points.tiled(Basis::Triangular, shape, work)?, []))
}

/// The vertices at every row and column below the limits for which `keep` holds.
fn grid(
    rows: i32,
    cols: i32,
    keep: impl Fn(i32, i32) -> bool,
    xy: impl Fn(i32, i32) -> (f64, f64),
    work: Work,
) -> Result<Points, Error> {
    let mut points = Points::default();
    for row in 0..rows {
        for col in 0..cols {
            work.charge(1)?;
            if keep(row, col) {
                let (x, y) = xy(row, col);
                points.push(x, y)?;
            }
        }
    }
    Ok(points)
}

/// A triangle of triangles with `dim` on each side.
pub(crate) fn triangle(dim: i32, site: SiteType, work: Work) -> Result<Graph, Error> {
    let size = dim + extra(site);
    let points = grid(size, size, |row, col| row <= col, xy, work)?;
    points.tiled(Basis::Triangular, Shape::Triangle, work)
}

pub(crate) fn rectangle(a: i32, b: i32, site: SiteType, work: Work) -> Result<Generated, Error> {
    let (rows, cols) = (a + extra(site), b + extra(site));
    let within = |row, col| in_slanted_rectangle(cols, row, col);
    let points = grid(rows, cols.saturating_add(rows.max(0)), within, xy, work)?;
    let shape = if a == b { Shape::Square } else { Shape::Rectangle };
    let graph = points.tiled(Basis::Triangular, shape, work)?;
    Ok(Generated::new(graph, [a, b]))
}

fn diamond(a: i32, b: Option<i32>, site: SiteType, work: Work) -> Result<Generated, Error> {
    let rows = a + extra(site);
    let cols = b.unwrap_or(a) + extra(site);
    let upright = |row: i32, col: i32| {
        let across = 3.0_f64.sqrt() / 2.0;
        (across * f64::from(col - row), f64::from(row + col) * 0.5)
    };
    let points = match b {
        Some(_) => {
            let size = rows + cols - 1;
            grid(size, size, |row, col| (row - col).abs() < rows, upright, work)?
        }
        None => grid(rows, cols, |_, _| true, upright, work)?,
    };
    let (shape, dim) = match b {
        Some(b) => (Shape::Prism, vec![a, b]),
        None => (Shape::Diamond, vec![a]),
    };
    Ok(Generated::new(points.tiled(Basis::Triangular, shape, work)?, dim))
}

fn star(dim: i32, work: Work) -> Result<Generated, Error> {
    let size = dim.saturating_mul(4).saturating_add(1);
    let points = grid(size, size, |row, col| in_star(dim, row, col), xy, work)?;
    let graph = points.tiled(Basis::Triangular, Shape::Star, work)?;
    Ok(Generated::new(graph, [dim]))
}

/// A hexagon of triangles, built directly, so none of its elements has a basis or shape.
fn hexagon(dim: i32, site: SiteType, work: Work) -> Result<Generated, Error> {
    let side = dim + extra(site);
    let size = 2 * i64::from(side) - 1;
    if size.saturating_mul(size) > MAX_ELEMENTS as i64 {
        return Err(too_large("The board has too many vertices"));
    }
    let size = size.max(0) as i32;
    let mut graph = Graph::default();
    for row in 0..size {
        for col in 0..size {
            work.charge(1)?;
            if !(col > size / 2 + row || row - col > size / 2) {
                let (x, y) = xy(row, col);
                graph.add_vertex(Point::flat(x, y))?;
            }
        }
    }
    join_hexagon(&mut graph, size as usize, work)?;
    graph.make_faces(false, work)?;
    graph.reorder(work)?;
    Ok(Generated::new(graph, [dim]))
}

/// Joins the vertices of [`hexagon`]: along the rows, then up to the middle and down from the top.
fn join_hexagon(graph: &mut Graph, size: usize, work: Work) -> Result<(), Error> {
    if size == 0 {
        return Ok(());
    }
    let middle = size / 2;
    let mut join = |a: usize, b: usize| {
        work.charge(1)?;
        graph.add_edge(a, b).map(|_| ())
    };
    let lower = (0..=middle).map(|n| size / 2 + n);
    let upper = (0..middle).map(|n| size - 2 - n);
    let mut v = 0;
    for edges in lower.chain(upper) {
        for _ in 0..edges {
            join(v, v + 1)?;
            v += 1;
        }
        v += 1;
    }
    let mut v = 0;
    for n in 0..middle {
        let up = size / 2 + 1 + n;
        for _ in 0..size / 2 + 1 + n {
            join(v, v + up)?;
            join(v, v + up + 1)?;
            v += 1;
        }
    }
    v += size;
    for n in 0..middle {
        let down = size - n;
        for _ in 0..size - 1 - n {
            join(v, v - down)?;
            join(v, v - down + 1)?;
            v += 1;
        }
    }
    Ok(())
}
