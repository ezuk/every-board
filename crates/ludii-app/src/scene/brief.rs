//! Shapes with as few steps as a small picture needs, so that the library loads quickly. All numbers
//! are whole.

use std::collections::BTreeMap;

use super::shape::{Dash, Ink, Path, Pos, Shape, Step, pos};

/// How far an outline may be from the true one, in units of a picture.
const NEAR: f32 = 1.2;
/// How many letters it takes to say how another shape is painted.
const PAINT: usize = 40;

/// Two ends of a straight line.
type Side = (Pos, Pos);

/// Circles of one size as the round ends of very short lines, or the shape itself. A line around
/// them becomes larger dots under them.
pub(super) fn dots(shape: Shape) -> Vec<Shape> {
    let Shape::Path { path, fill: Some(fill), stroke } = &shape else { return vec![shape] };
    let circles: Option<Vec<_>> = path.parts().map(circle).collect();
    let Some(circles) = circles else { return vec![shape] };
    let turning = circles.first().map_or(0.0, |first| first.1);
    let clear = matches!(fill, Ink::Colour(colour) if colour.alpha < 255);
    let plain = stroke.is_none_or(|line| line.dash == Dash::Solid && !clear);
    if !plain || circles.iter().any(|circle| (circle.1 - turning).abs() > 1.0) {
        return vec![shape];
    }
    let dot = |(at, _): (Pos, f32)| [Step::Move(at), Step::Line(at.moved(1.0, 0.0))];
    let dots = Path(circles.into_iter().flat_map(dot).collect());
    let (width, edge) = (turning.abs(), stroke.map_or(0.0, |line| line.width));
    let under = stroke.map(|line| Shape::lined(dots.clone(), line.ink, width + edge));
    let over = Some(width - edge).filter(|&width| width > 0.0);
    let over = over.map(|width| Shape::lined(dots, *fill, width));
    under.into_iter().chain(over).collect()
}

/// The middle and the width of an outline that is a circle as `Path::circle` makes it. The width is
/// below 0 if it goes around the other way.
fn circle(part: &[Step]) -> Option<(Pos, f32)> {
    use Step::{Close, Cubic, Move};
    let &[Move(right), Cubic(.., below), Cubic(.., left), Cubic(.., above), Cubic(..), Close] =
        part
    else {
        return None;
    };
    let (width, height) = (right.x - left.x, below.y - above.y);
    let level = (right.y - left.y).abs() <= 1.0 && (below.x - above.x).abs() <= 1.0;
    let round = height > 0.0 && (width.abs() - height).abs() <= 1.0 && level;
    let middle = right.towards(left, 0.5);
    round.then(|| (pos(middle.x.floor(), middle.y.round()), width))
}

/// Whether a line cannot be seen because the line under it has the same colour and covers it.
pub(super) fn is_lost(shape: &Shape, under: &Shape) -> bool {
    let (
        Shape::Path { path, fill: None, stroke: Some(line) },
        Shape::Path { path: below, fill: None, stroke: Some(wide) },
    ) = (shape, under)
    else {
        return false;
    };
    let room = (wide.width - line.width) / 2.0;
    let covered = |at: Pos| below.positions().any(|other| at.distance(other) <= room);
    // Between two covered points that are so near each other nothing sticks out.
    let short = path
        .parts()
        .all(|part| matches!(part, &[Step::Move(a), Step::Line(b)] if a.distance(b) <= 1.0));
    line.ink == wide.ink && short && path.positions().all(covered)
}

/// One or two shapes that look the same and take less to write.
pub(super) fn brief(shape: Shape) -> Vec<Shape> {
    let Shape::Path { path, fill, stroke } = shape else { return vec![shape] };
    let path = straighter(&path);
    let whole = |path, fill, stroke| Shape::Path { path, fill, stroke };
    match (fill, stroke) {
        (Some(fill), None) => vec![whole(shorter(area(&path), path), Some(fill), None)],
        (None, Some(line)) if line.dash == Dash::Solid => {
            vec![whole(shorter(Some(lines(&path)), path), None, Some(line))]
        }
        (Some(fill), Some(line)) if line.dash == Dash::Solid => {
            let size = |path: &Path| path.to_string().len();
            match (area(&path), lines(&path)) {
                (Some(area), lines) if size(&area) + size(&lines) + PAINT < size(&path) => {
                    vec![whole(area, Some(fill), None), whole(lines, None, Some(line))]
                }
                _ => vec![whole(path, Some(fill), Some(line))],
            }
        }
        _ => vec![whole(path, fill, stroke)],
    }
}

fn shorter(new: Option<Path>, old: Path) -> Path {
    match new {
        Some(new) if new.to_string().len() < old.to_string().len() => new,
        _ => old,
    }
}

/// Small curves as straight lines, and no way back to the start before an outline is closed.
fn straighter(path: &Path) -> Path {
    let mut steps: Vec<Step> = vec![];
    let (mut start, mut last) = (pos(0.0, 0.0), pos(0.0, 0.0));
    for &step in &path.0 {
        match step {
            Step::Move(p) => {
                (start, last) = (p, p);
                steps.push(step);
            }
            Step::Line(p) => {
                last = p;
                steps.push(step);
            }
            Step::Quad(_, p) | Step::Cubic(_, _, p) => {
                match straight(last, step) {
                    Some(points) => steps.extend(points.map(Step::Line)),
                    None => steps.push(step),
                }
                last = p;
            }
            Step::Close => {
                if matches!(steps.last(), Some(&Step::Line(p)) if p == start) {
                    steps.pop();
                }
                last = start;
                steps.push(step);
            }
        }
    }
    Path(steps)
}

/// The middle and the end of a curve, if two lines through them are as good as the curve.
fn straight(from: Pos, curve: Step) -> Option<[Pos; 2]> {
    let at = |part: f32| curve.along(from, part);
    let (middle, end) = (at(0.5), at(1.0));
    let near = |part: f32, a: Pos, b: Pos| at(part).distance(a.towards(b, 0.5)) <= NEAR;
    let good = near(0.25, from, middle) && near(0.75, middle, end);
    good.then(|| [pos(middle.x.round(), middle.y.round()), end])
}

/// The whole numbers of a point, which can be put in order.
fn key(at: Pos) -> (i32, i32) {
    (at.x as i32, at.y as i32)
}

/// The sides of an outline that has no curves. `closed` adds the way back to the start.
fn sides(part: &[Step], closed: bool) -> Option<Vec<Side>> {
    let mut points = vec![];
    for step in part {
        match *step {
            Step::Move(p) | Step::Line(p) => points.push(p),
            Step::Close => points.extend(points.first().copied()),
            Step::Quad(..) | Step::Cubic(..) => return None,
        }
    }
    if closed {
        points.extend(points.first().copied());
    }
    Some(points.windows(2).map(|two| (two[0], two[1])).filter(|(a, b)| a != b).collect())
}

/// The outline of everything that a path without curves covers. Sides that two neighbours share are
/// left out.
fn area(path: &Path) -> Option<Path> {
    let mut kept: BTreeMap<_, Vec<Side>> = BTreeMap::new();
    for part in path.parts() {
        for (a, b) in sides(part, true)? {
            let back = kept.get_mut(&(key(b), key(a))).and_then(Vec::pop);
            if back.is_none() {
                kept.entry((key(a), key(b))).or_default().push((a, b));
            }
        }
    }
    let sides: Vec<Side> = kept.into_values().flatten().collect();
    Some(trails(&sides, false))
}

/// The lines along a path, each written once.
fn lines(path: &Path) -> Path {
    let (mut straight, mut rest) = (vec![], vec![]);
    for part in path.parts() {
        match sides(part, false) {
            Some(sides) if !sides.is_empty() => straight.extend(sides),
            _ => rest.extend_from_slice(part),
        }
    }
    let mut path = trails(&joined(straight), true);
    path.0.extend(rest);
    path
}

/// Straight lines with those that continue or cover each other made into one.
fn joined(sides: Vec<Side>) -> Vec<Side> {
    let mut lines = BTreeMap::<_, Vec<_>>::new();
    for (a, b) in sides {
        let (a, b) = if (a.x, a.y) <= (b.x, b.y) { (a, b) } else { (b, a) };
        let long = a.distance(b);
        let way = pos((b.x - a.x) / long, (b.y - a.y) / long);
        // Lines that lie on the same endless line have the same direction and distance from the corner.
        let key = [way.x * 50.0, way.y * 50.0, (a.x * way.y - a.y * way.x) / 2.0];
        lines.entry(key.map(|part| part.round() as i32)).or_default().push((a, b, way));
    }
    let along = |p: Pos, way: Pos| p.x * way.x + p.y * way.y;
    let mut whole: Vec<Side> = vec![];
    for mut line in lines.into_values() {
        line.sort_by(|a, b| along(a.0, a.2).total_cmp(&along(b.0, b.2)));
        let first = whole.len();
        for (a, b, way) in line {
            match whole.get_mut(first..).and_then(<[_]>::last_mut) {
                Some((_, end)) if along(a, way) <= along(*end, way) + 1.0 => {
                    if along(b, way) > along(*end, way) {
                        *end = b;
                    }
                }
                _ => whole.push((a, b)),
            }
        }
    }
    whole
}

/// Lines through all sides, each going on for as long as there is a side to follow. Without `back`,
/// sides are only followed in their own direction.
fn trails(sides: &[Side], back: bool) -> Path {
    let mut from: BTreeMap<_, Vec<(usize, Pos)>> = BTreeMap::new();
    for (index, &(a, b)) in sides.iter().enumerate() {
        from.entry(key(a)).or_default().push((index, b));
        if back {
            from.entry(key(b)).or_default().push((index, a));
        }
    }
    // A line with two ends has to start at one of them.
    let is_end = |p: Pos| from.get(&key(p)).is_some_and(|sides| sides.len() % 2 == 1);
    let mut starts: Vec<Pos> = sides.iter().flat_map(|&(a, b)| [a, b]).collect();
    starts.sort_by_key(|&p| !is_end(p));
    let mut used = vec![false; sides.len()];
    let mut steps = vec![];
    for start in starts {
        let mut points = vec![start];
        let mut at = start;
        while let Some((index, to)) = from.get_mut(&key(at)).and_then(Vec::pop) {
            if !std::mem::replace(&mut used[index], true) {
                if points.len() > 1 && is_between(points[points.len() - 2], at, to) {
                    points.pop();
                }
                points.push(to);
                at = to;
            }
        }
        let closed = points.len() > 2 && points.last() == points.first();
        if closed {
            points.pop();
        }
        if points.len() > 1 {
            steps.extend(Path::line(points).0);
            steps.extend(closed.then_some(Step::Close));
        }
    }
    Path(steps)
}

/// Whether a point lies on the straight way between two others.
fn is_between(a: Pos, middle: Pos, b: Pos) -> bool {
    let (first, second) =
        (pos(middle.x - a.x, middle.y - a.y), pos(b.x - middle.x, b.y - middle.y));
    first.x * second.y == first.y * second.x && first.x * second.x + first.y * second.y > 0.0
}

#[cfg(test)]
mod tests {
    use crate::scene::shape::Colour;

    use super::*;

    const INK: Colour = Colour::hex(0);
    const EDGE: Colour = Colour::hex(0xFF);

    fn paths(shape: Shape) -> Vec<String> {
        let path = |shape| match shape {
            Shape::Path { path, .. } => path.to_string(),
            Shape::Text { text, .. } => text,
        };
        brief(shape).into_iter().map(path).collect()
    }

    fn board() -> Path {
        let cells = (0..64).map(|at| pos((at % 8 * 100) as f32, (at / 8 * 100) as f32));
        cells.fold(Path::default(), |all, at| all.and(Path::rectangle(at, 100.0, 100.0)))
    }

    #[test]
    fn outlines_do_not_go_back_before_they_close() {
        let square = [pos(0.0, 0.0), pos(9.0, 0.0), pos(9.0, 9.0), pos(0.0, 9.0), pos(0.0, 0.0)];
        assert_eq!(straighter(&Path::polygon(square)).to_string(), "M0 0L9 0L9 9L0 9Z");
    }

    #[test]
    fn only_small_circles_become_polygons() {
        let curves = |radius| {
            let steps = straighter(&Path::circle(pos(50.0, 50.0), radius)).0;
            steps.iter().filter(|step| matches!(step, Step::Cubic(..))).count()
        };
        assert_eq!(curves(8.0), 0);
        assert_eq!(curves(50.0), 4);
    }

    #[test]
    fn a_board_becomes_its_edge_and_its_lines() {
        let [area, lines] = &paths(Shape::filled(board(), INK).edged(INK, 4.0))[..] else {
            panic!("not two shapes")
        };
        // The four corners, and at most both ends of the 18 lines.
        assert_eq!(area.matches(['M', 'L']).count(), 4, "{area}");
        assert!(lines.matches(['M', 'L']).count() <= 36, "{lines}");
        let inside = |x, y| super::area(&board()).unwrap().contains(pos(x, y));
        assert!(inside(50.0, 50.0) && inside(750.0, 750.0) && !inside(850.0, 50.0));
    }

    #[test]
    fn holes_stay_open() {
        let ring = (0..9).filter(|&at| at != 4).map(|at| pos((at % 3) as f32, (at / 3) as f32));
        let ring = ring.fold(Path::default(), |all, at| all.and(Path::rectangle(at, 1.0, 1.0)));
        let area = area(&ring).unwrap();
        assert!(!area.contains(pos(1.5, 1.5)));
        assert!(area.contains(pos(0.5, 1.5)));
        assert!(area.0.len() < 12);
    }

    #[test]
    fn lines_that_continue_each_other_become_one() {
        let line = |a: (f32, f32), b: (f32, f32)| Path::line([pos(a.0, a.1), pos(b.0, b.1)]);
        let row = line((10.0, 0.0), (20.0, 0.0)).and(line((10.0, 0.0), (0.0, 0.0)));
        assert_eq!(lines(&row).to_string(), "M0 0L20 0");
        let apart = row.and(line((30.0, 0.0), (40.0, 0.0))).and(line((0.0, 0.0), (0.0, 9.0)));
        assert_eq!(lines(&apart).0.len(), 5);
    }

    #[test]
    fn circles_become_dots() {
        let circle = |x: f32| Path::circle(pos(x, 50.0), 8.0);
        let circles = Shape::filled(circle(50.0).and(circle(90.0)), INK);
        let row = Path::line([pos(50.0, 50.0), pos(51.0, 50.0)]);
        let row = row.and(Path::line([pos(90.0, 50.0), pos(91.0, 50.0)]));
        assert_eq!(dots(circles.clone()), [Shape::lined(row.clone(), INK, 16.0)]);
        let edged = dots(circles.edged(EDGE, 2.0));
        assert_eq!(edged, [Shape::lined(row.clone(), EDGE, 18.0), Shape::lined(row, INK, 14.0)]);
    }

    #[test]
    fn a_dot_on_a_larger_one_of_its_colour_is_lost() {
        let dot = |x: f32, radius: f32, ink| {
            let dots = dots(Shape::filled(Path::circle(pos(x, 50.0), radius), ink));
            dots.into_iter().next().unwrap()
        };
        let under = dot(50.0, 20.0, INK);
        assert!(is_lost(&dot(50.0, 10.0, INK), &under));
        assert!(is_lost(&dot(55.0, 10.0, INK), &under));
        assert!(!is_lost(&dot(65.0, 10.0, INK), &under));
        assert!(!is_lost(&dot(50.0, 10.0, EDGE), &under));
        assert!(!is_lost(&under, &dot(50.0, 10.0, INK)));
    }

    #[test]
    fn other_shapes_do_not_become_dots() {
        // The edge of a clear dot would be seen through it.
        let clear = Shape::filled(Path::circle(pos(9.0, 9.0), 5.0), INK.faded(99)).edged(EDGE, 2.0);
        let ring = Path::circle(pos(9.0, 9.0), 9.0).and(Path::circle(pos(9.0, 9.0), 6.0));
        let square = Path::rectangle(pos(0.0, 0.0), 9.0, 9.0);
        for shape in [clear, Shape::filled(ring, INK), Shape::filled(square, INK)] {
            assert_eq!(dots(shape.clone()), [shape]);
        }
    }
}
