//! Celtic knotwork: a grid of diamonds whose outline is closed with curves.

use super::{Generated, join_neighbours, span};
use crate::board::geometry::{Point, Vector, angle_difference};
use crate::board::graph::Graph;
use crate::board::kinds::{Basis, Shape};
use crate::board::measure::perimeters;
use crate::board::polygon::{Polygon, from_sides};
use crate::board::value::{given, optional_size, polygon, size, sizes};
use crate::board::work::{MAX_ELEMENTS, Work, invalid, too_large};
use crate::error::Error;
use crate::language::Call;
use crate::site::SiteType;
use std::f64::consts::PI;

/// `(celtic ...)`.
pub(super) fn celtic(call: &Call, _: SiteType, work: Work) -> Result<Generated, Error> {
    let unit = 1.0 / 2.0_f64.sqrt();
    let step = 2.0 * unit;
    let outline = match (given(call, "poly"), given(call, "sides")) {
        (Some(arg), _) => Some((polygon(arg, work)?, Shape::NoShape, vec![])),
        (None, Some(arg)) => {
            let steps = [(step, 0.0), (0.0, step), (-step, 0.0), (0.0, -step)];
            Some((from_sides(&sizes(arg, work)?, &steps), Shape::NoShape, vec![]))
        }
        (None, None) => None,
    };
    let (outline, shape, dim) = match outline {
        Some(outline) => outline,
        None => {
            let rows = size(call, "rows", work)?;
            let cols = optional_size(call, "columns", work)?;
            let shape = if cols.is_none() { Shape::Square } else { Shape::Rectangle };
            (Polygon::default(), shape, vec![rows, cols.unwrap_or(rows)])
        }
    };
    let mut graph = diamonds(&outline, &dim, step, unit, work)?;
    if graph.vertices.len() > MAX_ELEMENTS / 2 {
        return Err(too_large("The board has too many vertices"));
    }
    join_neighbours(&mut graph, work)?;
    graph.make_faces(true, work)?;
    close_outline(&mut graph, work)?;
    graph.set_style(Basis::Celtic, shape);
    graph.reorder(work)?;
    Ok(Generated::new(graph, dim))
}

/// Four vertices around each centre in the range, or inside the outline.
fn diamonds(
    outline: &Polygon,
    dim: &[i32],
    step: f64,
    unit: f64,
    work: Work,
) -> Result<Graph, Error> {
    let (rows, cols, outline) = match *dim {
        [rows, cols] if outline.is_empty() => (0..=rows - 1, 0..=cols - 1, None),
        _ => {
            let outline = outline.inflated();
            let b = outline.bounds();
            (span(b.min_y, b.max_y, 1), span(b.min_x, b.max_x, 1), Some(outline))
        }
    };
    let corners = [(unit, 0.0), (0.0, unit), (-unit, 0.0), (0.0, -unit)];
    let mut graph = Graph::default();
    for row in rows {
        for col in cols.clone() {
            work.charge(outline.as_ref().map_or(1, Polygon::len))?;
            let centre = Point::flat(f64::from(col) * step, f64::from(row) * step);
            if outline.as_ref().is_some_and(|o| !o.contains(centre)) {
                continue;
            }
            for (dx, dy) in corners {
                graph.find_or_add_vertex(Point::flat(centre.x + dx, centre.y + dy), work)?;
            }
        }
    }
    Ok(graph)
}

/// Adds a curve at each turn of the outline and at every second straight step.
fn close_outline(graph: &mut Graph, work: Work) -> Result<(), Error> {
    let outline = perimeters(graph, work)?.into_iter().next();
    let outline = outline.ok_or_else(|| invalid("A celtic board needs at least one cell"))?;
    let count = outline.len();
    let corner = |graph: &Graph, n: usize| graph.vertices[outline[n % count]].at;
    let turn = |graph: &Graph, n: usize| {
        let (a, b, c) = (corner(graph, n + count - 1), corner(graph, n), corner(graph, n + 1));
        angle_difference(a, b, c)
    };
    let mut keys = vec![];
    let mut flat_run = 0;
    for n in 0..count {
        work.charge(1)?;
        let turned = turn(graph, n);
        if turned > 0.25 * PI {
            keys.push(n);
            flat_run = 0;
        } else if turned.abs() < 0.1 * PI {
            flat_run += 1;
            if flat_run % 2 == 0 {
                keys.push(n);
            }
        }
    }
    for n in keys {
        work.charge(graph.size())?;
        let [b, c, d, e] = [count - 1, 0, 1, 2].map(|k| outline[(n + k) % count]);
        let at = |graph: &Graph, v: usize| graph.vertices[v].at;
        let (pb, pc, pd, pe) = (at(graph, b), at(graph, c), at(graph, d), at(graph, e));
        if angle_difference(pc, pd, pe) < -0.25 * PI {
            let from_c = Vector::between(pd, pe).normalised().scaled(1.25);
            let from_e = Vector::between(pd, pc).normalised().scaled(1.25);
            graph.add_curve(c, e, from_c, from_e)?;
            graph.find_or_add_face(&[d, c, e])?;
        } else {
            let mut out = Vector::between(pb, pc);
            if angle_difference(pb, pc, pd).abs() < 0.1 * PI {
                out = Vector::between(pc, pd).perpendicular().reversed();
            }
            let (mx, my) = ((pc.x + pd.x) / 2.0, (pc.y + pd.y) / 2.0);
            let control = Point::flat(mx + 0.5 * out.x, my + 0.5 * out.y);
            let tip = graph.add_vertex(Point::flat(mx + 0.9 * out.x, my + 0.9 * out.y))?;
            let out = out.normalised().scaled(1.333);
            let into_c = Vector::between(control, pc).normalised();
            let into_d = Vector::between(control, pd).normalised();
            graph.add_curve(c, tip, out, into_c)?;
            graph.add_curve(tip, d, into_d, out)?;
            graph.find_or_add_face(&[c, tip, d])?;
        }
    }
    Ok(())
}
