//! Outlines given by authors, used to pick or cut sites.

use super::geometry::{Bounds, Point, clockwise, inside};
use super::work::{MAX_ELEMENTS, Work, too_large};
use crate::error::Error;
use crate::maths;

/// A closed outline on the flat board.
#[derive(Clone, Debug, Default)]
pub(crate) struct Polygon(pub(crate) Vec<Point>);

/// The amount by which Java widens an outline before testing what is inside it.
const MARGIN: f64 = 0.1;

impl Polygon {
    /// The corners, repeated `turns` times round the origin. A negative count goes the other way.
    pub(crate) fn turned(mut corners: Vec<Point>, turns: i32, work: Work) -> Result<Self, Error> {
        if turns != 0 {
            let copies = turns.unsigned_abs() as usize;
            if copies.saturating_mul(corners.len().max(1)) > MAX_ELEMENTS {
                return Err(too_large("The polygon has too many corners"));
            }
            work.charge(copies * corners.len().max(1))?;
            if turns < 0 {
                corners.reverse();
            }
            let step = 2.0 * std::f64::consts::PI / f64::from(turns);
            let first = corners.clone();
            let mut angle = 0.0;
            for _ in 1..copies {
                angle += step;
                let (sin, cos) = (maths::sin(angle), maths::cos(angle));
                let turn = |p: &Point| Point::flat(p.x * cos - p.y * sin, p.y * cos + p.x * sin);
                corners.extend(first.iter().map(turn));
            }
        }
        Ok(Self(corners))
    }

    /// The outline pushed out a little, so that sites on its border count as inside.
    ///
    /// Outlines drawn anticlockwise shrink instead, as in Java.
    #[must_use]
    pub(crate) fn inflated(&self) -> Self {
        let corners = &self.0;
        let count = corners.len();
        let push: Vec<Point> = (0..count)
            .map(|n| {
                let (a, b, c) = (corners[n], corners[(n + 1) % count], corners[(n + 2) % count]);
                let (into, out) = if clockwise(a, b, c) {
                    (difference(b, a), difference(b, c))
                } else {
                    (difference(a, b), difference(c, b))
                };
                let (into, out) = (scaled_unit(into), scaled_unit(out));
                Point::flat((into.x + out.x) * 0.5, (into.y + out.y) * 0.5)
            })
            .collect();
        let moved = |(n, p): (usize, &Point)| {
            let by = push[(n + count - 1) % count];
            Point::flat(p.x + by.x, p.y + by.y)
        };
        Self(corners.iter().enumerate().map(moved).collect())
    }

    pub(crate) fn contains(&self, p: Point) -> bool {
        inside(p, &self.0)
    }

    pub(crate) fn bounds(&self) -> Bounds {
        Bounds::of(self.0.iter().copied())
    }

    pub(crate) fn len(&self) -> usize {
        self.0.len()
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

fn difference(to: Point, from: Point) -> Point {
    Point::flat(to.x - from.x, to.y - from.y)
}

fn scaled_unit(v: Point) -> Point {
    let length = (v.x * v.x + v.y * v.y).sqrt();
    let v = if length < 0.000_000_1 { v } else { Point::flat(v.x / length, v.y / length) };
    Point::flat(v.x * MARGIN, v.y * MARGIN)
}

/// An outline walked side by side, turning one direction of `steps` each time.
///
/// Each side moves `length * steps[direction]`, and a negative length turns the other way.
pub(crate) fn from_sides(sides: &[i32], steps: &[(f64, f64)]) -> Polygon {
    let count = steps.len() as i32;
    let mut direction = count - 1;
    let mut at = Point::default();
    let mut corners = vec![at];
    for &side in sides {
        direction = (direction + if side < 0 { -1 } else { 1 } + count) % count;
        let (x, y) = steps[direction as usize];
        at = Point::flat(at.x + f64::from(side) * x, at.y + f64::from(side) * y);
        corners.push(at);
    }
    Polygon(corners)
}
