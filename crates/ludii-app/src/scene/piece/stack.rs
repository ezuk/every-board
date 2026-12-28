//! Which pieces of a stack are drawn, and the numbers written over them.

use std::collections::BTreeMap;

use ludii_core::equipment::Component;
use ludii_core::site::SiteType;

use super::super::seen::{Seen, Sight};
use super::super::shape::{Pos, Shape, is_between, join, pos};
use super::layout::{self, Reach, Slot};
use super::{
    Drawings, Portrait, Site, Sprite, badge, large, look_at, marked, number_width, sprite,
};
use crate::scene::look::{Stack, StackShape, Subject};

/// How many pieces of a column are drawn.
const COLUMN: usize = 8;
/// Up to how many pieces of a column can be counted at a glance.
const GLANCE: usize = 5;
/// How many pieces are drawn that lie next to each other or inside one another.
const SPREAD: usize = 16;
/// How many pieces are in one column of a backgammon point, if the author does not say.
const POINT: usize = 5;
/// How far each level is above the one below, compared with the radius of a site.
const STEP: f32 = 0.4;
/// How far the pieces on a backgammon point are apart, in steps.
const APART: f32 = 4.8;
/// How many times larger a piece is that covers another one because of its size.
const LARGER: f32 = 1.25;

/// A piece and its level.
type Level = (usize, Seen);

/// The pieces on one site from the lowest to the highest, and the number written over them.
pub(super) fn on_site(
    sight: &Sight<'_>,
    drawings: &mut Drawings<'_>,
    place: &Site<'_>,
) -> Vec<Sprite> {
    let levels: Vec<Level> = sight.levels(place.kind, place.site).collect();
    let Some(&(_, highest)) = levels.last() else { return vec![] };
    let mut stack = asked(sight, drawings, place, highest);
    if stack.is_nested() {
        stack.shape = StackShape::None;
    }
    let is_pile = is_pile(stack.shape, place.container > 0);
    let mut sprites = pieces(sight, drawings, place, &levels, stack, is_pile);
    sprites.extend(number(sight, drawings, place, &levels, stack.shape, is_pile, &sprites));
    sprites
}

/// The pieces of a stack that are drawn, each where it can be seen.
fn pieces(
    sight: &Sight<'_>,
    drawings: &mut Drawings<'_>,
    place: &Site<'_>,
    levels: &[Level],
    stack: Stack,
    is_pile: bool,
) -> Vec<Sprite> {
    let covers = |piece| look_at(sight, piece).is_some_and(large::covers_cells);
    let tiles = levels.iter().filter(|(_, piece)| covers(*piece)).count();
    // On the board a piece of several cells stays where it is, and so does a tile under others.
    let is_fixed = |level: usize, piece| {
        let is_large = look_at(sight, piece).is_some_and(Component::is_large);
        place.container == 0 && (is_large || level == 0 && tiles == 1 && covers(piece))
    };
    let (mut sprites, mut loose) = (vec![], vec![]);
    for (level, piece) in chosen(levels, most(stack, is_pile)) {
        let sprite = sprite(sight, drawings, place, piece, level, place.at);
        if is_fixed(level, piece) { sprites.push(sprite) } else { loose.push(sprite) }
    }
    let shape = if is_pile { StackShape::Default } else { stack.shape };
    if shape == StackShape::None {
        nest(drawings, place, &mut loose);
    } else if loose.len() > 1 {
        let reaches: Vec<Reach> = loose.iter().map(|sprite| reach(drawings, sprite)).collect();
        let slots = arranged(sight, place, Stack { shape, ..stack }, &reaches);
        // These lines go over the board.
        let is_line = matches!(shape, StackShape::Backgammon | StackShape::TowardsCenter);
        let slots = if is_line { slots } else { inside(place, &reaches, slots) };
        loose.iter_mut().zip(slots).for_each(|(sprite, slot)| put(sprite, place, slot));
    }
    sprites.extend(loose);
    sprites.sort_by_key(|sprite| sprite.level);
    sprites
}

/// Puts a piece where it goes on its site.
fn put(sprite: &mut Sprite, place: &Site<'_>, slot: Slot) {
    sprite.at = place.at.moved(slot.at.x, slot.at.y);
    sprite.size *= slot.scale;
}

/// The number over a stack: how many pieces its site counts, or else how many levels it has if the
/// `sprites` leave some of them out or are too many to count.
fn number(
    sight: &Sight<'_>,
    drawings: &mut Drawings<'_>,
    place: &Site<'_>,
    levels: &[Level],
    shape: StackShape,
    is_pile: bool,
    sprites: &[Sprite],
) -> Option<Sprite> {
    let (height, &(top, highest)) = (levels.len(), levels.last()?);
    if look_at(sight, highest).is_some_and(Component::is_die) {
        return None;
    }
    let is_column = is_pile || is_upright(shape);
    let is_told = height > 1 && (is_pile || shape == StackShape::DefaultAndCount)
        || height > sprites.len()
        || height > GLANCE && is_column
        || sprites.iter().any(Sprite::is_covered);
    let text = match sight.count(place.kind, place.site) {
        None => "?".to_owned(),
        Some(count) if count > 1 => count.to_string(),
        Some(_) if shape == StackShape::CountColoured && height > 1 => {
            return Some(by_player(sight, drawings, place, levels));
        }
        Some(_) if is_told => height.to_string(),
        Some(_) => return None,
    };
    let (right, down) = match place.kind {
        // Beside the middle of a line it would be on another site.
        SiteType::Edge => (0.0, 0.0),
        _ => {
            let (has_state, has_value) = marked(sight, drawings, place, highest);
            // The rims of a column are in its lower part.
            let is_high = is_column && !is_pile && height > 1;
            // The upper left corner is free of marks.
            match if is_high { has_state } else { has_value } {
                true => (-0.6, -0.6),
                false => (0.6, if is_high { -0.6 } else { 0.6 }),
            }
        }
    };
    let room = room(place);
    let radius = place.frame.radius.min(room.x).min(room.y);
    let at = place.at.moved(radius * right, radius * down);
    Some(badge(drawings, text, top, at, radius))
}

/// Puts pieces that lie on one another where each can be seen. One under a clearly larger piece
/// stays there unseen, as it would on a table.
fn nest(drawings: &Drawings<'_>, place: &Site<'_>, sprites: &mut [Sprite]) {
    let lids: Vec<usize> = sprites.iter().map(|below| lid(drawings, sprites, below)).collect();
    sprites.iter_mut().zip(lids).for_each(|(sprite, lid)| sprite.lid = lid);
    let open: Vec<&Sprite> = sprites.iter().filter(|sprite| !sprite.is_covered()).collect();
    let is_hidden = |(index, below): (usize, &&Sprite)| {
        let above = &open[index + 1..];
        !above.is_empty() && !peeks_out(drawings, below, above)
    };
    if !open.iter().enumerate().any(is_hidden) {
        return;
    }
    let reaches: Vec<Reach> = open.iter().map(|sprite| reach(drawings, sprite)).collect();
    // What is written on them stays free.
    let slots = inside(place, &reaches, layout::rows(&reaches, pos(1.0, 0.5), room(place)));
    let mut slots: BTreeMap<usize, Slot> =
        open.iter().map(|sprite| sprite.level).zip(slots).collect();
    // A larger piece takes those under it along.
    for sprite in sprites.iter_mut().rev() {
        let level = if sprite.is_covered() { sprite.lid } else { sprite.level };
        let Some(&slot) = slots.get(&level) else { continue };
        slots.insert(sprite.level, slot);
        put(sprite, place, slot);
    }
}

/// The highest level with a clearly larger piece that would hide this one, or 0.
fn lid(drawings: &Drawings<'_>, sprites: &[Sprite], below: &Sprite) -> usize {
    let size = |sprite: &Sprite| {
        let (low, high) = reach(drawings, sprite);
        (high.x - low.x).max(high.y - low.y)
    };
    let least = size(below) * LARGER;
    let hides = |above: &&Sprite| size(above) >= least && !peeks_out(drawings, below, &[*above]);
    sprites.iter().rev().find(hides).map_or(0, |sprite| sprite.level)
}

/// How the author wants stacks on a site to look.
fn asked(sight: &Sight<'_>, drawings: &Drawings<'_>, place: &Site<'_>, highest: Seen) -> Stack {
    let holder = sight.game.equipment.containers.get(place.container);
    drawings.look.pieces.stack(&Subject {
        owner: holder.map_or(0, |container| container.owner),
        name: holder.map_or("", |container| container.name.as_str()),
        container: place.container,
        state: highest.state.unwrap_or(-1),
        value: highest.value.unwrap_or(-1),
        site: Some((place.kind, place.site)),
    })
}

/// Whether the levels go up from the site.
fn is_upright(shape: StackShape) -> bool {
    matches!(shape, StackShape::Default | StackShape::Reverse | StackShape::DefaultAndCount)
}

/// Whether a stack is shown by one piece of each kind in it, and by its height.
fn is_pile(shape: StackShape, beside_board: bool) -> bool {
    match shape {
        StackShape::Count | StackShape::CountColoured => true,
        StackShape::None | StackShape::Ground | StackShape::GroundDynamic | StackShape::Ring => {
            false
        }
        // There is no room for the others beside the board.
        _ => beside_board,
    }
}

/// How many pieces of a stack are drawn, and whether equal ones are drawn only once.
fn most(stack: Stack, is_pile: bool) -> (usize, bool) {
    match stack.shape {
        _ if is_pile => (COLUMN, true),
        StackShape::None => (SPREAD, true),
        StackShape::Default | StackShape::Reverse | StackShape::DefaultAndCount => (COLUMN, false),
        StackShape::Backgammon => (stack.limit.unwrap_or(POINT) * 3, false),
        _ => (SPREAD, false),
    }
}

/// The pieces of a stack that are drawn: the highest one of each kind, and then the highest others.
fn chosen(levels: &[Level], (most, once): (usize, bool)) -> Vec<Level> {
    let (mut kinds, mut others) = (Vec::<Level>::new(), vec![]);
    for &(level, piece) in levels.iter().rev() {
        let is_known = kinds.iter().any(|&(_, other)| other == piece);
        let group = if is_known { &mut others } else { &mut kinds };
        if group.len() < most {
            group.push((level, piece));
        }
    }
    if !once {
        kinds.extend(others);
    }
    kinds.truncate(most);
    kinds.sort_by_key(|&(level, _)| level);
    kinds
}

/// Where the pieces of a stack go.
fn arranged(sight: &Sight<'_>, place: &Site<'_>, stack: Stack, pieces: &[Reach]) -> Vec<Slot> {
    let (count, room) = (pieces.len(), room(place));
    let spaced = place.frame.radius * stack.scale;
    let step = spaced * STEP;
    let number = |level: usize| level as f32;
    match stack.shape {
        // These stay on one another, or `nest` spreads them.
        StackShape::None => vec![],
        StackShape::Default
        | StackShape::Reverse
        | StackShape::DefaultAndCount
        | StackShape::Count
        | StackShape::CountColoured => layout::column(pieces, step, room),
        StackShape::GroundDynamic if count == 2 => layout::pair(pieces, spaced / 2.0, room),
        StackShape::Ground | StackShape::GroundDynamic if count <= 4 => {
            layout::corners(pieces, spaced / 2.0, room)
        }
        StackShape::Ground | StackShape::GroundDynamic => {
            layout::rows(pieces, pos(0.75, 0.75), room)
        }
        StackShape::Fan => {
            let along: Vec<f32> = (0..count).map(|level| number(level) * step).collect();
            layout::fan(pieces, &along, room)
        }
        StackShape::FanAlternating => {
            let side = |level: usize| {
                if level.is_multiple_of(2) { number(level) + 1.0 } else { -number(level) }
            };
            let along: Vec<f32> = (0..count).map(|level| side(level) * step / 2.0).collect();
            layout::fan(pieces, &along, room)
        }
        StackShape::Ring => {
            let radius = if place.kind == SiteType::Cell { room.x.min(room.y) } else { spaced };
            layout::ring(pieces, radius * 0.7, room)
        }
        StackShape::Backgammon => {
            let limit = stack.limit.unwrap_or(POINT);
            let sites = place.frame.sites(place.kind).count();
            let is_far = usize::try_from(place.site).is_ok_and(|site| site >= sites / 2);
            let along = |level: usize| {
                let away = number(level % limit) * step * APART + number(level / limit) * step;
                pos(0.0, if is_far { away } else { -away })
            };
            layout::alike((0..count).map(along), 1.0)
        }
        StackShape::TowardsCenter => towards_middle(sight, place, step * APART, count),
    }
}

/// A line of pieces from a site towards the middle of the board, closer together if they would reach
/// past it. Lines get closer to each other there, so one next to another ends earlier.
fn towards_middle(sight: &Sight<'_>, place: &Site<'_>, step: f32, count: usize) -> Vec<Slot> {
    /// How much of the way a line can take that has another one next to it.
    const SHARED: f32 = 0.6;
    let (low, high) = place.frame.bounds;
    let middle = low.towards(high, 0.5);
    let far = place.at.distance(middle).max(0.01);
    let is_shared = place.frame.sites(place.kind).any(|(site, at)| {
        site != place.site
            && at.distance(place.at) < place.frame.radius * 2.5
            && sight.height(place.kind, site) > 1
    });
    let free = if is_shared { far * SHARED } else { (far - place.frame.radius).max(0.0) };
    let part = step.min(free / count.saturating_sub(1).max(1) as f32) / far;
    let along = |level: usize| {
        let away = part * level as f32;
        pos((middle.x - place.at.x) * away, (middle.y - place.at.y) * away)
    };
    layout::alike((0..count).map(along), 1.0)
}

/// How far a site reaches from its middle, across and down.
fn room(place: &Site<'_>) -> Pos {
    let (at, frame) = (place.at, place.frame);
    let cell = (place.kind == SiteType::Cell).then_some(place.site);
    let outline = cell.and_then(|cell| Some((frame.outline(cell)?, frame.clearance(cell, at)?)));
    let Some((outline, free)) = outline else { return pos(frame.radius, frame.radius) };
    let reach = outline.positions().fold(pos(0.0, 0.0), |reach, p| {
        pos(reach.x.max((p.x - at.x).abs()), reach.y.max((p.y - at.y).abs()))
    });
    let near = |x: f32, y: f32| at.moved(x * reach.x * 0.95, y * reach.y * 0.95);
    let corners = [near(1.0, 1.0), near(-1.0, 1.0), near(1.0, -1.0), near(-1.0, -1.0)];
    // Without corners to fill there is as much room as in the largest circle.
    let is_rectangle = corners.into_iter().all(|corner| outline.contains(corner));
    if is_rectangle { reach } else { pos(free, free) }
}

/// Makes a stack smaller where it would reach over the sides of its cell, whatever form that has.
fn inside(place: &Site<'_>, pieces: &[Reach], slots: Vec<Slot>) -> Vec<Slot> {
    let outline = place.frame.outline(place.site).filter(|_| place.kind == SiteType::Cell);
    match outline.filter(|outline| outline.contains(place.at)) {
        Some(outline) => {
            layout::within(pieces, slots, |p| outline.contains(place.at.moved(p.x, p.y)))
        }
        None => slots,
    }
}

/// Whether some of a picture is seen beside others on the same place, or through a hole in them.
fn peeks_out(drawings: &Drawings<'_>, below: &Sprite, above: &[&Sprite]) -> bool {
    /// How many points across and down are looked at.
    const POINTS: usize = 9;
    let (low, high) = reach(drawings, below);
    let edge = (high.x - low.x).max(high.y - low.y) * 0.02;
    let boxes = above.iter().map(|sprite| reach(drawings, sprite)).reduce(join);
    let is_wider = boxes.is_none_or(|(l, h)| {
        low.x < l.x - edge || low.y < l.y - edge || high.x > h.x + edge || high.y > h.y + edge
    });
    if is_wider {
        return true;
    }
    let along = |from: f32, to: f32, point: usize| {
        from + (to - from) * (point as f32 + 0.5) / POINTS as f32
    };
    let points = (0..POINTS * POINTS).map(|point| {
        pos(along(low.x, high.x, point % POINTS), along(low.y, high.y, point / POINTS))
    });
    let (mut painted, mut free) = (0, 0);
    for point in points.filter(|&point| paints(drawings, below, point)) {
        painted += 1;
        free += usize::from(!above.iter().any(|sprite| paints(drawings, sprite, point)));
    }
    free * 10 > painted
}

/// Whether a picture has a colour at some distance from its middle.
fn paints(drawings: &Drawings<'_>, sprite: &Sprite, at: Pos) -> bool {
    let at = pos(at.x / sprite.size, at.y / sprite.size);
    drawings.shapes(&sprite.drawing).iter().any(|shape| match shape {
        Shape::Path { path, fill: Some(_), .. } => path.contains(at),
        _ => false,
    })
}

/// Whether a piece is painted over a corner or the middle of a box.
pub(super) fn covers(drawings: &Drawings<'_>, sprite: &Sprite, (low, high): (Pos, Pos)) -> bool {
    let places = [low, high, pos(low.x, high.y), pos(high.x, low.y), low.towards(high, 0.5)];
    let is_painted =
        |at: &Pos| paints(drawings, sprite, pos(at.x - sprite.at.x, at.y - sprite.at.y));
    places.iter().any(is_painted)
}

/// How much of a ring around a site lies on its pieces, from 0 to 1. Numbers do not count.
pub(in crate::scene) fn ring_covered(
    drawings: &Drawings<'_>,
    pieces: &[Sprite],
    at: Pos,
    ring: f32,
) -> f32 {
    /// How many places on the ring are looked at.
    const PLACES: usize = 32;
    let places: [Pos; PLACES] =
        std::array::from_fn(|place| at.toward(360.0 * place as f32 / PLACES as f32, ring));
    let mut covered = 0u32;
    for sprite in pieces.iter().filter(|piece| number_width(piece).is_none()) {
        for shape in drawings.shapes(&sprite.drawing) {
            let Shape::Path { path, fill: Some(_), stroke } = shape else { continue };
            // The line around it reaches further out by half of its width.
            let edge = stroke.map_or(0.0, |stroke| stroke.width / 2.0) * sprite.size;
            if covered == u32::MAX {
                return 1.0;
            }
            let lines = path.lines();
            let middle = pos(0.0, 0.0);
            let far = lines.iter().map(|(end, _)| end.distance(middle)).fold(0.0, f32::max);
            for (place, on) in places.iter().enumerate() {
                let away = on.distance(sprite.at);
                if away > far * sprite.size + edge || covered >> place & 1 == 1 {
                    continue;
                }
                let on = on.towards(sprite.at, edge / away.max(edge).max(0.01));
                let on =
                    pos((on.x - sprite.at.x) / sprite.size, (on.y - sprite.at.y) / sprite.size);
                covered |= u32::from(is_between(&lines, on)) << place;
            }
        }
    }
    covered.count_ones() as f32 / PLACES as f32
}

/// The boxes around what is written on pieces, without the numbers of pieces on a site.
pub(in crate::scene) fn writing<'a>(
    drawings: &'a Drawings<'_>,
    pieces: &'a [Sprite],
) -> impl Iterator<Item = (Pos, Pos)> + 'a {
    pieces
        .iter()
        .filter(|piece| number_width(piece).is_none())
        .flat_map(|piece| texts(drawings, piece))
}

/// The boxes around the texts of one picture.
fn texts<'a>(
    drawings: &'a Drawings<'_>,
    piece: &'a Sprite,
) -> impl Iterator<Item = (Pos, Pos)> + 'a {
    let texts = drawings.shapes(&piece.drawing).iter();
    let texts = texts.filter(|shape| matches!(shape, Shape::Text { .. }));
    texts.filter_map(|text| text.placed(piece.at, piece.size, piece.turn).bounds())
}

/// The boxes around everything that is written on pieces and beside them, and not covered by those
/// that are painted later.
pub(in crate::scene) fn readable(drawings: &Drawings<'_>, pieces: &[Sprite]) -> Vec<(Pos, Pos)> {
    let of_piece = |(number, piece): (usize, &Sprite)| {
        let above = &pieces[number + 1..];
        let is_covered = |&(low, high): &(Pos, Pos)| {
            let middle = low.towards(high, 0.5);
            let is_near = |other: &&Sprite| other.at.distance(middle) < other.size;
            let from = |other: &Sprite| pos(middle.x - other.at.x, middle.y - other.at.y);
            above.iter().filter(is_near).any(|other| paints(drawings, other, from(other)))
        };
        texts(drawings, piece).filter(|text| !is_covered(text)).collect::<Vec<_>>()
    };
    pieces.iter().enumerate().flat_map(of_piece).collect()
}

/// How far the picture of a piece reaches from its middle.
fn reach(drawings: &Drawings<'_>, sprite: &Sprite) -> Reach {
    let bounds = drawings.shapes(&sprite.drawing).iter().filter_map(Shape::bounds).reduce(join);
    let (low, high) = bounds.unwrap_or((pos(0.0, 0.0), pos(0.0, 0.0)));
    let grown = |p: Pos| pos(p.x * sprite.size, p.y * sprite.size);
    (grown(low), grown(high))
}

/// How many levels each player has in a stack, one number above the other in their colours.
fn by_player(
    sight: &Sight<'_>,
    drawings: &mut Drawings<'_>,
    place: &Site<'_>,
    levels: &[Level],
) -> Sprite {
    let mut counts = BTreeMap::new();
    for &(_, piece) in levels {
        if let Some(component) = look_at(sight, piece) {
            *counts.entry(place.subject(Some(component), piece).owner).or_insert(0) += 1;
        }
    }
    let name: Vec<String> = counts.iter().map(|(who, count)| format!("{who}:{count}")).collect();
    let name = format!("counts {}", name.join(" "));
    let look = drawings.look;
    let size = drawings.need(&name, || {
        let lines = counts.len().max(1) as f32;
        let line = (1.0 / lines).min(0.5);
        let shapes = counts.iter().enumerate().map(|(row, (&who, count))| {
            let y = (row as f32 - (lines - 1.0) / 2.0) * line;
            Shape::sign(count.to_string(), pos(0.0, y), line, look.players.colour(who)).within(0.95)
        });
        Portrait { shapes: shapes.collect(), size: 1.0 }
    });
    let top = levels.last().map_or(0, |&(level, _)| level);
    Sprite::new(name, top, place.at, place.frame.radius * 2.0 * size)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A stack with these kinds of pieces, from the lowest to the highest.
    fn levels(kinds: &str) -> Vec<Level> {
        let seen = |kind: char| Seen {
            what: Some(kind as usize),
            who: Some(1),
            state: Some(0),
            value: Some(0),
            rotation: Some(0),
        };
        kinds.chars().map(seen).enumerate().collect()
    }

    fn numbers(chosen: &[Level]) -> Vec<usize> {
        chosen.iter().map(|&(level, _)| level).collect()
    }

    #[test]
    fn a_tall_stack_shows_its_top_and_every_kind_of_piece() {
        assert_eq!(numbers(&chosen(&levels("aba"), (4, false))), [0, 1, 2]);
        assert_eq!(numbers(&chosen(&levels("aaaaaa"), (4, false))), [2, 3, 4, 5]);
        assert_eq!(numbers(&chosen(&levels("cbaaaaaa"), (4, false))), [0, 1, 6, 7]);
        assert_eq!(numbers(&chosen(&levels("abcdef"), (4, false))), [2, 3, 4, 5]);
    }

    #[test]
    fn a_pile_shows_each_kind_once() {
        assert_eq!(numbers(&chosen(&levels("aaaa"), (4, true))), [3]);
        assert_eq!(numbers(&chosen(&levels("baab"), (4, true))), [2, 3]);
    }
}
