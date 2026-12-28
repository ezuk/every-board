//! Taking elements out of a graph, renumbering it and moving it about.

use super::{Edge, Graph, Pivot};
use crate::board::geometry::{Point, Vector, ascending};
use crate::board::work::Work;
use crate::error::Error;
use crate::maths;
use crate::site::SiteType;

impl Graph {
    /// Takes out a face. With `orphans`, edges that are left with no face go too.
    pub(crate) fn remove_face(
        &mut self,
        face: usize,
        orphans: bool,
        work: Work,
    ) -> Result<(), Error> {
        if face >= self.faces.len() {
            return Ok(());
        }
        work.charge(self.size())?;
        let mut doomed = vec![];
        for &e in &self.faces[face].edges {
            let edge = &mut self.edges[e];
            if edge.left == Some(face) {
                edge.left = None;
                if orphans && edge.right.is_none() {
                    doomed.push(e);
                }
            }
            if edge.right == Some(face) {
                edge.right = None;
                if orphans && edge.left.is_none() {
                    doomed.push(e);
                }
            }
        }
        for &v in &self.faces[face].vertices {
            self.vertices[v].faces.retain(|&f| f != face);
        }
        self.faces.remove(face);
        let lower = |f: &mut usize| *f -= usize::from(*f > face);
        self.vertices.iter_mut().flat_map(|v| &mut v.faces).for_each(lower);
        self.edges.iter_mut().flat_map(|e| [&mut e.left, &mut e.right]).flatten().for_each(lower);
        doomed.sort_unstable();
        doomed.dedup();
        for &e in doomed.iter().rev() {
            self.remove_edge(e, work)?;
        }
        Ok(())
    }

    /// Takes out an edge and the faces that use it.
    pub(crate) fn remove_edge(&mut self, edge: usize, work: Work) -> Result<(), Error> {
        if edge >= self.edges.len() {
            return Ok(());
        }
        work.charge(self.size())?;
        for face in (0..self.faces.len()).rev() {
            if self.faces.get(face).is_some_and(|f| f.edges.contains(&edge)) {
                self.remove_face(face, false, work)?;
            }
        }
        for end in self.edges[edge].ends {
            self.vertices[end].edges.retain(|&e| e != edge);
        }
        self.edges.remove(edge);
        let lower = |e: &mut usize| *e -= usize::from(*e > edge);
        self.vertices.iter_mut().flat_map(|v| &mut v.edges).for_each(lower);
        self.faces.iter_mut().flat_map(|f| &mut f.edges).for_each(lower);
        Ok(())
    }

    /// Takes out a vertex with its edges and faces.
    pub(crate) fn remove_vertex(&mut self, vertex: usize, work: Work) -> Result<(), Error> {
        if vertex >= self.vertices.len() {
            return Ok(());
        }
        work.charge(self.size())?;
        let doomed_face: Vec<bool> =
            self.faces.iter().map(|f| f.vertices.contains(&vertex)).collect();
        let doomed_edge: Vec<bool> = self.edges.iter().map(|e| e.has(vertex)).collect();
        let face_ids = renumbering(&doomed_face);
        let edge_ids = renumbering(&doomed_edge);
        for edge in &mut self.edges {
            edge.left = edge.left.and_then(|f| face_ids[f]);
            edge.right = edge.right.and_then(|f| face_ids[f]);
        }
        let at = self.vertices[vertex].at;
        for v in &mut self.vertices {
            v.faces = v.faces.iter().filter_map(|&f| face_ids[f]).collect();
            v.edges = v.edges.iter().filter_map(|&e| edge_ids[e]).collect();
            v.pivot = v.pivot.map(|pivot| match pivot {
                Pivot::Vertex(id) if id == vertex => Pivot::Gone(id, at),
                Pivot::Vertex(id) => Pivot::Vertex(id - usize::from(id > vertex)),
                gone => gone,
            });
        }
        keep_unmarked(&mut self.faces, &doomed_face);
        keep_unmarked(&mut self.edges, &doomed_edge);
        self.vertices.remove(vertex);
        let lower = |v: &mut usize| *v -= usize::from(*v > vertex);
        for face in &mut self.faces {
            face.vertices.iter_mut().for_each(lower);
            face.edges.iter_mut().for_each(|e| *e = edge_ids[*e].unwrap_or(*e));
        }
        self.edges.iter_mut().flat_map(|e| &mut e.ends).for_each(lower);
        Ok(())
    }

    /// Drops edges with a loose end, then vertices with no edges unless they are pivots.
    pub(crate) fn trim(&mut self, work: Work) -> Result<(), Error> {
        for edge in (0..self.edges.len()).rev() {
            let loose = |e: &Edge| e.ends.iter().any(|&v| self.vertices[v].edges.len() == 1);
            if self.edges.get(edge).is_some_and(loose) {
                self.remove_edge(edge, work)?;
            }
        }
        let pivots = self.vertices.iter().filter_map(|v| v.pivot);
        let pivots: Vec<usize> = pivots.map(Pivot::id).collect();
        for vertex in (0..self.vertices.len()).rev() {
            if self.vertices[vertex].edges.is_empty() && !pivots.contains(&vertex) {
                self.remove_vertex(vertex, work)?;
            }
        }
        Ok(())
    }

    /// Renumbers every kind of element from the bottom left.
    pub(crate) fn reorder(&mut self, work: Work) -> Result<(), Error> {
        for kind in SiteType::ALL {
            self.reorder_kind(kind, work)?;
        }
        Ok(())
    }

    /// Renumbers one kind of element by `y * 100 + x`, keeping the order of equals.
    pub(crate) fn reorder_kind(&mut self, kind: SiteType, work: Work) -> Result<(), Error> {
        work.charge(self.size())?;
        let mut order: Vec<(f64, usize)> = (0..self.count(kind))
            .map(|id| {
                let at = self.position(kind, id);
                (at.y * 100.0 + at.x, id)
            })
            .collect();
        order.sort_by(|a, b| ascending(a.0, b.0));
        let order: Vec<usize> = order.into_iter().map(|(_, id)| id).collect();
        let mut new = vec![0; order.len()];
        for (to, &from) in order.iter().enumerate() {
            new[from] = to;
        }
        let renumber = |id: &mut usize| *id = new[*id];
        match kind {
            SiteType::Vertex => {
                permute(&mut self.vertices, &order);
                for vertex in &mut self.vertices {
                    if let Some(Pivot::Vertex(id)) = &mut vertex.pivot {
                        renumber(id);
                    }
                }
                self.edges.iter_mut().flat_map(|e| &mut e.ends).for_each(renumber);
                self.faces.iter_mut().flat_map(|f| &mut f.vertices).for_each(renumber);
            }
            SiteType::Edge => {
                permute(&mut self.edges, &order);
                self.vertices.iter_mut().flat_map(|v| &mut v.edges).for_each(renumber);
                self.faces.iter_mut().flat_map(|f| &mut f.edges).for_each(renumber);
            }
            SiteType::Cell => {
                permute(&mut self.faces, &order);
                self.vertices.iter_mut().flat_map(|v| &mut v.faces).for_each(renumber);
                let sides = self.edges.iter_mut().flat_map(|e| [&mut e.left, &mut e.right]);
                sides.flatten().for_each(renumber);
            }
        }
        Ok(())
    }

    /// Moves every vertex with `to`, then recomputes the centres.
    pub(crate) fn move_vertices(&mut self, to: impl Fn(Point) -> Point) {
        self.vertices.iter_mut().for_each(|v| v.at = to(v.at));
        self.recentre();
    }

    pub(crate) fn rotate(&mut self, degrees: f64) {
        let turn = maths::to_radians(degrees);
        let (sin, cos) = (maths::sin(turn), maths::cos(turn));
        let bounds = self.bounds();
        let px = bounds.min_x + bounds.width() / 2.0;
        let py = bounds.min_y + bounds.height() / 2.0;
        // Curves turn about the origin, not the middle of the board.
        for tangent in self.edges.iter_mut().flat_map(|e| &mut e.tangents).flatten() {
            let Vector { x, y } = *tangent;
            *tangent = Vector::new(x * cos - y * sin, y * cos + x * sin);
        }
        self.move_vertices(|p| {
            let (dx, dy) = (p.x - px, p.y - py);
            Point::new(px + dx * cos - dy * sin, py + dy * cos + dx * sin, p.z)
        });
    }

    pub(crate) fn skew(&mut self, amount: f64) {
        let low = self.bounds().min_y;
        // Java shifts a curve's direction as though it were a position.
        for tangent in self.edges.iter_mut().flat_map(|e| &mut e.tangents).flatten() {
            tangent.x += (tangent.y - low) * amount;
        }
        self.move_vertices(|p| Point::new(p.x + (p.y - low) * amount, p.y, p.z));
    }
}

/// The new number of each element once the marked ones are gone.
fn renumbering(doomed: &[bool]) -> Vec<Option<usize>> {
    let mut next = 0;
    doomed
        .iter()
        .map(|&gone| {
            (!gone).then(|| {
                next += 1;
                next - 1
            })
        })
        .collect()
}

fn keep_unmarked<T>(items: &mut Vec<T>, doomed: &[bool]) {
    let mut marks = doomed.iter();
    items.retain(|_| !marks.next().copied().unwrap_or(false));
}

fn permute<T>(items: &mut Vec<T>, order: &[usize]) {
    let mut old: Vec<Option<T>> = std::mem::take(items).into_iter().map(Some).collect();
    items.extend(order.iter().filter_map(|&from| old[from].take()));
}
