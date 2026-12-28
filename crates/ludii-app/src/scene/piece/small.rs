//! Pieces for the small pictures of the library, with no more detail than can be seen there.

use crate::scene::shape::{Path, Pos, Shape, Step, join, pos};

/// How far a simpler outline may be from the true one, in units of a board that is 100 wide.
const NEAR: f32 = 0.2;
/// Parts of an outline smaller than this cannot be seen.
const SPECK: f32 = 1.0;
/// Writing lower than this cannot be read.
const LETTER: f32 = 1.4;
/// Lines thinner than this only muddy what is under them.
const THIN: f32 = 0.12;

/// The shape as it is worth keeping in a small picture, if at all.
pub(crate) fn small(shape: Shape) -> Option<Shape> {
    match shape {
        Shape::Path { path, fill, stroke } => {
            let stroke = stroke.filter(|stroke| stroke.width >= THIN);
            let path = Path(path.parts().flat_map(simpler).collect());
            let shown = !path.0.is_empty() && (fill.is_some() || stroke.is_some());
            shown.then_some(Shape::Path { path, fill, stroke })
        }
        Shape::Text { size, .. } if size < LETTER => None,
        text @ Shape::Text { .. } => Some(text),
    }
}

/// One outline with fewer steps: a circle, straight lines near it, or itself if those are hardly
/// shorter. Nothing is left of an outline that is too small.
fn simpler(part: &[Step]) -> Vec<Step> {
    let points = flat(part);
    let Some((low, high)) = points.iter().map(|&point| (point, point)).reduce(join) else {
        return vec![];
    };
    if (high.x - low.x).max(high.y - low.y) < SPECK {
        return vec![];
    }
    if let Some(circle) = circle(part, &points, (low, high)) {
        return circle.0;
    }
    let mut lines = Path::line(thinned(&points)).0;
    lines.extend(part.contains(&Step::Close).then_some(Step::Close));
    if cost(part) * 3 <= cost(&lines) * 4 { part.to_vec() } else { lines }
}

/// How many numbers it takes to write some steps.
fn cost(steps: &[Step]) -> usize {
    let cost = |step: &Step| match step {
        Step::Move(_) | Step::Line(_) => 2,
        Step::Quad(..) => 4,
        Step::Cubic(..) => 6,
        Step::Close => 0,
    };
    steps.iter().map(cost).sum()
}

/// The circle that an outline of curves is, if it is one, going around the same way.
fn circle(part: &[Step], points: &[Pos], (low, high): (Pos, Pos)) -> Option<Path> {
    let middle = low.towards(high, 0.5);
    let radius = (high.x - low.x + high.y - low.y) / 4.0;
    let near = |a: f32, b: f32| (a - b).abs() <= (radius * 0.04).min(NEAR);
    let is_curve = |step: &Step| matches!(step, Step::Quad(..) | Step::Cubic(..));
    let round = part.iter().filter(|step| is_curve(step)).count() > 1
        && points.first().zip(points.last()).is_some_and(|(a, b)| near(a.distance(*b), 0.0))
        && points.iter().all(|point| near(point.distance(middle), radius))
        && points.windows(2).all(|two| two[0].distance(two[1]) < radius);
    let area: f32 = points.windows(2).map(|two| two[0].x * two[1].y - two[1].x * two[0].y).sum();
    let circle = Path::circle(middle, radius);
    let mirrored = |path: Path| path.map(|at| pos(2.0 * middle.x - at.x, at.y));
    round.then(|| if area < 0.0 { mirrored(circle) } else { circle })
}

/// Points along an outline.
fn flat(part: &[Step]) -> Vec<Pos> {
    let mut points: Vec<Pos> = vec![];
    for step in part {
        let last = points.last().copied();
        match (*step, last) {
            (Step::Move(to) | Step::Line(to), _) => points.push(to),
            (Step::Quad(..) | Step::Cubic(..), Some(from)) => {
                points.extend((1..=8u8).map(|eighth| step.along(from, f32::from(eighth) / 8.0)));
            }
            (Step::Quad(..) | Step::Cubic(..) | Step::Close, _) => {}
        }
    }
    points
}

/// The points without those that are near the line between their neighbours.
fn thinned(points: &[Pos]) -> Vec<Pos> {
    let (Some(&first), Some(&last)) = (points.first(), points.last()) else { return vec![] };
    let mut keep = vec![false; points.len()];
    keep[0] = true;
    keep[points.len() - 1] = true;
    let mut spans = vec![(0, points.len() - 1)];
    while let Some((from, to)) = spans.pop() {
        let furthest =
            (from + 1..to).map(|at| (at, points[at].distance_to_line(points[from], points[to])));
        if let Some((at, away)) = furthest.max_by(|a, b| a.1.total_cmp(&b.1))
            && away > NEAR
        {
            keep[at] = true;
            spans.extend([(from, at), (at, to)]);
        }
    }
    let mut kept: Vec<Pos> =
        points.iter().zip(keep).filter_map(|(&p, keep)| keep.then_some(p)).collect();
    // The ends of a closed outline are often the same point.
    if kept.len() > 2 && first.distance(last) < NEAR {
        kept.pop();
    }
    kept
}

#[cfg(test)]
mod tests {
    use ludii_core::maths;

    use super::*;
    use crate::scene::shape::Colour;

    const INK: Colour = Colour::hex(0);

    fn kept(path: Path) -> Option<Path> {
        match small(Shape::filled(path, INK))? {
            Shape::Path { path, .. } => Some(path),
            Shape::Text { .. } => None,
        }
    }

    fn circle(x: f32, radius: f32) -> Path {
        Path::circle(pos(x, 0.0), radius)
    }

    #[test]
    fn small_pictures_keep_only_what_can_be_seen() {
        assert_eq!(kept(circle(0.0, 5.0).and(circle(0.0, 0.2))), Some(circle(0.0, 5.0)));
        assert_eq!(kept(circle(0.0, 0.2)), None);
        assert!(small(Shape::text("a", pos(0.0, 0.0), 1.0, INK)).is_none());
        assert!(small(Shape::lined(circle(0.0, 5.0), INK, 0.05)).is_none());
    }

    #[test]
    fn circles_stay_round_however_they_are_written() {
        // A circle of eight curves that goes around the other way.
        let eighth = std::f64::consts::FRAC_PI_8;
        let at = |turned: u8, far: f64| {
            let turn = -f64::from(turned) * eighth;
            pos((4.0 * far * maths::cos(turn)) as f32, (4.0 * far * maths::sin(turn)) as f32)
        };
        let far = 1.0 / maths::cos(eighth);
        let curves = (0..8).map(|curve| Step::Quad(at(2 * curve + 1, far), at(2 * curve + 2, 1.0)));
        let written = Path(std::iter::once(Step::Move(at(0, 1.0))).chain(curves).collect());
        let kept = kept(circle(0.0, 6.0).and(written)).expect("a ring");
        assert_eq!(kept.0.iter().filter(|step| matches!(step, Step::Cubic(..))).count(), 8);
        assert!(
            kept.parts()
                .nth(1)
                .is_some_and(|inner| { matches!(inner[0], Step::Move(start) if start.x < 0.0) })
        );
    }

    #[test]
    fn thin_strokes_of_characters_keep_their_corners() {
        let stroke = Path::rectangle(pos(0.0, 0.0), 3.0, 0.3);
        assert_eq!(kept(stroke.clone()), Some(stroke));
    }

    #[test]
    fn other_outlines_become_lines_near_them() {
        let rounded = Path::rounded(pos(0.0, 0.0), 10.0, 10.0, 0.5);
        let lines = kept(rounded).expect("a square");
        assert!((5..=10).contains(&lines.0.len()));
        assert!(!lines.0.iter().any(|step| matches!(step, Step::Cubic(..))));
        let square = Path::rectangle(pos(0.0, 0.0), 10.0, 10.0);
        assert_eq!(kept(square.clone()), Some(square));
    }
}
