//! `(merge ...)`: graphs laid over each other, with the vertices that meet made one.

use super::join::{NEAR, connect_all, operands};
use super::{reset_basis, reset_shape};
use crate::board::geometry::{Point, Vector};
use crate::board::graph::{Graph, Pivot};
use crate::board::value::flag;
use crate::board::work::{MAX_ELEMENTS, Work, too_large};
use crate::error::Error;
use crate::language::Call;
use crate::site::SiteType;

/// A pivot while graphs are being merged.
///
/// It keeps its number from its own graph until the vertex it names is merged away.
#[derive(Clone, Copy)]
struct Merging {
    id: usize,
    at: Point,
    redirected: bool,
}

struct Corner {
    at: Point,
    pivot: Option<Merging>,
}

struct Side {
    ends: [usize; 2],
    tangents: [Option<Vector>; 2],
}

/// All the vertices and edges of some graphs, which are made fewer step by step.
#[derive(Default)]
struct Pile {
    corners: Vec<Corner>,
    sides: Vec<Side>,
}

/// `(merge ...)`.
pub(super) fn merge(call: &Call, site: SiteType, work: Work) -> Result<Graph, Error> {
    let mut pile = Pile::default();
    for graph in operands(call, site, work)? {
        pile.add(&graph, work)?;
    }
    pile.join_corners(work)?;
    pile.drop_double_sides(work)?;
    let mut merged = pile.into_graph(work)?;
    if flag(call, "connect", false)? {
        connect_all(&mut merged, work)?;
    }
    reset_basis(&mut merged);
    reset_shape(&mut merged);
    Ok(merged)
}

impl Pile {
    fn add(&mut self, graph: &Graph, work: Work) -> Result<(), Error> {
        work.charge(graph.size())?;
        let offset = self.corners.len();
        self.corners.extend(graph.vertices.iter().map(|vertex| Corner {
            at: vertex.at,
            pivot: vertex.pivot.map(|pivot| Merging {
                id: pivot.id(),
                at: graph.place(pivot),
                redirected: false,
            }),
        }));
        self.sides.extend(
            graph
                .edges
                .iter()
                .map(|edge| Side { ends: edge.ends.map(|v| v + offset), tangents: edge.tangents }),
        );
        if self.corners.len() > MAX_ELEMENTS {
            return Err(too_large("The combined board is too large"));
        }
        Ok(())
    }

    /// Makes one of any vertices in the same place, the last ones first as Java does.
    fn join_corners(&mut self, work: Work) -> Result<(), Error> {
        let mut kept = 0;
        while kept < self.corners.len() {
            for other in (kept + 1..self.corners.len()).rev() {
                work.charge(1)?;
                if self.corners[kept].at.coincides(self.corners[other].at, NEAR) {
                    self.replace(other, kept, work)?;
                }
            }
            kept += 1;
        }
        Ok(())
    }

    /// Replaces vertex `gone` with vertex `kept`, which comes before it.
    fn replace(&mut self, gone: usize, kept: usize, work: Work) -> Result<(), Error> {
        work.charge(self.corners.len() + self.sides.len())?;
        let survivor = Merging { id: kept, at: self.corners[kept].at, redirected: true };
        for corner in &mut self.corners {
            match &mut corner.pivot {
                Some(p) if p.id == gone => *p = survivor,
                Some(p) if p.redirected && p.id > gone => p.id -= 1,
                _ => {}
            }
        }
        for end in self.sides.iter_mut().flat_map(|side| &mut side.ends) {
            if *end == gone {
                *end = kept;
            } else if *end > gone {
                *end -= 1;
            }
        }
        self.corners.remove(gone);
        Ok(())
    }

    /// Keeps the first of any edges that join the same two vertices.
    fn drop_double_sides(&mut self, work: Work) -> Result<(), Error> {
        let mut kept = 0;
        while kept < self.sides.len() {
            work.charge(self.sides.len())?;
            let [from, to] = self.sides[kept].ends;
            for other in (kept + 1..self.sides.len()).rev() {
                if [[from, to], [to, from]].contains(&self.sides[other].ends) {
                    self.sides.remove(other);
                }
            }
            kept += 1;
        }
        Ok(())
    }

    /// The graph of what is left, with the faces that its edges enclose.
    fn into_graph(self, work: Work) -> Result<Graph, Error> {
        let mut graph = Graph::default();
        for corner in &self.corners {
            graph.add_vertex(corner.at)?;
        }
        for (id, corner) in self.corners.iter().enumerate() {
            if let Some(pivot) = corner.pivot {
                work.charge(self.corners.len())?;
                let pivot = graph.find_vertex(Point::flat(pivot.at.x, pivot.at.y));
                graph.vertices[id].pivot = pivot.map(Pivot::Vertex);
            }
        }
        for Side { ends: [from, to], tangents } in self.sides {
            work.charge(1)?;
            if let Some(id) = graph.find_or_add_edge(from, to)? {
                for (kept, new) in graph.edges[id].tangents.iter_mut().zip(tangents) {
                    *kept = new.or(*kept);
                }
            }
        }
        graph.assemble(work)?;
        Ok(graph)
    }
}
