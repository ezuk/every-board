//! Connections, loops and patterns of pieces.

mod connect;
mod graph;
mod loops;
mod path;
mod pyramid;

use connect::{Blocked, Connected};
use graph::Graph;
use loops::Loop;
use path::Path;
use pyramid::{Corners, Freedom};

use crate::language::Call;
use crate::rules::{Builder, Context, Result};

/// Whether pieces form a certain shape.
#[derive(Clone, Debug)]
pub enum Shape {
    /// Whether a group touches enough regions.
    Connected(Box<Connected>),
    /// Whether a player can no longer connect some regions.
    Blocked(Box<Blocked>),
    /// Whether pieces close a ring.
    Loop(Box<Loop>),
    /// Whether edge pieces form a path or a cycle of some length.
    Path(Box<Path>),
    /// Something about the graph that the edge pieces form.
    Graph(Box<Graph>),
    /// Whether some site has a free neighbour on the ground.
    Freedom(Box<Freedom>),
    /// Whether four like pieces mark the corners of a pyramid with a like one at its tip.
    PyramidCorners(Box<Corners>),
}

impl Shape {
    pub(super) fn eval(&self, ctx: &mut Context<'_>) -> bool {
        match self {
            Self::Connected(connected) => connected.eval(ctx),
            Self::Blocked(blocked) => blocked.eval(ctx),
            Self::Loop(ring) => ring.eval(ctx),
            Self::Path(path) => path.eval(ctx),
            Self::Graph(graph) => graph.eval(ctx),
            Self::Freedom(freedom) => freedom.eval(ctx),
            Self::PyramidCorners(corners) => corners.eval(ctx),
        }
    }
}

pub(super) fn build(call: &Call, b: &Builder<'_>) -> Result<Option<Shape>> {
    if call.path() != "functions.booleans.is.Is" {
        return Ok(None);
    }
    Ok(Some(match call.word() {
        "Connected" => Shape::Connected(connect::connected(call, b)?.into()),
        "Blocked" => Shape::Blocked(connect::blocked(call, b)?.into()),
        "Loop" => Shape::Loop(loops::build(call, b)?.into()),
        "Path" => Shape::Path(path::build(call, b)?.into()),
        "Tree" | "SpanningTree" | "CaterpillarTree" | "TreeCentre" | "RegularGraph" => {
            Shape::Graph(graph::build(call, b)?.into())
        }
        "Freedom" => Shape::Freedom(pyramid::freedom(call, b)?.into()),
        "PyramidCorners" => Shape::PyramidCorners(pyramid::corners(call, b)?.into()),
        _ => return Ok(None),
    }))
}
