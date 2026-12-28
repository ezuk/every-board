//! Taking parts of a graph away.

use super::{reset_shape, source};
use crate::board::geometry::Point;
use crate::board::graph::{Graph, Style};
use crate::board::kinds::Shape;
use crate::board::polygon::Polygon;
use crate::board::value::{flag, given, int, list, needed, points, polygon, typed};
use crate::board::work::{Work, invalid};
use crate::error::Error;
use crate::language::{Arg, Call};
use crate::site::SiteType;

/// Whole numbers sorted from high to low, so that removing in order keeps the rest in place.
fn descending(arg: &Arg, work: Work) -> Result<Vec<i32>, Error> {
    let mut ids = list(arg)?.iter().map(|item| int(item, work)).collect::<Result<Vec<_>, _>>()?;
    ids.sort_unstable_by(|a, b| b.cmp(a));
    Ok(ids)
}

/// An element number, or an error: Java fails on a negative one.
fn id(value: i32) -> Result<usize, Error> {
    usize::try_from(value).map_err(|_| invalid("An element number cannot be negative"))
}

/// `(remove ...)`.
pub(super) fn remove(call: &Call, site: SiteType, work: Work) -> Result<Graph, Error> {
    let mut graph = source(call, site, work)?;
    if let Some(arg) = given(call, "poly") {
        let outline = polygon(arg, work)?;
        for vertex in (0..graph.vertices.len()).rev() {
            work.charge(outline.len())?;
            if graph.vertices.get(vertex).is_some_and(|v| outline.contains(v.at)) {
                graph.remove_vertex(vertex, work)?;
            }
        }
    }
    let trim = flag(call, "trimEdges", true)?;
    remove_faces(&mut graph, call, trim, work)?;
    remove_edges(&mut graph, call, work)?;
    remove_vertices(&mut graph, call, work)?;
    reset_shape(&mut graph);
    Ok(graph)
}

fn remove_faces(graph: &mut Graph, call: &Call, trim: bool, work: Work) -> Result<(), Error> {
    if let Some(faces) = typed(call, "cells", "java.lang.Float") {
        for face in list(faces)? {
            let mut ids = vec![];
            for at in points(face, work)? {
                work.charge(graph.vertices.len())?;
                ids.push(graph.find_vertex(at).unwrap_or(usize::MAX));
            }
            work.charge(graph.faces.len())?;
            if let Some(found) = graph.find_face(&ids) {
                graph.remove_face(found, trim, work)?;
            }
        }
    } else if let Some(faces) = typed(call, "cells", "DimFunction") {
        for face in descending(faces, work)? {
            work.charge(1)?;
            graph.remove_face(id(face)?, trim, work)?;
        }
    }
    Ok(())
}

fn remove_edges(graph: &mut Graph, call: &Call, work: Work) -> Result<(), Error> {
    let remove = |graph: &mut Graph, a: Option<usize>, b: Option<usize>| {
        work.charge(1)?;
        match a.zip(b).and_then(|(a, b)| graph.find_edge(a, b)) {
            Some(edge) => graph.remove_edge(edge, work),
            None => Ok(()),
        }
    };
    if let Some(edges) = typed(call, "edges", "java.lang.Float") {
        for edge in list(edges)? {
            let [a, b, ..] = points(edge, work)?[..] else {
                return Err(invalid("An edge needs two points"));
            };
            work.charge(graph.vertices.len())?;
            let (a, b) = (graph.find_vertex(a), graph.find_vertex(b));
            remove(graph, a, b)?;
        }
    } else if let Some(edges) = typed(call, "edges", "DimFunction") {
        for edge in list(edges)? {
            if let [a, b] = list(edge)? {
                let (a, b) = (int(a, work)?, int(b, work)?);
                remove(graph, usize::try_from(a).ok(), usize::try_from(b).ok())?;
            }
        }
    }
    Ok(())
}

fn remove_vertices(graph: &mut Graph, call: &Call, work: Work) -> Result<(), Error> {
    if let Some(vertices) = typed(call, "vertices", "java.lang.Float") {
        for at in points(vertices, work)? {
            work.charge(graph.vertices.len())?;
            if let Some(vertex) = graph.find_vertex(at) {
                graph.remove_vertex(vertex, work)?;
            }
        }
    } else if let Some(vertices) = typed(call, "vertices", "DimFunction") {
        for vertex in descending(vertices, work)? {
            work.charge(1)?;
            graph.remove_vertex(id(vertex)?, work)?;
        }
    }
    Ok(())
}

/// The vertices for which `stays` holds and the edges between them.
fn filtered(source: &Graph, stays: impl Fn(Point) -> bool, work: Work) -> Result<Graph, Error> {
    let mut graph = Graph::default();
    let mut new_id = vec![None; source.vertices.len()];
    for (id, vertex) in source.vertices.iter().enumerate() {
        work.charge(1)?;
        if stays(vertex.at) {
            new_id[id] = Some(graph.add_vertex(vertex.at)?);
        }
    }
    for edge in &source.edges {
        work.charge(1)?;
        if let [Some(a), Some(b)] = edge.ends.map(|v| new_id[v]) {
            graph.find_or_add_edge(a, b)?;
        }
    }
    graph.assemble(work)?;
    Ok(graph)
}

/// `(keep ...)` of an outline that has already been read.
pub(crate) fn keep(source: Graph, outline: &Polygon, work: Work) -> Result<Graph, Error> {
    if outline.len() < 3 {
        return Ok(source);
    }
    let outline = outline.inflated();
    work.charge(source.vertices.len().saturating_mul(outline.len()))?;
    let mut graph = filtered(&source, |at| outline.contains(at), work)?;
    graph.style = Style { basis: source.style.basis, shape: Some(Shape::NoShape) };
    Ok(graph)
}

pub(super) fn keep_call(call: &Call, site: SiteType, work: Work) -> Result<Graph, Error> {
    let graph = source(call, site, work)?;
    keep(graph, &polygon(needed(call, "poly")?, work)?, work)
}

/// `(clip ...)`: removes what lies inside the outline.
pub(super) fn clip_call(call: &Call, site: SiteType, work: Work) -> Result<Graph, Error> {
    let source = source(call, site, work)?;
    let outline = polygon(needed(call, "poly")?, work)?;
    if outline.len() < 3 {
        return Ok(source);
    }
    let outline = outline.inflated();
    work.charge(source.vertices.len().saturating_mul(outline.len()))?;
    let mut graph = filtered(&source, |at| !outline.contains(at), work)?;
    reset_shape(&mut graph);
    Ok(graph)
}

/// `(hole ...)`: removes the faces whose centres lie inside the outline.
pub(super) fn hole(call: &Call, site: SiteType, work: Work) -> Result<Graph, Error> {
    let mut graph = source(call, site, work)?;
    let outline = polygon(needed(call, "poly")?, work)?;
    if outline.len() < 3 {
        return Ok(graph);
    }
    let outline = outline.inflated();
    for face in (0..graph.faces.len()).rev() {
        work.charge(outline.len())?;
        // A face that goes can take others along that share an edge with it. Java fails here too.
        let Some(found) = graph.faces.get(face) else {
            return Err(invalid("The hole removes more cells than it covers"));
        };
        if outline.contains(found.at) {
            graph.remove_face(face, true, work)?;
        }
    }
    Ok(graph)
}

/// `(trim ...)`.
pub(super) fn trim(call: &Call, site: SiteType, work: Work) -> Result<Graph, Error> {
    let mut graph = source(call, site, work)?;
    graph.trim(work)?;
    Ok(graph)
}
