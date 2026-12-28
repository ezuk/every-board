//! Whether every piece that may be seen is there, once, and looks like what it is.
//!
//! Each picture names the site it belongs to. That claim is checked against the position of the
//! site and against the pieces that the engine has there.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::hash::{DefaultHasher, Hash as _, Hasher as _};

use ludii_app::scene::shape::Shape;
use ludii_app::scene::{Painter, Panel, PanelKind, Scene, Spot, Sprite};
use ludii_core::equipment::Component;
use ludii_core::play::Place;
use ludii_core::site::SiteType;

use super::looks::{Facts, Looks, Medium};
use super::numbers::{Number, Start};
use super::picture::Picture;
use super::position::{Hidden, Piece, Position, Site, Viewer};
use super::{Cause, Findings, labels};

/// How large the painted part of a piece has to be, in radii of its site.
const VISIBLE: f32 = 0.25;
/// How far a picture has to stick out from under another one to be seen, in radii of its site.
const PEEKS_OUT: f32 = 0.05;
/// How much wider than its site a picture has to be before it need not be in the middle of it.
const WIDE: f32 = 1.5;
/// How many pieces of a taller heap have to be there to look at. The number tells the rest.
const HEAP: usize = 10;
/// How many times larger a piece has to be to cover another one by its size.
const LARGER: f32 = 1.25;

/// What is remembered about the pictures and labels of one game.
#[derive(Debug, Default)]
pub(super) struct Memory {
    /// A number for each picture under each name, for each round of a match. Equal pictures have
    /// equal numbers.
    pictures: HashMap<(usize, String), u64>,
    /// What the pieces of each round started with.
    starts: HashMap<usize, Start>,
    pub(super) looks: Looks,
}

impl Memory {
    /// The number of a picture. A name means the same picture as long as a round lasts.
    fn number(&mut self, round: usize, picture: &Picture<'_>) -> u64 {
        let name = picture.sprite.drawing.clone();
        *self.pictures.entry((round, name)).or_insert_with(|| {
            let mut hasher = DefaultHasher::new();
            serde_json::to_string(picture.shapes).unwrap_or_default().hash(&mut hasher);
            hasher.finish()
        })
    }
}

/// What the viewer may know about a piece, where a stack does not show each of its levels.
fn known(piece: &Piece) -> [Option<i64>; 4] {
    let Hidden { what, who, state, value, .. } = piece.hidden;
    [
        (!what).then_some(piece.what as i64),
        (!who).then_some(piece.who.into()),
        (!state).then_some(piece.state.into()),
        (!value).then_some(piece.value.into()),
    ]
}

/// One panel next to what should be on it.
pub(super) struct Shown<'a> {
    pub(super) position: &'a Position<'a>,
    painter: &'a Painter,
    pub(super) number: usize,
    pub(super) panel: &'a Panel,
    /// What the pieces of the round started with.
    pub(super) start: &'a Start,
    pub(super) spots: HashMap<Site, &'a Spot>,
    pictures: BTreeMap<Site, Vec<Picture<'a>>>,
}

/// Compares the pieces of the position with the pictures and labels of the scene.
///
/// A missing piece cannot be played with, and a picture too many is a piece that is not there, is
/// shown twice or should be hidden.
pub(super) fn check(
    position: &Position<'_>,
    painter: &Painter,
    scene: &Scene,
    memory: &mut Memory,
    findings: &mut Findings,
) {
    let drawings: HashMap<&str, &[Shape]> = scene
        .drawings
        .iter()
        .map(|drawing| (drawing.name.as_str(), drawing.shapes.as_slice()))
        .collect();
    let start = memory.starts.entry(position.round).or_insert_with(|| Start::of(position)).clone();
    for (number, container) in position.game.equipment.containers.iter().enumerate() {
        let Some(panel) = scene.panels.get(number) else {
            findings.add(Cause::PanelMissing, || format!("{:?} {number}", container.kind));
            continue;
        };
        let at = (number, panel);
        let shown = Shown::new(position, painter, at, &start, &drawings, findings);
        for site in position.playable(number) {
            // The empty rows at the end of a tray are left out.
            let is_board = panel.kind == PanelKind::Board;
            if !shown.spots.contains_key(&site) && (is_board || shown.is_in_use(site)) {
                findings.add(Cause::SpotMissing, || format!("{site:?}"));
            }
        }
        for (&site, pieces) in &position.pieces {
            if site.0 == number && pieces.iter().any(|piece| !piece.hidden.all) {
                shown.site(site, memory, findings);
            }
        }
        shown.extras(findings);
        labels::check(&shown, &mut memory.looks, findings);
    }
}

impl<'a> Shown<'a> {
    fn new(
        position: &'a Position<'a>,
        painter: &'a Painter,
        (number, panel): (usize, &'a Panel),
        start: &'a Start,
        drawings: &HashMap<&str, &'a [Shape]>,
        findings: &mut Findings,
    ) -> Self {
        let spots = panel.spots.iter();
        let spots = spots.map(|spot| ((number, spot.place.kind, spot.place.site), spot)).collect();
        let mut pictures = BTreeMap::<Site, Vec<Picture<'a>>>::new();
        for sprite in &panel.pieces {
            let site = (number, sprite.place.kind, sprite.place.site);
            match drawings.get(sprite.drawing.as_str()) {
                Some(shapes) => {
                    pictures.entry(site).or_default().push(Picture::new(sprite, shapes))
                }
                None => findings.add(Cause::NoDrawing, || sprite.drawing.clone()),
            }
        }
        Self { position, painter, number, panel, start, spots, pictures }
    }

    /// Whether something that the viewer may know of lies on a site, or on a later one of the same
    /// container.
    fn is_in_use(&self, (number, kind, site): Site) -> bool {
        let is_later = |at: &&Site| at.0 == number && at.1 == kind && at.2 >= site;
        let mut later = self.position.pieces.keys().filter(is_later);
        later.any(|&at| self.position.visible(at).next().is_some())
            || self.spots.keys().any(|at| is_later(&at))
    }

    fn at(&self, site: Site) -> &[Picture<'a>] {
        self.pictures.get(&site).map_or(&[], Vec::as_slice)
    }

    /// The pieces on one site that the viewer may know of.
    fn site(&self, site: Site, memory: &mut Memory, findings: &mut Findings) {
        let pieces: Vec<&Piece> = self.position.visible(site).collect();
        let Some(spot) = self.spots.get(&site) else {
            findings.add(Cause::SpotMissing, || self.position.describe(site, pieces[0]));
            return;
        };
        let standing = self.standing(site, spot);
        let shown = |level: usize| standing.iter().any(|picture| picture.sprite.level == level);
        let is_known = |piece: &&Piece| shown(piece.level) || self.counted(site, piece, &shown);
        if !pieces.iter().all(is_known) && self.is_heap(site, &standing) {
            self.heap(site, &pieces, memory, findings);
            return;
        }
        for piece in &pieces {
            let name = || {
                let levels: Vec<_> = standing.iter().map(|picture| picture.sprite.level).collect();
                let near = self.at(site).iter().map(|p| p.sprite.at.distance(spot.at) / spot.reach);
                let near = near.fold(f32::INFINITY, f32::min);
                let (name, height) = (self.position.describe(site, piece), self.height(site));
                format!(
                    "{name} of {height}, shown {levels:?}, nearest picture {near:.1} radii away"
                )
            };
            if shown(piece.level) {
                self.look(site, piece, self.facts(site, piece), memory, findings);
            } else if !self.covered_by_large(piece, spot)
                && !self.counted(site, piece, &shown)
                && !(self.is_covered_by_size(site, piece) && self.writes_height(site))
            {
                let under = (piece.level + 1..=pieces[pieces.len() - 1].level).any(shown);
                findings.add(if under { Cause::Buried } else { Cause::PieceMissing }, name);
            }
        }
        self.count(site, pieces[0], findings);
        for picture in &standing {
            let size = picture.bounds().map_or(0.0, |(a, b)| (b.x - a.x).max(b.y - a.y));
            let level = picture.sprite.level;
            let piece = pieces.iter().find(|piece| piece.level == level);
            if size < VISIBLE * spot.reach
                && !piece.is_some_and(|piece| self.has_symbol(piece, spot))
            {
                findings.add(Cause::Invisible, || picture.sprite.drawing.clone());
            }
        }
    }

    /// The pictures that stand for the levels of a site: the first of each level, where it is on
    /// its site or on a part of the stack that is. A large site reaches as far as it can be touched.
    /// A picture that is behind a higher one is not shown.
    fn standing(&self, site: Site, spot: &Spot) -> Vec<&Picture<'a>> {
        // The middle of a line, of a large piece or of any picture that is wider than its site can be
        // away from the spot.
        let spans = |picture: &Picture<'_>| {
            let level = picture.sprite.level;
            let piece = self.position.visible(site).find(|piece| piece.level == level);
            let is_wide = picture.bounds().is_some_and(|(low, high)| {
                (high.x - low.x).min(high.y - low.y) > 2.0 * WIDE * spot.reach
            });
            let is_long =
                is_wide || site.1 == SiteType::Edge || piece.is_some_and(|p| self.is_large(p));
            is_long && picture.covers(spot.at)
        };
        let mut levels = HashSet::new();
        let mut standing: Vec<&Picture<'a>> = vec![];
        for picture in self.at(site) {
            let at = picture.sprite.at;
            let on_stack = |below: &&Picture<'_>| {
                let away = below.sprite.at.distance(at);
                below.sprite.level < picture.sprite.level && away <= 2.0 * spot.reach
            };
            let placed = at.distance(spot.at) <= spot.reach
                || standing.iter().any(on_stack)
                || spans(picture)
                || self.is_touched_at(picture.sprite);
            if placed && levels.insert(picture.sprite.level) {
                standing.push(picture);
            }
        }
        let behind = |picture: &&Picture<'_>| {
            let above = standing.iter().filter(|front| front.sprite.level > picture.sprite.level);
            let above: Vec<_> = above.copied().collect();
            picture.is_behind(&above, PEEKS_OUT * spot.reach)
        };
        standing.iter().filter(|picture| !behind(picture)).copied().collect()
    }

    /// Whether a touch on the middle of a picture means the site that the picture belongs to.
    fn is_touched_at(&self, sprite: &Sprite) -> bool {
        let places: Vec<Place> = self.panel.spots.iter().map(|spot| spot.place).collect();
        let touched = self.painter.touched(self.number, self.panel.whole(sprite.at), 0.0, &places);
        let site = |place: Place| (place.kind, place.site);
        touched.map(site) == Some(site(sprite.place))
    }

    /// Whether a stack is painted as one picture that has something for each of its pieces, or for
    /// many of them and their number.
    fn is_heap(&self, site: Site, standing: &[&Picture<'_>]) -> bool {
        let [picture] = standing else { return false };
        let height = self.height(site);
        let top = self.position.visible(site).last();
        height > 1
            && top.is_some_and(|top| top.level == picture.sprite.level)
            && picture.copies() >= height.min(HEAP)
            && self.writes(site, &height.to_string())
    }

    /// Notes what a heap looks like. It stands for all of its pieces in any order.
    fn heap(&self, site: Site, pieces: &[&Piece], memory: &mut Memory, findings: &mut Findings) {
        let mut parts: Vec<Facts> = pieces.iter().map(|piece| self.facts(site, piece)).collect();
        parts.sort();
        self.look(site, pieces[pieces.len() - 1], Facts::all(parts), memory, findings);
    }

    fn is_large(&self, piece: &Piece) -> bool {
        self.position.component(piece).is_some_and(Component::is_large)
    }

    /// Whether a large piece is shown on this site by its picture on another one.
    fn covered_by_large(&self, piece: &Piece, spot: &Spot) -> bool {
        self.is_large(piece)
            && self.pictures.iter().any(|(&site, pictures)| {
                let same = self.position.visible(site).any(|other| other.what == piece.what);
                same && pictures.iter().any(|picture| picture.covers(spot.at))
            })
    }

    /// Whether a piece lies unseen under a larger one, as the author wants it to. Of equal pieces only
    /// the highest needs a picture.
    pub(super) fn is_covered_by_size(&self, site: Site, piece: &Piece) -> bool {
        let Some(spot) = self.spots.get(&site).filter(|_| self.position.is_nested) else {
            return false;
        };
        let size = |picture: &Picture<'_>| {
            picture.bounds().map_or(0.0, |(low, high)| (high.x - low.x).max(high.y - low.y))
        };
        let at = |level| self.at(site).iter().find(|picture| picture.sprite.level == level);
        let above = || self.position.visible(site).filter(|other| other.level > piece.level);
        let pictures: Vec<&Picture<'_>> = above().filter_map(|other| at(other.level)).collect();
        let is_smaller = |picture: &Picture<'_>| {
            let largest = pictures.iter().map(|other| size(other)).fold(0.0, f32::max);
            largest >= LARGER * size(picture)
        };
        match at(piece.level) {
            Some(own) => is_smaller(own) && own.is_behind(&pictures, PEEKS_OUT * spot.reach),
            None => {
                let mut equal = above().filter(|other| known(other) == known(piece));
                equal.find_map(|equal| at(equal.level)).is_some_and(is_smaller)
            }
        }
    }

    /// Whether a level left out of a tall stack is still known: the height is written on the site,
    /// and a level that is shown holds the same kind of piece.
    fn counted(&self, site: Site, piece: &Piece, shown: &impl Fn(usize) -> bool) -> bool {
        let mut above = self.position.visible(site).filter(|other| other.level > piece.level);
        above.any(|other| shown(other.level) && known(other) == known(piece))
            && self.writes_height(site)
    }

    /// Whether the height of a stack is written on its site.
    fn writes_height(&self, site: Site) -> bool {
        self.writes(site, &self.height(site).to_string())
    }

    /// How many levels the viewer knows of.
    pub(super) fn height(&self, site: Site) -> usize {
        self.position.visible(site).count()
    }

    /// Whether a number is written on a site, in one of its pictures or on the panel.
    fn writes(&self, site: Site, number: &str) -> bool {
        let on_panel = |shape: &Shape| {
            let Shape::Text { text, at, .. } = shape else { return false };
            text == number
                && self.spots.get(&site).is_some_and(|spot| spot.at.distance(*at) <= spot.reach)
        };
        self.at(site).iter().any(|picture| picture.texts().any(|text| text == number))
            || self.panel.under.iter().chain(&self.panel.over).any(on_panel)
    }

    /// The number of pieces on a site has to be written, unless the viewer may not know it.
    fn count(&self, site: Site, piece: &Piece, findings: &mut Findings) {
        if piece.count <= 1 {
            return;
        }
        let written = self.writes(site, &piece.count.to_string());
        let name = || self.position.describe(site, piece);
        if piece.hidden.count && written {
            findings.add(Cause::Leak, || format!("the number of {}", name()));
        } else if !piece.hidden.count && !written {
            findings.add(Cause::CountMissing, || format!("{} of {}", piece.count, name()));
        }
    }

    /// Notes what a piece looks like: all its pictures but the number of pieces on its site.
    fn look(
        &self,
        site: Site,
        piece: &Piece,
        facts: Facts,
        memory: &mut Memory,
        findings: &mut Findings,
    ) {
        let round = self.position.round;
        let numbers = [piece.count.to_string(), self.height(site).to_string()];
        let mut look = String::new();
        if self.is_partly_covered(site, piece) {
            look += "below another;";
        }
        let own_part = look.len();
        let mut names = HashSet::new();
        for picture in self.at(site).iter().filter(|p| p.sprite.level == piece.level) {
            if !names.insert(&picture.sprite.drawing) {
                findings.add(Cause::PieceExtra, || format!("two of {}", picture.sprite.drawing));
            }
            let counts = !piece.hidden.count
                && look.len() > own_part
                && picture.texts().next().is_some()
                && picture.texts().all(|text| numbers.iter().any(|number| number == text));
            if !counts {
                let number = memory.number(round, picture);
                look += &format!("{} {number};", picture.sprite.turn);
            }
        }
        let place = format!("{:?} {} {numbers:?}", (site.0, site.1), piece.level);
        let place = if piece.hidden.count { format!("{:?}", (site.0, site.1)) } else { place };
        let place = place + &self.known_numbers(piece);
        if self.ring(site) == Some(piece.state) {
            look += &format!("in the ring of player {}", piece.state);
        }
        let example = || self.position.describe(site, piece) + &self.position.viewer.whose();
        memory.looks.add((Medium::Picture, round), look, (facts, place), example);
    }

    /// Whether the author draws a symbol on a site in the colour of the owner of its piece, which is
    /// as large as a piece.
    fn has_symbol(&self, piece: &Piece, spot: &Spot) -> bool {
        let owner = usize::try_from(piece.who - 1).ok();
        let Some(colour) = owner.and_then(|owner| self.position.colours.get(owner)) else {
            return false;
        };
        self.panel.under.iter().any(|shape| {
            let Shape::Path { fill: Some(fill), .. } = shape else { return false };
            let Some((low, high)) = shape.bounds() else { return false };
            let size = (high.x - low.x).max(high.y - low.y);
            let away = low.towards(high, 0.5).distance(spot.at);
            fill == colour && away < 0.5 * spot.reach && size > spot.reach
        })
    }

    /// The player whose colour is painted around a site, as around a hole that is somebody's.
    fn ring(&self, site: Site) -> Option<i32> {
        let spot = self.spots.get(&site)?;
        let ring = |shape: &Shape| {
            let Shape::Path { fill: None, stroke: Some(stroke), .. } = shape else { return None };
            let (low, high) = shape.bounds()?;
            let is_around = low.towards(high, 0.5).distance(spot.at) < 0.5 * spot.reach
                && (1.6..8.0).contains(&((high.x - low.x) / spot.reach));
            let player = self.position.colours.iter().position(|colour| *colour == stroke.ink)?;
            i32::try_from(player + 1).ok().filter(|_| is_around)
        };
        self.panel.under.iter().find_map(ring)
    }

    /// The state and value of a piece, as far as the viewer knows them.
    fn known_numbers(&self, piece: &Piece) -> String {
        let hidden = piece.hidden;
        let state = (!hidden.state).then_some(piece.state);
        format!(" {state:?} {:?}", (!hidden.value).then_some(piece.value))
    }

    /// What a player has to be able to tell from a picture: what kind of thing it is, its owner
    /// and, where the rules use them, its rotation and whatever is unusual about its state and
    /// value. A die is known by the number it shows, and only the label tells the state and value of
    /// a piece that others cover in part.
    fn facts(&self, site: Site, piece: &Piece) -> Facts {
        if let Some(answer) = self.position.answer(piece) {
            return Facts::new([(format!("the answer {answer}"), false)]);
        }
        let flags = self.position.game.layout.features().flags;
        let hidden = piece.hidden;
        // A piece that is nobody's can change to being everybody's, which means nothing to players.
        let owned = (1..=self.position.players.len()).any(|player| piece.who == player as i32);
        let owner = self.position.component(piece).filter(|_| !owned);
        let owner = owner.map_or(piece.who, |component| component.owner);
        let owner = (format!("owner {owner}"), hidden.who);
        if let Some(face) = self.position.face(piece) {
            let shows = (format!("showing {face}"), hidden.what || hidden.state);
            return Facts::new([("a die".to_owned(), hidden.what), owner, shows]);
        }
        let sort = self.position.kind(piece).to_owned();
        let told = |name: &str, number: Number| {
            let told = number.is_shown.then_some(number.number);
            told.map_or_else(|| format!("the usual {name}"), |number| format!("{name} {number}"))
        };
        let state = self.position.state(piece, self.start).map(|state| told("state", state));
        let value = self.position.value(piece, self.start).map(|value| told("value", value));
        let rotation = flags.rotation.then(|| format!("rotation {}", piece.rotation));
        let numbers =
            [(state, hidden.state), (value, hidden.value), (rotation, hidden.rotation)].into_iter();
        let is_covered = self.is_partly_covered(site, piece);
        let numbers = numbers.filter(|&(_, is_hidden)| is_hidden || !is_covered);
        let used = numbers.filter_map(|(part, hidden)| Some((part?, hidden)));
        Facts::new([(sort, hidden.what), owner].into_iter().chain(used))
    }

    /// Whether the picture of a higher piece on the same site lies over a part of a piece.
    fn is_partly_covered(&self, site: Site, piece: &Piece) -> bool {
        let pictures = self.at(site).iter();
        let own = pictures.clone().find(|picture| picture.sprite.level == piece.level);
        let Some((low, high)) = own.and_then(Picture::bounds) else { return false };
        let above = pictures.filter(|picture| picture.sprite.level > piece.level);
        above
            .filter_map(Picture::bounds)
            .any(|(l, h)| l.x < high.x && low.x < h.x && l.y < high.y && low.y < h.y)
    }

    /// Pictures that show no piece, and numbers that say nothing true.
    fn extras(&self, findings: &mut Findings) {
        for (&site, pictures) in &self.pictures {
            for picture in pictures {
                let level = picture.sprite.level;
                let piece = self.position.visible(site).find(|piece| piece.level == level);
                let first = pictures.iter().find(|other| other.sprite.level == level);
                // Any number can belong to the picture of a piece, but not to the answer of a puzzle.
                let is_first = first.is_some_and(|first| std::ptr::eq(first, picture))
                    && !self.position.is_puzzle();
                let right =
                    piece.is_some_and(|piece| is_first || self.is_true(site, piece, picture));
                if !right {
                    let name = &picture.sprite.drawing;
                    findings.add(Cause::PieceExtra, || format!("{name} at {site:?}"));
                }
            }
        }
    }

    /// Whether every number in an additional picture is one that belongs to its piece.
    fn is_true(&self, site: Site, piece: &Piece, picture: &Picture<'_>) -> bool {
        let height = i32::try_from(self.height(site)).unwrap_or(i32::MAX);
        let counts = [piece.count, height].into_iter().filter(|&count| count > 1);
        let others = [piece.state, piece.value, piece.rotation];
        let allowed = counts.chain(others).chain(self.position.face(piece));
        let clues = self.position.is_puzzle().then(|| self.position.clues());
        let allowed: Vec<i32> = allowed.chain(clues.into_iter().flatten()).collect();
        let wrong = |text: &str| text.parse().is_ok_and(|number: i32| !allowed.contains(&number));
        !picture.texts().any(wrong)
    }

    /// Whether the scene is for a player, or for nobody, who may not see everything.
    pub(super) fn has_secrets(&self) -> bool {
        self.position.viewer != Viewer::All
    }
}
