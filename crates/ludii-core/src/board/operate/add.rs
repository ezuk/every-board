//! `(add ...)`: a graph with more vertices, edges and faces, written as positions or as numbers.

use super::join::connect;
use super::{child, reset_basis, reset_shape};
use crate::board::geometry::{Point, Vector};
use crate::board::graph::Graph;
use crate::board::value::{flag, given, int, list, point, points, typed};
use crate::board::work::{Work, invalid};
use crate::error::Error;
use crate::language::{Arg, Call};
use crate::site::SiteType;

/// The type of the parameters that take positions, and of those that take the numbers of vertices.
const POSITIONS: &str = "FloatFunction";
const NUMBERS: &str = "DimFunction";

/// `(add ...)`.
pub(super) fn add(call: &Call, site: SiteType, work: Work) -> Result<Graph, Error> {
    let mut graph = match given(call, "graph") {
        Some(arg) => child(arg, site, work)?,
        None => Graph::default(),
    };
    add_curves(&mut graph, call, work)?;
    let added = add_vertices(&mut graph, call, work)?;
    add_edges(&mut graph, call, work)?;
    add_faces(&mut graph, call, work)?;
    add_edges_by_number(&mut graph, call, work)?;
    add_faces_by_number(&mut graph, call, work)?;
    if flag(call, "connect", false)? {
        connect(&mut graph, &added, work)?;
    }
    reset_basis(&mut graph);
    reset_shape(&mut graph);
    Ok(graph)
}

/// The items of an optional list argument of one parameter type.
fn items<'a>(call: &'a Call, name: &str, class: &str) -> Result<&'a [Arg], Error> {
    typed(call, name, class).map_or(Ok(&[]), list)
}

/// Whether this is a position. Java only warns about shorter lists, so they are skipped.
fn is_position(arg: &Arg) -> bool {
    matches!(arg, Arg::List(values) if values.len() >= 2)
}

fn add_curves(graph: &mut Graph, call: &Call, work: Work) -> Result<(), Error> {
    let is_pair = |arg: &Arg| matches!(arg, Arg::List(values) if values.len() == 2);
    for item in items(call, "edgesCurved", POSITIONS)? {
        let [a, b, from_a, from_b] = list(item)? else { continue };
        if !(is_position(a) && is_position(b) && is_pair(from_a) && is_pair(from_b)) {
            continue;
        }
        let a = graph.find_or_add_vertex(point(a, work)?, work)?;
        let b = graph.find_or_add_vertex(point(b, work)?, work)?;
        let (from_a, from_b) = (point(from_a, work)?, point(from_b, work)?);
        graph.add_curve(a, b, Vector::new(from_a.x, from_a.y), Vector::new(from_b.x, from_b.y))?;
    }
    Ok(())
}

/// Adds the vertices that are not there yet, and returns their numbers.
fn add_vertices(graph: &mut Graph, call: &Call, work: Work) -> Result<Vec<usize>, Error> {
    let mut added = vec![];
    for item in items(call, "vertices", POSITIONS)?.iter().filter(|item| is_position(item)) {
        let at = point(item, work)?;
        work.charge(graph.vertices.len())?;
        if graph.find_vertex(at).is_none() {
            added.push(graph.add_vertex(at)?);
        }
    }
    Ok(added)
}

fn add_edges(graph: &mut Graph, call: &Call, work: Work) -> Result<(), Error> {
    for item in items(call, "edges", POSITIONS)? {
        if let [a, b] = list(item)?
            && is_position(a)
            && is_position(b)
        {
            let a = graph.find_or_add_vertex(point(a, work)?, work)?;
            let b = graph.find_or_add_vertex(point(b, work)?, work)?;
            graph.find_or_add_edge(a, b)?;
        }
    }
    Ok(())
}

fn add_faces(graph: &mut Graph, call: &Call, work: Work) -> Result<(), Error> {
    for item in items(call, "cells", POSITIONS)? {
        let corners: Vec<Point> = points(item, work)?;
        work.charge(corners.len())?;
        let ids = corners.into_iter().map(|at| graph.find_or_add_vertex(at, work));
        let ids = ids.collect::<Result<Vec<_>, _>>()?;
        for (n, &a) in ids.iter().enumerate() {
            graph.find_or_add_edge(a, ids[(n + 1) % ids.len()])?;
        }
        graph.find_or_add_face(&ids)?;
    }
    Ok(())
}

fn add_edges_by_number(graph: &mut Graph, call: &Call, work: Work) -> Result<(), Error> {
    for item in items(call, "edges", NUMBERS)? {
        if let [a, b, ..] = list(item)? {
            let (a, b) = (int(a, work)?, int(b, work)?);
            if let (Ok(a), Ok(b)) = (usize::try_from(a), usize::try_from(b)) {
                graph.find_or_add_edge(a, b)?;
            }
        }
    }
    Ok(())
}

fn add_faces_by_number(graph: &mut Graph, call: &Call, work: Work) -> Result<(), Error> {
    for item in items(call, "cells", NUMBERS)? {
        let corners = list(item)?;
        if corners.len() < 3 {
            continue;
        }
        let vertex = |corner: &Arg| {
            usize::try_from(int(corner, work)?)
                .map_err(|_| invalid("A vertex number cannot be negative"))
        };
        let ids = corners.iter().map(vertex).collect::<Result<Vec<_>, _>>()?;
        if ids.iter().all(|&id| id < graph.vertices.len()) {
            work.charge(graph.size())?;
            graph.find_or_add_face(&ids)?;
        }
    }
    Ok(())
}
