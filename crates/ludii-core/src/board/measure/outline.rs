//! The outline of a board: its perimeter, extremes, corners and sides.

use super::{PerElement, discrete_direction, property};
use crate::board::geometry::{Point, clockwise, distance_to_line, inside};
use crate::board::graph::Graph;
use crate::board::work::{Work, invalid};
use crate::error::Error;
use crate::maths;
use crate::site::SiteType;

/// How close two coordinates or scores count as equal.
const TOLERANCE: f64 = 0.001;

/// How close to a side of the board counts as being on it.
const EDGE_TOLERANCE: f64 = 0.01;

pub(super) fn measure(
    graph: &Graph,
    properties: &mut PerElement<u64>,
    work: Work,
) -> Result<(), Error> {
    let outlines = perimeters(graph, work)?;
    mark_perimeters(graph, &outlines, properties, work)?;
    inner_outer(graph, properties, work)?;
    extremes(graph, properties);
    major_minor(graph, properties);
    corners(graph, &outlines, properties, work)?;
    sides(graph, &outlines, properties, work)
}

fn positions(graph: &Graph, ids: &[usize]) -> Vec<Point> {
    ids.iter().map(|&v| graph.vertices[v].at).collect()
}

/// The outline of each connected part that does not lie inside another, as vertex numbers.
pub(crate) fn perimeters(graph: &Graph, work: Work) -> Result<Vec<Vec<usize>>, Error> {
    let mut covered = vec![false; graph.vertices.len()];
    let mut outlines: Vec<Vec<usize>> = vec![];
    loop {
        work.charge(graph.vertices.len())?;
        let mut start = None;
        let mut left = 1_000_000.0;
        for (id, vertex) in graph.vertices.iter().enumerate() {
            if !covered[id] && vertex.at.x < left {
                start = Some(id);
                left = vertex.at.x;
            }
        }
        let Some(start) = start else { break };
        let outline = follow(graph, start, work)?;
        outline.iter().for_each(|&v| covered[v] = true);
        let polygon = positions(graph, &outline);
        for (id, vertex) in graph.vertices.iter().enumerate() {
            work.charge(polygon.len())?;
            if !covered[id] && inside(vertex.at, &polygon) {
                covered[id] = true;
            }
        }
        outlines.push(outline);
    }
    for a in (0..outlines.len()).rev() {
        let Some(&first) = outlines[a].first() else { continue };
        let start = graph.vertices[first].at;
        let mut enclosed = false;
        for (b, other) in outlines.iter().enumerate() {
            if a != b {
                work.charge(other.len())?;
                if inside(start, &positions(graph, other)) {
                    enclosed = true;
                    break;
                }
            }
        }
        if enclosed {
            outlines.remove(a);
        }
    }
    Ok(outlines)
}

/// Walks round the outside of a part, starting from its leftmost vertex.
fn follow(graph: &Graph, start: usize, work: Work) -> Result<Vec<usize>, Error> {
    let from = graph.vertices[start].at;
    let mut first = None;
    let mut best = 1_000_000.0;
    for &e in &graph.vertices[start].edges {
        let to = graph.vertices[graph.edges[e].other(start)].at;
        let (dx, dy) = (to.x - from.x, to.y - from.y);
        let angle = maths::atan2(dx, -dy);
        if angle < best {
            first = Some(e);
            best = angle;
        }
    }
    let Some(mut edge) = first else { return Ok(vec![start]) };
    let mut outline = vec![];
    let mut vertex = start;
    loop {
        work.charge(1)?;
        if outline.len() > 2 * graph.edges.len() {
            return Err(invalid("The outline of the board does not close"));
        }
        outline.push(vertex);
        let previous = vertex;
        vertex = graph.edges[edge].other(vertex);
        let around = &graph.vertices[vertex].edges;
        let at = around.iter().position(|&e| e == edge).unwrap_or(0);
        for n in 1..around.len() {
            edge = around[(at + n) % around.len()];
            if graph.edges[edge].other(vertex) != previous {
                break;
            }
        }
        if vertex == start {
            return Ok(outline);
        }
    }
}

fn mark_perimeters(
    graph: &Graph,
    outlines: &[Vec<usize>],
    [vertices, edges, faces]: &mut PerElement<u64>,
    work: Work,
) -> Result<(), Error> {
    for outline in outlines {
        for (n, &a) in outline.iter().enumerate() {
            work.charge(1)?;
            let b = outline[(n + 1) % outline.len()];
            vertices[a] |= property::PERIMETER;
            vertices[b] |= property::PERIMETER;
            let around = &graph.vertices[a].edges;
            let Some(&edge) = around.iter().find(|&&e| graph.edges[e].joins(a, b)) else {
                continue;
            };
            edges[edge] |= property::PERIMETER;
            if let Some(face) = graph.edges[edge].left.or(graph.edges[edge].right) {
                faces[face] |= property::PERIMETER;
            }
        }
    }
    Ok(())
}

fn inner_outer(graph: &Graph, properties: &mut PerElement<u64>, work: Work) -> Result<(), Error> {
    work.charge(graph.size())?;
    for bits in properties.iter_mut().flatten() {
        if *bits & property::PERIMETER != 0 {
            *bits |= property::OUTER;
        }
    }
    let [vertices, edges, faces] = properties;
    let on_outline = |v: usize| vertices[v] & property::PERIMETER != 0;
    let open = |e: usize| graph.edges[e].left.is_none() || graph.edges[e].right.is_none();
    for (face, bits) in graph.faces.iter().zip(faces.iter_mut()) {
        if face.vertices.iter().any(|&v| on_outline(v)) {
            *bits |= property::OUTER | property::PERIMETER;
        }
        if face.edges.iter().any(|&e| open(e)) {
            *bits |= property::NULL_NEIGHBOUR;
        }
    }
    for (id, (edge, bits)) in graph.edges.iter().zip(edges.iter_mut()).enumerate() {
        if edge.ends.iter().all(|&v| on_outline(v)) && open(id) {
            *bits |= property::OUTER | property::PERIMETER;
        }
    }
    for bits in properties.iter_mut().flatten() {
        if *bits & property::OUTER == 0 {
            *bits |= property::INNER;
        }
    }
    Ok(())
}

fn extremes(graph: &Graph, properties: &mut PerElement<u64>) {
    for kind in SiteType::ALL {
        let bounds = crate::board::geometry::Bounds::of(
            (0..graph.count(kind)).map(|id| graph.position(kind, id)),
        );
        for (id, bits) in properties[kind.index()].iter_mut().enumerate() {
            let at = graph.position(kind, id);
            let sides = [
                (at.x - bounds.min_x, property::LEFT),
                (at.y - bounds.min_y, property::BOTTOM),
                (bounds.max_x - at.x, property::RIGHT),
                (bounds.max_y - at.y, property::TOP),
            ];
            for (gap, side) in sides {
                if gap < EDGE_TOLERANCE {
                    *bits |= side;
                }
            }
        }
    }
}

fn major_minor(graph: &Graph, [_, _, faces]: &mut PerElement<u64>) {
    let most = graph.faces.iter().map(|f| f.vertices.len()).max().unwrap_or(0);
    for (face, bits) in graph.faces.iter().zip(faces) {
        *bits |= if face.vertices.len() == most { property::MAJOR } else { property::MINOR };
    }
}

/// How sharply the outline turns outwards at each of its points.
fn sharpness(polygon: &[Point]) -> Vec<f64> {
    let num = polygon.len();
    let scores: Vec<f64> = (0..num)
        .map(|n| {
            let at = polygon[n];
            let mut score = 0.0;
            for k in 1..4 {
                let a = polygon[(n + num - k) % num];
                let b = polygon[(n + k) % num];
                let mut distance = distance_to_line(at, a, b);
                if clockwise(a, at, b) {
                    distance = -distance;
                }
                score += distance / k as f64;
            }
            score
        })
        .collect();
    // One smoothing pass.
    (0..num)
        .map(|n| (4.0 * scores[n] + scores[(n + 1) % num] + scores[(n + num - 1) % num]) / 6.0)
        .collect()
}

/// Marks the vertices where one outline turns.
fn outline_corners(graph: &Graph, outline: &[usize], vertices: &mut [u64]) {
    let num = outline.len();
    let convex = property::CORNER | property::CORNER_CONVEX;
    if num < 6 {
        outline.iter().for_each(|&v| vertices[v] |= convex);
        return;
    }
    let scores = sharpness(&positions(graph, outline));
    let before = |n: usize| (n + num - 1) % num;
    let after = |n: usize| (n + 1) % num;

    let mut keep: Vec<bool> = (0..num)
        .map(|n| {
            !(scores[n] < 0.320
                || scores[n] < scores[before(n)] - TOLERANCE
                || scores[n] < scores[after(n)] - TOLERANCE)
        })
        .collect();
    // Neighbours nearly as sharp join in, and then their neighbours.
    for n in 0..num {
        if keep[n] {
            for other in [before(n), after(n)] {
                if scores[other] >= 0.95 * scores[n] {
                    keep[other] = true;
                }
            }
        }
    }
    for (n, &v) in outline.iter().enumerate() {
        if keep[n] {
            vertices[v] |= convex;
        }
        let concave = !(scores[n] > -0.25
            || scores[n] > scores[before(n)] + TOLERANCE
            || scores[n] > scores[after(n)] + TOLERANCE);
        if concave {
            vertices[v] |= property::CORNER | property::CORNER_CONCAVE;
        }
    }
}

/// Marks corner vertices and the edges and cells that make up each corner.
fn corners(
    graph: &Graph,
    outlines: &[Vec<usize>],
    [vertices, edges, faces]: &mut PerElement<u64>,
    work: Work,
) -> Result<(), Error> {
    for outline in outlines {
        work.charge(outline.len().saturating_mul(8))?;
        outline_corners(graph, outline, vertices);
    }
    for (v, vertex) in graph.vertices.iter().enumerate() {
        work.charge(1)?;
        if vertices[v] & property::CORNER == 0 {
            continue;
        }
        let concave = vertices[v] & property::CORNER_CONCAVE != 0;
        let kind = property::CORNER
            | if concave { property::CORNER_CONCAVE } else { property::CORNER_CONVEX };
        let beside = |e: usize| graph.edges[e].left.or(graph.edges[e].right);
        let mut shared = false;
        for &e in &vertex.edges {
            if vertices[graph.edges[e].other(v)] & property::CORNER != 0 {
                edges[e] |= kind;
                if let Some(face) = beside(e) {
                    faces[face] |= kind;
                }
                shared = true;
            }
        }
        if shared {
            continue;
        }
        for &e in &vertex.edges {
            if edges[e] & property::PERIMETER == 0 {
                continue;
            }
            edges[e] |= kind;
            if concave {
                for &face in &vertex.faces {
                    let on_outline = graph.faces[face]
                        .vertices
                        .iter()
                        .filter(|&&v| vertices[v] & property::PERIMETER != 0);
                    if on_outline.count() == 1 {
                        faces[face] |= kind;
                    }
                }
            } else if let Some(face) = beside(e) {
                faces[face] |= kind;
            }
        }
    }
    Ok(())
}

/// The side that faces a direction, out of sixteen counted anticlockwise from east.
fn side(direction: u32) -> u64 {
    match direction {
        0 => property::SIDE_E,
        4 => property::SIDE_N,
        8 => property::SIDE_W,
        12 => property::SIDE_S,
        1..=3 => property::SIDE_NE,
        5..=7 => property::SIDE_NW,
        9..=11 => property::SIDE_SW,
        _ => property::SIDE_SE,
    }
}

/// Marks each run of the outline between corners with the side it faces.
fn sides(
    graph: &Graph,
    outlines: &[Vec<usize>],
    [vertices, edges, faces]: &mut PerElement<u64>,
    work: Work,
) -> Result<(), Error> {
    let count = graph.vertices.len() as f64;
    let (sx, sy) = graph.vertices.iter().fold((0.0, 0.0), |(x, y), v| (x + v.at.x, y + v.at.y));
    let (mid_x, mid_y) = (sx / count, sy / count);
    for outline in outlines {
        let num = outline.len();
        let corner: Vec<bool> =
            outline.iter().map(|&v| vertices[v] & property::CORNER != 0).collect();
        for from in (0..num).filter(|&from| corner[from]) {
            let mut to = from + 1;
            while !corner[to % num] {
                to += 1;
            }
            work.charge(to - from)?;
            let run = (from..=to).map(|n| outline[n % num]);
            let places = run.clone().map(|v| graph.vertices[v].at);
            let sum = places.reduce(|a, b| Point::flat(a.x + b.x, a.y + b.y)).unwrap_or_default();
            let length = (to - from + 1) as f64;
            let angle = maths::atan2(sum.y / length - mid_y, sum.x / length - mid_x);
            let bit = side(discrete_direction(angle, 16));
            run.for_each(|v| vertices[v] |= bit);
        }
    }
    const SIDES: [u64; 8] = [
        property::SIDE_N,
        property::SIDE_E,
        property::SIDE_S,
        property::SIDE_W,
        property::SIDE_NE,
        property::SIDE_SE,
        property::SIDE_SW,
        property::SIDE_NW,
    ];
    let any = SIDES.iter().fold(0, |all, side| all | side);
    for (v, vertex) in graph.vertices.iter().enumerate() {
        work.charge(vertex.edges.len() + vertex.faces.len() + 1)?;
        if vertices[v] & property::CORNER == 0 {
            continue;
        }
        for side in SIDES {
            if vertices[v] & side == 0 {
                continue;
            }
            for &e in &vertex.edges {
                if vertices[graph.edges[e].other(v)] & side != 0 {
                    edges[e] |= side;
                }
            }
            vertex.faces.iter().for_each(|&f| faces[f] |= side);
        }
    }
    for (v, vertex) in graph.vertices.iter().enumerate() {
        work.charge(vertex.edges.len() + vertex.faces.len() + 1)?;
        let bits = vertices[v] & any;
        vertex.edges.iter().for_each(|&e| edges[e] |= bits);
        vertex.faces.iter().for_each(|&f| faces[f] |= bits);
    }
    Ok(())
}
