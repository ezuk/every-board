//! Shapes that several boards need.

use crate::scene::shape::{Path, Pos, Step, pos};

/// The smallest distance between two of some points that do not coincide.
pub(super) fn closest(points: &[Pos]) -> Option<f32> {
    let pairs = points.iter().enumerate();
    let distances = pairs.flat_map(|(at, a)| points[at + 1..].iter().map(move |b| a.distance(*b)));
    distances.filter(|&away| away > 0.01).reduce(f32::min)
}

/// The outline around some points, clockwise on the screen.
pub(super) fn hull(points: &[Pos]) -> Path {
    let mut sorted = points.to_vec();
    sorted.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    let turn = |o: Pos, a: Pos, b: Pos| (a.x - o.x) * (b.y - o.y) - (a.y - o.y) * (b.x - o.x);
    let half = |points: &mut dyn Iterator<Item = &Pos>| {
        let mut chain: Vec<Pos> = vec![];
        for &p in points {
            while let [.., a, b] = chain[..] {
                if turn(a, b, p) > 0.0 {
                    break;
                }
                chain.pop();
            }
            chain.push(p);
        }
        chain.pop();
        chain
    };
    let mut corners = half(&mut sorted.iter());
    corners.extend(half(&mut sorted.iter().rev()));
    Path::polygon(corners)
}

/// The circle that all outer corners of some points lie on, if they do. A rectangle has too few
/// corners to count.
pub(super) fn circle_through(points: &[Pos]) -> Option<Path> {
    let corners: Vec<Pos> = hull(points).positions().collect();
    let count = corners.len() as f32;
    let sum = corners.iter().fold(pos(0.0, 0.0), |sum, at| sum.moved(at.x, at.y));
    let middle = pos(sum.x / count, sum.y / count);
    let away = corners.iter().map(|at| at.distance(middle));
    let radius = away.clone().sum::<f32>() / count;
    let is_round =
        corners.len() > 4 && away.into_iter().all(|r| (r - radius).abs() < radius * 0.02);
    is_round.then(|| Path::circle(middle, radius))
}

/// A smooth line through some points.
pub(super) fn smooth(points: &[Pos]) -> Path {
    let Some(&first) = points.first() else { return Path::default() };
    let at = |index: usize| points[index.min(points.len() - 1)];
    let curves = (0..points.len().saturating_sub(1)).map(|i| {
        let (before, from, to, after) = (at(i.saturating_sub(1)), at(i), at(i + 1), at(i + 2));
        let lean = |p: Pos, a: Pos, b: Pos| pos(p.x + (b.x - a.x) / 6.0, p.y + (b.y - a.y) / 6.0);
        Step::Cubic(lean(from, before, to), lean(to, after, from), to)
    });
    Path(std::iter::once(Step::Move(first)).chain(curves).collect())
}

/// One path made of several, which is painted as one shape.
pub(super) fn all(paths: impl IntoIterator<Item = Path>) -> Path {
    Path(paths.into_iter().flat_map(|path| path.0).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_outline_leaves_out_points_inside() {
        let square = [pos(0.0, 0.0), pos(2.0, 0.0), pos(2.0, 2.0), pos(0.0, 2.0), pos(1.0, 1.0)];
        assert_eq!(hull(&square).positions().count(), 4);
        assert_eq!(closest(&square), Some(std::f32::consts::SQRT_2));
    }

    #[test]
    fn only_points_in_a_ring_make_a_circle() {
        let ring = |corners: u8| {
            let turn = |at| f32::from(at) / f32::from(corners) * std::f32::consts::TAU;
            (0..corners).map(|at| pos(5.0, 5.0).out(turn(at), 3.0)).collect::<Vec<_>>()
        };
        assert!(circle_through(&ring(7)).is_some());
        assert!(circle_through(&ring(4)).is_none());
        let mut dented = ring(7);
        dented[0] = pos(5.0, 7.5);
        assert!(circle_through(&dented).is_none());
        assert!(circle_through(&[]).is_none());
    }
}
