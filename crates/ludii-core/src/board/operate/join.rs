//! Putting graphs side by side, and what several graphs share.

use super::{child, reset_basis, reset_shape};
use crate::board::geometry::Point;
use crate::board::graph::{Graph, Pivot};
use crate::board::value::{flag, given, list, needed};
use crate::board::work::{Work, invalid, too_large};
use crate::error::Error;
use crate::language::{Arg, Call};
use crate::site::SiteType;

/// How close vertices must be for `merge` and `intersect` to treat them as one.
pub(super) const NEAR: f64 = 0.01;

/// Most graphs that one operator may combine.
const MAX_GRAPHS: usize = 1000;

/// The graphs given as `graphs:{...}` or `graphA` and `graphB`.
pub(super) fn operands(call: &Call, site: SiteType, work: Work) -> Result<Vec<Graph>, Error> {
    let args: Vec<&Arg> = match given(call, "graphs") {
        Some(arg) => list(arg)?.iter().collect(),
        None => vec![needed(call, "graphA")?, needed(call, "graphB")?],
    };
    if args.len() > MAX_GRAPHS {
        return Err(too_large("Too many graphs to combine"));
    }
    args.into_iter().map(|arg| child(arg, site, work)).collect()
}

/// Joins every pair of `from` and any vertex closer than a little over the average edge.
pub(super) fn connect(graph: &mut Graph, from: &[usize], work: Work) -> Result<(), Error> {
    let total: f64 = graph
        .edges
        .iter()
        .map(|e| graph.vertices[e.ends[0]].at.distance(graph.vertices[e.ends[1]].at))
        .sum();
    let average = if graph.edges.is_empty() { 0.0 } else { total / graph.edges.len() as f64 };
    let threshold = 1.1 * average;
    for &a in from {
        work.charge(graph.vertices.len())?;
        for b in 0..graph.vertices.len() {
            if a != b && graph.vertices[a].at.distance_flat(graph.vertices[b].at) < threshold {
                graph.find_or_add_edge(a, b)?;
            }
        }
    }
    Ok(())
}

/// Joins every vertex to those near it, and finds the faces anew.
pub(super) fn connect_all(graph: &mut Graph, work: Work) -> Result<(), Error> {
    let all: Vec<usize> = (0..graph.vertices.len()).collect();
    connect(graph, &all, work)?;
    graph.make_faces(true, work)
}

/// `(union ...)`.
pub(super) fn union_call(call: &Call, site: SiteType, work: Work) -> Result<Graph, Error> {
    union(operands(call, site, work)?, flag(call, "connect", false)?, work)
}

/// All the elements of some graphs side by side, keeping each graph's numbering.
pub(crate) fn union(graphs: Vec<Graph>, join: bool, work: Work) -> Result<Graph, Error> {
    let mut graphs = graphs.into_iter();
    let mut all = graphs.next().unwrap_or_default();
    for graph in graphs {
        work.charge(graph.size())?;
        let (v, e, f) = (all.vertices.len(), all.edges.len(), all.faces.len());
        for mut vertex in graph.vertices {
            vertex.edges.iter_mut().for_each(|id| *id += e);
            vertex.faces.iter_mut().for_each(|id| *id += f);
            if let Some(Pivot::Vertex(id)) = &mut vertex.pivot {
                *id += v;
            }
            all.vertices.push(vertex);
        }
        for mut edge in graph.edges {
            edge.ends.iter_mut().for_each(|id| *id += v);
            edge.left = edge.left.map(|id| id + f);
            edge.right = edge.right.map(|id| id + f);
            all.edges.push(edge);
        }
        for mut face in graph.faces {
            face.vertices.iter_mut().for_each(|id| *id += v);
            face.edges.iter_mut().for_each(|id| *id += e);
            all.faces.push(face);
        }
        if all.size() > 3 * crate::board::work::MAX_ELEMENTS {
            return Err(too_large("The combined board is too large"));
        }
    }
    if join {
        connect_all(&mut all, work)?;
    }
    reset_basis(&mut all);
    reset_shape(&mut all);
    Ok(all)
}

/// `(intersect ...)`: what the first graph shares with all the others.
pub(super) fn intersect(call: &Call, site: SiteType, work: Work) -> Result<Graph, Error> {
    let mut graphs = operands(call, site, work)?.into_iter();
    let first = graphs.next().ok_or_else(|| invalid("intersect needs a graph"))?;
    let others: Vec<Graph> = graphs.collect();
    if others.is_empty() {
        return Ok(first);
    }
    let same = |a: Point, b: Point| a.coincides(b, NEAR);
    let at = |graph: &Graph, id: usize| graph.vertices[id].at;
    let mut shared = Graph::default();
    let mut new_id = vec![None; first.vertices.len()];
    for (id, vertex) in first.vertices.iter().enumerate() {
        let mut everywhere = true;
        for other in &others {
            work.charge(other.vertices.len())?;
            everywhere &= other.vertices.iter().any(|v| same(vertex.at, v.at));
        }
        if everywhere {
            new_id[id] = Some(shared.add_vertex(vertex.at)?);
        }
    }
    for edge in &first.edges {
        let (a, b) = (at(&first, edge.ends[0]), at(&first, edge.ends[1]));
        let mut everywhere = true;
        for other in &others {
            work.charge(other.edges.len())?;
            everywhere &= other.edges.iter().any(|o| {
                let (c, d) = (at(other, o.ends[0]), at(other, o.ends[1]));
                same(a, c) && same(b, d) || same(a, d) && same(b, c)
            });
        }
        if let [Some(a), Some(b)] = edge.ends.map(|v| new_id[v])
            && everywhere
        {
            shared.find_or_add_edge(a, b)?;
        }
    }
    shared.assemble(work)?;
    reset_basis(&mut shared);
    reset_shape(&mut shared);
    Ok(shared)
}
