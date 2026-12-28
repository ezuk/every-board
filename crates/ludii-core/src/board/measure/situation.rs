//! Rows, columns, layers and labels, and which elements are in the middle.

use std::collections::HashSet;
use std::f64::consts::PI;

use super::{PerElement, Situation, property};
use crate::board::geometry::{Bounds, Point, ascending, distance_to_line};
use crate::board::graph::Graph;
use crate::board::work::Work;
use crate::error::Error;
use crate::maths;
use crate::site::SiteType;

/// The direction coordinates are counted in.
#[derive(Clone, Copy)]
enum Along {
    Row,
    Column,
    Layer,
}

pub(super) fn measure(
    graph: &Graph,
    work: Work,
) -> Result<(PerElement<Situation>, [bool; 3]), Error> {
    let mut situations: PerElement<Situation> = Default::default();
    let mut duplicates = [false; 3];
    // The best angles for rows and columns. Edges reuse those of the vertices.
    let mut angles = [0.0, 0.5];
    for kind in SiteType::ALL {
        let count = graph.count(kind);
        if count == 0 {
            continue;
        }
        let points: Vec<Point> = (0..count).map(|id| graph.position(kind, id)).collect();
        let bounds = Bounds::of(points.iter().copied());
        let unit = (bounds.width() + bounds.height()) / 2.0 / (count as f64).sqrt();
        let found = &mut situations[kind.index()];
        found.resize_with(count, Situation::default);
        if kind != SiteType::Edge {
            angles[0] = best_angle(&points, Along::Row, unit, 0.0, 0, work)?;
            angles[1] = best_angle(&points, Along::Column, unit, angles[0], 90, work)?;
        }
        let (rows, _) = cluster(&points, Along::Row, unit, angles[0], work)?;
        let (columns, _) = cluster(&points, Along::Column, unit, angles[1], work)?;
        let (layers, _) = cluster(&points, Along::Layer, unit, 0.0, work)?;
        for (id, situation) in found.iter_mut().enumerate() {
            situation.row = rows[id];
            situation.column = columns[id];
            situation.layer = layers[id];
        }
        duplicates[kind.index()] = label(found, work)?;
    }
    Ok((situations, duplicates))
}

/// The angle, out of five spaced by 15 degrees from `from`, that lines the points up best.
fn best_angle(
    points: &[Point],
    along: Along,
    unit: f64,
    base: f64,
    from: i32,
    work: Work,
) -> Result<f64, Error> {
    let steps = if from == 0 { 4 } else { 2 };
    let mut best = (1000.0, 0.0);
    for step in 0..=steps {
        let angle = base + f64::from(from + 15 * step) / 180.0 * PI;
        let (_, error) = cluster(points, along, unit, angle, work)?;
        if error < best.0 {
            best = (error, angle);
            if error < 0.01 {
                break;
            }
        }
    }
    Ok(best.1)
}

/// Groups points by their distance from a line at `angle`, or by height.
///
/// Returns each point's group and how far the groups are from being tight.
fn cluster(
    points: &[Point],
    along: Along,
    unit: f64,
    angle: f64,
    work: Work,
) -> Result<(Vec<i32>, f64), Error> {
    work.charge(points.len().saturating_mul(2))?;
    let bounds = Bounds::of(points.iter().copied());
    let (width, height) = (bounds.width(), bounds.height());
    let from = match along {
        Along::Row => Point::flat(bounds.min_x + width / 2.0, bounds.min_y - height),
        _ => Point::flat(bounds.min_x - width, bounds.min_y + height / 2.0),
    };
    let to = Point::flat(from.x + width * maths::cos(angle), from.y + width * maths::sin(angle));
    let mut ranked: Vec<(f64, usize)> = points
        .iter()
        .enumerate()
        .map(|(id, &at)| match along {
            Along::Layer => (at.z, id),
            _ => (distance_to_line(at, from, to), id),
        })
        .collect();
    ranked.sort_by(|a, b| ascending(a.0, b.0));

    let margin = 0.6 * unit;
    let mut groups = vec![0; points.len()];
    // For each group: the sum of its distances and where it ends in the ranking.
    let mut buckets: Vec<(f64, usize)> = vec![];
    let mut start = 0;
    for (n, &(score, id)) in ranked.iter().enumerate() {
        let fits = buckets
            .last()
            .is_some_and(|&(total, end)| (score - total / (end - start) as f64).abs() <= margin);
        if !fits {
            start = n;
            buckets.push((0.0, n));
        }
        groups[id] = buckets.len() as i32 - 1;
        if let Some(bucket) = buckets.last_mut() {
            bucket.0 += score;
            bucket.1 = n + 1;
        }
    }
    let mut error = 0.0;
    let mut start = 0;
    for &(total, end) in &buckets {
        let size = (end - start) as f64;
        // Java overwrites the sum, so only the last item counts.
        let last = total / size - ranked[end - 1].0;
        error += last * last / size;
        start = end;
    }
    error += 0.01 * buckets.len() as f64;
    Ok((groups, error))
}

/// The letters of a column, as graph labels write them.
fn letters(column: i32) -> String {
    // Java's arithmetic gives `@` for a later letter before column 26 of its block.
    let letter = |n: i32| char::from((i32::from(b'A') + n) as u8);
    let mut column = column;
    let mut label = String::from(letter(column % 26));
    while column >= 26 {
        column /= 26;
        label.insert(0, letter(column % 26 - 1));
    }
    label
}

/// Gives each element its label and says whether any two got the same one.
fn label(situations: &mut [Situation], work: Work) -> Result<bool, Error> {
    work.charge(situations.len())?;
    let layered = situations.windows(2).any(|pair| pair[0].layer != pair[1].layer);
    let mut seen = HashSet::new();
    let mut duplicate = false;
    for situation in situations {
        let mut label = format!("{}{}", letters(situation.column), situation.row + 1);
        if layered {
            label = format!("{label}/{}", situation.layer);
        }
        duplicate |= !seen.insert(label.clone());
        situation.label = label;
    }
    Ok(duplicate)
}

/// Marks the elements nearest to the outline and corners taken together.
pub(super) fn centre(
    graph: &Graph,
    properties: &mut PerElement<u64>,
    work: Work,
) -> Result<(), Error> {
    for kind in SiteType::ALL {
        let bits = &mut properties[kind.index()];
        let with = |flag: u64| {
            let found = bits.iter().enumerate().filter(move |(_, b)| **b & flag != 0);
            found.map(|(id, _)| graph.position(kind, id))
        };
        // Large boards only measure to the corners.
        let mut targets: Vec<Point> =
            if bits.len() < 100 { with(property::PERIMETER).collect() } else { vec![] };
        targets.extend(with(property::CORNER));
        work.charge(bits.len().saturating_mul(targets.len() + 1))?;
        let distances: Vec<f64> = (0..bits.len())
            .map(|id| {
                let at = graph.position(kind, id);
                targets.iter().fold(0.0, |sum, to| {
                    let (dx, dy) = (to.x - at.x, to.y - at.y);
                    sum + (dx * dx + dy * dy)
                })
            })
            .collect();
        let least = distances.iter().fold(1_000_000.0_f64, |least, &d| least.min(d));
        for (bits, distance) in bits.iter_mut().zip(distances) {
            if (distance - least).abs() < 0.0001 {
                *bits |= property::CENTRE;
            }
        }
    }
    Ok(())
}
