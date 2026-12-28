//! Semi-regular tilings.

use super::{Generated, Points};
use crate::board::graph::Graph;
use crate::board::kinds::{Basis, Shape};
use crate::board::operate::keep;
use crate::board::value::{given, optional_size, polygon, size, word};
use crate::board::work::{Work, too_large, unsupported};
use crate::error::Error;
use crate::language::Call;
use crate::maths;
use crate::site::SiteType;
use std::f64::consts::PI;

/// Most tiles along a side that keep the board within limits.
const MAX_TILES: i32 = 100;

/// `(tiling ...)`.
pub(super) fn tiling(call: &Call, _: SiteType, work: Work) -> Result<Generated, Error> {
    let kind = word(call, "tiling").unwrap_or_default();
    if given(call, "poly").is_some() || given(call, "sides").is_some() {
        return outlined(call, kind, work);
    }
    let a = size(call, "dimA", work)?;
    let b = optional_size(call, "dimB", work)?;
    if a.max(b.unwrap_or(0)) > MAX_TILES {
        return Err(too_large("The board has too many tiles"));
    }
    match kind {
        "T333333_33434" => hexagon(a, Kind::Mixed, work),
        "T33336" => hexagon(a, Kind::Snub, work),
        "T31212" => hexagon(a, Kind::Dodecagons(3.732_050_8, Basis::T31212), work),
        "T4612" => hexagon(a, Kind::Dodecagons(4.732_050_8, Basis::T4612), work),
        "T33434" => diamond_33434(a, work),
        "T33344" => rhombus_33344(a, b, work),
        "T3636" => on_3636(a, b, work),
        "T488" => on_488(a, b, work),
        "T3464" if b.is_none() => hexagon_3464(a, work),
        "T3464" => Err(unsupported("a 3464 tiling in the shape of a parallelogram")),
        other => Err(unsupported(other)),
    }
}

/// The forms given an outline instead of a size. Most ignore it.
fn outlined(call: &Call, kind: &str, work: Work) -> Result<Generated, Error> {
    match kind {
        "T333333_33434" => hexagon(2, Kind::Mixed, work),
        "T33336" => hexagon(3, Kind::Snub, work),
        "T31212" => hexagon(3, Kind::Dodecagons(3.732_050_8, Basis::T31212), work),
        "T4612" => hexagon(3, Kind::Dodecagons(4.732_050_8, Basis::T4612), work),
        "T33434" => match given(call, "poly") {
            Some(arg) => {
                let outline = polygon(arg, work)?;
                let graph = diamond_33434(5, work)?.graph;
                Ok(Generated::new(keep(graph, &outline, work)?, []))
            }
            None => diamond_33434(3, work),
        },
        other => Err(unsupported(&format!("a {other} tiling inside an outline"))),
    }
}

/// Places `offsets` around each centre and joins the corners one unit apart.
fn lay(
    centres: impl Iterator<Item = (f64, f64)>,
    offsets: &[(f64, f64)],
    work: Work,
) -> Result<Points, Error> {
    let mut points = Points::default();
    for centre in centres {
        points.add_tile(centre, offsets, work)?;
    }
    Ok(points)
}

fn every(rows: i32, cols: i32) -> impl Iterator<Item = (i32, i32)> {
    (0..rows).flat_map(move |row| (0..cols).map(move |col| (row, col)))
}

fn generated(
    points: Points,
    basis: Basis,
    shape: Shape,
    dim: Vec<i32>,
    work: Work,
) -> Result<Generated, Error> {
    Ok(Generated::new(points.tiled(basis, shape, work)?, dim))
}

/// Tilings whose tiles are only laid out as a hexagon.
#[derive(Clone, Copy)]
enum Kind {
    /// 3.3.3.3.6
    Snub,
    /// 3.3.3.3.3.3 with 3.3.4.3.4
    Mixed,
    /// Twelve sided tiles this far apart.
    Dodecagons(f64, Basis),
}

fn hexagon(dim: i32, kind: Kind, work: Work) -> Result<Generated, Error> {
    if dim > MAX_TILES {
        return Err(too_large("The board has too many tiles"));
    }
    let size = dim * 2 - 1;
    let tiles = every(size, size).filter(|&(row, col)| (row - col).abs() <= size / 2);
    let root = 3.0_f64.sqrt();
    let (basis, points) = match kind {
        Kind::Snub => {
            let (ux, uy) = (0.5, root / 2.0);
            let units = [
                (-1.0, 1.0),
                (1.0, 1.0),
                (2.0, 0.0),
                (1.0, -1.0),
                (-1.0, -1.0),
                (-2.0, 0.0),
                (-2.0, 2.0),
                (0.0, 2.0),
                (2.0, 2.0),
                (3.0, 1.0),
                (4.0, 0.0),
                (3.0, -1.0),
                (2.0, -2.0),
                (0.0, -2.0),
                (-2.0, -2.0),
                (-3.0, -1.0),
                (-4.0, 0.0),
                (-3.0, 1.0),
            ];
            let offsets = units.map(|(x, y)| (x * ux, y * uy));
            let centres = tiles.map(|(row, col)| {
                let (row, col) = (f64::from(row), f64::from(col));
                (col * 5.0 * ux - row * 4.0 * ux, row * 2.0 * uy + col * uy)
            });
            (Basis::T33336, lay(centres, &offsets, work)?)
        }
        Kind::Mixed => {
            let (hx, hy) = (1.5 + root, 2.0 + root);
            let centres = tiles
                .map(|(row, col)| (hx * f64::from(col - row), hy * f64::from(row + col) * 0.5));
            (Basis::T333333_33434, lay(centres, &offsets_3464(), work)?)
        }
        Kind::Dodecagons(across, basis) => {
            let radius = 1.0 / (2.0 - root).sqrt();
            let offsets: [(f64, f64); 12] = std::array::from_fn(|n| {
                let theta = PI / 12.0 + n as f64 / 12.0 * 2.0 * PI;
                (radius * maths::cos(theta), radius * maths::sin(theta))
            });
            let up = across * root / 2.0;
            let centres = tiles.map(|(row, col)| {
                let (row, col) = (f64::from(row), f64::from(col));
                ((col - 0.5 * row) * across, row * up)
            });
            (basis, lay(centres, &offsets, work)?)
        }
    };
    generated(points, basis, Shape::Hexagon, vec![dim], work)
}

/// A hexagon tile with the outer corners of the squares and triangles round it.
fn offsets_3464() -> [(f64, f64); 18] {
    let uy = 3.0_f64.sqrt() / 2.0;
    let inner = [(-0.5, uy), (0.5, uy), (1.0, 0.0), (0.5, -uy), (-0.5, -uy), (-1.0, 0.0)];
    let far = (1.0 + uy) / maths::cos(maths::to_radians(15.0));
    std::array::from_fn(|n| match inner.get(n) {
        Some(&corner) => corner,
        None => {
            let theta = maths::to_radians((15 + (n - 6) * 30) as f64);
            (far * maths::cos(theta), far * maths::sin(theta))
        }
    })
}

fn hexagon_3464(dim: i32, work: Work) -> Result<Generated, Error> {
    let size = 2 * dim - 1;
    let root = 3.0_f64.sqrt();
    let (hx, hy) = (1.0 + root, (3.0 + root) / 2.0);
    let tiles =
        every(size, size).filter(|&(row, col)| !(col > size / 2 + row || row - col > size / 2));
    let centres =
        tiles.map(|(row, col)| (hy * f64::from(col - row), hx * f64::from(row + col) * 0.5));
    let points = lay(centres, &offsets_3464(), work)?;
    generated(points, Basis::T3464, Shape::Hexagon, vec![dim], work)
}

fn diamond_33434(dim: i32, work: Work) -> Result<Generated, Error> {
    let (u, w) = (0.5, 3.0_f64.sqrt() / 2.0);
    let offsets = [
        (-u, -u - w),
        (u, -u - w),
        (-u - w, -w),
        (u + w, -w),
        (0.0, -u),
        (-2.0 * u - w, 0.0),
        (-w, 0.0),
        (w, 0.0),
        (2.0 * u + w, 0.0),
        (0.0, u),
        (-u - w, w),
        (u + w, w),
        (-u, u + w),
        (u, u + w),
    ];
    let apart = (1.0 + 3.0_f64.sqrt()) / 2.0;
    let centres = every(dim, dim)
        .map(|(row, col)| (apart * f64::from(col - row), apart * f64::from(row + col)));
    let points = lay(centres, &offsets, work)?;
    generated(points, Basis::T33434, Shape::Diamond, vec![dim], work)
}

fn rhombus_33344(a: i32, b: Option<i32>, work: Work) -> Result<Generated, Error> {
    let b = b.unwrap_or(a);
    let up = 1.0 + 3.0_f64.sqrt() / 2.0;
    let centres =
        every(a, b).map(|(row, col)| (f64::from(col) + 0.5 * f64::from(row), f64::from(row) * up));
    let offsets = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
    let points = lay(centres, &offsets, work)?;
    generated(points, Basis::T33344, Shape::Rhombus, vec![a, b], work)
}

fn on_3636(a: i32, b: Option<i32>, work: Work) -> Result<Generated, Error> {
    let rows = 2 * a - 1;
    let cols = 2 * b.unwrap_or(a) - 1;
    let tiles = every(rows, cols)
        .filter(|&(row, col)| b.is_some() || !(col > cols / 2 + row || row - col > cols / 2));
    let root = 3.0_f64.sqrt();
    let centres = tiles.map(|(row, col)| {
        let (row, col) = (f64::from(row), f64::from(col));
        (2.0 * (col - 0.5 * row), root * row)
    });
    let ux = root / 2.0;
    // The corners of a hexagon lying on its side.
    let offsets = [(1.0, 0.0), (0.5, ux), (-0.5, ux), (-1.0, 0.0), (-0.5, -ux), (0.5, -ux)];
    let points = lay(centres, &offsets, work)?;
    let (shape, dim) = match b {
        Some(b) => (Shape::Rhombus, vec![a, b]),
        None => (Shape::Hexagon, vec![a]),
    };
    generated(points, Basis::T3636, shape, dim, work)
}

/// Octagons and squares. Unlike the others this keeps the order the vertices were found in.
fn on_488(a: i32, b: Option<i32>, work: Work) -> Result<Generated, Error> {
    let (u, v) = (0.5, 1.0 + 2.0 / 2.0_f64.sqrt());
    let h = v / 2.0;
    let offsets = [(u, h), (h, u), (h, -u), (u, -h), (-u, -h), (-h, -u), (-h, u), (-u, h)];
    let centres =
        every(a, b.unwrap_or(a)).map(|(row, col)| (f64::from(col) * v, f64::from(row) * v));
    let points = lay(centres, &offsets, work)?;
    let (shape, dim) = match b {
        Some(b) => (Shape::Rectangle, vec![a, b]),
        None => (Shape::Square, vec![a]),
    };
    let graph: Graph = points.joined(Basis::T488, shape, work)?;
    Ok(Generated::new(graph, dim))
}
