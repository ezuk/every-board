//! Rings within rings: nested polygons, circles cut into cells, and targets.

use super::Generated;
use crate::board::geometry::{Point, Vector, ascending, distance};
use crate::board::graph::{Graph, Pivot, TOLERANCE};
use crate::board::kinds::{Basis, Shape};
use crate::board::value::{dimension, flag, given, list, optional_size, word};
use crate::board::work::{MAX_ELEMENTS, Work, invalid, too_large, unsupported};
use crate::error::Error;
use crate::language::Call;
use crate::maths;
use crate::site::SiteType;
use std::f64::consts::PI;

/// `(concentric ...)`.
pub(super) fn concentric(call: &Call, site: SiteType, work: Work) -> Result<Generated, Error> {
    let shape = word(call, "shape");
    let rings = optional_size(call, "rings", work)?;
    let graph = match (shape, rings, given(call, "sides"), given(call, "cells")) {
        (Some("Triangle"), Some(rings), ..) => regular(3, rings, call, site, work)?,
        (Some("Square"), Some(rings), ..) => regular(4, rings, call, site, work)?,
        (Some("Hexagon"), Some(rings), ..) => regular(6, rings, call, site, work)?,
        (Some("Target"), Some(rings), ..) => match optional_size(call, "steps", work)? {
            Some(steps) => {
                check_total(rings.max(0) as usize, steps)?;
                circle(&vec![steps; rings.max(0) as usize], false, site, work)?
            }
            None => return Err(unsupported("a concentric Target without steps")),
        },
        (_, Some(rings), Some(sides), _) => {
            regular(dimension(sides, work)?, rings, call, site, work)?
        }
        (_, _, _, Some(cells)) => {
            let cells = list(cells)?
                .iter()
                .map(|count| dimension(count, work))
                .collect::<Result<Vec<_>, _>>()?;
            for &count in &cells {
                check_total(cells.len(), count)?;
            }
            circle(&cells, flag(call, "stagger", false)?, site, work)?
        }
        _ => return Err(invalid("A concentric board needs sides, cells or rings")),
    };
    Ok(Generated::new(graph, []))
}

fn check_total(rings: usize, per_ring: i32) -> Result<(), Error> {
    if rings.saturating_mul(per_ring.unsigned_abs() as usize) > MAX_ELEMENTS {
        return Err(too_large("The board has too many cells"));
    }
    Ok(())
}

/// Polygons of `sides` sides, one inside the next.
fn regular(
    sides: i32,
    rings: i32,
    call: &Call,
    site: SiteType,
    work: Work,
) -> Result<Graph, Error> {
    if sides < 3 {
        return Err(invalid("A concentric board needs at least three sides"));
    }
    let mut graph = Graph::default();
    if rings < 1 {
        return Ok(graph);
    }
    check_total(rings as usize, sides)?;
    let midpoints = flag(call, "midpoints", true)?;
    let join_midpoints = flag(call, "joinMidpoints", true)?;
    let join_corners = flag(call, "joinCorners", false)?;
    for ring in 0..rings {
        let radius = f64::from(1 + ring * if sides == 3 { 2 } else { 1 });
        add_polygon(&mut graph, sides, radius, midpoints, work)?;
    }
    if midpoints && join_midpoints || join_corners {
        let per_side = if midpoints { 2 } else { 1 };
        let per_ring = sides as usize * per_side;
        for v in (0..(rings as usize - 1) * per_ring).step_by(per_side) {
            work.charge(1)?;
            if join_corners {
                graph.add_edge(v, v + per_ring)?;
            }
            if join_midpoints {
                graph.add_edge(v + 1, v + 1 + per_ring)?;
            }
        }
    }
    let shape = match sides {
        3 => Shape::Triangle,
        4 => Shape::Square,
        6 => Shape::Hexagon,
        _ => Shape::Regular,
    };
    graph.set_style(Basis::Concentric, shape);
    graph.reorder(work)?;
    if site == SiteType::Cell {
        // The faces stay numbered in the order they are found.
        graph.make_faces(true, work)?;
    }
    Ok(graph)
}

/// Adds a polygon around the middle, with a vertex halfway along each side if there are `midpoints`.
fn add_polygon(
    graph: &mut Graph,
    sides: i32,
    radius: f64,
    midpoints: bool,
    work: Work,
) -> Result<(), Error> {
    let arc = 2.0 * PI / f64::from(sides);
    let start = PI / 2.0 + if sides % 2 == 0 { arc / 2.0 } else { 0.0 };
    let corner = |side: i32| {
        let theta = start + arc * f64::from(side);
        (radius * maths::cos(theta), radius * maths::sin(theta))
    };
    let first = graph.vertices.len();
    for side in 0..sides {
        let ((xa, ya), (xc, yc)) = (corner(side), corner(side + 1));
        graph.find_or_add_vertex(Point::flat(xa, ya), work)?;
        if midpoints {
            let middle = Point::flat((xa + xc) / 2.0, (ya + yc) / 2.0);
            graph.find_or_add_vertex(middle, work)?;
        }
    }
    for v in first..graph.vertices.len() {
        work.charge(1)?;
        let next = if v + 1 < graph.vertices.len() { v + 1 } else { first };
        graph.add_edge(v, next)?;
    }
    Ok(())
}

/// A vertex position on a circle and the angle it was made at.
#[derive(Clone, Copy)]
struct Sample {
    x: f64,
    y: f64,
    theta: f64,
}

impl Sample {
    fn polar(radius: f64, theta: f64) -> Self {
        Self { x: radius * maths::cos(theta), y: radius * maths::sin(theta), theta }
    }

    fn point(self) -> Point {
        Point::flat(self.x, self.y)
    }
}

/// Sorts a ring by angle and drops samples closer than `tolerance` to the one before.
fn tidy(ring: &mut Vec<Sample>, tolerance: f64) {
    ring.sort_by(|a, b| ascending(a.theta, b.theta));
    for n in (1..ring.len()).rev() {
        let (a, b) = (ring[n], ring[n - 1]);
        if distance(a.x, a.y, b.x, b.y) < tolerance {
            ring.remove(n);
        }
    }
}

/// Curves round one ring, each leaving its ends towards the samples either side.
fn arcs(graph: &mut Graph, ring: &[Sample], work: Work) -> Result<(), Error> {
    let size = ring.len();
    if size < 2 {
        return Ok(());
    }
    for n in 0..size {
        let (a, b) = (ring[n], ring[(n + 1) % size]);
        let va = graph.find_or_add_vertex(a.point(), work)?;
        let vb = graph.find_or_add_vertex(b.point(), work)?;
        if va == vb || graph.find_edge(va, vb).is_some() {
            continue;
        }
        let (before, after) = (ring[(n + size - 1) % size], ring[(n + 2) % size]);
        let from_a = Vector::new(b.x - before.x, b.y - before.y).normalised();
        let from_b = Vector::new(a.x - after.x, a.y - after.y).normalised();
        graph.add_curve(va, vb, from_a, from_b)?;
    }
    Ok(())
}

/// The angle of cell `step` out of `count`, starting at the top and going clockwise.
fn angle(ring: usize, step: i32, count: i32, stagger: bool) -> f64 {
    let offset = if stagger && ring % 2 == 1 { 2.0 * PI / f64::from(count) / 2.0 } else { 0.0 };
    PI / 2.0 + offset - 2.0 * PI * f64::from(step) / f64::from(count)
}

fn circle(cells: &[i32], stagger: bool, site: SiteType, work: Work) -> Result<Graph, Error> {
    if site == SiteType::Cell {
        circle_of_cells(cells, stagger, work)
    } else {
        circle_of_points(cells, stagger, work)
    }
}

fn radii(ring: usize) -> (f64, f64) {
    ((ring as f64 - 0.5).max(0.0), ring as f64 + 0.5)
}

/// Rings that are cut into cells by lines from the middle.
fn circle_of_cells(cells: &[i32], stagger: bool, work: Work) -> Result<Graph, Error> {
    let mut graph = Graph::default();
    if cells.is_empty() {
        return Ok(graph);
    }
    let pivot = graph.add_vertex(Point::default())?;
    let rings = cell_corners(cells, stagger, work)?;
    for sample in rings.iter().flatten() {
        graph.find_or_add_vertex(sample.point(), work)?;
    }
    for ring in &rings {
        arcs(&mut graph, ring, work)?;
    }
    for (ring, count) in cut(cells) {
        add_spokes(&mut graph, ring, count, stagger, work)?;
    }
    graph.vertices.iter_mut().for_each(|v| v.pivot = Some(Pivot::Vertex(pivot)));
    graph.make_faces(true, work)?;
    Ok(graph)
}

/// The rings that have more than one cell, with how many they have.
fn cut(cells: &[i32]) -> impl Iterator<Item = (usize, i32)> {
    cells.iter().map(|count| count.abs()).enumerate().filter(|&(_, count)| count > 1)
}

/// Where the lines between cells meet each circle, from the innermost circle to the outermost.
fn cell_corners(cells: &[i32], stagger: bool, work: Work) -> Result<Vec<Vec<Sample>>, Error> {
    let mut circles: Vec<Vec<Sample>> = vec![vec![]; cells.len() + 1];
    for (ring, count) in cut(cells) {
        let (inner, outer) = radii(ring);
        for step in 0..count {
            work.charge(1)?;
            let mut theta = angle(ring, step, count, stagger);
            while theta < -PI {
                theta += 2.0 * PI;
            }
            while theta > PI {
                theta -= 2.0 * PI;
            }
            circles[ring].push(Sample::polar(inner, theta));
            circles[ring + 1].push(Sample::polar(outer, theta));
        }
    }
    for circle in &mut circles {
        work.charge(circle.len())?;
        tidy(circle, TOLERANCE);
    }
    Ok(circles)
}

/// Adds the lines between the cells of one ring.
fn add_spokes(
    graph: &mut Graph,
    ring: usize,
    count: i32,
    stagger: bool,
    work: Work,
) -> Result<(), Error> {
    let (inner, outer) = radii(ring);
    for step in 0..count {
        let theta = angle(ring, step, count, stagger);
        let a = graph.find_or_add_vertex(Sample::polar(inner, theta).point(), work)?;
        let b = graph.find_or_add_vertex(Sample::polar(outer, theta).point(), work)?;
        if a != b {
            graph.find_or_add_edge(a, b)?;
        }
    }
    Ok(())
}

/// Points on circles, each joined to its neighbours and to the point further out.
fn circle_of_points(cells: &[i32], stagger: bool, work: Work) -> Result<Graph, Error> {
    let mut graph = Graph::default();
    let Some(&first) = cells.first() else { return Ok(graph) };
    if cells.len() == 1 {
        super::shapes::polygon(&mut graph, first, false, work)?;
        graph.reorder(work)?;
        return Ok(graph);
    }
    let centre = (first.abs() > 1).then_some(0);
    let counts: Vec<i32> = centre.into_iter().chain(cells.iter().copied()).collect();
    let rings = ring_points(&counts, stagger, work)?;
    for sample in rings.iter().flatten() {
        graph.find_or_add_vertex(sample.point(), work)?;
    }
    for (ring, &count) in rings.iter().zip(&counts).skip(1) {
        if count >= 2 {
            arcs(&mut graph, ring, work)?;
        }
    }
    let has_centre = counts[0] != 0;
    join_to_centre(&mut graph, &rings, work)?;
    join_outwards(&mut graph, &rings, !has_centre, work)?;
    if has_centre && let Some(pivot) = graph.find_vertex(Point::default()) {
        graph.vertices.iter_mut().for_each(|v| v.pivot = Some(Pivot::Vertex(pivot)));
    }
    if graph.vertices.len() > MAX_ELEMENTS {
        return Err(too_large("The board has too many vertices"));
    }
    Ok(graph)
}

/// The points of each ring, from the middle outwards.
fn ring_points(counts: &[i32], stagger: bool, work: Work) -> Result<Vec<Vec<Sample>>, Error> {
    let mut rings: Vec<Vec<Sample>> = vec![vec![]; counts.len()];
    for (ring, count) in counts.iter().map(|count| count.abs()).enumerate() {
        for step in 0..count {
            work.charge(1)?;
            let theta = angle(ring, step, count, stagger);
            rings[ring].push(Sample::polar(ring as f64, theta));
        }
    }
    for ring in rings.iter_mut().skip(1) {
        work.charge(ring.len())?;
        tidy(ring, 0.1);
    }
    Ok(rings)
}

/// Joins whatever is in the middle to every point of the first ring around it.
fn join_to_centre(graph: &mut Graph, rings: &[Vec<Sample>], work: Work) -> Result<(), Error> {
    for &centre in &rings[0] {
        work.charge(graph.vertices.len())?;
        let Some(a) = graph.find_vertex(centre.point()) else { continue };
        for &next in &rings[1] {
            work.charge(graph.vertices.len())?;
            if let Some(b) = graph.find_vertex(next.point()) {
                graph.find_or_add_edge(a, b)?;
            }
        }
    }
    Ok(())
}

/// Joins each point of a ring to the one straight behind it in the next ring, if there is one. That
/// one turns about it if there are to be `pivots`.
fn join_outwards(
    graph: &mut Graph,
    rings: &[Vec<Sample>],
    pivots: bool,
    work: Work,
) -> Result<(), Error> {
    for (number, ring) in rings.iter().enumerate().take(rings.len() - 1).skip(1) {
        let ratio = (number + 1) as f64 / number as f64;
        for &sample in ring {
            work.charge(graph.vertices.len())?;
            let Some(a) = graph.find_vertex(sample.point()) else { continue };
            let out = Point::flat(sample.x * ratio, sample.y * ratio);
            if let Some(b) = graph.find_vertex(out) {
                graph.find_or_add_edge(a, b)?;
                if pivots {
                    graph.vertices[b].pivot = Some(Pivot::Vertex(a));
                }
            }
        }
    }
    Ok(())
}
