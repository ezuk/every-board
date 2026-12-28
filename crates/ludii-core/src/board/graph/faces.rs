//! Finding the faces that the edges enclose.

use super::{Face, Graph, Style, centre};
use crate::board::geometry::{Point, ascending, segments_intersect, signed_area};
use crate::board::kinds::Basis;
use crate::board::work::{MAX_ELEMENTS, Work, invalid, too_large};
use crate::error::Error;
use crate::maths;

/// Most corners a face may have.
const MAX_SIDES: usize = 32;

impl Graph {
    /// The face with these corners, in this cyclic order or its reverse.
    pub(crate) fn find_face(&self, ids: &[usize]) -> Option<usize> {
        // Every face with the same corners is listed at the first of them.
        let around = &self.vertices.get(*ids.first()?)?.faces;
        around.iter().copied().filter(|&f| same_cycle(&self.faces[f].vertices, ids)).min()
    }

    /// Adds the face with these corners unless it is already there.
    ///
    /// `None` if a corner or the first edge does not exist. If a later edge is missing, Java leaves
    /// half a face behind that its other steps then trip over, so that is an error here.
    pub(crate) fn find_or_add_face(&mut self, ids: &[usize]) -> Result<Option<usize>, Error> {
        let count = self.vertices.len();
        if ids.is_empty() || ids.len() > count || ids.iter().any(|&id| id >= count) {
            return Ok(None);
        }
        if let Some(face) = self.find_face(ids) {
            return Ok(Some(face));
        }
        if self.faces.len() >= MAX_ELEMENTS {
            return Err(too_large("The board has too many faces"));
        }
        let face = self.faces.len();
        let mut edges = Vec::with_capacity(ids.len());
        for (i, &from) in ids.iter().enumerate() {
            let to = ids[(i + 1) % ids.len()];
            let e = match self.find_edge(from, to) {
                Some(e) => e,
                None if i == 0 => return Ok(None),
                None => {
                    let problem = format!("A cell needs an edge between vertices {from} and {to}");
                    return Err(invalid(problem));
                }
            };
            if self.edges[e].ends[0] == from {
                self.edges[e].right = Some(face);
            } else {
                self.edges[e].left = Some(face);
            }
            edges.push(e);
        }
        for &id in ids {
            self.vertices[id].faces.push(face);
        }
        // Java compares the corners after the first with the graph's vertex 0, clears only the
        // basis when they differ, and always takes that vertex's shape.
        let style = self.vertices[0].style;
        let same = ids.iter().skip(1).all(|&id| self.vertices[id].style == style);
        let basis = if same { style.basis } else { Some(Basis::NoBasis) };
        let style = Style { basis, shape: style.shape };
        let at = centre(&self.vertices, ids);
        self.faces.push(Face { vertices: ids.to_vec(), edges, at, style });
        Ok(Some(face))
    }

    pub(crate) fn clear_faces(&mut self) {
        self.faces.clear();
        self.edges.iter_mut().for_each(|e| (e.left, e.right) = (None, None));
        self.vertices.iter_mut().for_each(|v| v.faces.clear());
    }

    /// Replaces the faces with every clockwise loop of edges, found by always turning the same way.
    ///
    /// With `check_crossings`, a loop that runs along an edge crossing an earlier one is left out.
    pub(crate) fn make_faces(&mut self, check_crossings: bool, work: Work) -> Result<(), Error> {
        self.clear_faces();
        for start in 0..self.vertices.len() {
            for first in self.vertices[start].edges.clone() {
                let Some(ids) = self.walk(start, first, check_crossings, work)? else { continue };
                let corners: Vec<Point> = ids.iter().map(|&id| self.vertices[id].at).collect();
                if signed_area(&corners) < 0.0 {
                    self.find_or_add_face(&ids)?;
                }
            }
        }
        Ok(())
    }

    /// Follows edges from `start` until it comes back, giving the corners of a closed loop.
    fn walk(
        &self,
        start: usize,
        first: usize,
        check_crossings: bool,
        work: Work,
    ) -> Result<Option<Vec<usize>>, Error> {
        let height = self.vertices[start].at.z;
        let mut ids = vec![start];
        let mut vertex = start;
        let mut edge = first;
        let mut closed = false;
        while ids.len() <= MAX_SIDES {
            let previous = vertex;
            let ends = self.edges[edge].ends;
            let edges = &self.vertices[vertex].edges;
            work.charge(edges.len())?;
            let here = edges.iter().position(|&e| self.edges[e].joins(ends[0], ends[1]));
            let here = here.unwrap_or(0);
            // Leave by the next edge round that stays level with the start.
            let mut found = false;
            for step in 1..edges.len() {
                edge = edges[(here + step) % edges.len()];
                let next = self.edges[edge].other(vertex);
                if (self.vertices[next].at.z - height).abs() < 0.0001 {
                    vertex = next;
                    found = true;
                    break;
                }
            }
            if !found {
                break;
            }
            if vertex == start {
                closed = true;
                break;
            }
            if ids.contains(&vertex) {
                break;
            }
            ids.push(vertex);
            if check_crossings && self.crosses_earlier_edge(previous, vertex, work)? {
                break;
            }
        }
        Ok((closed && ids.len() >= 3).then_some(ids))
    }

    /// Whether the line from `a` to `b` crosses an edge numbered below the one that joins them.
    fn crosses_earlier_edge(&self, a: usize, b: usize, work: Work) -> Result<bool, Error> {
        let (pa, pb) = (self.vertices[a].at, self.vertices[b].at);
        work.charge(self.edges.len())?;
        for edge in &self.edges {
            if edge.joins(a, b) {
                return Ok(false);
            }
            let [c, d] = edge.ends.map(|v| self.vertices[v].at);
            let shares_end = [c, d].iter().any(|p| {
                p.distance_flat(pa) < super::TOLERANCE || p.distance_flat(pb) < super::TOLERANCE
            });
            if !shares_end && segments_intersect((pa, pb), (c, d)) {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Orders each vertex's faces by the angle towards their centres.
    pub(crate) fn sort_faces(&mut self) {
        let faces = &self.faces;
        for vertex in &mut self.vertices {
            let from = vertex.at;
            let angle = |f: usize| maths::atan2(faces[f].at.y - from.y, faces[f].at.x - from.x);
            let mut keyed: Vec<(f64, usize)> =
                vertex.faces.iter().map(|&f| (angle(f), f)).collect();
            keyed.sort_by(|a, b| ascending(a.0, b.0));
            vertex.faces = keyed.into_iter().map(|(_, f)| f).collect();
        }
    }
}

fn same_cycle(corners: &[usize], ids: &[usize]) -> bool {
    let count = corners.len();
    let Some(&first) = ids.first() else { return false };
    if count != ids.len() {
        return false;
    }
    let Some(at) = corners.iter().position(|&v| v == first) else { return false };
    (0..count).all(|i| ids[i] == corners[(at + i) % count])
        || (0..count).all(|i| ids[i] == corners[(at + count - i) % count])
}
