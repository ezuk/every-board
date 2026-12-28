//! Points and the few pieces of plane geometry that boards need, with Java's arithmetic.

use crate::maths;
use std::cmp::Ordering;

/// A position in board units. `y` grows upwards.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point {
    /// Across.
    pub x: f64,
    /// Up.
    pub y: f64,
    /// Height, zero on flat boards.
    pub z: f64,
}

impl Point {
    /// A point on the flat board.
    pub fn flat(x: f64, y: f64) -> Self {
        Self { x, y, z: 0.0 }
    }

    pub(crate) fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    pub(crate) fn midpoint(a: Self, b: Self) -> Self {
        Self::new((a.x + b.x) * 0.5, (a.y + b.y) * 0.5, (a.z + b.z) * 0.5)
    }

    /// Distance in three dimensions.
    pub(crate) fn distance(self, other: Self) -> f64 {
        let (dx, dy, dz) = (self.x - other.x, self.y - other.y, self.z - other.z);
        (dx * dx + dy * dy + dz * dz).sqrt()
    }

    /// Distance ignoring height.
    pub(crate) fn distance_flat(self, other: Self) -> f64 {
        distance(self.x, self.y, other.x, other.y)
    }

    /// Whether the two differ by less than `tolerance`, adding up the differences on each axis.
    pub(crate) fn coincides(self, other: Self, tolerance: f64) -> bool {
        (self.x - other.x).abs() + (self.y - other.y).abs() + (self.z - other.z).abs() < tolerance
    }

    /// The way from `other` to here.
    fn minus(self, other: Self) -> Self {
        Self::new(self.x - other.x, self.y - other.y, self.z - other.z)
    }

    fn dot(self, other: Self) -> f64 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    pub(crate) fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite()
    }
}

pub(crate) fn distance(ax: f64, ay: f64, bx: f64, by: f64) -> f64 {
    let (dx, dy) = (ax - bx, ay - by);
    (dx * dx + dy * dy).sqrt()
}

/// Distance from `p` to the whole line through `a` and `b`.
pub(crate) fn distance_to_line(p: Point, a: Point, b: Point) -> f64 {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    if dx.abs() + dy.abs() < 0.000_000_1 {
        return p.distance_flat(a);
    }
    let c = (p.y - a.y) * dx - (p.x - a.x) * dy;
    (c * c / (dx * dx + dy * dy)).sqrt()
}

/// Distance from `p` to the part of the line between `a` and `b`, in three dimensions.
pub(crate) fn distance_to_segment(p: Point, a: Point, b: Point) -> f64 {
    let along = b.minus(a);
    if along.x.abs() + along.y.abs() + along.z.abs() < 0.000_000_1 {
        return p.distance(a);
    }
    let (to_a, square) = (a.minus(p), along.dot(along));
    if square < 0.000_000_1 {
        return to_a.dot(to_a).sqrt();
    }
    let t = -to_a.dot(along) / square;
    let gap = if t <= 0.0 {
        to_a
    } else if t >= 1.0 {
        b.minus(p)
    } else {
        Point::new(to_a.x + t * along.x, to_a.y + t * along.y, to_a.z + t * along.z)
    };
    gap.dot(gap).sqrt()
}

/// Whether the turn from `a` through `b` to `c` is clockwise. A straight line counts as clockwise.
pub(crate) fn clockwise(a: Point, b: Point, c: Point) -> bool {
    (b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y) < 0.000_000_1
}

/// Where lines `a` and `b` meet, as fractions along each, unless they are parallel.
fn meeting(a: (Point, Point), b: (Point, Point)) -> Option<(f64, f64)> {
    let (xnm, ynm) = (a.1.x - a.0.x, a.1.y - a.0.y);
    let (xlk, ylk) = (b.1.x - b.0.x, b.1.y - b.0.y);
    let (xmk, ymk) = (b.0.x - a.0.x, b.0.y - a.0.y);
    let det = xnm * ylk - ynm * xlk;
    if det.abs() < 0.000_000_1 {
        return None;
    }
    let inverse = 1.0 / det;
    let s = (xmk * ylk - ymk * xlk) * inverse;
    let t = (xmk * ynm - ymk * xnm) * inverse;
    Some((s, t))
}

/// Whether the two segments touch or cross.
pub(crate) fn segments_intersect(a: (Point, Point), b: (Point, Point)) -> bool {
    let within = |v: f64| (-0.000_000_1..=1.000_000_1).contains(&v);
    meeting(a, b).is_some_and(|(s, t)| within(s) && within(t))
}

/// Where the two segments cross, well away from their ends.
pub(crate) fn crossing_point(a: (Point, Point), b: (Point, Point)) -> Option<Point> {
    let inside = |v: f64| v > 0.01 && v < 0.99;
    let (s, t) = meeting(a, b)?;
    (inside(s) && inside(t))
        .then(|| Point::flat(a.0.x + s * (a.1.x - a.0.x), a.0.y + s * (a.1.y - a.0.y)))
}

/// Whether `p` lies inside the polygon.
pub(crate) fn inside(p: Point, polygon: &[Point]) -> bool {
    let (x, y) = (p.x, p.y);
    let mut odd = false;
    let Some(mut previous) = polygon.last().copied() else { return false };
    for &corner in polygon {
        let (ix, iy, jx, jy) = (corner.x, corner.y, previous.x, previous.y);
        if (iy < y && jy >= y || jy < y && iy >= y) && (ix <= x || jx <= x) {
            odd ^= ix + (y - iy) / (jy - iy) * (jx - ix) < x;
        }
        previous = corner;
    }
    odd
}

/// Twice halved sum of cross products: negative for a clockwise polygon.
pub(crate) fn signed_area(polygon: &[Point]) -> f64 {
    let mut area = 0.0;
    for (i, a) in polygon.iter().enumerate() {
        let b = polygon[(i + 1) % polygon.len()];
        area += a.x * b.y - b.x * a.y;
    }
    area / 2.0
}

/// The turn made at `b` when walking from `a` to `c`, in radians.
pub(crate) fn angle_difference(a: Point, b: Point, c: Point) -> f64 {
    let (vx, vy) = (b.x - a.x, b.y - a.y);
    let (ux, uy) = (c.x - b.x, c.y - b.y);
    maths::atan2(ux * -vy + uy * vx, ux * vx + uy * vy)
}

/// Orders numbers from low to high, with anything that is not a number last.
pub(crate) fn ascending(a: f64, b: f64) -> Ordering {
    a.partial_cmp(&b).unwrap_or_else(|| a.is_nan().cmp(&b.is_nan()))
}

/// A direction in the plane, used for the curves of edges.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vector {
    /// Across.
    pub x: f64,
    /// Up.
    pub y: f64,
}

impl Vector {
    pub(crate) fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    pub(crate) fn between(from: Point, to: Point) -> Self {
        Self::new(to.x - from.x, to.y - from.y)
    }

    pub(crate) fn normalised(self) -> Self {
        let length = (self.x * self.x + self.y * self.y).sqrt();
        if length < 0.000_000_1 { self } else { Self::new(self.x / length, self.y / length) }
    }

    pub(crate) fn scaled(self, by: f64) -> Self {
        Self::new(self.x * by, self.y * by)
    }

    pub(crate) fn perpendicular(self) -> Self {
        Self::new(-self.y, self.x)
    }

    pub(crate) fn reversed(self) -> Self {
        Self::new(-self.x, -self.y)
    }
}

/// The smallest upright box around some points: left, bottom, right, top.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Bounds {
    pub(crate) min_x: f64,
    pub(crate) min_y: f64,
    pub(crate) max_x: f64,
    pub(crate) max_y: f64,
}

impl Bounds {
    /// All zero when there are no points.
    pub(crate) fn of(points: impl Iterator<Item = Point>) -> Self {
        const LIMIT: f64 = 1_000_000.0;
        // Comparing keeps the first of 0 and -0, which `f64::min` leaves open.
        let lower = |least: f64, v: f64| if v < least { v } else { least };
        let higher = |most: f64, v: f64| if v > most { v } else { most };
        let mut b = Self { min_x: LIMIT, min_y: LIMIT, max_x: -LIMIT, max_y: -LIMIT };
        for p in points {
            (b.min_x, b.max_x) = (lower(b.min_x, p.x), higher(b.max_x, p.x));
            (b.min_y, b.max_y) = (lower(b.min_y, p.y), higher(b.max_y, p.y));
        }
        if b.min_x == LIMIT || b.min_y == LIMIT { Self::default() } else { b }
    }

    pub(crate) fn width(self) -> f64 {
        self.max_x - self.min_x
    }

    pub(crate) fn height(self) -> f64 {
        self.max_y - self.min_y
    }
}
