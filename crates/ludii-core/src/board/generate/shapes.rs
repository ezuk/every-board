//! Polygons, repeated tiles, wedges and spirals.

use super::Generated;
use crate::board::geometry::{Point, Vector};
use crate::board::graph::{Graph, Pivot};
use crate::board::kinds::{Basis, Shape};
use crate::board::value::{
    given, list, needed, optional_size, points, polygon as read_polygon, size, word,
};
use crate::board::work::{MAX_ELEMENTS, Work, invalid, too_large};
use crate::error::Error;
use crate::language::Call;
use crate::maths;
use crate::site::SiteType;
use std::f64::consts::PI;

/// Adds the corners of a regular polygon with unit sides, or a star inside one.
pub(super) fn polygon(graph: &mut Graph, sides: i32, star: bool, work: Work) -> Result<(), Error> {
    if sides.max(0) as usize > MAX_ELEMENTS {
        return Err(too_large("The board has too many vertices"));
    }
    let count = sides.max(0) as usize;
    let radius = f64::from(sides) / (2.0 * PI);
    let offset = if sides == 4 { PI / 4.0 } else { PI / 2.0 };
    for n in 0..count {
        work.charge(1)?;
        let theta = offset + n as f64 / f64::from(sides) * 2.0 * PI;
        graph.add_vertex(Point::flat(radius * maths::cos(theta), radius * maths::sin(theta)))?;
    }
    for n in 0..count {
        work.charge(1)?;
        let step = if star { (count - 1) / 2 } else { 1 };
        graph.add_edge(n, (n + step) % count)?;
    }
    Ok(())
}

/// `(regular ...)`. Its elements never get a basis or shape.
pub(super) fn regular(call: &Call, site: SiteType, work: Work) -> Result<Generated, Error> {
    let sides = size(call, "numSides", work)?;
    let mut graph = Graph::default();
    polygon(&mut graph, sides, word(call, "star").is_some(), work)?;
    if site == SiteType::Cell {
        graph.make_faces(true, work)?;
    }
    graph.reorder(work)?;
    Ok(Generated::new(graph, [sides]))
}

/// `(repeat ...)`: copies of some polygons laid out in rows and columns.
pub(super) fn repeat(call: &Call, _: SiteType, work: Work) -> Result<Generated, Error> {
    let rows = size(call, "rows", work)?;
    let cols = size(call, "columns", work)?;
    let steps = list(needed(call, "step")?)?;
    let pair = |n: usize| {
        let values = list(&steps[n])?;
        match values {
            [_, _, ..] => {
                Ok(Some(points(&crate::language::Arg::List(vec![steps[n].clone()]), work)?))
            }
            _ => Ok::<_, Error>(None),
        }
    };
    let (across, up) = match (steps.len() >= 2).then(|| Ok::<_, Error>((pair(0)?, pair(1)?))) {
        Some(found) => match found? {
            (Some(a), Some(b)) => (a[0], b[0]),
            _ => (Point::flat(1.0, 0.0), Point::flat(0.0, 1.0)),
        },
        None => (Point::flat(1.0, 0.0), Point::flat(0.0, 1.0)),
    };
    let polygons = match (given(call, "poly"), given(call, "polys")) {
        (Some(one), _) => vec![read_polygon(one, work)?],
        (None, Some(many)) => {
            list(many)?.iter().map(|p| read_polygon(p, work)).collect::<Result<_, _>>()?
        }
        (None, None) => return Err(invalid("repeat needs a polygon")),
    };
    let mut graph = Graph::default();
    for row in 0..rows {
        for col in 0..cols {
            work.charge(1)?;
            let (row, col) = (f64::from(row), f64::from(col));
            let x = col * across.x + row * up.x;
            let y = col * across.y + row * up.y;
            for shape in &polygons {
                for n in 0..shape.len() {
                    let (a, b) = (shape.0[n], shape.0[(n + 1) % shape.len()]);
                    let a = graph.find_or_add_vertex(Point::flat(x + a.x, y + a.y), work)?;
                    let b = graph.find_or_add_vertex(Point::flat(x + b.x, y + b.y), work)?;
                    graph.find_or_add_edge(a, b)?;
                }
            }
        }
    }
    graph.make_faces(false, work)?;
    graph.reorder(work)?;
    Ok(Generated::new(graph, []))
}

/// `(wedge ...)`: rows of vertices fanning out below a point.
pub(super) fn wedge(call: &Call, _: SiteType, work: Work) -> Result<Generated, Error> {
    let rows = size(call, "rows", work)?;
    let given_cols = optional_size(call, "columns", work)?;
    let cols = given_cols.unwrap_or(3);
    if i64::from(rows.max(0)) * i64::from(cols.max(1)) > MAX_ELEMENTS as i64 {
        return Err(too_large("The board has too many vertices"));
    }
    let mut graph = Graph::default();
    let middle = rows - 1;
    for r in 0..rows {
        if r == 0 {
            graph.add_vertex(Point::flat(f64::from(middle), f64::from(middle)))?;
            continue;
        }
        let (left, right) = (f64::from(middle - r), f64::from(middle + r));
        for c in 0..cols {
            work.charge(1)?;
            let t = f64::from(c) / f64::from(cols - 1);
            let at = Point::flat(left + t * (right - left), f64::from(middle - r));
            graph.add_vertex(at)?;
        }
    }
    let (rows_count, cols_count) = (rows.max(0) as usize, cols.max(0) as usize);
    for r in 0..rows_count {
        work.charge(cols_count + 1)?;
        if r == 0 {
            for c in 0..cols_count {
                graph.add_edge(0, c + 1)?;
            }
            continue;
        }
        let from = (r * cols_count + 1).saturating_sub(cols_count);
        for c in 0..cols_count.saturating_sub(1) {
            graph.add_edge(from + c, from + c + 1)?;
        }
        if r < rows_count - 1 {
            for c in 0..cols_count {
                graph.add_edge(from + c, from + cols_count + c)?;
            }
        }
    }
    graph.set_style(Basis::NoBasis, Shape::Wedge);
    let dim = match given_cols {
        Some(cols) => vec![rows, cols],
        None => vec![rows],
    };
    Ok(Generated::new(graph, dim))
}

/// The number of sites on the first ring of a spiral.
fn first_ring(turns: i32, sites: i32, work: Work) -> Result<i32, Error> {
    for base in 1..sites {
        let (mut steps, mut total) = (i64::from(base), 1_i64);
        for ring in 1..turns {
            work.charge(1)?;
            total += steps;
            if total > i64::from(sites) {
                return Ok(base - 1);
            }
            if ring <= 2 {
                steps *= 2;
            }
        }
    }
    Ok(0)
}

/// `(spiral ...)`.
pub(super) fn spiral(call: &Call, _: SiteType, work: Work) -> Result<Generated, Error> {
    let turns = size(call, "turns", work)?;
    let sites = size(call, "sites", work)?;
    let clockwise = crate::board::value::flag(call, "clockwise", true)?;
    if !(1..=1000).contains(&sites) {
        return Err(invalid("A spiral needs between 1 and 1000 sites"));
    }
    let mut graph = Graph::default();
    let pivot = graph.add_vertex(Point::default())?;
    let base = first_ring(turns, sites, work)?;
    let mut thetas = vec![0.0_f64; 4 * sites as usize];
    let mut next = 1;
    let mut steps = i64::from(base);
    for ring in 1..=turns.saturating_add(1) {
        work.charge(1)?;
        let arc = PI * 2.0 / steps as f64;
        let mut theta = PI * 2.0 * f64::from(ring);
        if ring <= 2 || ring % 2 == 1 {
            theta -= arc / 2.0;
        }
        for _ in 0..steps {
            work.charge(1)?;
            let slot = thetas.get_mut(next);
            *slot.ok_or_else(|| invalid("The spiral has too many turns for its sites"))? = theta;
            next += 1;
            theta += arc;
        }
        if ring <= 2 {
            steps *= 2;
        }
    }
    let count = sites as usize;
    // Two smoothing passes, each using the values already smoothed.
    for _ in 0..2 {
        for v in 2..count {
            thetas[v] = (thetas[v - 1] + thetas[v + 1]) / 2.0;
        }
    }
    thetas[1] -= 0.5 * (thetas[2] - thetas[1]);
    for &theta in thetas.iter().take(count).skip(1) {
        work.charge(1)?;
        let radius = 0.0 + 1.0 * theta;
        let across = radius * maths::cos(theta);
        let x = if clockwise { 0.0 - across } else { 0.0 + across };
        graph.add_vertex(Point::flat(x, 0.0 + radius * maths::sin(theta)))?;
    }
    for v in 0..graph.vertices.len() - 1 {
        work.charge(1)?;
        let at = |v: usize| graph.vertices[v].at;
        let from_n = Vector::between(at(v.saturating_sub(1)), at(v + 1)).normalised();
        let from_o = Vector::between(at(v), at(v + 1)).normalised();
        graph.add_curve(v, v + 1, from_n, from_o)?;
    }
    graph.vertices.iter_mut().for_each(|v| v.pivot = Some(Pivot::Vertex(pivot)));
    graph.set_style(Basis::Spiral, Shape::Spiral);
    Ok(Generated::new(graph, [turns, sites, i32::from(clockwise)]))
}
