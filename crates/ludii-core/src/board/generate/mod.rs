//! Graphs made from a size or an outline, one module for each family.

mod brick;
mod celtic;
mod concentric;
mod hex;
mod quadhex;
mod shapes;
mod square;
mod tiling;
mod tri;

use super::geometry::{Point, distance};
use super::graph::Graph;
use super::kinds::{Basis, Shape};
use super::polygon::Polygon;
use super::work::{MAX_ELEMENTS, Work, too_large};
use crate::error::Error;
use crate::language::Call;
use crate::site::SiteType;

pub(crate) use hex::hexagon as hexagon_of_hexes;
pub(crate) use hex::rectangle as strip_of_hexes;
pub(crate) use square::rectangle;
pub(crate) use tri::rectangle as strip_of_triangles;
pub(crate) use tri::triangle as triangle_of_triangles;

/// A generated graph and the sizes it reports.
pub(crate) struct Generated {
    pub(crate) graph: Graph,
    pub(crate) dim: Vec<i32>,
}

impl Generated {
    pub(crate) fn new(graph: Graph, dim: impl Into<Vec<i32>>) -> Self {
        Self { graph, dim: dim.into() }
    }
}

/// Builds `call` if it is a generator, asked for by a board that plays on `site`.
pub(crate) fn generate(
    call: &Call,
    site: SiteType,
    work: Work,
) -> Option<Result<Generated, Error>> {
    let name = call.class.name.strip_prefix("game.functions.graph.generators.")?;
    let build = match name {
        "basis.square.Square" => square::square,
        "basis.hex.Hex" => hex::hex,
        "basis.tri.Tri" => tri::tri,
        "basis.brick.Brick" => brick::brick,
        "basis.celtic.Celtic" => celtic::celtic,
        "basis.quadhex.Quadhex" => quadhex::quadhex,
        "basis.tiling.Tiling" => tiling::tiling,
        "shape.Rectangle" => square::named_rectangle,
        "shape.Regular" => shapes::regular,
        "shape.Repeat" => shapes::repeat,
        "shape.Wedge" => shapes::wedge,
        "shape.Spiral" => shapes::spiral,
        "shape.concentric.Concentric" => concentric::concentric,
        _ => return None,
    };
    Some(build(call, site, work))
}

/// The extra row or column a board needs so that it has the asked number of cells.
fn extra(site: SiteType) -> i32 {
    i32::from(site == SiteType::Cell)
}

/// Points gathered from overlapping tiles, keeping the first of any that nearly coincide.
#[derive(Default)]
struct Points(Vec<(f64, f64)>);

impl Points {
    fn push(&mut self, x: f64, y: f64) -> Result<(), Error> {
        if self.0.len() >= MAX_ELEMENTS {
            return Err(too_large("The board has too many vertices"));
        }
        self.0.push((x, y));
        Ok(())
    }

    fn add_new(&mut self, x: f64, y: f64, work: Work) -> Result<(), Error> {
        work.charge(self.0.len())?;
        if self.0.iter().any(|&(px, py)| distance(px, py, x, y) < 0.1) {
            return Ok(());
        }
        self.push(x, y)
    }

    /// Adds a tile's corners around its centre.
    fn add_tile(
        &mut self,
        (x, y): (f64, f64),
        offsets: &[(f64, f64)],
        work: Work,
    ) -> Result<(), Error> {
        offsets.iter().try_for_each(|&(dx, dy)| self.add_new(x + dx, y + dy, work))
    }

    /// Joins every two points that are one unit apart.
    fn joined(&self, basis: Basis, shape: Shape, work: Work) -> Result<Graph, Error> {
        let mut pairs = vec![];
        for (a, &(ax, ay)) in self.0.iter().enumerate() {
            work.charge(self.0.len() - a)?;
            for (b, &(bx, by)) in self.0.iter().enumerate().skip(a + 1) {
                if (distance(bx, by, ax, ay) - 1.0).abs() < 0.01 {
                    if pairs.len() >= MAX_ELEMENTS {
                        return Err(too_large("The board has too many edges"));
                    }
                    pairs.push((a, b));
                }
            }
        }
        let mut graph = Graph::default();
        for &(x, y) in &self.0 {
            // Java stores these coordinates in single precision.
            graph.add_vertex(Point::flat(f64::from(x as f32), f64::from(y as f32)))?;
        }
        for (a, b) in pairs {
            work.charge(1)?;
            graph.find_or_add_edge(a, b)?;
        }
        graph.assemble(work)?;
        // Every element already has no basis, so only the graph takes these.
        graph.set_style(basis, shape);
        Ok(graph)
    }

    /// [`joined`](Self::joined), numbered from the bottom left.
    fn tiled(&self, basis: Basis, shape: Shape, work: Work) -> Result<Graph, Error> {
        let mut graph = self.joined(basis, shape, work)?;
        graph.reorder(work)?;
        Ok(graph)
    }
}

/// An outline walked along the six directions of the hexagonal grid, for `xy` of a row and column.
///
/// Each side is one site shorter than written. A side of length one only turns.
fn six_way_outline(
    sides: &[i32],
    xy: impl Fn(i32, i32) -> (f64, f64),
    work: Work,
) -> Result<Polygon, Error> {
    const STEPS: [(i32, i32); 6] = [(1, 0), (1, 1), (0, 1), (-1, 0), (-1, -1), (0, -1)];
    let mut direction: i32 = 1;
    let (mut row, mut col) = (0_i32, 0_i32);
    let at = |row, col| {
        let (x, y) = xy(row, col);
        Point::flat(x, y)
    };
    let mut corners = vec![at(0, 0)];
    if sides.is_empty() {
        return Ok(Polygon(corners));
    }
    for n in 0..sides.len().max(5) {
        work.charge(1)?;
        let side = sides[n % sides.len()];
        let side = if side < 0 { side + 1 } else { side - 1 };
        direction = (direction + if side < 0 { -1 } else { 1 } + 6) % 6;
        if side > 0 {
            let (dr, dc) = STEPS[direction as usize];
            row = row.saturating_add(side * dr);
            col = col.saturating_add(side * dc);
            corners.push(at(row, col));
        }
    }
    Ok(Polygon(corners))
}

/// The rows or columns to look through for sites inside an outline.
fn span(low: f64, high: f64, margin: i32) -> std::ops::RangeInclusive<i32> {
    let limit = MAX_ELEMENTS as i32;
    let whole = |v: f64| (v as i32).clamp(-limit, limit);
    whole(low).saturating_sub(margin)..=whole(high).saturating_add(margin)
}

/// Joins the vertices of a graph that are one unit apart, from both sides as Java does.
fn join_neighbours(graph: &mut Graph, work: Work) -> Result<(), Error> {
    for a in 0..graph.vertices.len() {
        work.charge(graph.vertices.len())?;
        for b in 0..graph.vertices.len() {
            let gap = graph.vertices[a].at.distance(graph.vertices[b].at);
            if a != b && (gap - 1.0).abs() < 0.05 {
                graph.find_or_add_edge(a, b)?;
            }
        }
    }
    Ok(())
}

/// Whether a column lies in a rectangle of `cols` columns, whose rows each start half a column
/// after the one below.
fn in_slanted_rectangle(cols: i32, row: i32, col: i32) -> bool {
    col >= (row + 1) / 2 && col < cols + row / 2
}

/// Whether a row and column lie in the six pointed star with points of size `dim`.
fn in_star(dim: i32, row: i32, col: i32) -> bool {
    let size = 4 * dim + 1;
    if row < dim {
        col >= dim && col - row <= dim
    } else if row <= 2 * dim {
        row - col <= dim && col < size - dim
    } else if row <= 3 * dim {
        col >= dim && col - row <= dim
    } else {
        col <= 3 * dim && row - col <= dim
    }
}
