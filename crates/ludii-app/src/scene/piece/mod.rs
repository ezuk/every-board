//! Pieces, dice and anything else that is put on a site.
//!
//! Every picture of a piece is made once, under a name that says what went into it, and the pieces of
//! a scene refer to it by that name.

mod alike;
mod dice;
mod face;
mod large;
mod layout;
mod small;
mod specimen;
mod stack;
mod studs;
mod tags;
#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, PoisonError};

use ludii_core::equipment::Component;
use ludii_core::game::Game;
use ludii_core::play::Place;
use ludii_core::site::SiteType;

pub(crate) use large::sides;
pub(crate) use small::small;
pub use specimen::{Specimen, borrowed_pictures, specimens_of};
pub(super) use stack::{readable, ring_covered, writing};
pub(crate) use studs::{Which, beside, name_of};
pub(crate) use tags::{Tags, tags};

use super::carried::Told;
use super::frame::Frame;
use super::look::Subject;
use super::seen::{Seen, Sight};
use super::shape::{Colour, Ink, Path, Pos, Shape, pos};
use super::{Drawing, Look, Sprite, palette};
use studs::Mark;

/// A picture in the square from -0.5 to 0.5, and how large that square is on the board, compared with
/// the diameter of a site.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Portrait {
    pub(crate) shapes: Vec<Shape>,
    pub(crate) size: f32,
}

/// The pictures that a painter has drawn, kept from one scene to the next under everything that they
/// depend on.
#[derive(Clone, Debug, Default)]
pub(crate) struct Painted(Arc<Mutex<BTreeMap<String, Portrait>>>);

/// How many pictures are kept before they are all thrown away.
const MOST_KEPT: usize = 4096;

impl Painted {
    fn get_or_draw(&self, key: String, draw: impl FnOnce() -> Portrait) -> Portrait {
        let mut known = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(portrait) = known.get(&key) {
            debug_assert!(*portrait == draw(), "the picture of {key} is out of date");
            return portrait.clone();
        }
        if known.len() == MOST_KEPT {
            known.clear();
        }
        known.entry(key).or_insert_with(draw).clone()
    }
}

/// The pictures of a scene, each made once.
#[derive(Debug)]
pub(crate) struct Drawings<'a> {
    /// What the author asks for.
    pub(super) look: &'a Look,
    /// Where the sites of the board are, which large pieces take their shapes from.
    board: &'a Frame,
    /// What is written on pieces that look like others.
    tags: &'a Tags,
    /// The colour that most of the board has.
    ground: Colour,
    /// Those drawn for earlier scenes.
    painted: &'a Painted,
    pictures: BTreeMap<String, Portrait>,
}

impl<'a> Drawings<'a> {
    pub(crate) fn new(
        look: &'a Look,
        board: &'a Frame,
        tags: &'a Tags,
        ground: Colour,
        painted: &'a Painted,
    ) -> Self {
        Self { look, board, tags, ground, painted, pictures: BTreeMap::new() }
    }

    /// Makes sure there is a picture with this name, and says how large it is.
    fn need(&mut self, name: &str, draw: impl FnOnce() -> Portrait) -> f32 {
        self.need_as(name, name.to_owned(), draw)
    }

    /// [`Self::need`] for a picture that depends on more than its name. `key` says on what.
    fn need_as(&mut self, name: &str, key: String, draw: impl FnOnce() -> Portrait) -> f32 {
        if let Some(portrait) = self.pictures.get(name) {
            return portrait.size;
        }
        let portrait = self.painted.get_or_draw(key, draw);
        let size = portrait.size;
        self.pictures.insert(name.to_owned(), portrait);
        size
    }

    /// Makes sure there is a picture with this name that fills its square.
    pub(super) fn plain(&mut self, name: &str, draw: impl FnOnce() -> Vec<Shape>) {
        self.need(name, || Portrait { shapes: draw(), size: 1.0 });
    }

    /// What is written on a component that looks like another one.
    pub(super) fn tag(&self, what: usize) -> Option<&'a str> {
        self.tags.get(&what).map(String::as_str)
    }

    /// The shapes of a picture.
    pub(crate) fn shapes(&self, name: &str) -> &[Shape] {
        self.pictures.get(name).map_or(&[], |portrait| &portrait.shapes)
    }

    pub(crate) fn into_vec(self) -> Vec<Drawing> {
        let drawings = self.pictures.into_iter();
        drawings
            .map(|(name, Portrait { shapes, .. })| Drawing { name, shapes, body: None })
            .collect()
    }
}

/// How many sites of a board have each colour. Lines, dots and other things smaller than a piece do
/// not count.
pub(crate) fn site_colours(backdrop: &[Shape], frame: &Frame, kind: SiteType) -> Counted {
    let sites: Vec<Pos> = frame.sites(kind).map(|(_, at)| at).collect();
    colours_at(backdrop, &sites, frame.radius)
}

/// How many places have each colour.
type Counted = BTreeMap<[u8; 3], usize>;

/// The colours at some places among the fills that are at least this large. Paper is where nothing
/// is filled.
pub(crate) fn colours_at(backdrop: &[Shape], sites: &[Pos], size: f32) -> Counted {
    /// More sites than this are not needed to know the colours.
    const ENOUGH: usize = 400;
    let fills = backdrop.iter().rev().filter_map(|shape| match shape {
        Shape::Path { path, fill: Some(Ink::Colour(colour)), .. } if colour.alpha > 128 => {
            let (low, high) = shape.bounds()?;
            let shorter = (high.x - low.x).min(high.y - low.y);
            // A slanting line has a wide box, but it fills little.
            let is_area = path.area() >= size * size * 0.4;
            (shorter >= size && is_area).then_some((path, colour.rgb))
        }
        _ => None,
    });
    let fills: Vec<_> = fills.collect();
    let mut counts = Counted::new();
    for &at in sites.iter().step_by(sites.len().div_ceil(ENOUGH).max(1)) {
        let seen = fills.iter().find(|(path, _)| path.contains(at));
        *counts.entry(seen.map_or(palette::PAPER.rgb, |&(_, rgb)| rgb)).or_insert(0) += 1;
    }
    counts
}

/// The colours that say nothing about a site: the one or two that most sites of a board have.
pub(crate) fn plain_colours(colours: &Counted) -> BTreeSet<[u8; 3]> {
    let all: usize = colours.values().sum();
    let is_plain = |&(_, &count): &(&[u8; 3], &usize)| count * 5 >= all * 2;
    colours.iter().filter(is_plain).map(|(&rgb, _)| rgb).collect()
}

/// The colour that lies under most pieces.
pub(crate) fn ground(colours: Counted) -> Colour {
    let most = colours.into_iter().max_by_key(|&(_, count)| count);
    most.map_or(palette::PAPER, |(rgb, _)| Colour { rgb, alpha: 255 })
}

/// One site that pieces are drawn on.
#[derive(Clone, Copy, Debug)]
struct Site<'a> {
    kind: SiteType,
    site: i32,
    /// The number of its container.
    container: usize,
    /// The frame of that container.
    frame: &'a Frame,
    at: Pos,
}

impl<'a> Site<'a> {
    fn new(game: &Game, frame: &'a Frame, place: Place, at: Pos) -> Self {
        let Place { kind, site, .. } = place;
        Self { kind, site, container: container_of(game, kind, site), frame, at }
    }

    /// What settings are asked about for a piece on this site.
    fn subject<'b>(&self, component: Option<&'b Component>, piece: Seen) -> Subject<'b> {
        subject_in(self.container, component, piece, (self.kind, self.site))
    }
}

/// The number of the container of a site.
fn container_of(game: &Game, kind: SiteType, site: i32) -> usize {
    let found = usize::try_from(site).ok().and_then(|site| game.equipment.container_of.get(site));
    match kind {
        SiteType::Cell => found.map_or(0, |&container| container as usize),
        SiteType::Vertex | SiteType::Edge => 0,
    }
}

/// The pieces on one site, from the lowest to the highest.
pub(crate) fn on_site(
    sight: &Sight<'_>,
    drawings: &mut Drawings<'_>,
    frame: &Frame,
    place: Place,
    at: Pos,
) -> Vec<Sprite> {
    stack::on_site(sight, drawings, &Site::new(sight.game, frame, place, at))
}

/// The piece at one level of a site, drawn at some place, if there is one that the viewer knows of.
pub(crate) fn at_level(
    sight: &Sight<'_>,
    drawings: &mut Drawings<'_>,
    frame: &Frame,
    place: Place,
    level: usize,
    at: Pos,
) -> Option<Sprite> {
    let piece = sight.piece(place.kind, place.site, level)?;
    let site = Site::new(sight.game, frame, place, at);
    Some(sprite(sight, drawings, &site, piece, level, at))
}

/// Leaves out the numbers on pieces that others on the same site cover in part. The label of the
/// site still tells them.
pub(crate) fn drop_covered_marks(
    sight: &Sight<'_>,
    drawings: &mut Drawings<'_>,
    frame: &Frame,
    place: Place,
    sprites: &mut [Sprite],
) {
    let site = Site::new(sight.game, frame, place, pos(0.0, 0.0));
    for below in 0..sprites.len().saturating_sub(1) {
        let Sprite { level, at, size, turn, .. } = sprites[below];
        let piece = sight.piece(place.kind, place.site, level);
        let Some(piece) = piece.filter(|&piece| !marks(sight, piece).is_empty()) else { continue };
        let bare = marked_sprite(sight, drawings, &site, piece, &[], level, at).drawing;
        let known = drawings.shapes(&bare);
        let added = drawings.shapes(&sprites[below].drawing).iter();
        let added =
            added.filter(|shape| matches!(shape, Shape::Text { .. }) && !known.contains(shape));
        let is_covered =
            added.filter_map(|text| text.placed(at, size, turn).bounds()).any(|text| {
                let above = &sprites[below + 1..];
                above.iter().any(|sprite| stack::covers(drawings, sprite, text))
            });
        if is_covered {
            sprites[below].drawing = bare;
        }
    }
}

/// The picture that the author gives a value of a deduction puzzle, if it is not shown as a number.
pub(crate) fn value(
    drawings: &mut Drawings<'_>,
    value: u32,
    place: Place,
    at: Pos,
    radius: f32,
) -> Option<Sprite> {
    let portrait = face::value(drawings.look, value, place, drawings.ground)?;
    // The author can ask for another picture on some sites.
    let name = format!("answer {value} on {}", place.site);
    let size = drawings.need_as(&name, format!("{name} {:?}", place.kind), || portrait);
    Some(Sprite::new(name, 0, at, radius * 2.0 * size))
}

/// The piece at a level, and the component it is, if the viewer may know.
fn look_at<'a>(sight: &Sight<'a>, piece: Seen) -> Option<&'a Component> {
    piece.what.and_then(|what| sight.game.equipment.components.get(what))
}

/// The name of a kind of piece without the number of its owner.
fn kind_name(component: &Component) -> &str {
    component.name.trim_end_matches(|c: char| c.is_ascii_digit())
}

/// What settings are asked about for a piece. They learn nothing that the viewer may not know.
pub(crate) fn subject<'a>(
    game: &Game,
    component: Option<&'a Component>,
    piece: Seen,
    place: Place,
) -> Subject<'a> {
    let Place { kind, site, .. } = place;
    subject_in(container_of(game, kind, site), component, piece, (kind, site))
}

fn subject_in<'a>(
    container: usize,
    component: Option<&'a Component>,
    piece: Seen,
    site: (SiteType, i32),
) -> Subject<'a> {
    let (owner, name) = match (component, piece.who) {
        (Some(component), Some(_)) => (component.owner, component.name.as_str()),
        (Some(component), None) => (0, kind_name(component)),
        (None, who) => (who.unwrap_or(0), ""),
    };
    Subject {
        owner,
        name,
        container,
        state: piece.state.unwrap_or(-1),
        value: piece.value.unwrap_or(-1),
        site: Some(site),
    }
}

/// A sprite of one piece, with its picture made if need be.
fn sprite(
    sight: &Sight<'_>,
    drawings: &mut Drawings<'_>,
    place: &Site<'_>,
    piece: Seen,
    level: usize,
    at: Pos,
) -> Sprite {
    marked_sprite(sight, drawings, place, piece, &marks(sight, piece), level, at)
}

/// A sprite of one piece with some of its marks.
fn marked_sprite(
    sight: &Sight<'_>,
    drawings: &mut Drawings<'_>,
    place: &Site<'_>,
    piece: Seen,
    marks: &[Mark],
    level: usize,
    at: Pos,
) -> Sprite {
    let component = look_at(sight, piece);
    let large = component.is_some_and(large::covers_cells);
    let part = |value: Option<i32>| value.map_or("?".to_owned(), |value| value.to_string());
    let what = match (piece.what, component) {
        (None, _) => "?".to_owned(),
        // The number of a component would tell whose it is.
        (Some(_), Some(component)) if piece.who.is_none() => kind_name(component).to_owned(),
        (Some(what), _) => what.to_string(),
    };
    let is_used = component.is_some_and(Component::is_die) && sight.is_used_die(place.site);
    let mut name = format!(
        "{what}/{}/{}/{}/{}/{}",
        part(piece.who),
        part(piece.state),
        part(piece.value),
        part(piece.rotation),
        place.container
    );
    // A large piece or a tile takes its shape from where it is.
    if large {
        name = format!("{name}/{}", place.site);
    }
    if is_used {
        name.push_str("/used");
    }
    name.push_str(&name_of(marks));
    let look = drawings.look;
    let draw = plain(sight, drawings, place);
    let tag = piece.who.and(piece.what).and_then(|what| drawings.tag(what));
    // Settings and large pieces can tell sites apart. The name does not say all that marks depend on,
    // nor which component a piece is whose owner is hidden.
    let mut key = name.clone();
    if !marks.is_empty() {
        key = format!("{key} {marks:?}");
    }
    if large || piece.who.is_none() || look.pieces.asks_where() {
        key = format!("{key} {:?} {:?} {}", piece.what, place.kind, place.site);
    }
    let size = drawings.need_as(&name, key, || {
        let mut portrait = draw(piece);
        let marks = needed(sight, look, place, piece, marks, &portrait, draw);
        studs::add(&mut portrait, look, &marks);
        portrait.shapes.extend(tag.into_iter().flat_map(tag_shapes));
        if is_used {
            portrait.shapes = portrait.shapes.into_iter().map(|shape| shape.faded(3)).collect();
        }
        portrait
    });
    Sprite::new(name, level, at, place.frame.radius * 2.0 * size)
}

/// Draws the pieces of a site as the author wants them, without any marks.
fn plain<'a>(
    sight: &'a Sight<'_>,
    drawings: &Drawings<'a>,
    place: &'a Site<'_>,
) -> impl Fn(Seen) -> Portrait + use<'a> {
    let (look, board, ground) = (drawings.look, drawings.board, drawings.ground);
    move |piece| match look_at(sight, piece) {
        Some(component) if large::covers_cells(component) => {
            large::portrait(sight.game, look, board, component, piece, place)
        }
        component => {
            let subject = place.subject(component, piece);
            face::portrait(sight.game, look, component, piece, &subject, ground)
        }
    }
}

/// The marks on a piece. A number that the author's pictures show already needs none.
fn needed(
    sight: &Sight<'_>,
    look: &Look,
    place: &Site<'_>,
    piece: Seen,
    marks: &[Mark],
    portrait: &Portrait,
    draw: impl Fn(Seen) -> Portrait,
) -> Vec<Mark> {
    let component = look_at(sight, piece);
    let subject = place.subject(component, piece);
    let is_written = |which| {
        !component.is_some_and(large::covers_cells)
            && face::is_written(look, component, piece, &subject, which == Which::Value)
    };
    let is_same = |other: Seen| draw(other).shapes == portrait.shapes;
    let is_needed = |&mark: &Mark| !is_written(mark.0) && others(sight, piece, mark).any(is_same);
    marks.iter().copied().filter(is_needed).collect()
}

/// Whether a piece has a mark for its state, and whether it has one for its value.
fn marked(
    sight: &Sight<'_>,
    drawings: &Drawings<'_>,
    place: &Site<'_>,
    piece: Seen,
) -> (bool, bool) {
    let marks = marks(sight, piece);
    if marks.is_empty() {
        return (false, false);
    }
    let draw = plain(sight, drawings, place);
    let marks = needed(sight, drawings.look, place, piece, &marks, &draw(piece), draw);
    let has = |which| marks.iter().any(|(mark, _)| *mark == which);
    (has(Which::State), has(Which::Value))
}

/// The numbers of a piece that can have a mark.
pub(crate) fn marks(sight: &Sight<'_>, piece: Seen) -> Vec<Mark> {
    let state = sight.state_of(piece).map(|told| (Which::State, told));
    let value = sight.value_of(piece).map(|told| (Which::Value, told));
    state.into_iter().chain(value).filter(|&(_, told)| studs::is_marked(told)).collect()
}

/// The same piece with other numbers that it could be taken to have.
fn others(sight: &Sight<'_>, piece: Seen, (which, told): Mark) -> impl Iterator<Item = Seen> {
    let (own, carried) = match which {
        Which::State => (piece.state, &sight.game.states),
        Which::Value => (piece.value, &sight.game.values),
    };
    let own = own.unwrap_or(0);
    let mut numbers: BTreeSet<i32> = match told {
        Told::Usual(_) | Told::Site(_) => BTreeSet::new(),
        Told::Other { usual, .. } => [0, usual, own - 1, own.saturating_add(1)].into(),
        Told::Player(_) => (0..=sight.game.layout.features().players as i32).collect(),
    };
    numbers.extend(carried.given.iter().flat_map(|given| nearest(given, own)));
    let numbers = numbers.into_iter().filter(move |&number| number >= 0 && number != own);
    numbers.map(move |number| match which {
        Which::State => Seen { state: Some(number), ..piece },
        Which::Value => Seen { value: Some(number), ..piece },
    })
}

/// The numbers next to one of them, at most 16 on each side.
fn nearest(numbers: &BTreeSet<i32>, own: i32) -> impl Iterator<Item = i32> {
    let below = numbers.range(..own).rev().take(16);
    below.chain(numbers.range(own..).take(17)).copied()
}

/// How large the square of a small sign is compared with a site, if it holds one or two letters.
const SIGN: f32 = 0.425;

/// What the names of the pictures of numbers begin with.
const NUMBER: &str = "number ";

/// How wide a number is that is written over pieces, or `None` if this is something else.
pub(crate) fn number_width(sprite: &Sprite) -> Option<f32> {
    let width = sign_width(sprite.drawing.strip_prefix(NUMBER)?);
    Some(width / sign_square(width) * sprite.size)
}

/// How wide the sign behind a number is.
fn sign_width(text: &str) -> f32 {
    0.9f32.max(0.42 * text.chars().count() as f32 + 0.35)
}

/// The square around such a sign. A longer number needs a larger one.
fn sign_square(width: f32) -> f32 {
    (width + 0.1).max(1.0)
}

/// A small sign over the corner of a site, with a number or a question mark.
pub(crate) fn badge(
    drawings: &mut Drawings<'_>,
    text: String,
    level: usize,
    at: Pos,
    radius: f32,
) -> Sprite {
    let name = format!("{NUMBER}{text}");
    let size = drawings.need(&name, || {
        let middle = pos(0.0, 0.0);
        let width = sign_width(&text);
        let back = Path::rounded(pos(-width / 2.0, -0.42), width, 0.84, 0.42);
        let back = Shape::filled(back, palette::BADGE).edged(palette::IVORY, 0.08);
        let number = Shape::Text {
            text,
            at: middle,
            size: 0.66,
            ink: palette::IVORY.into(),
            rim: None,
            bold: true,
        };
        let square = sign_square(width);
        let shapes = [back, number].map(|shape| shape.placed(middle, 1.0 / square, 0.0));
        // It is never larger than the site.
        Portrait { shapes: shapes.into(), size: (SIGN * square).min(1.0) }
    });
    Sprite::new(name, level, at, 2.0 * radius * size)
}

/// Puts the numbers on a site below its pieces, which become smaller to make room.
pub(crate) fn number_below(pieces: &mut [Sprite], at: Pos, radius: f32) {
    /// How large pieces are then, compared with their usual size.
    const PIECE: f32 = 0.74;
    /// How large numbers are then.
    const SMALLER: f32 = 0.8;
    let is_number = |piece: &Sprite| piece.drawing.starts_with(NUMBER);
    if !pieces.iter().any(is_number) {
        return;
    }
    let top = at.moved(0.0, -radius);
    for piece in pieces {
        if is_number(piece) {
            piece.at = at.moved(0.0, radius * 0.72);
            piece.size *= SMALLER;
        } else {
            piece.at = top.towards(piece.at, PIECE);
            piece.size *= PIECE;
        }
    }
}

/// Letters on a small sign at the lower left of a piece.
fn tag_shapes(tag: &str) -> [Shape; 2] {
    let letters = tag.chars().count() as f32;
    let (width, height) = ((0.24 * letters + 0.14).max(0.38), 0.38);
    let corner = pos(-0.5, 0.5 - height);
    let back = Path::rounded(corner, width, height, height / 2.0);
    let back = Shape::filled(back, palette::IVORY).edged(palette::EDGE, 0.03);
    let middle = corner.moved(width / 2.0, height / 2.0);
    [back, Shape::text(tag, middle, 0.3, palette::EDGE)]
}
