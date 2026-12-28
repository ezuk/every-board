//! Small marks on a piece for the numbers that it carries.
//!
//! A round stud at the upper right is for the local state, and a square plate on the foot for the
//! value. The number of pieces on a site has its dark sign at the lower right, and the letters of
//! a kind of piece are at the lower left.

use super::Portrait;
use crate::scene::carried::Told;
use crate::scene::look::Look;
use crate::scene::palette;
use crate::scene::shape::{Ink, Path, Pos, Shape, join, pos};

/// Which of the two numbers of a piece a mark is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Which {
    State,
    Value,
}

/// One number of a piece, with what there is to say about it.
pub(crate) type Mark = (Which, Told);

const CENTRE: Pos = pos(0.0, 0.0);

/// How far from the middle of a site a mark can reach: up to the ring around a piece that can move.
const REACH: f32 = 0.47;

/// The height of a mark with a number, and what each digit after the first adds to its width.
const HEIGHT: f32 = 0.36;
const DIGIT: f32 = 0.16;

/// How wide a mark can be. One with more digits is drawn smaller.
const WIDEST: f32 = 0.7;

/// How large the mark of a state is on a piece with writing, which it has to leave free.
const BESIDE_WRITING: f32 = 0.7;

/// How far two marks next to each other are apart.
const GAP: f32 = 0.02;

/// How round the corners of a plate are.
const ROUND: f32 = 0.06;

/// What is written on a mark, or nothing for a plain one. Not everything there is to say has a mark.
fn text(told: Told) -> Option<String> {
    match told {
        Told::Usual(_) | Told::Site(_) => None,
        Told::Other { alone: true, .. } | Told::Player(_) => Some(String::new()),
        Told::Other { number, .. } => Some(number.to_string()),
    }
}

/// Whether there is a mark for this.
pub(super) fn is_marked(told: Told) -> bool {
    text(told).is_some()
}

/// What marks add to the name of a picture.
pub(crate) fn name_of(marks: &[Mark]) -> String {
    let part = |(which, told): &Mark| {
        let which = if *which == Which::State { "state" } else { "value" };
        format!("/{which} {}", text(*told).unwrap_or_default())
    };
    marks.iter().map(part).collect()
}

/// Marks in the upper corners of a picture that is no single piece.
pub(crate) fn beside(look: &Look, marks: &[Mark]) -> Vec<Shape> {
    let is_shared = marks.len() > 1;
    // Each has a half of its own if there are two.
    let widest = if is_shared { REACH - GAP } else { WIDEST };
    let placed = |&(which, told): &Mark| {
        let side = if which == Which::State { 1.0 } else { -1.0 };
        let shapes = shapes(look, (which, told));
        let half = half(&shapes);
        let scale = (widest / 2.0 / half.x.max(0.01)).min(1.0);
        let half = pos(half.x * scale, half.y * scale);
        let mut at = in_corner(pos(REACH * side, -REACH), half);
        if is_shared {
            at.x = at.x.abs().max(half.x + GAP / 2.0) * side;
        }
        shapes.into_iter().map(move |shape| shape.placed(at, scale, 0.0))
    };
    marks.iter().flat_map(placed).collect()
}

/// Puts marks on a piece. They are as large on a small picture as on a large one.
pub(super) fn add(portrait: &mut Portrait, look: &Look, marks: &[Mark]) {
    let size = portrait.size.max(0.1);
    let writing = portrait.shapes.iter().filter(|shape| matches!(shape, Shape::Text { .. }));
    let writing: Vec<_> =
        writing.filter_map(|text| text.placed(CENTRE, size, 0.0).bounds()).collect();
    let placed = |&(which, told): &Mark| {
        let shapes = shapes(look, (which, told));
        let half = half(&shapes);
        let (at, scale) = if which == Which::State && !writing.is_empty() {
            let half = pos(half.x * BESIDE_WRITING, half.y * BESIDE_WRITING);
            (free_corner(&writing, half), BESIDE_WRITING)
        } else {
            let way = if which == Which::State { pos(1.0, -1.0) } else { pos(0.0, 1.0) };
            let near = rim(&portrait.shapes, way);
            room(which, pos(near.x * size, near.y * size), half, marks.len() > 1)
        };
        let at = pos(at.x / size, at.y / size);
        shapes.into_iter().map(move |shape| shape.placed(at, scale / size, 0.0))
    };
    let marks: Vec<Shape> = marks.iter().flat_map(placed).collect();
    portrait.shapes.extend(marks);
}

/// The middle of a mark in the corner of a piece where it hides the least of what is written there.
fn free_corner(writing: &[(Pos, Pos)], half: Pos) -> Pos {
    // The sign for the number of pieces is at the lower right.
    const CORNERS: [(f32, f32); 4] = [(1.0, -1.0), (-1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)];
    let shared = |low: f32, high: f32, at: f32, half: f32| {
        (high.min(at + half) - low.max(at - half)).max(0.0)
    };
    let hidden = |at: Pos| -> f32 {
        let boxes = writing.iter().map(|&(low, high)| {
            shared(low.x, high.x, at.x, half.x) * shared(low.y, high.y, at.y, half.y)
        });
        boxes.sum()
    };
    let corners = CORNERS.map(|(x, y)| in_corner(pos(REACH * x, REACH * y), half));
    let best = corners.into_iter().min_by(|&a, &b| hidden(a).total_cmp(&hidden(b)));
    best.unwrap_or(corners[0])
}

/// Where the middle of a mark goes that belongs near some place of a piece, and how much smaller it
/// gets if it is long. Two of them share the piece: the state has the upper half, the value the
/// lower one.
fn room(which: Which, near: Pos, half: Pos, is_shared: bool) -> (Pos, f32) {
    let at = |scale: f32| {
        let half = pos(half.x * scale, half.y * scale);
        let apart = if is_shared { half.y } else { 0.0 };
        match which {
            Which::State => in_corner(pos(near.x, near.y.min(-apart)), half),
            Which::Value => on_foot(pos(near.x, near.y.max(apart)), half),
        }
    };
    let is_free = |&scale: &f32| {
        let is_apart = !is_shared || at(scale).y.abs() >= half.y * scale - 0.001;
        is_apart && half.x * scale <= WIDEST / 2.0
    };
    let scales = (3u8..=10).rev().map(|tenths| f32::from(tenths) / 10.0);
    let scale = scales.into_iter().find(is_free).unwrap_or(0.3);
    (at(scale), scale)
}

/// Half the width and height of a mark around the middle.
fn half(shapes: &[Shape]) -> Pos {
    let bounds = shapes.iter().filter_map(Shape::bounds).reduce(join);
    bounds.map_or(pos(0.0, 0.0), |(_, high)| high)
}

/// The middle of a mark in an upper corner, near some place and within reach.
fn in_corner(near: Pos, half: Pos) -> Pos {
    let more = (half.x - half.y).max(0.0) * near.x.signum();
    // The middle of its outer end.
    let end = pos(near.x + more, near.y);
    let middle = pos(0.0, 0.0);
    let end = middle.towards(end, ((REACH - half.y) / end.distance(middle).max(0.01)).min(1.0));
    pos(end.x - more, end.y)
}

/// The middle of a mark at the foot of a piece, near some place and with its corners within reach.
fn on_foot(near: Pos, half: Pos) -> Pos {
    let (across, down) = (near.x.abs() + half.x - ROUND, half.y - ROUND);
    let reach = REACH - ROUND;
    let lowest = (reach * reach - across * across).max(0.0).sqrt() - down;
    pos(near.x, near.y.min(lowest.max(0.0)))
}

/// A mark around the middle, as large as it is on a piece that fills its site.
fn shapes(look: &Look, (which, told): Mark) -> Vec<Shape> {
    let Some(text) = text(told) else { return vec![] };
    let middle = pos(0.0, 0.0);
    let circle = |radius: f32| Path::circle(middle, radius);
    if let Told::Player(player) = told {
        return vec![
            Shape::filled(circle(0.16), palette::IVORY).edged(palette::EDGE, 0.03),
            Shape::filled(circle(0.1), look.players.colour(player)).edged(palette::EDGE, 0.03),
        ];
    }
    if text.is_empty() {
        let dot = |radius: f32| match which {
            Which::State => circle(radius),
            Which::Value => Path::rectangle(pos(-radius, -radius), radius * 2.0, radius * 2.0),
        };
        // Dark in a pale rim, so that it is seen on every colour of piece.
        return vec![
            Shape::filled(dot(0.13), palette::IVORY).edged(palette::EDGE, 0.03),
            Shape::filled(dot(0.08), palette::EDGE),
        ];
    }
    let width = HEIGHT + DIGIT * (text.chars().count() - 1) as f32;
    let round = if which == Which::State { HEIGHT / 2.0 } else { ROUND };
    let plate = Path::rounded(pos(-width / 2.0, -HEIGHT / 2.0), width, HEIGHT, round);
    let ink = palette::EDGE.into();
    vec![
        Shape::filled(plate, palette::IVORY).edged(palette::EDGE, 0.03),
        Shape::Text { text, at: middle, size: 0.3, ink, rim: None, bold: true },
    ]
}

/// Where the outline of a piece is, on the way to a corner or side of the square around it.
fn rim(shapes: &[Shape], way: Pos) -> Pos {
    const STEPS: u8 = 16;
    let solid = |shape: &Shape| match shape {
        Shape::Path { path, fill: Some(Ink::Colour(fill)), .. } if fill.alpha >= 128 => {
            Some((path.clone(), shape.bounds()?))
        }
        _ => None,
    };
    let solid: Vec<_> = shapes.iter().filter_map(solid).collect();
    let bounds = solid.iter().map(|(_, bounds)| *bounds).reduce(join);
    let Some((low, high)) = bounds else { return pos(REACH * way.x, REACH * way.y) };
    let middle = low.towards(high, 0.5);
    let corner = middle.moved((high.x - middle.x) * way.x, (high.y - middle.y) * way.y);
    let is_inside = |&at: &Pos| solid.iter().any(|(path, _)| path.contains(at));
    let mut ways =
        (0..=STEPS).map(|step| corner.towards(middle, f32::from(step) / f32::from(STEPS)));
    let at = ways.find(is_inside).unwrap_or_else(|| corner.towards(middle, 0.3));
    // A little outside, so that it covers less of the piece and still touches it.
    at.towards(corner, (0.1 / at.distance(corner).max(0.1)).min(1.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    const MANY: Told = Told::Other { number: 7, usual: 0, alone: false };

    fn far(shapes: &[Shape]) -> f32 {
        let corners = shapes.iter().filter_map(Shape::bounds);
        corners.fold(0.0, |far, (low, high)| far.max(-low.y).max(high.x).max(-low.x))
    }

    #[test]
    fn a_mark_stays_inside_the_ring_around_a_piece() {
        let numbers =
            [1, 12, 345, i32::MAX].map(|number| Told::Other { number, usual: 0, alone: false });
        for told in numbers.into_iter().chain([Told::Player(1)]) {
            for which in [Which::State, Which::Value] {
                let marks = beside(&Look::default(), &[(which, told)]);
                assert!(far(&marks) <= REACH + 0.001, "{told:?}: {}", far(&marks));
            }
        }
    }

    #[test]
    fn two_marks_beside_each_other_do_not_touch() {
        for number in [1, 12, 345, 6789] {
            let told = Told::Other { number, usual: 0, alone: false };
            let marks = beside(&Look::default(), &[(Which::State, told), (Which::Value, told)]);
            let (state, value) = (marks[0].bounds().unwrap(), marks[2].bounds().unwrap());
            assert!(value.1.x < state.0.x, "{number}: {value:?} {state:?}");
            assert!(far(&marks) <= REACH + 0.001, "{number}: {}", far(&marks));
        }
    }

    #[test]
    fn a_plate_leaves_the_upper_half_of_a_piece_free() {
        let disc = Shape::filled(Path::circle(pos(0.0, 0.0), 0.4), palette::IVORY);
        for number in [1, 12, 345] {
            let mut portrait = Portrait { shapes: vec![disc.clone()], size: 1.0 };
            let told = Told::Other { number, usual: 0, alone: false };
            add(&mut portrait, &Look::default(), &[(Which::Value, told)]);
            let (low, high) = portrait.shapes[1].bounds().expect("a plate");
            assert!(low.y > -0.05, "{number}: {low:?}");
            let corner = pos(high.x - ROUND, high.y - ROUND);
            assert!(corner.distance(pos(0.0, 0.0)) <= REACH - ROUND + 0.001, "{number}: {high:?}");
            assert!((low.x + high.x).abs() < 0.001, "{number}: {low:?} {high:?}");
        }
    }

    #[test]
    fn a_stud_leaves_the_writing_on_a_piece_free() {
        let tile = Shape::filled(Path::rectangle(pos(-0.35, -0.45), 0.7, 0.9), palette::IVORY);
        // One character above the other, as on a shogi piece.
        let character = Shape::text("\u{98DB}", pos(0.0, -0.18), 0.28, palette::EDGE);
        let mut portrait = Portrait { shapes: vec![tile, character.clone()], size: 0.9 };
        add(&mut portrait, &Look::default(), &[(Which::State, MANY)]);
        let (low, high) = portrait.shapes[2].bounds().expect("a stud");
        assert!(high.x > 0.35 && low.y > -0.5, "{low:?} {high:?}");
        let (_, right) = character.bounds().expect("a character");
        assert!(low.x > right.x, "{low:?} {right:?}");
    }

    #[test]
    fn a_stud_goes_to_a_corner_without_writing() {
        let tile = Shape::filled(Path::rectangle(pos(-0.5, -0.5), 1.0, 1.0), palette::IVORY);
        // A long number along the top, and a name in the lower left corner.
        let top = Shape::text("6000", pos(0.0, -0.35), 0.3, palette::EDGE);
        let foot = Shape::text("AB", pos(-0.3, 0.35), 0.3, palette::EDGE);
        let mut portrait = Portrait { shapes: vec![tile, top, foot], size: 1.0 };
        add(&mut portrait, &Look::default(), &[(Which::State, MANY)]);
        let (low, _) = portrait.shapes[3].bounds().expect("a stud");
        assert!(low.x > 0.0 && low.y > 0.0, "{low:?}");
    }

    #[test]
    fn a_state_and_a_value_leave_each_other_free() {
        let disc = |radius: f32| Shape::filled(Path::circle(pos(0.0, 0.0), radius), palette::IVORY);
        for radius in [0.1, 0.25, 0.45] {
            for number in [1, 12, 345, 6789] {
                let told = Told::Other { number, usual: 0, alone: false };
                let mut portrait = Portrait { shapes: vec![disc(radius)], size: 1.0 };
                let marks = [(Which::State, told), (Which::Value, told)];
                add(&mut portrait, &Look::default(), &marks);
                let bounds = |index: usize| portrait.shapes[index].bounds().expect("a mark");
                let (state, value) = (bounds(1), bounds(3));
                assert!(
                    state.1.y <= value.0.y + 0.002,
                    "{number} on {radius}: {state:?} {value:?}"
                );
                for (low, high) in [state, value] {
                    assert!(high.x - low.x <= WIDEST + 0.001, "{number} on {radius}");
                    assert!(high.y - low.y > 0.25, "{number} on {radius} is too small");
                }
            }
        }
    }

    #[test]
    fn a_mark_is_on_the_rim_of_what_can_be_seen_and_as_large_on_every_piece() {
        let disc = Shape::filled(Path::circle(pos(0.0, 0.0), 0.2), palette::IVORY);
        let clear = Shape::filled(Path::circle(pos(0.0, 0.0), 0.5), palette::IVORY.faded(1));
        let mark = |shapes: Vec<Shape>, size: f32| {
            let plain = shapes.len();
            let mut portrait = Portrait { shapes, size };
            add(&mut portrait, &Look::default(), &[(Which::State, MANY)]);
            let (low, high) = portrait.shapes[plain].bounds().expect("a plate");
            (low.towards(high, 0.5), (high.x - low.x) * size)
        };
        let (at, wide) = mark(vec![disc.clone()], 1.0);
        assert!((0.1..0.2).contains(&at.x) && (-0.2..-0.1).contains(&at.y), "{at:?}");
        assert_eq!(mark(vec![clear, disc.clone()], 1.0).0, at);
        assert!((mark(vec![disc], 0.5).1 - wide).abs() < 0.001);
    }
}
