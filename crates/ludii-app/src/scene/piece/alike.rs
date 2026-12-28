//! Whether two pictures look the same, however their lines were written down.

use std::fmt::Write;

use super::super::shape::{Pos, Shape, join};

/// A description that pictures have in common if they look the same. A disc keeps it when it is
/// turned, and an arrow does not.
pub(super) fn looks(shapes: &[Shape]) -> String {
    let mut looks = String::new();
    for shape in shapes {
        // Writing to a string cannot fail.
        let _ = match shape {
            Shape::Text { text, at, size, ink, rim, bold } => {
                let place = [at.x, at.y, *size].map(short);
                write!(looks, "{text:?} {place:?} {ink:?} {rim:?} {bold};")
            }
            Shape::Path { path, fill, stroke } => {
                let lines = path.lines();
                let sum = |weigh: fn(Pos, Pos) -> [f32; 6]| {
                    let all = lines.iter().map(|&(a, b)| weigh(a, b));
                    let sum = all.fold([0.0; 6], |sum, line| {
                        std::array::from_fn(|index| sum[index] + line[index])
                    });
                    // An outline looks the same whichever way round it goes.
                    let sign = if sum[0] < 0.0 { -1.0 } else { 1.0 };
                    sum.map(|value| short(value * sign))
                };
                let inside = fill.map(|ink| (ink, sum(area)));
                let along = stroke
                    .map(|stroke| (stroke.ink, short(stroke.width), stroke.dash, sum(length)));
                let ends = lines.iter().map(|&(a, b)| join((a, a), (b, b))).reduce(join);
                let ends = ends.map(|(low, high)| [low.x, low.y, high.x, high.y].map(short));
                write!(looks, "{inside:?} {along:?} {ends:?};")
            }
        };
    }
    looks
}

/// A number of thousandths. Smaller differences cannot be seen.
fn short(value: f32) -> i32 {
    (value * 1000.0).round() as i32
}

/// What one side of an outline adds to its area, and to how that lies around the middle.
fn area(a: Pos, b: Pos) -> [f32; 6] {
    let cross = a.x * b.y - b.x * a.y;
    [
        cross / 2.0,
        (a.x + b.x) * cross / 6.0,
        (a.y + b.y) * cross / 6.0,
        (a.x * a.x + a.x * b.x + b.x * b.x) * cross / 12.0,
        (a.y * a.y + a.y * b.y + b.y * b.y) * cross / 12.0,
        (a.x * b.y + 2.0 * a.x * a.y + 2.0 * b.x * b.y + b.x * a.y) * cross / 24.0,
    ]
}

/// What one line adds to the length, and to how that lies around the middle.
fn length(a: Pos, b: Pos) -> [f32; 6] {
    let long = a.distance(b);
    [
        long,
        (a.x + b.x) / 2.0 * long,
        (a.y + b.y) / 2.0 * long,
        (a.x * a.x + a.x * b.x + b.x * b.x) / 3.0 * long,
        (a.y * a.y + a.y * b.y + b.y * b.y) / 3.0 * long,
        (a.x * b.y + 2.0 * a.x * a.y + 2.0 * b.x * b.y + b.x * a.y) / 6.0 * long,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::shape::{Colour, Path, pos};

    fn turned(path: &Path, degrees: f32) -> String {
        let shape = Shape::filled(path.clone(), Colour::hex(0xFF0000)).edged(Colour::hex(0), 0.04);
        looks(&[super::super::face::rotated(&shape, degrees)])
    }

    #[test]
    fn turning_changes_an_arrow_and_not_a_disc() {
        let disc = Path::circle(pos(0.0, 0.0), 0.47);
        assert_eq!(turned(&disc, 0.0), turned(&disc, 180.0));
        let arrow = Path::polygon([pos(0.0, -0.4), pos(0.3, 0.4), pos(-0.3, 0.4)]);
        assert_ne!(turned(&arrow, 0.0), turned(&arrow, 180.0));
        let square = Path::rectangle(pos(-0.3, -0.3), 0.6, 0.6);
        assert_eq!(turned(&square, 0.0), turned(&square, 90.0));
        assert_ne!(turned(&square, 0.0), turned(&square, 45.0));
    }

    #[test]
    fn paint_and_writing_count() {
        let disc = |colour| Shape::filled(Path::circle(pos(0.0, 0.0), 0.4), Colour::hex(colour));
        assert_ne!(looks(&[disc(1)]), looks(&[disc(2)]));
        let text = |text| Shape::text(text, pos(0.0, 0.0), 0.4, Colour::hex(0));
        assert_ne!(looks(&[text("a")]), looks(&[text("b")]));
    }
}
