//! The graph a board is made of: vertices, edges and faces, numbered in Java's order.

mod edit;
mod faces;

use super::geometry::{Bounds, Point, Vector, ascending};
use super::kinds::{Basis, Shape};
use super::work::{MAX_ELEMENTS, Work, too_large};
use crate::error::Error;
use crate::maths;
use crate::site::SiteType;

/// The tiling and outline an element was made with. `None` differs from "no basis" in Java.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Style {
    /// The tiling.
    pub basis: Option<Basis>,
    /// The outline.
    pub shape: Option<Shape>,
}

/// The centre that rotational directions turn around.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pivot {
    /// A vertex of the graph.
    Vertex(usize),
    /// A vertex that has been taken out: its last number and place, which still count in Java.
    Gone(usize, Point),
}

impl Pivot {
    /// Its number, or the last one it had.
    pub fn id(self) -> usize {
        let (Self::Vertex(id) | Self::Gone(id, _)) = self;
        id
    }
}

/// A point where edges meet.
#[derive(Clone, Debug)]
pub struct Vertex {
    /// Where it is.
    pub at: Point,
    /// Its edges, anticlockwise from just after due west.
    pub edges: Vec<usize>,
    /// The faces around it.
    pub faces: Vec<usize>,
    /// The centre of its rotational directions.
    pub pivot: Option<Pivot>,
    /// Tiling and outline.
    pub style: Style,
}

/// A line between two vertices.
#[derive(Clone, Debug)]
pub struct Edge {
    /// The two vertices.
    pub ends: [usize; 2],
    /// The face found walking this edge backwards.
    pub left: Option<usize>,
    /// The face found walking this edge forwards.
    pub right: Option<usize>,
    /// For a curved edge, the direction it leaves each end.
    pub tangents: [Option<Vector>; 2],
    /// The middle of the straight line between the ends.
    pub at: Point,
    /// Tiling and outline.
    pub style: Style,
}

impl Edge {
    /// The end that is not `vertex`.
    pub fn other(&self, vertex: usize) -> usize {
        if self.ends[0] == vertex { self.ends[1] } else { self.ends[0] }
    }

    pub(crate) fn joins(&self, a: usize, b: usize) -> bool {
        self.ends == [a, b] || self.ends == [b, a]
    }

    pub(crate) fn has(&self, vertex: usize) -> bool {
        self.ends.contains(&vertex)
    }

    /// The face on the other side from `face`, if `face` is on either side.
    pub(crate) fn other_face(&self, face: usize) -> Option<usize> {
        if self.left == Some(face) {
            self.right
        } else if self.right == Some(face) {
            self.left
        } else {
            None
        }
    }
}

/// An area enclosed by edges.
#[derive(Clone, Debug)]
pub struct Face {
    /// Its corners, clockwise.
    pub vertices: Vec<usize>,
    /// Edge `i` joins corner `i` to the next one.
    pub edges: Vec<usize>,
    /// Its centre: the average of the corners.
    pub at: Point,
    /// Tiling and outline.
    pub style: Style,
}

/// The vertices, edges and faces of a board.
#[derive(Clone, Debug, Default)]
pub struct Graph {
    /// The vertices, by number.
    pub vertices: Vec<Vertex>,
    /// The edges, by number.
    pub edges: Vec<Edge>,
    /// The faces, by number.
    pub faces: Vec<Face>,
    /// Tiling and outline of the whole board.
    pub style: Style,
}

/// How close two points must be to count as the same vertex.
pub(crate) const TOLERANCE: f64 = 0.001;

impl Graph {
    /// How many elements of one kind there are.
    pub fn count(&self, kind: SiteType) -> usize {
        match kind {
            SiteType::Vertex => self.vertices.len(),
            SiteType::Edge => self.edges.len(),
            SiteType::Cell => self.faces.len(),
        }
    }

    /// Where element `id` of one kind is.
    pub fn position(&self, kind: SiteType, id: usize) -> Point {
        match kind {
            SiteType::Vertex => self.vertices[id].at,
            SiteType::Edge => self.edges[id].at,
            SiteType::Cell => self.faces[id].at,
        }
    }

    /// Where a pivot is, or was when it was taken out.
    pub(crate) fn place(&self, pivot: Pivot) -> Point {
        match pivot {
            Pivot::Vertex(id) => self.vertices[id].at,
            Pivot::Gone(_, at) => at,
        }
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.vertices.is_empty()
    }

    pub(crate) fn bounds(&self) -> Bounds {
        Bounds::of(self.vertices.iter().map(|v| v.at))
    }

    /// The work of one pass over the graph, for the budget.
    pub(crate) fn size(&self) -> usize {
        self.vertices.len() + self.edges.len() + self.faces.len()
    }

    /// The first vertex within [`TOLERANCE`] of `at`.
    pub(crate) fn find_vertex(&self, at: Point) -> Option<usize> {
        self.vertices.iter().position(|v| v.at.coincides(at, TOLERANCE))
    }

    pub(crate) fn add_vertex(&mut self, at: Point) -> Result<usize, Error> {
        if self.vertices.len() >= MAX_ELEMENTS {
            return Err(too_large("The board has too many vertices"));
        }
        let id = self.vertices.len();
        self.vertices.push(Vertex {
            at,
            edges: vec![],
            faces: vec![],
            pivot: None,
            style: Style::default(),
        });
        Ok(id)
    }

    pub(crate) fn find_or_add_vertex(&mut self, at: Point, work: Work) -> Result<usize, Error> {
        work.charge(self.vertices.len())?;
        match self.find_vertex(at) {
            Some(id) => Ok(id),
            None => self.add_vertex(at),
        }
    }

    /// The first edge joining `a` and `b`, either way round.
    pub(crate) fn find_edge(&self, a: usize, b: usize) -> Option<usize> {
        let edges = &self.vertices.get(a)?.edges;
        edges.iter().copied().filter(|&e| self.edges[e].joins(a, b)).min()
    }

    /// Adds an edge even if one already joins these vertices. `None` if a vertex does not exist.
    pub(crate) fn add_edge(&mut self, a: usize, b: usize) -> Result<Option<usize>, Error> {
        if a >= self.vertices.len() || b >= self.vertices.len() {
            return Ok(None);
        }
        if self.edges.len() >= MAX_ELEMENTS {
            return Err(too_large("The board has too many edges"));
        }
        let id = self.edges.len();
        let (va, vb) = (&self.vertices[a], &self.vertices[b]);
        let style = Style {
            basis: va.style.basis.filter(|_| va.style.basis == vb.style.basis),
            shape: va.style.shape.filter(|_| va.style.shape == vb.style.shape),
        };
        let at = Point::midpoint(va.at, vb.at);
        self.edges.push(Edge {
            ends: [a, b],
            left: None,
            right: None,
            tangents: [None, None],
            at,
            style,
        });
        for end in [a, b] {
            self.vertices[end].edges.push(id);
            self.sort_edges(end);
        }
        Ok(Some(id))
    }

    /// Adds a curved edge, leaving `a` along `from_a` and `b` along `from_b`.
    pub(crate) fn add_curve(
        &mut self,
        a: usize,
        b: usize,
        from_a: Vector,
        from_b: Vector,
    ) -> Result<(), Error> {
        if let Some(id) = self.add_edge(a, b)? {
            self.edges[id].tangents = [Some(from_a), Some(from_b)];
        }
        Ok(())
    }

    pub(crate) fn find_or_add_edge(&mut self, a: usize, b: usize) -> Result<Option<usize>, Error> {
        match self.find_edge(a, b) {
            Some(id) => Ok(Some(id)),
            None => self.add_edge(a, b),
        }
    }

    /// Orders a vertex's edges by the angle towards the other end.
    fn sort_edges(&mut self, vertex: usize) {
        let from = self.vertices[vertex].at;
        let mut edges = std::mem::take(&mut self.vertices[vertex].edges);
        let angle = |&e: &usize| {
            let to = self.vertices[self.edges[e].other(vertex)].at;
            maths::atan2(to.y - from.y, to.x - from.x)
        };
        let mut keyed: Vec<(f64, usize)> = edges.iter().map(|e| (angle(e), *e)).collect();
        keyed.sort_by(|a, b| ascending(a.0, b.0));
        edges.clear();
        edges.extend(keyed.into_iter().map(|(_, e)| e));
        self.vertices[vertex].edges = edges;
    }

    /// Rebuilds every vertex's edge list from the edges.
    pub(crate) fn link_edges(&mut self, work: Work) -> Result<(), Error> {
        work.charge(self.size())?;
        self.vertices.iter_mut().for_each(|v| v.edges.clear());
        for id in 0..self.edges.len() {
            for end in self.edges[id].ends {
                self.vertices[end].edges.push(id);
            }
        }
        for vertex in 0..self.vertices.len() {
            self.sort_edges(vertex);
        }
        Ok(())
    }

    /// Recomputes the centres of edges and faces after vertices have moved.
    pub(crate) fn recentre(&mut self) {
        for edge in &mut self.edges {
            let [a, b] = edge.ends;
            edge.at = Point::midpoint(self.vertices[a].at, self.vertices[b].at);
        }
        for face in &mut self.faces {
            face.at = centre(&self.vertices, &face.vertices);
        }
    }

    /// Gives a basis and shape to the elements that have none, and to the graph in any case.
    pub(crate) fn set_style(&mut self, basis: Basis, shape: Shape) {
        let fill = |style: &mut Style| {
            style.basis.get_or_insert(basis);
            style.shape.get_or_insert(shape);
        };
        self.vertices.iter_mut().for_each(|v| fill(&mut v.style));
        self.edges.iter_mut().for_each(|e| fill(&mut e.style));
        self.faces.iter_mut().for_each(|f| fill(&mut f.style));
        self.style = Style { basis: Some(basis), shape: Some(shape) };
    }

    /// Finishes a graph made from lists of vertices and edges.
    pub(crate) fn assemble(&mut self, work: Work) -> Result<(), Error> {
        self.link_edges(work)?;
        self.make_faces(false, work)?;
        self.sort_faces();
        self.set_style(Basis::NoBasis, Shape::NoShape);
        Ok(())
    }

    /// Whether the whole graph is one regular tiling, as Java judges it.
    pub(crate) fn is_regular(&self) -> bool {
        use Basis::{Hexagonal, NoBasis, Square, Triangular};
        if matches!(self.style.basis, Some(Square | Triangular | Hexagonal)) {
            return true;
        }
        let first = self.faces.first().map(|f| f.style.basis);
        let first = first.or_else(|| self.edges.first().map(|e| e.style.basis));
        let first = first.or_else(|| self.vertices.first().map(|v| v.style.basis));
        let Some(Some(basis)) = first else { return false };
        basis != NoBasis
            && self.vertices.iter().all(|v| v.style.basis == Some(basis))
            && self.edges.iter().all(|e| e.style.basis == Some(basis))
            && self.faces.iter().all(|f| f.style.basis == Some(basis))
    }
}

/// The average of some vertices, adding them up in order.
pub(crate) fn centre(vertices: &[Vertex], ids: &[usize]) -> Point {
    let mut sum = Point::default();
    for &id in ids {
        let at = vertices[id].at;
        sum = Point::new(sum.x + at.x, sum.y + at.y, sum.z + at.z);
    }
    let count = ids.len() as f64;
    Point::new(sum.x / count, sum.y / count, sum.z / count)
}
