//! A hexagon divided into four sided cells.

use super::Generated;
use crate::board::geometry::Point;
use crate::board::graph::Graph;
use crate::board::kinds::{Basis, Shape};
use crate::board::value::{flag, size};
use crate::board::work::{Work, invalid, too_large};
use crate::error::Error;
use crate::language::Call;
use crate::maths;
use crate::site::SiteType;
use std::f64::consts::PI;

/// Most layers that keep the board within limits.
const MAX_LAYERS: i32 = 60;

/// `(quadhex ...)`.
pub(super) fn quadhex(call: &Call, _: SiteType, work: Work) -> Result<Generated, Error> {
    let layers = size(call, "layers", work)?;
    if layers > MAX_LAYERS {
        return Err(too_large("The board has too many layers"));
    }
    let mut graph = if flag(call, "thirds", false)? {
        three_sections(layers, work)?
    } else {
        six_sections(layers, work)?
    };
    graph.make_faces(true, work)?;
    graph.set_style(Basis::QuadHex, Shape::Hexagon);
    graph.reorder(work)?;
    Ok(Generated::new(graph, [layers]))
}

fn lerp(t: f64, a: Point, b: Point) -> Point {
    Point::flat(a.x + t * (b.x - a.x), a.y + t * (b.y - a.y))
}

fn turned(theta: f64, p: Point) -> Point {
    let (sin, cos) = (maths::sin(theta), maths::cos(theta));
    Point::flat(p.x * cos - p.y * sin, p.y * cos + p.x * sin)
}

fn six_sections(layers: i32, work: Work) -> Result<Graph, Error> {
    let n = f64::from(layers);
    let height = n * 3.0_f64.sqrt() / 2.0;
    let a = Point::flat(0.0, 0.0);
    let b = Point::flat(0.0, height);
    let c = Point::flat(n / 2.0, height);
    let e = Point::flat(n, 0.0);
    let d = Point::flat((c.x + e.x) / 2.0, (c.y + e.y) / 2.0);
    let mut graph = Graph::default();
    for turn in 0..6 {
        let theta = f64::from(turn) * PI / 3.0;
        for row in 0..layers {
            let (r0, r1) = (f64::from(row) / n, f64::from(row + 1) / n);
            let (ad0, ad1) = (turned(theta, lerp(r0, a, d)), turned(theta, lerp(r1, a, d)));
            let (bc0, bc1) = (turned(theta, lerp(r0, b, c)), turned(theta, lerp(r1, b, c)));
            for col in 0..layers {
                let (c0, c1) = (f64::from(col) / n, f64::from(col + 1) / n);
                let p = graph.find_or_add_vertex(lerp(c0, ad0, bc0), work)?;
                let q = graph.find_or_add_vertex(lerp(c1, ad0, bc0), work)?;
                let r = graph.find_or_add_vertex(lerp(c1, ad1, bc1), work)?;
                graph.find_or_add_edge(p, q)?;
                graph.find_or_add_edge(q, r)?;
                if row == layers - 1 {
                    let s = graph.find_or_add_vertex(lerp(c0, ad1, bc1), work)?;
                    graph.find_or_add_edge(r, s)?;
                }
            }
        }
    }
    Ok(graph)
}

/// One third of the hexagon, mirrored about the vertical.
fn section(layers: i32, work: Work) -> Result<Graph, Error> {
    let n = f64::from(layers);
    let height = n * 3.0_f64.sqrt() / 2.0;
    let o = Point::flat(0.0, 0.0);
    let a = Point::flat(-n / 2.0, -height);
    let c = Point::flat(-n, 0.0);
    let e = Point::flat(0.0, -height);
    let ratio = n / (n + 0.5);
    let f = lerp(ratio, e, o);
    let g = lerp(ratio / 2.0, a, c);
    let mut graph = Graph::default();
    for row in 0..layers {
        let (r0, r1) = (f64::from(row) / n, f64::from(row + 1) / n);
        let (ae0, ae1) = (lerp(r0, a, e), lerp(r1, a, e));
        let (gf0, gf1) = (lerp(r0, g, f), lerp(r1, g, f));
        for col in 0..layers {
            let (c0, c1) = (f64::from(col) / n, f64::from(col + 1) / n);
            let quad =
                [lerp(c0, ae0, gf0), lerp(c1, ae0, gf0), lerp(c0, ae1, gf1), lerp(c1, ae1, gf1)];
            let mirrored = quad.map(|p| Point::flat(-p.x, p.y));
            for [p, q, r, s] in [quad, mirrored] {
                let mut ids = [0; 4];
                for (id, at) in ids.iter_mut().zip([p, q, r, s]) {
                    *id = graph.find_or_add_vertex(at, work)?;
                }
                for (from, to) in [(0, 1), (2, 3), (0, 2), (1, 3)] {
                    graph.find_or_add_edge(ids[from], ids[to])?;
                }
            }
        }
    }
    Ok(graph)
}

fn three_sections(layers: i32, work: Work) -> Result<Graph, Error> {
    let mut part = section(layers, work)?;
    let count = part.vertices.len();
    let theta = 2.0 * PI / 3.0;
    let (sin, cos) = (maths::sin(theta), maths::cos(theta));
    let mut graph = Graph::default();
    let n = layers.max(0) as usize;
    for turn in 0..3 {
        for vertex in &part.vertices {
            graph.add_vertex(Point::flat(vertex.at.x, vertex.at.y))?;
        }
        for edge in &part.edges {
            work.charge(1)?;
            graph.add_edge(edge.ends[0] + turn * count, edge.ends[1] + turn * count)?;
        }
        // The turns add up, as the section itself is turned each time.
        for vertex in &mut part.vertices {
            let Point { x, y, .. } = vertex.at;
            vertex.at = Point::flat(x * cos - y * sin, y * cos + x * sin);
        }
    }
    let corner = |turn: usize, k: usize| turn * count + [4 * n, 4 * n + 2, n * (2 * n + 3)][k];
    for [a, b] in [
        [corner(0, 2), corner(1, 2)],
        [corner(1, 2), corner(2, 2)],
        [corner(2, 2), corner(0, 2)],
        [corner(0, 1), corner(1, 0)],
        [corner(1, 1), corner(2, 0)],
        [corner(2, 1), corner(0, 0)],
    ] {
        // Java fails on a single layer, which has too few vertices.
        if a >= graph.vertices.len() || b >= graph.vertices.len() {
            return Err(invalid("A quadhex board in thirds needs at least two layers"));
        }
        graph.find_or_add_edge(a, b)?;
    }
    Ok(graph)
}
