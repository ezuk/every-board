//! Dots on dice, and the sticks and shells of dice games of North America.

use super::super::shape::{Colour, Path, Shape, pos};
use crate::scene::palette;

/// The places of the dots for one to six, in steps from the middle.
const DOTS: [&[(f32, f32)]; 6] = [
    &[(0.0, 0.0)],
    &[(1.0, 1.0), (-1.0, -1.0)],
    &[(1.0, 1.0), (-1.0, -1.0), (0.0, 0.0)],
    &[(1.0, 1.0), (-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0)],
    &[(1.0, 1.0), (-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (0.0, 0.0)],
    &[(1.0, 1.0), (-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (0.0, 1.0), (0.0, -1.0)],
];

/// What is on the face of a die of some shape: dots up to six, or else the number. Nothing is on the
/// face for none, and a question mark for a face that may not be seen.
pub(super) fn face(shape: &str, value: Option<i32>, numbers: bool, ink: Colour) -> Vec<Shape> {
    // How large the dots are, how far apart, where their middle is, and how wide a number can be.
    let (size, step, centre, room) = match shape {
        "square" => (0.15, 0.25, 0.0, 0.8),
        "triangle" => (0.1, 0.1, 0.15, 0.5),
        "rectangle" => (0.1, 0.1, 0.0, 0.7),
        _ => (0.0, 0.0, 0.0, 0.7),
    };
    let text = |text: String| vec![Shape::text(text, pos(0.0, centre), 0.45, ink).within(room)];
    let Some(value) = value else { return text("?".to_owned()) };
    let dots = usize::try_from(value).ok().filter(|&value| value <= DOTS.len());
    match dots {
        Some(dots) if size > 0.0 && !numbers => {
            let places = dots.checked_sub(1).map_or(&[][..], |dots| DOTS[dots]);
            let dot =
                |&(x, y): &(f32, f32)| Path::circle(pos(x * step, centre + y * step), size / 2.0);
            let path = places.iter().map(dot).fold(Path::default(), Path::and);
            if places.is_empty() { vec![] } else { vec![Shape::filled(path, ink)] }
        }
        _ => text(value.to_string()),
    }
}

/// The names of the dice, as authors write them, and their other names.
const NATIVE: [(&str, &str); 16] = [
    ("PatolDice", "Patol1"),
    ("Dice2", "Patol2"),
    ("NotchedDice", "Notched"),
    ("SetDilthDice", "SetDilth"),
    ("NebakuthanaDice1", "Nebakuthana1"),
    ("NebakuthanaDice2", "Nebakuthana2"),
    ("NebakuthanaDice3", "Nebakuthana3"),
    ("NebakuthanaDice4", "Nebakuthana4"),
    ("KintsDice1", "Kints1"),
    ("KintsDice2", "Kints2"),
    ("KintsDice3", "Kints3"),
    ("KintsDice4", "Kints4"),
    ("Kolica1", "Kolica1"),
    ("Kolica2", "Kolica2"),
    ("Kolica3", "Kolica3"),
    ("Kolica4", "Kolica4"),
];

/// The height and width of a flat die, and where its top edge is.
const TOP: f32 = -0.235;
const BOTTOM: f32 = 0.235;
const HALF: f32 = 0.43;

/// A flat die with lines on one of its two sides.
pub(super) fn native(name: &str, state: i32) -> Vec<Shape> {
    let body = Path::rounded(pos(-HALF, TOP), HALF * 2.0, BOTTOM - TOP, 0.05);
    let mut shapes = vec![Shape::filled(body, palette::BONE).edged(palette::EDGE, 0.025)];
    let kind =
        NATIVE.iter().position(|(full, short)| *full == name || short.eq_ignore_ascii_case(name));
    let Some(kind) = kind else { return shapes };
    let marks = |ink: Colour, lines: &[&[(f32, f32)]]| {
        // Positions are parts of the width and height of the die, from its top left corner.
        let at = |&(x, y): &(f32, f32)| pos((x * 2.0 - 1.0) * HALF, TOP + y * (BOTTOM - TOP));
        let line = |line: &&[(f32, f32)]| Path::line(line.iter().map(at));
        let path = lines.iter().map(line).fold(Path::default(), Path::and);
        Shape::lined(path, ink, 0.035)
    };
    let (black, red) = (palette::EDGE, palette::RED);
    let marked = match (kind, state) {
        (0, 1) => marks(black, &[&[(0.5, 0.0), (0.0, 1.0)], &[(1.0, 0.0), (0.5, 1.0)]]),
        (1, 1) => marks(
            black,
            &[&[(0.5, 0.0), (0.0, 1.0)], &[(1.0, 0.0), (0.5, 1.0)], &[(0.0, 0.0), (1.0, 1.0)]],
        ),
        (2, 1) => marks(
            black,
            &[
                &[(0.2, 0.0), (0.2, 0.2)],
                &[(0.4, 0.0), (0.4, 0.2)],
                &[(0.6, 0.0), (0.6, 0.2)],
                &[(0.6, 1.0), (0.6, 0.8)],
                &[(0.8, 1.0), (0.8, 0.8)],
            ],
        ),
        (3 | 14 | 15, 1) => marks(black, &[&[(0.5, 0.0), (0.33, 1.0)], &[(0.67, 0.0), (0.5, 1.0)]]),
        (4, 1) | (12, 0) => marks(
            if kind == 4 { red } else { black },
            &[
                &[(0.1, 0.0), (0.3, 0.0), (0.2, 0.3), (0.1, 0.0)],
                &[(0.9, 0.0), (0.7, 0.0), (0.8, 0.3), (0.9, 0.0)],
                &[(0.1, 1.0), (0.3, 1.0), (0.2, 0.7), (0.1, 1.0)],
                &[(0.9, 1.0), (0.7, 1.0), (0.8, 0.7), (0.9, 1.0)],
            ],
        ),
        (5, 1) | (13, 0) => marks(
            if kind == 5 { red } else { black },
            &[&[(0.0, 0.5), (1.0, 0.5)], &[(0.33, 0.0), (0.67, 1.0)], &[(0.33, 1.0), (0.67, 0.0)]],
        ),
        (6, 1) => marks(
            red,
            &[
                &[(0.5, 0.1), (0.33, 0.5), (0.5, 0.9), (0.67, 0.5), (0.5, 0.1)],
                &[(0.49, 0.5), (0.51, 0.5)],
            ],
        ),
        (7, 0) => marks(
            black,
            &[
                &[(0.12, 0.0), (0.12, 0.3)],
                &[(0.25, 0.0), (0.25, 0.3)],
                &[(0.5, 0.0), (0.5, 1.0)],
                &[(0.75, 1.0), (0.75, 0.7)],
                &[(0.88, 1.0), (0.88, 0.7)],
            ],
        ),
        (7, 1) => marks(
            palette::GREEN,
            &[
                &[(0.25, 0.0), (0.75, 1.0)],
                &[(0.75, 0.0), (0.25, 1.0)],
                &[(0.5, 0.0), (0.5, 1.0)],
                &[(0.25, 0.5), (0.75, 0.5)],
            ],
        ),
        (8, 1) => marks(
            black,
            &[&[
                (0.0, 0.0),
                (0.17, 1.0),
                (0.33, 0.0),
                (0.5, 1.0),
                (0.67, 0.0),
                (0.83, 1.0),
                (1.0, 0.0),
            ]],
        ),
        (9, 1) => marks(
            black,
            &[
                &[(0.17, 0.0), (0.17, 1.0)],
                &[(0.33, 0.0), (0.33, 1.0)],
                &[(0.67, 0.0), (0.67, 1.0)],
                &[(0.83, 0.0), (0.83, 1.0)],
            ],
        ),
        (10, 1) => marks(
            black,
            &[&[(0.0, 1.0), (0.17, 0.0), (0.33, 1.0)], &[(1.0, 0.0), (0.83, 1.0), (0.67, 0.0)]],
        ),
        (11, 1) => marks(black, &[&[(0.33, 0.0), (0.67, 1.0)], &[(0.33, 1.0), (0.67, 0.0)]]),
        _ => return shapes,
    };
    shapes.push(marked);
    shapes
}
