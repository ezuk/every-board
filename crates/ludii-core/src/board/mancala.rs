//! The mancala board: rows of holes with a store at each end.

use super::build::from_lists;
use super::generate::rectangle;
use super::geometry::Point;
use super::graph::Graph;
use super::kinds::Shape;
use super::operate::union;
use super::value::{size, word};
use super::work::Work;
use crate::error::Error;
use crate::language::{Arg, Call};
use crate::site::SiteType;

/// `(mancalaBoard ...)`.
pub(super) fn mancala(call: &Call, work: Work) -> Result<Graph, Error> {
    let rows = size(call, "rows", work)?;
    let columns = size(call, "columns", work)?;
    let store = word(call, "store").unwrap_or("Outer");
    let stores = match call.arg("numStores") {
        Arg::Int(stores) => *stores,
        _ => 2,
    };
    let grid = |rows, columns| {
        rectangle(rows, columns, Shape::Rectangle, None, false, SiteType::Vertex, work)
    };
    if store == "Inner" || stores != 2 || !(2..=6).contains(&rows) {
        return grid(rows, rows);
    }

    let mut parts = vec![];
    for row in 0..rows {
        let mut graph = grid(1, columns)?;
        if row > 0 {
            shift(&mut graph, 0.0, row as f32);
        }
        parts.push(graph);
    }
    if store != "None" {
        // Where each store sits, and how far the right one is then moved.
        let (left, middle, past, nudge): (f32, f32, f64, f32) = match rows {
            2 => (-0.85, 0.5, 0.0, -0.15),
            3 => (-1.0, 1.0, 0.0, 0.0),
            4 => (-0.9, 1.5, 0.0, -0.1),
            5 => (-1.0, 2.0, 0.1, -0.1),
            _ => (-0.9, 2.5, 0.0, -0.1),
        };
        let single =
            |x: f32, y: f32| from_lists(&[Point::flat(f64::from(x), f64::from(y))], &[], work);
        parts.insert(0, single(left, middle)?);
        let mut right = single((f64::from(columns) + past) as f32, middle)?;
        shift(&mut right, nudge, 0.0);
        parts.push(right);
    }
    union(parts, true, work)
}

fn shift(graph: &mut Graph, x: f32, y: f32) {
    let (x, y) = (f64::from(x), f64::from(y));
    graph.move_vertices(|p| Point::new(p.x + x, p.y + y, p.z));
}
