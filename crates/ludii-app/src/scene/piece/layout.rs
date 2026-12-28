//! Where the pieces of a stack go, so that each can be seen and none leaves its site.
//!
//! Positions are distances from the middle of the site. The lowest piece always comes first.

use ludii_core::maths;

use super::super::shape::{Pos, pos};

/// How far a picture reaches from its middle: its top left and bottom right corners.
pub(super) type Reach = (Pos, Pos);

/// How much of a site its stack can fill.
const FILL: f32 = 0.95;
/// How small the pieces of a column get before they come closer together instead.
const SMALLEST: f32 = 0.7;
/// The least that is seen of each piece in a column, compared with the room of its site.
const RIM: f32 = 0.09;
/// How far apart the pieces in a ring are, compared with their size.
const GAP: f32 = 1.06;
/// How far apart small pieces in rows are, compared with their size.
const WIDE_GAP: f32 = 1.5;

/// Where a piece goes, and how many times its normal size it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Slot {
    pub(super) at: Pos,
    pub(super) scale: f32,
}

/// Pieces that change their size in the same way.
pub(super) fn alike(places: impl IntoIterator<Item = Pos>, scale: f32) -> Vec<Slot> {
    places.into_iter().map(|at| Slot { at, scale }).collect()
}

/// How wide and how high the largest of some pictures are.
fn largest(pieces: &[Reach]) -> Pos {
    let sizes = pieces.iter().map(|(low, high)| pos(high.x - low.x, high.y - low.y));
    sizes.fold(pos(0.01, 0.01), |a, b| pos(a.x.max(b.x), a.y.max(b.y)))
}

/// One piece above the other, each a step higher than the one below, which shows under it. The
/// pieces get smaller and closer together until the column fits into the room.
pub(super) fn column(pieces: &[Reach], step: f32, room: Pos) -> Vec<Slot> {
    let steps = pieces.len().saturating_sub(1).max(1) as f32;
    let (across, down) = (2.0 * FILL * room.x, 2.0 * FILL * room.y);
    let (low, high) = ends(&rising(pieces, 1.0, 0.0), pieces, 1.0);
    let height = (high - low).max(0.01);
    let scale = (down / (height + steps * step))
        .max(SMALLEST)
        .min((down - steps * RIM * room.y) / height)
        .min(across / largest(pieces).x)
        .clamp(0.1, 1.0);
    let step = step.min((down - height * scale) / steps).max(0.0);
    let ys = rising(pieces, scale, step);
    let (low, high) = ends(&ys, pieces, scale);
    let middle = (low + high) / 2.0;
    alike(ys.iter().map(|y| pos(0.0, y - middle)), scale)
}

/// How far down each piece of a column is. A piece under a larger one sticks out below it.
fn rising(pieces: &[Reach], scale: f32, step: f32) -> Vec<f32> {
    let (mut at, mut lowest) = (-step, f32::NEG_INFINITY);
    let mut ys: Vec<f32> = vec![];
    for (_, high) in pieces.iter().rev() {
        at = (at + step).max(lowest + step - high.y * scale);
        lowest = at + high.y * scale;
        ys.push(at);
    }
    ys.reverse();
    ys
}

/// Where the highest and the lowest part of a column are.
fn ends(ys: &[f32], pieces: &[Reach], scale: f32) -> (f32, f32) {
    let ends = ys.iter().zip(pieces);
    let ends = ends.map(|(y, (low, high))| (y + low.y * scale, y + high.y * scale));
    ends.reduce(|a, b| (a.0.min(b.0), a.1.max(b.1))).unwrap_or((0.0, 0.0))
}

/// Up to four pieces, each in a corner of its own that lies `half` to the side of the middle.
pub(super) fn corners(pieces: &[Reach], half: f32, room: Pos) -> Vec<Slot> {
    const CORNERS: [(f32, f32); 4] = [(1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)];
    let half = half.min(room.x / 2.0).min(room.y / 2.0);
    let places = CORNERS.iter().take(pieces.len()).map(|(x, y)| pos(x * half, y * half));
    alike(places, beside(pieces, half, room))
}

/// Two pieces next to each other.
pub(super) fn pair(pieces: &[Reach], half: f32, room: Pos) -> Vec<Slot> {
    let half = half.min(room.x / 2.0);
    alike([pos(half, 0.0), pos(-half, 0.0)], beside(pieces, half, room))
}

/// How large pieces can be whose middles are `half` to the side of that of their site.
fn beside(pieces: &[Reach], half: f32, room: Pos) -> f32 {
    let size = largest(pieces);
    let fits = |room: f32, size: f32| (room - half).max(0.0) * 2.0 / size;
    fits(room.x, size.x).min(fits(room.y, size.y)).clamp(0.1, 1.0)
}

/// Rows of pieces from the bottom to the top. At least the part `seen` of the width and height of
/// each stays free of its neighbours. Small pieces shrink less than large ones, but stay smaller.
pub(super) fn rows(pieces: &[Reach], seen: Pos, room: Pos) -> Vec<Slot> {
    let count = pieces.len().max(1);
    let size = largest(pieces);
    let (across, down) = (2.0 * FILL * room.x, 2.0 * FILL * room.y);
    let rows = |columns: usize| count.div_ceil(columns);
    let fits = |columns: usize| {
        let wide = (1.0 + (columns - 1) as f32 * seen.x) * size.x;
        let high = (1.0 + (rows(columns) - 1) as f32 * seen.y) * size.y;
        (across / wide).min(down / high).min(1.0)
    };
    let uneven = |columns: usize| columns.abs_diff(rows(columns));
    let better =
        |a: &usize, b: &usize| fits(*a).total_cmp(&fits(*b)).then(uneven(*b).cmp(&uneven(*a)));
    let columns = (1..=count).max_by(better).unwrap_or(1);
    let (scale, rows) = (fits(columns), rows(columns));
    let step = |size: f32, all: f32, number: usize| {
        (size * scale * WIDE_GAP).min((all - size * scale) / (number.max(2) - 1) as f32)
    };
    let step = pos(step(size.x, across, columns), step(size.y, down, rows));
    let slot = |(index, (low, high)): (usize, &Reach)| {
        let (row, column) = (index / columns, index % columns);
        let in_row = columns.min(count - row * columns);
        let at = pos(
            ((in_row - 1) as f32 / 2.0 - column as f32) * step.x,
            ((rows - 1) as f32 / 2.0 - row as f32) * step.y,
        );
        let part = ((high.x - low.x) / size.x).max((high.y - low.y) / size.y).max(0.01);
        Slot { at, scale: (scale / part.sqrt()).min(1.0) }
    };
    pieces.iter().enumerate().map(slot).collect()
}

/// A ring of pieces `around` the middle, and further out if they need more room there.
pub(super) fn ring(pieces: &[Reach], around: f32, room: Pos) -> Vec<Slot> {
    let size = largest(pieces);
    let (count, size) = (pieces.len().max(1) as f32, size.x.max(size.y));
    let room = FILL * room.x.min(room.y);
    let apart = count * size * GAP / std::f32::consts::TAU;
    let around = around.max(apart.min(room - size / 2.0));
    let scale = (room / (around + size / 2.0)).clamp(0.1, 1.0);
    let place = |index: usize| {
        let turn = std::f64::consts::TAU * index as f64 / f64::from(count);
        let away = around * scale;
        pos(away * maths::cos(turn) as f32, away * maths::sin(turn) as f32)
    };
    alike((0..pieces.len()).map(place), scale)
}

/// A row of pieces that are partly on top of each other, squeezed if it is too wide for its site.
pub(super) fn fan(pieces: &[Reach], along: &[f32], room: Pos) -> Vec<Slot> {
    let size = largest(pieces);
    let across = 2.0 * FILL * room.x;
    let low = along.iter().copied().fold(f32::INFINITY, f32::min);
    let high = along.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    if high.max(-low) + size.x / 2.0 <= room.x {
        return alike(along.iter().map(|&x| pos(x, 0.0)), 1.0);
    }
    let scale = (SMALLEST * across / size.x).clamp(0.1, 1.0);
    let squeezed = ((across - size.x * scale) / (high - low).max(0.01)).clamp(0.0, 1.0);
    let middle = (low + high) / 2.0;
    alike(along.iter().map(|x| pos((x - middle) * squeezed, 0.0)), scale)
}

/// The same pieces, all smaller and closer to the middle if some would reach out of a site. Up to
/// half their size is taken away.
pub(super) fn within(
    pieces: &[Reach],
    slots: Vec<Slot>,
    is_inside: impl Fn(Pos) -> bool,
) -> Vec<Slot> {
    /// How much of a picture has to be inside. Most have round corners.
    const PART: f32 = 0.8;
    /// In how many steps the size gets down to nothing.
    const STEPS: u8 = 20;
    let corners: Vec<Pos> = slots
        .iter()
        .zip(pieces)
        .flat_map(|(slot, &(low, high))| {
            let corners = [low, high, pos(low.x, high.y), pos(high.x, low.y)];
            corners.map(|p| slot.at.moved(p.x * slot.scale * PART, p.y * slot.scale * PART))
        })
        .collect();
    let sizes = (STEPS / 2..=STEPS).rev().map(|size| f32::from(size) / f32::from(STEPS));
    let fits = |&size: &f32| corners.iter().all(|p| is_inside(pos(p.x * size, p.y * size)));
    let size = sizes.clone().find(fits).unwrap_or(0.5);
    let smaller =
        |slot: Slot| Slot { at: pos(slot.at.x * size, slot.at.y * size), scale: slot.scale * size };
    slots.into_iter().map(smaller).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROOM: Pos = Pos { x: 10.0, y: 10.0 };

    /// The picture of a round piece.
    fn round(radius: f32) -> Reach {
        (pos(-radius, -radius), pos(radius, radius))
    }

    /// The box around every piece of a stack, as its left, top, right and bottom sides.
    fn sides(slots: &[Slot], pieces: &[Reach]) -> [f32; 4] {
        let boxes = slots.iter().zip(pieces).map(|(&Slot { at, scale }, (low, high))| {
            let side = |place: f32, reach: f32| place + reach * scale;
            [side(at.x, low.x), side(at.y, low.y), side(at.x, high.x), side(at.y, high.y)]
        });
        let nothing = [f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY];
        boxes.fold(nothing, |a, b| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])])
    }

    #[test]
    fn every_stack_stays_on_its_site() {
        for (count, radius) in (2..=8).flat_map(|count| [2.0, 5.0, 9.0, 40.0].map(|r| (count, r))) {
            let pieces = vec![round(radius); count];
            let along: Vec<f32> = (0..count).map(|level| level as f32 * 4.0).collect();
            let forms = [
                column(&pieces, 4.0, ROOM),
                rows(&pieces, pos(1.0, 0.5), ROOM),
                rows(&pieces, pos(0.7, 0.7), ROOM),
                corners(&pieces[..count.min(4)], 5.0, ROOM),
                pair(&pieces[..2], 5.0, ROOM),
                fan(&pieces, &along, ROOM),
                ring(&pieces, 7.0, ROOM),
            ];
            for (form, slots) in forms.iter().enumerate() {
                let sides = sides(slots, &pieces);
                let fits = sides.iter().all(|side| side.abs() < 10.01);
                assert!(fits, "{count} of {radius} in form {form}: {sides:?}");
            }
        }
    }

    #[test]
    fn a_stack_fits_into_a_site_of_any_form() {
        let pieces = [round(4.0); 9];
        // A triangle that points up, and a site of the usual form.
        let triangle = |p: Pos| p.y < 5.0 && p.y > 2.0 * p.x.abs() - 10.0;
        let square = |p: Pos| p.x.abs() < 10.0 && p.y.abs() < 10.0;
        let slots = rows(&pieces, pos(0.7, 0.7), ROOM);
        assert_eq!(within(&pieces, slots.clone(), square), slots);
        let smaller = within(&pieces, slots.clone(), triangle);
        assert!(smaller[0].scale < slots[0].scale);
        assert!(smaller.iter().all(|slot| triangle(slot.at)), "{smaller:?}");
        // One that is far too narrow does not make pieces vanish.
        let least = within(&pieces, slots.clone(), |p| p.x.abs() < 0.1);
        assert_eq!(least[0].scale, slots[0].scale / 2.0);
    }

    #[test]
    fn each_piece_of_a_column_shows_under_the_next() {
        for count in 2..=8 {
            let pieces = vec![round(9.0); count];
            let slots = column(&pieces, 4.0, ROOM);
            assert!(slots.windows(2).all(|two| two[0].at.y - two[1].at.y > 0.89), "{slots:?}");
        }
        // A small one sticks out from under a large one.
        let pieces = [round(3.0), round(8.0)];
        let slots = column(&pieces, 4.0, ROOM);
        let [small, large] = [0, 1].map(|at| slots[at].at.y + pieces[at].1.y * slots[at].scale);
        assert!(small > large + 0.9, "{small} {large}");
    }

    #[test]
    fn small_pieces_keep_their_size_and_their_step() {
        let slots = column(&[round(3.0); 3], 4.0, ROOM);
        assert_eq!(slots, alike([4.0, 0.0, -4.0].map(|y| pos(0.0, y)), 1.0));
        let slots = corners(&[round(4.0); 3], 5.0, ROOM);
        assert_eq!(slots, alike([pos(5.0, 5.0), pos(-5.0, 5.0), pos(5.0, -5.0)], 1.0));
    }

    #[test]
    fn rows_use_the_form_of_their_site() {
        let apart = pos(1.0, 1.0);
        let wide = rows(&[round(5.0); 6], apart, pos(30.0, 10.0));
        let ys: Vec<f32> = wide.iter().map(|slot| slot.at.y).collect();
        assert!(ys[..3].iter().all(|&y| y > 0.0) && ys[3..].iter().all(|&y| y < 0.0), "{ys:?}");
        // The last row is in the middle.
        let five = rows(&[round(5.0); 5], apart, ROOM);
        assert!((five[3].at.x + five[4].at.x).abs() < 0.001, "{five:?}");
    }

    #[test]
    fn small_pieces_in_rows_stay_the_smallest() {
        let sizes = [9.0, 6.0, 3.0, 9.0, 6.0, 3.0, 9.0];
        let slots = rows(&sizes.map(round), pos(0.7, 0.7), ROOM);
        let [large, middle, small] = [0, 1, 2].map(|at| sizes[at] * slots[at].scale);
        assert!(large > middle * 1.1 && middle > small * 1.1, "{large} {middle} {small}");
        assert!(slots[2].scale > slots[0].scale * 1.5);
    }
}
