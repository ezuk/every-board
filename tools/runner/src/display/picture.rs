//! One picture in a panel, and what can be read from it.

use std::cell::OnceCell;
use std::collections::BTreeMap;

use ludii_app::scene::Sprite;
use ludii_app::scene::shape::{Path, Pos, Shape, Step};

/// How large a detail of a piece can be, compared with the piece. The seeds next to a large ball in a
/// heap are larger.
const DETAIL: f32 = 0.3;

/// How much of a picture has to be seen under others.
const SEEN: f32 = 0.04;

/// A picture in a panel, with what it shows.
pub(super) struct Picture<'a> {
    pub(super) sprite: &'a Sprite,
    pub(super) shapes: &'a [Shape],
    /// The corners of the painted part, once somebody has asked.
    bounds: OnceCell<Option<(Pos, Pos)>>,
}

impl<'a> Picture<'a> {
    pub(super) fn new(sprite: &'a Sprite, shapes: &'a [Shape]) -> Self {
        Self { sprite, shapes, bounds: OnceCell::new() }
    }

    /// Everything that is written in it.
    pub(super) fn texts(&self) -> impl Iterator<Item = &str> {
        self.shapes.iter().filter_map(|shape| match shape {
            Shape::Text { text, .. } => Some(text.as_str()),
            Shape::Path { .. } => None,
        })
    }

    /// The corners of the painted part.
    pub(super) fn bounds(&self) -> Option<(Pos, Pos)> {
        let sprite = self.sprite;
        let placed = |shape: &Shape| shape.placed(sprite.at, sprite.size, sprite.turn).bounds();
        *self.bounds.get_or_init(|| self.shapes.iter().filter_map(placed).reduce(join))
    }

    /// Whether the painted part includes a position.
    pub(super) fn covers(&self, at: Pos) -> bool {
        self.bounds().is_some_and(|bounds| is_in(at, bounds))
    }

    /// Whether nothing of it is left to see under others: it does not reach some distance beyond
    /// them, and they have no holes that it shows through.
    pub(super) fn is_behind(&self, above: &[&Self], distance: f32) -> bool {
        let around = above.iter().filter_map(|picture| picture.bounds()).reduce(join);
        let (Some((l, h)), Some((low, high))) = (self.bounds(), around) else { return false };
        let beyond = [low.x - l.x, low.y - l.y, h.x - high.x, h.y - high.y];
        beyond.into_iter().all(|beyond| beyond < distance) && self.seen_under(above) < SEEN
    }

    /// How much of its painted part is not painted over by others.
    fn seen_under(&self, above: &[&Self]) -> f32 {
        /// How many places are looked at across and down.
        const PLACES: usize = 24;
        let Some((low, high)) = self.bounds() else { return 0.0 };
        let along = |low: f32, high: f32, place: usize| {
            low + (high - low) * (place as f32 + 0.5) / PLACES as f32
        };
        let place = |place| Pos {
            x: along(low.x, high.x, place % PLACES),
            y: along(low.y, high.y, place / PLACES),
        };
        let places = (0..PLACES * PLACES).map(place).collect::<Vec<_>>();
        let own = self.painted();
        let others: Vec<_> = above.iter().map(|picture| picture.painted()).collect();
        let painted = places.into_iter().filter(|&at| own.iter().any(|part| part.covers(at)));
        let (mut all, mut free) = (0, 0);
        for at in painted {
            all += 1;
            free += usize::from(!others.iter().flatten().any(|part| part.covers(at)));
        }
        free as f32 / all.max(1) as f32
    }

    /// The parts of the panel that it paints.
    pub(super) fn painted(&self) -> Vec<Painted> {
        let sprite = self.sprite;
        let placed =
            self.shapes.iter().map(|shape| shape.placed(sprite.at, sprite.size, sprite.turn));
        placed.map(|shape| Painted::new(&shape)).collect()
    }

    /// How many times it shows an outline of the same form in different places, as a heap does.
    /// Those much smaller than the largest are details, such as the light on a ball.
    pub(super) fn copies(&self) -> usize {
        let filled = self.shapes.iter().filter_map(|shape| match shape {
            Shape::Path { path, fill: Some(_), .. } => Some(path),
            _ => None,
        });
        let mut places = BTreeMap::<String, Vec<(Pos, f32)>>::new();
        for outline in filled.flat_map(outlines) {
            let around = outline.positions().map(|p| (p, p)).reduce(join);
            let Some((low, high)) = around else { continue };
            let (middle, size) = (low.towards(high, 0.5), low.distance(high));
            let rounded = |length: f32| (length / size * 100.0).round();
            let form =
                outline.map(|p| Pos { x: rounded(p.x - middle.x), y: rounded(p.y - middle.y) });
            let places = places.entry(form.to_string()).or_default();
            if places.iter().all(|(place, _)| place.distance(middle) > size / 10.0) {
                places.push((middle, size));
            }
        }
        let large = |places: &Vec<(Pos, f32)>| {
            let largest = places.iter().map(|&(_, size)| size).fold(0.0, f32::max);
            places.iter().filter(|(_, size)| *size > DETAIL * largest).count()
        };
        places.values().map(large).max().unwrap_or(0)
    }
}

/// The area that one shape paints.
pub(super) struct Painted {
    /// The smallest box around it.
    bounds: Option<(Pos, Pos)>,
    /// The corners of each of its outlines, with curves cut into short lines.
    outlines: Vec<Vec<Pos>>,
    is_filled: bool,
    /// How far its line reaches to each side.
    line: Option<f32>,
}

impl Painted {
    pub(super) fn new(shape: &Shape) -> Self {
        let bounds = shape.bounds();
        match shape {
            Shape::Path { path, fill, stroke } => Self {
                bounds,
                outlines: outlines(path).iter().map(corners).collect(),
                is_filled: fill.is_some(),
                line: stroke.map(|stroke| stroke.width / 2.0),
            },
            Shape::Text { .. } => {
                let box_of = |(low, high): (Pos, Pos)| {
                    vec![low, Pos { x: high.x, ..low }, high, Pos { x: low.x, ..high }]
                };
                let outlines = bounds.map(box_of).into_iter().collect();
                Self { bounds, outlines, is_filled: true, line: None }
            }
        }
    }

    /// Places along its outlines, close to each other.
    pub(super) fn points(&self) -> Vec<Pos> {
        /// How many there are on each straight part.
        const PLACES: usize = 8;
        let on = |ends: &[Pos], place: usize| {
            ends[0].towards(ends[1], (place as f32 + 0.5) / PLACES as f32)
        };
        let sides = self.outlines.iter().flat_map(|outline| outline.windows(2));
        sides.flat_map(|ends| (0..PLACES).map(move |place| on(ends, place))).collect()
    }

    pub(super) fn covers(&self, at: Pos) -> bool {
        if !self.bounds.is_some_and(|bounds| is_in(at, bounds)) {
            return false;
        }
        // How often the outlines go around the place, as both apps count it.
        let around = |outline: &Vec<Pos>| {
            let sides = outline.iter().zip(outline.iter().cycle().skip(1));
            let crossed = sides.filter(|(a, b)| {
                (a.y > at.y) != (b.y > at.y)
                    && at.x < a.x + (at.y - a.y) / (b.y - a.y) * (b.x - a.x)
            });
            crossed.map(|(a, b)| if a.y > b.y { 1 } else { -1 }).sum::<i32>()
        };
        let is_inside = self.outlines.iter().map(around).sum::<i32>() != 0;
        let is_on = |reach: f32| {
            let mut lines = self.outlines.iter().flat_map(|outline| outline.windows(2));
            lines.any(|line| away(at, line[0], line[1]) <= reach)
        };
        self.is_filled && is_inside || self.line.is_some_and(is_on)
    }
}

/// How far a position is from a straight line between two others.
fn away(at: Pos, from: Pos, to: Pos) -> f32 {
    let (x, y) = (to.x - from.x, to.y - from.y);
    let along = ((at.x - from.x) * x + (at.y - from.y) * y) / (x * x + y * y).max(1e-9);
    from.towards(to, along.clamp(0.0, 1.0)).distance(at)
}

/// The corners of one outline, with each curve cut into short lines.
fn corners(outline: &Path) -> Vec<Pos> {
    /// Into how many.
    const PARTS: usize = 6;
    let mut corners: Vec<Pos> = vec![];
    for step in &outline.0 {
        let Some(&from) = corners.last() else {
            corners.extend(match step {
                Step::Move(p) | Step::Line(p) | Step::Quad(_, p) | Step::Cubic(_, _, p) => Some(*p),
                Step::Close => None,
            });
            continue;
        };
        let parts = (1..=PARTS).map(|part| part as f32 / PARTS as f32);
        match *step {
            Step::Move(p) | Step::Line(p) => corners.push(p),
            Step::Quad(a, p) => {
                corners.extend(parts.map(|t| from.towards(a, t).towards(a.towards(p, t), t)));
            }
            Step::Cubic(a, b, p) => corners.extend(parts.map(|t| {
                let (one, two, three) = (from.towards(a, t), a.towards(b, t), b.towards(p, t));
                one.towards(two, t).towards(two.towards(three, t), t)
            })),
            Step::Close => corners.extend(corners.first().copied()),
        }
    }
    corners
}

/// Whether a position is in a box.
fn is_in(at: Pos, (low, high): (Pos, Pos)) -> bool {
    (low.x..=high.x).contains(&at.x) && (low.y..=high.y).contains(&at.y)
}

/// The smallest box around two boxes.
fn join(a: (Pos, Pos), b: (Pos, Pos)) -> (Pos, Pos) {
    let low = Pos { x: a.0.x.min(b.0.x), y: a.0.y.min(b.0.y) };
    (low, Pos { x: a.1.x.max(b.1.x), y: a.1.y.max(b.1.y) })
}

/// The separate outlines of a path.
fn outlines(path: &Path) -> Vec<Path> {
    let mut outlines: Vec<Path> = vec![];
    for step in &path.0 {
        match outlines.last_mut() {
            Some(outline) if !matches!(step, Step::Move(_)) => outline.0.push(*step),
            _ => outlines.push(Path(vec![*step])),
        }
    }
    outlines
}
