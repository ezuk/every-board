//! From a board construct to its graph.

use super::generate::{self, Generated};
use super::graph::Graph;
use super::operate::operate;
use super::value::{given, int, list, needed, points};
use super::work::{Work, invalid, unsupported};
use crate::error::Error;
use crate::language::{Arg, Call};
use crate::site::SiteType;

/// The graph that `arg` describes, for a board that plays on `site`.
pub(crate) fn graph(arg: &Arg, site: SiteType, work: Work) -> Result<Generated, Error> {
    work.charge(1)?;
    let Arg::Call(call) = arg else { return Err(invalid("Expected a graph")) };
    described(call, site, work).map_err(|error| error.within(call.span))
}

fn described(call: &Call, site: SiteType, work: Work) -> Result<Generated, Error> {
    if let Some(generated) = generate::generate(call, site, work) {
        return generated;
    }
    if let Some(graph) = operate(call, site, work) {
        return Ok(Generated::new(graph?, []));
    }
    if call.class.name == "game.util.graph.Graph" {
        return Ok(Generated::new(literal(call, work)?, []));
    }
    Err(unsupported(call.class.name))
}

/// `(graph vertices:{...} edges:{...})`.
fn literal(call: &Call, work: Work) -> Result<Graph, Error> {
    let vertices = points(needed(call, "vertices")?, work)?;
    let mut edges = vec![];
    if let Some(arg) = given(call, "edges") {
        for edge in list(arg)? {
            let [a, b, ..] = list(edge)? else {
                return Err(invalid("An edge needs two vertex numbers"));
            };
            edges.push((int(a, work)?, int(b, work)?));
        }
    }
    from_lists(&vertices, &edges, work)
}

/// A graph with the given vertices, joined by number. Numbers past the end are ignored.
pub(crate) fn from_lists(
    vertices: &[super::geometry::Point],
    edges: &[(i32, i32)],
    work: Work,
) -> Result<Graph, Error> {
    let mut graph = Graph::default();
    for &at in vertices {
        work.charge(1)?;
        graph.add_vertex(at)?;
    }
    for &(a, b) in edges {
        work.charge(1)?;
        let (Ok(a), Ok(b)) = (usize::try_from(a), usize::try_from(b)) else {
            return Err(invalid("A vertex number cannot be negative"));
        };
        graph.find_or_add_edge(a, b)?;
    }
    graph.assemble(work)?;
    Ok(graph)
}
