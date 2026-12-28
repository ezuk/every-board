//! Changing a graph's structure, numbering or coordinates.

use super::{reset_basis, source};
use crate::board::geometry::{Point, crossing_point, distance_to_segment};
use crate::board::graph::{Graph, Pivot, TOLERANCE};
use crate::board::kinds::{Basis, Shape};
use crate::board::value::{dimension, flag, float, given, needed, word};
use crate::board::work::{Work, too_large};
use crate::error::Error;
use crate::language::Call;
use crate::site::SiteType;

/// `(dual ...)`: a vertex for each face, joined where faces share an edge.
pub(super) fn dual(call: &Call, site: SiteType, work: Work) -> Result<Graph, Error> {
    let source = source(call, site, work)?;
    if source.vertices.is_empty() || source.edges.is_empty() || source.faces.is_empty() {
        return Ok(source);
    }
    work.charge(source.size())?;
    let mut graph = Graph::default();
    for face in &source.faces {
        graph.add_vertex(face.at)?;
    }
    for edge in &source.edges {
        if let (Some(left), Some(right)) = (edge.left, edge.right) {
            graph.add_edge(left, right)?;
        }
    }
    graph.make_faces(false, work)?;
    graph.set_style(Basis::Dual, Shape::NoShape);
    graph.reorder(work)?;
    Ok(graph)
}

/// `(subdivide ...)`: splits faces around a new vertex in the middle of each.
pub(super) fn subdivide(call: &Call, site: SiteType, work: Work) -> Result<Graph, Error> {
    let mut graph = source(call, site, work)?;
    let min = match given(call, "min") {
        Some(arg) => dimension(arg, work)?,
        None => 1,
    };
    if site == SiteType::Vertex {
        graph.make_faces(true, work)?;
    }
    let mut split = vec![];
    for face in (0..graph.faces.len()).rev() {
        let corners = graph.faces[face].vertices.clone();
        work.charge(corners.len() + 1)?;
        if i64::try_from(corners.len()).is_ok_and(|n| n < i64::from(min)) {
            continue;
        }
        let middle = graph.add_vertex(graph.faces[face].at)?;
        for corner in corners {
            graph.find_or_add_edge(middle, corner)?;
        }
        split.push(face);
    }
    if site == SiteType::Cell {
        for face in split {
            graph.remove_face(face, false, work)?;
        }
        graph.make_faces(true, work)?;
    } else {
        graph.clear_faces();
    }
    reset_basis(&mut graph);
    Ok(graph)
}

/// `(complete ...)`: joins every pair of vertices, of each face or of the whole graph.
pub(super) fn complete(call: &Call, site: SiteType, work: Work) -> Result<Graph, Error> {
    let mut graph = source(call, site, work)?;
    if flag(call, "eachCell", false)? {
        for face in 0..graph.faces.len() {
            let corners = graph.faces[face].vertices.clone();
            for (n, &a) in corners.iter().enumerate() {
                work.charge(corners.len())?;
                for &b in &corners[n + 1..] {
                    graph.find_or_add_edge(a, b)?;
                }
            }
        }
    } else {
        graph.clear_faces();
        graph.edges.clear();
        graph.vertices.iter_mut().for_each(|v| v.edges.clear());
        for a in 0..graph.vertices.len() {
            work.charge(graph.vertices.len())?;
            for b in a + 1..graph.vertices.len() {
                graph.find_or_add_edge(a, b)?;
            }
        }
        graph.make_faces(true, work)?;
    }
    reset_basis(&mut graph);
    Ok(graph)
}

/// `(makeFaces ...)`.
pub(super) fn make_faces(call: &Call, site: SiteType, work: Work) -> Result<Graph, Error> {
    let mut graph = source(call, site, work)?;
    graph.make_faces(true, work)?;
    Ok(graph)
}

/// The pivots of the ends of an edge.
fn pivots(graph: &Graph, edge: usize) -> [Option<Pivot>; 2] {
    graph.edges[edge].ends.map(|end| graph.vertices[end].pivot)
}

/// `(splitCrossings ...)`: adds a vertex wherever edges cross or a vertex lies on an edge.
pub(super) fn split_crossings(call: &Call, site: SiteType, work: Work) -> Result<Graph, Error> {
    let mut graph = source(call, site, work)?;
    while split_one_crossing(&mut graph, work)? {}
    while split_one_touch(&mut graph, work)? {}
    graph.make_faces(true, work)?;
    reset_basis(&mut graph);
    Ok(graph)
}

fn split_one_crossing(graph: &mut Graph, work: Work) -> Result<bool, Error> {
    for a in 0..graph.edges.len() {
        work.charge(graph.edges.len())?;
        let [first, second] = pivots(graph, a);
        let mut pivot = second.or(first);
        let [a0, a1] = graph.edges[a].ends;
        for b in a + 1..graph.edges.len() {
            let [b0, b1] = graph.edges[b].ends;
            // Once set, a pivot carries over to the later edges.
            let [first, second] = pivots(graph, b);
            pivot = pivot.or(first).or(second);
            let at = |v: usize| graph.vertices[v].at;
            let Some(crossing) = crossing_point((at(a0), at(a1)), (at(b0), at(b1))) else {
                continue;
            };
            let middle = graph.add_vertex(crossing)?;
            graph.vertices[middle].pivot = pivot;
            graph.remove_edge(b, work)?;
            graph.remove_edge(a, work)?;
            for (from, to) in [(a0, middle), (middle, a1), (b0, middle), (middle, b1)] {
                graph.find_or_add_edge(from, to)?;
            }
            return Ok(true);
        }
    }
    Ok(false)
}

fn split_one_touch(graph: &mut Graph, work: Work) -> Result<bool, Error> {
    for a in 0..graph.edges.len() {
        work.charge(graph.vertices.len())?;
        let [first, second] = pivots(graph, a);
        let pivot = second.or(first);
        let [a0, a1] = graph.edges[a].ends;
        let mut split = false;
        for v in 0..graph.vertices.len() {
            if v == a0 || v == a1 {
                continue;
            }
            let at = |v: usize| graph.vertices[v].at;
            let (p, from, to): (Point, Point, Point) = (at(v), at(a0), at(a1));
            let touching = p.distance(from) >= TOLERANCE
                && p.distance(to) >= TOLERANCE
                && distance_to_segment(p, from, to) <= TOLERANCE;
            if !touching {
                continue;
            }
            if pivot.is_some() {
                graph.vertices[v].pivot = pivot;
            }
            // A second vertex on the same edge removes whatever now has its number.
            graph.remove_edge(a, work)?;
            graph.find_or_add_edge(a0, v)?;
            graph.find_or_add_edge(v, a1)?;
            split = true;
            if graph.edges.len() > crate::board::work::MAX_ELEMENTS {
                return Err(too_large("The board has too many edges"));
            }
        }
        if split {
            return Ok(true);
        }
    }
    Ok(false)
}

/// `(renumber ...)`.
pub(super) fn renumber(call: &Call, site: SiteType, work: Work) -> Result<Graph, Error> {
    let mut graph = source(call, site, work)?;
    if graph.is_empty() {
        return Ok(graph);
    }
    let asked: Vec<SiteType> = ["siteTypeA", "siteTypeB", "siteTypeC"]
        .into_iter()
        .filter_map(|name| word(call, name).and_then(SiteType::from_name))
        .collect();
    if asked.is_empty() {
        graph.reorder(work)?;
    } else {
        for kind in SiteType::ALL {
            if asked.contains(&kind) {
                graph.reorder_kind(kind, work)?;
            }
        }
    }
    Ok(graph)
}

/// Applies `change` to the vertices of a graph that has any.
fn moved(
    call: &Call,
    site: SiteType,
    work: Work,
    change: impl FnOnce(&mut Graph) -> Result<(), Error>,
) -> Result<Graph, Error> {
    let mut graph = source(call, site, work)?;
    if graph.is_empty() {
        call.constructor.parameters.iter().for_each(|parameter| call.pass_over(parameter.name));
    } else {
        work.charge(graph.size())?;
        change(&mut graph)?;
        graph.recentre();
    }
    Ok(graph)
}

pub(super) fn rotate(call: &Call, site: SiteType, work: Work) -> Result<Graph, Error> {
    moved(call, site, work, |graph| {
        let degrees = float(needed(call, "degreesFn")?, work)?;
        graph.rotate(f64::from(degrees));
        Ok(())
    })
}

pub(super) fn scale(call: &Call, site: SiteType, work: Work) -> Result<Graph, Error> {
    moved(call, site, work, |graph| {
        let value = |name: &str| given(call, name).map(|arg| float(arg, work)).transpose();
        let x = f64::from(float(needed(call, "scaleX")?, work)?);
        let y = value("scaleY")?.map_or(x, f64::from);
        let z = value("scaleZ")?.map_or(1.0, f64::from);
        graph.move_vertices(|p| Point::new(p.x * x, p.y * y, p.z * z));
        Ok(())
    })
}

pub(super) fn shift(call: &Call, site: SiteType, work: Work) -> Result<Graph, Error> {
    moved(call, site, work, |graph| {
        let value = |name: &str| given(call, name).map(|arg| float(arg, work)).transpose();
        let x = f64::from(float(needed(call, "dx")?, work)?);
        let y = f64::from(float(needed(call, "dy")?, work)?);
        let z = value("dz")?.map_or(0.0, f64::from);
        graph.move_vertices(|p| Point::new(p.x + x, p.y + y, p.z + z));
        Ok(())
    })
}

pub(super) fn skew(call: &Call, site: SiteType, work: Work) -> Result<Graph, Error> {
    moved(call, site, work, |graph| {
        graph.skew(f64::from(float(needed(call, "amount")?, work)?));
        Ok(())
    })
}
