//! Mancala boards: pits and stores hollowed out of a piece of wood, with seeds in them.

use ludii_core::board::{Board, BoardKind};
use ludii_core::equipment::Component;
use ludii_core::game::Meaning;
use ludii_core::play::Place;
use ludii_core::site::SiteType;

use super::geometry::{all, circle_through, closest, hull};
use crate::scene::frame::Frame;
use crate::scene::look::{BoardPart, HoleShape, Look, SCALE};
use crate::scene::palette;
use crate::scene::piece::{self, Drawings, Which};
use crate::scene::shape::{Colour, Path, Pos, Shape, Step, join, pos};
use crate::scene::{Sight, Sprite};

const WOOD: Colour = Colour::hex(0xC89A62);
const BLACK: Colour = Colour::hex(0x000000);
/// Seeds that belong to nobody in particular.
const SEED: Colour = Colour::hex(0xF4ECD4);
/// How wide a seed is, in a picture of one hole.
const SEED_SIZE: f32 = 0.22;
/// How much wider another kind of piece is drawn among the seeds.
const SPECIAL: f32 = 1.4;
/// How many seeds are drawn in one hole. The number is always written too.
const SHOWN: usize = 12;
/// Below this radius a hole has room for the number only.
const SMALL: f32 = 4.6;
/// The radius of a hole, compared with the shortest step between two of them.
const HOLE: f32 = 0.46;

/// Sizes the holes and gives each its outline.
pub(super) fn arrange(board: &Board, look: &Look, frame: &mut Frame) {
    let kind = board.default_site;
    let mut centres: Vec<Pos> = frame.sites(kind).map(|(_, at)| at).collect();
    let Some(step) = closest(&centres) else { return };
    let radius = step * HOLE;
    let stores = if board.kind == BoardKind::Mancala { stores(&centres) } else { vec![] };
    move_out(&mut centres, &stores, step);
    let (low, high) = corners(&centres);
    let outline = |(at, &centre): (usize, &Pos)| {
        if stores.contains(&at) {
            // A store is as long as the board is high.
            let top = pos(centre.x - radius, low.y - radius);
            return Path::rounded(top, radius * 2.0, high.y - low.y + radius * 2.0, radius);
        }
        match look.holes.shape(at as i32) {
            None => Path::circle(centre, radius),
            Some(HoleShape::Square) => {
                let corner = centre.moved(-radius * 0.95, -radius * 0.95);
                Path::rounded(corner, radius * 1.9, radius * 1.9, radius * 0.2)
            }
            Some(HoleShape::Oval) => {
                Path::ellipse(centre, oval_width(&centres, at, look, radius), radius * 0.8)
            }
        }
    };
    frame.zones = centres.iter().enumerate().map(outline).collect();
    frame.radius = radius;
    frame.rearrange(kind, centres, (low, high));
}

/// The top left and bottom right corners of the area that some points take up.
fn corners(centres: &[Pos]) -> (Pos, Pos) {
    let points = centres.iter().map(|&at| (at, at));
    points.reduce(join).unwrap_or_default()
}

/// The holes that are alone at an end of the board, next to columns of several holes.
fn stores(centres: &[Pos]) -> Vec<usize> {
    let (low, high) = corners(centres);
    if high.y - low.y < 0.01 {
        return vec![];
    }
    let alone = |end: f32| {
        let column = centres.iter().enumerate().filter(|(_, at)| (at.x - end).abs() < 0.5);
        let column: Vec<usize> = column.map(|(index, _)| index).collect();
        (column.len() == 1).then(|| column[0])
    };
    [low.x, high.x].into_iter().filter_map(alone).collect()
}

/// Moves stores outwards until they are a whole step from the nearest column, because they reach
/// past its holes.
fn move_out(centres: &mut [Pos], stores: &[usize], step: f32) {
    let middle = centres.iter().map(|at| at.x).sum::<f32>() / centres.len().max(1) as f32;
    for &store in stores {
        let x = centres[store].x;
        let others = centres.iter().enumerate().filter(|&(other, _)| other != store);
        let gap = others.map(|(_, at)| (at.x - x).abs()).fold(f32::INFINITY, f32::min);
        let missing = (step - gap).max(0.0);
        centres[store].x += if x < middle { -missing } else { missing };
    }
}

/// Half the width of an oval hole: three times that of a round one if its row has room.
fn oval_width(centres: &[Pos], at: usize, look: &Look, radius: f32) -> f32 {
    let centre = centres[at];
    let in_row = |&(other, p): &(usize, &Pos)| other != at && (p.y - centre.y).abs() < radius * 1.9;
    let room = centres.iter().enumerate().filter(in_row).map(|(other, p)| {
        let away = (p.x - centre.x).abs();
        let is_oval = look.holes.shape(other as i32) == Some(HoleShape::Oval);
        if is_oval { away * HOLE } else { away - radius * 1.1 }
    });
    room.fold(radius * 3.0, f32::min).max(radius)
}

/// The wooden body with its holes.
pub(super) fn draw(frame: &Frame, look: &Look) -> Vec<Shape> {
    let wood = look.board.colour(BoardPart::Phase(0)).unwrap_or(WOOD);
    let radius = frame.radius;
    // Where the middle of a round hole could be without leaving the hole that is there.
    let inner = |outline: &Path| {
        let (low, high) = corners(&outline.positions().collect::<Vec<_>>());
        let shrunk = |low: f32, high: f32| {
            let middle = f32::midpoint(low, high);
            // Rounded, so that holes in a row stay in a row.
            let half = ((high - middle - radius).max(0.0) * 100.0).round() / 100.0;
            (middle - half, middle + half)
        };
        let ((left, right), (top, bottom)) = (shrunk(low.x, high.x), shrunk(low.y, high.y));
        [pos(left, top), pos(right, top), pos(right, bottom), pos(left, bottom)]
    };
    let inside: Vec<Pos> = frame.zones.iter().flat_map(inner).collect();
    let body = circle_through(&inside).unwrap_or_else(|| hull(&inside));
    let pad = radius * 2.8;
    let rim = wood.mixed(BLACK, 0.45);
    // A darker rim around a lighter floor gives each hole its depth.
    let floor = Shape::filled(all(frame.zones.iter().cloned()), wood.mixed(BLACK, 0.26));
    vec![
        Shape::filled(body.clone(), rim).edged(rim, pad + 1.2),
        Shape::filled(body, wood).edged(wood, pad),
        floor.edged(wood.mixed(BLACK, 0.42), radius * 0.16),
    ]
}

/// Whether the hole at a site is a store, which is as long as the board is high.
pub(super) fn is_store(frame: &Frame, kind: SiteType, site: i32) -> bool {
    let outline =
        frame.zone(kind, site).and_then(|zone| Shape::filled(zone.clone(), WOOD).bounds());
    outline.is_some_and(|(low, high)| high.y - low.y > frame.radius * 2.5)
}

/// The outline of the hole at a site.
pub(super) fn hole(frame: &Frame, kind: SiteType, site: i32, at: Pos) -> Path {
    frame.zone(kind, site).cloned().unwrap_or_else(|| Path::circle(at, frame.radius))
}

/// Whether the state of a hole says whose it is: if the author says so, or the rules.
fn shows_states(sight: &Sight<'_>, look: &Look) -> bool {
    look.holes.states || sight.game.states.meaning == Meaning::Player
}

/// Rings around the holes that belong to a player for now.
pub(super) fn owners(sight: &Sight<'_>, frame: &Frame, look: &Look) -> Vec<Shape> {
    let (by_value, by_state) = (look.holes.players, shows_states(sight, look));
    if !by_value && !by_state {
        return vec![];
    }
    let width = frame.radius * 0.18;
    let rings = frame.sites(SiteType::Vertex).filter_map(|(site, at)| {
        let owner = sight.hole_owner(site, by_value, by_state)?;
        Some((owner, hole(frame, SiteType::Vertex, site, at)))
    });
    let shape = |(owner, ring): (i32, Path)| {
        [
            Shape::lined(ring.clone(), palette::EDGE, width * 1.7),
            Shape::lined(ring, look.players.colour(owner), width),
        ]
    };
    rings.flat_map(shape).collect()
}

/// How one seed looks.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Seed<'a> {
    colour: Colour,
    /// How wide it is, compared with an ordinary seed.
    size: f32,
    /// Whether it is another kind of piece among seeds, which has a ring on it.
    special: bool,
    /// What is written on such a piece in the place of the ring, if it looks like one of another player.
    tag: Option<&'a str>,
}

/// How the pieces in a hole look, the special ones first. None of them is known if the viewer may
/// not know what is there.
fn contents<'a>(sight: &Sight<'_>, drawings: &Drawings<'a>, place: Place) -> Vec<Seed<'a>> {
    let look = drawings.look;
    let Place { kind, site, .. } = place;
    let players = sight.game.layout.features().players as i32;
    let components = &sight.game.equipment.components;
    let is_seed = |component: &Component| component.name.starts_with("Seed");
    let has_seeds = components.iter().any(is_seed);
    let levels = (0..sight.height(kind, site)).filter_map(|level| sight.piece(kind, site, level));
    let mut seeds: Vec<Seed> = levels
        .map(|piece| {
            let component = piece.what.and_then(|what| components.get(what));
            let owner = component.filter(|_| piece.who.is_some()).map(|component| component.owner);
            let owner = owner.filter(|owner| (1..=players).contains(owner));
            let special = has_seeds && component.is_some_and(|component| !is_seed(component));
            let subject = piece::subject(sight.game, component, piece, place);
            let named = look.pieces.colours(&subject).fill;
            let size = (look.pieces.scale(&subject).0 / SCALE).clamp(0.5, 2.0);
            let usual = || owner.map_or(SEED, |owner| look.players.colour(owner));
            Seed {
                colour: named.unwrap_or_else(usual),
                size: size * if special { SPECIAL } else { 1.0 },
                special,
                tag: owner.and(piece.what).filter(|_| special).and_then(|what| drawings.tag(what)),
            }
        })
        .collect();
    seeds.sort_by_key(|seed| !seed.special);
    seeds
}

/// The seeds in one hole or hand, as one picture with their number.
pub(super) fn seeds(
    sight: &Sight<'_>,
    drawings: &mut Drawings<'_>,
    frame: &Frame,
    place: Place,
    at: Pos,
) -> Vec<Sprite> {
    let Place { kind, site, .. } = place;
    let mut seeds = contents(sight, drawings, place);
    let (Some(&last), Some(top)) = (seeds.last(), sight.height(kind, site).checked_sub(1)) else {
        return vec![];
    };
    let number =
        sight.count(kind, site).map(|count| usize::try_from(count).unwrap_or(0).max(top + 1));
    // A hole that is counted rather than stacked repeats its one seed.
    seeds.resize(number.unwrap_or(0).min(SHOWN), last);
    let small = frame.radius < SMALL;
    let number = number.map_or("?".to_owned(), |number| number.to_string());
    let key = |seed: &Seed<'_>| {
        let Seed { colour, size, special, tag } = seed;
        format!("{:?}{size}{special}{}", colour.rgb, tag.unwrap_or(""))
    };
    let key: String = seeds.iter().map(key).collect();
    let look = drawings.look;
    // The state of the highest piece, if there is no ring around the hole for it.
    let ringed = sight.hole_owner(site, false, shows_states(sight, look)).is_some();
    let marks = sight.piece(kind, site, top).map_or(vec![], |piece| piece::marks(sight, piece));
    let marks: Vec<_> =
        marks.into_iter().filter(|(which, _)| !ringed || *which != Which::State).collect();
    let name = format!("seeds {number} {small} {key}{}", piece::name_of(&marks));
    drawings.plain(&name, || {
        let mut shapes = if small { counter(&number, &seeds) } else { pile(&number, &seeds) };
        shapes.extend(piece::beside(look, &marks));
        shapes
    });
    vec![Sprite::new(name, top, at, frame.radius * 2.0)]
}

/// The number of seeds on a disc, for holes that are too small to show them.
fn counter(number: &str, seeds: &[Seed<'_>]) -> Vec<Shape> {
    let fill = seeds.first().map_or(SEED, |seed| seed.colour);
    let middle = pos(0.0, 0.0);
    let mut shapes =
        vec![Shape::filled(Path::circle(middle, 0.4), fill).edged(palette::EDGE, 0.05)];
    if seeds.iter().any(|seed| seed.special) {
        shapes.push(Shape::lined(Path::circle(middle, 0.32), palette::EDGE, 0.03));
    }
    shapes.push(Shape::text(number, middle, 0.5, fill.contrast()).within(0.75));
    let tag = seeds.iter().find_map(|seed| seed.tag);
    shapes.extend(tag.map(|tag| Shape::sign(tag, pos(-0.36, 0.36), 0.3, palette::IVORY)));
    shapes
}

/// Seeds and their number, in a hole that fills the picture.
fn pile(number: &str, seeds: &[Seed<'_>]) -> Vec<Shape> {
    let mut heaps: Vec<(Seed<'_>, Vec<Pos>)> = vec![];
    for (at, &seed) in seeds.iter().enumerate() {
        let middle = in_heap(seeds, at);
        // Seeds that look alike and do not overlap are painted as one shape, which keeps the
        // pictures small without joining their outlines.
        let width = SEED_SIZE * seed.size;
        let apart = |others: &[Pos]| others.iter().all(|other| other.distance(middle) >= width);
        match heaps.iter_mut().find(|(other, heap)| *other == seed && apart(heap)) {
            Some((_, heap)) => heap.push(middle),
            None => heaps.push((seed, vec![middle])),
        }
    }
    // The first seeds are the special ones and end up on top.
    let mut shapes: Vec<Shape> =
        heaps.iter().rev().flat_map(|(seed, heap)| paint(*seed, heap)).collect();
    let size = if number.len() > 2 { 0.32 } else { 0.4 };
    shapes.push(Shape::sign(number, pos(0.0, 0.29), size, Colour::hex(0xFFFFFF)).within(0.95));
    shapes
}

/// Where a seed lies in a heap: in a spiral that fills a round space evenly. Several special ones
/// lie side by side instead, so that all of them can be read, with the others in a bow above them.
fn in_heap(seeds: &[Seed<'_>], at: usize) -> Pos {
    let middle = pos(0.0, -0.1);
    let special = seeds.iter().take_while(|seed| seed.special).count();
    // How far along a line a seed lies that it shares with others.
    let along = |at: usize, seeds: usize| (at as f32 + 0.5) / seeds as f32;
    if special < 2 {
        let out = if seeds.len() == 1 { 0.0 } else { 0.27 * along(at, seeds.len()).sqrt() };
        return middle.out(at as f32 * 2.4, out);
    }
    if at < special {
        let row = (SEED_SIZE * seeds[at].size * special as f32).min(0.9);
        return middle.moved((along(at, special) - 0.5) * row, 0.0);
    }
    let bow = 1.15 + 0.7 * along(at - special, seeds.len() - special);
    middle.out(bow * std::f32::consts::PI, 0.29)
}

/// Some seeds that look alike.
fn paint(seed: Seed<'_>, places: &[Pos]) -> impl Iterator<Item = Shape> {
    let radius = SEED_SIZE * seed.size / 2.0;
    let circles = |radius: f32| all(places.iter().map(|&at| small_circle(at, radius)));
    let body = Shape::filled(circles(radius), seed.colour).edged(palette::EDGE, 0.025);
    let tag = |tag: &str| {
        let ink = seed.colour.contrast();
        let write = |&at: &Pos| Shape::text(tag, at, radius * 1.3, ink);
        places.iter().map(write).collect()
    };
    let ring = || vec![Shape::lined(circles(radius * 0.5), palette::EDGE, 0.025)];
    let marks = if seed.special { seed.tag.map_or_else(ring, tag) } else { vec![] };
    std::iter::once(body).chain(marks)
}

/// A small circle of two curves, which keeps the pictures of full boards small.
fn small_circle(at: Pos, radius: f32) -> Path {
    let (left, right) = (at.moved(-radius, 0.0), at.moved(radius, 0.0));
    let up = -radius * 4.0 / 3.0;
    Path(vec![
        Step::Move(left),
        Step::Cubic(left.moved(0.0, up), right.moved(0.0, up), right),
        Step::Cubic(right.moved(0.0, -up), left.moved(0.0, -up), left),
        Step::Close,
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(places: &[(f32, f32)]) -> Vec<Pos> {
        places.iter().map(|&(x, y)| pos(x * 10.0, y * 10.0)).collect()
    }

    #[test]
    fn a_huge_number_of_seeds_stays_in_its_hole() {
        let seed = Seed { colour: SEED, size: 1.0, special: false, tag: None };
        for (shapes, room) in [(counter("1234567", &[seed]), 0.8), (pile("1234567", &[seed]), 1.0)]
        {
            let Some(Shape::Text { size, .. }) = shapes.last() else { panic!("a number") };
            assert!(size * 0.55 * 7.0 < room, "{size}");
        }
    }

    #[test]
    fn stores_are_the_single_holes_at_the_ends() {
        let mut centres = at(&[(1.0, 0.0), (2.0, 0.0), (1.0, 1.0), (2.0, 1.0)]);
        assert_eq!(stores(&centres), Vec::<usize>::new());
        centres.extend(at(&[(0.0, 0.5), (3.0, 0.5)]));
        assert_eq!(stores(&centres), vec![4, 5]);
    }

    #[test]
    fn stores_keep_clear_of_the_nearest_holes() {
        let mut centres = at(&[(1.0, 0.0), (2.0, 0.0), (1.0, 1.0), (2.0, 1.0)]);
        centres.extend(at(&[(0.2, 0.5), (3.0, 0.5)]));
        move_out(&mut centres, &[4, 5], 10.0);
        assert!((centres[4].x - 0.0).abs() < 0.001);
        assert_eq!(centres[5], pos(30.0, 5.0));
    }

    #[test]
    fn a_special_piece_is_painted_last_and_has_a_ring() {
        let plain = Seed { colour: SEED, size: 1.0, special: false, tag: None };
        let special = Seed { size: 1.4, special: true, ..plain };
        let count = |seeds: &[Seed<'_>]| pile("3", seeds).len();
        assert_eq!(count(&[special, plain, plain]), count(&[plain, plain, plain]) + 2);
        let shapes = pile("3", &[special, plain, plain]);
        // The number comes after everything else, and the ring just before it.
        let ring = &shapes[shapes.len() - 2];
        assert!(matches!(ring, Shape::Path { fill: None, stroke: Some(_), .. }));
    }

    #[test]
    fn two_special_pieces_in_a_hole_lie_side_by_side() {
        let plain = Seed { colour: SEED, size: 1.0, special: false, tag: None };
        let special = |tag| Seed { size: 1.8, special: true, tag: Some(tag), ..plain };
        let seeds = [special("1"), special("2"), plain, plain];
        let apart = in_heap(&seeds, 0).distance(in_heap(&seeds, 1));
        assert!(apart >= SEED_SIZE * 1.8 - 0.001, "{apart}");
        for seed in [in_heap(&seeds, 2), in_heap(&seeds, 3)] {
            assert!(seed.y < -0.25, "a seed looks out above them: {seed:?}");
        }
    }
}
