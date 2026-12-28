//! Operators: graphs made from other graphs.

mod add;
mod cut;
mod join;
mod merge;
mod reshape;

use super::graph::{Graph, Style};
use super::kinds::{Basis, Shape};
use super::value::{needed, typed};
use super::work::{Work, unsupported};
use crate::error::Error;
use crate::language::{Arg, Call};
use crate::site::SiteType;

pub(crate) use cut::keep;
pub(crate) use join::union;

/// Builds `call` if it is an operator.
pub(crate) fn operate(call: &Call, site: SiteType, work: Work) -> Option<Result<Graph, Error>> {
    let name = call.class.name.strip_prefix("game.functions.graph.operators.")?;
    let run = match name {
        "Add" => add::add,
        "Union" => join::union_call,
        "Merge" => merge::merge,
        "Intersect" => join::intersect,
        "Remove" => cut::remove,
        "Clip" => cut::clip_call,
        "Keep" => cut::keep_call,
        "Hole" => cut::hole,
        "Trim" => cut::trim,
        "Dual" => reshape::dual,
        "Subdivide" => reshape::subdivide,
        "SplitCrossings" => reshape::split_crossings,
        "Complete" => reshape::complete,
        "MakeFaces" => reshape::make_faces,
        "Renumber" => reshape::renumber,
        "Rotate" => reshape::rotate,
        "Scale" => reshape::scale,
        "Shift" => reshape::shift,
        "Skew" => reshape::skew,
        _ => return Some(Err(unsupported(call.class.name))),
    };
    Some(run(call, site, work))
}

/// The graph described by one argument.
fn child(arg: &Arg, site: SiteType, work: Work) -> Result<Graph, Error> {
    Ok(crate::board::build::graph(arg, site, work.deeper()?)?.graph)
}

/// The graph named `graph`.
fn source(call: &Call, site: SiteType, work: Work) -> Result<Graph, Error> {
    let arg = match typed(call, "graph", "GraphFunction") {
        Some(arg) => arg,
        None => needed(call, "graphFn")?,
    };
    child(arg, site, work)
}

/// Marks the whole graph, though not its elements, as having no tiling.
fn reset_basis(graph: &mut Graph) {
    graph.style = Style { basis: Some(Basis::NoBasis), ..graph.style };
}

/// Marks the whole graph, though not its elements, as having no outline.
fn reset_shape(graph: &mut Graph) {
    graph.style = Style { shape: Some(Shape::NoShape), ..graph.style };
}
