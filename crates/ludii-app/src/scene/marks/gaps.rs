//! Gaps in the lines of marks, where something is written on a piece.

use super::super::shape::{Path, Pos, Shape, Step};

/// Opens the lines of marks where they come closer than `room` to something written, which is given
/// by the boxes around it.
pub(in crate::scene) fn open(marks: &mut [Shape], written: &[(Pos, Pos)], room: f32) {
    let is_free = |at: Pos| {
        !written.iter().any(|&(low, high)| {
            (low.x - room..=high.x + room).contains(&at.x)
                && (low.y - room..=high.y + room).contains(&at.y)
        })
    };
    for mark in marks {
        if let Shape::Path { path, fill: None, stroke: Some(_) } = mark
            && let Some(opened) = opened(path, is_free)
        {
            *path = opened;
        }
    }
}

/// The free parts of a line, or `None` if all of it is free.
fn opened(path: &Path, is_free: impl Fn(Pos) -> bool) -> Option<Path> {
    /// How many parts a step is cut into.
    const PARTS: u8 = 16;
    let (mut start, mut last) = (Pos { x: 0.0, y: 0.0 }, Pos { x: 0.0, y: 0.0 });
    let (mut steps, mut is_whole, mut is_open) = (vec![], true, true);
    let go = |steps: &mut Vec<Step>, is_open: &mut bool, from: Pos, step: Step| {
        if std::mem::take(is_open) {
            steps.push(Step::Move(from));
        }
        steps.push(step);
    };
    for &step in &path.0 {
        let step = match step {
            Step::Move(at) => {
                (start, last, is_open) = (at, at, true);
                continue;
            }
            Step::Close => Step::Line(start),
            step => step,
        };
        let points = (0..=PARTS).map(|part| step.along(last, f32::from(part) / f32::from(PARTS)));
        let points: Vec<(Pos, bool)> = points.map(|at| (at, is_free(at))).collect();
        if points.iter().all(|&(_, is_free)| is_free) {
            go(&mut steps, &mut is_open, last, step);
        } else {
            is_whole = false;
            for part in points.windows(2) {
                if part[0].1 && part[1].1 {
                    go(&mut steps, &mut is_open, part[0].0, Step::Line(part[1].0));
                } else {
                    is_open = true;
                }
            }
        }
        last = step.along(last, 1.0);
    }
    (!is_whole).then_some(Path(steps))
}

#[cfg(test)]
mod tests {
    use super::super::super::shape::{Colour, pos};
    use super::*;

    #[test]
    fn a_line_leaves_a_gap_where_something_is_written() {
        let ring = Path::circle(pos(0.0, 0.0), 10.0);
        let mark = || Shape::lined(ring.clone(), Colour::hex(0), 1.0);
        let mut marks = [mark()];
        open(&mut marks, &[(pos(-2.0, -2.0), pos(2.0, 2.0))], 1.0);
        assert_eq!(marks, [mark()], "what lies inside is not in the way");
        open(&mut marks, &[(pos(8.0, -2.0), pos(12.0, 2.0))], 1.0);
        let Shape::Path { path, .. } = &marks[0] else { panic!("a line stays a line") };
        let near = |p: &Pos| p.x > 7.0 && p.y.abs() < 3.0;
        assert!(!path.positions().any(|p| near(&p)), "{path}");
        assert!(path.positions().any(|p| p.x < -9.0), "the rest of the ring stays");
    }
}
