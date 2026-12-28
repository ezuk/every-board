//! What to draw for a position, worked out once for both apps.
//!
//! A [`Scene`] is made for one viewer and holds nothing that the viewer may not know. It is made of
//! panels: the board, and next to it hands, decks and dice. Each has positions of its own, starting
//! at its top left corner. An app decides where the panels go and how large they are, paints them,
//! and says where one was touched.

pub mod art;
mod board;
mod brief;
mod carried;
mod coords;
mod drawn;
mod dye;
mod frame;
pub(crate) mod look;
mod marks;
mod palette;
pub mod picture;
mod piece;
mod seen;
pub mod shape;
mod solved;
#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};
use std::ops::RangeInclusive;
use std::sync::Arc;

use ludii_core::equipment::{ComponentKind, ContainerKind};
use ludii_core::game::{Flags, Game, MatchTrial};
use ludii_core::play::Place;
use ludii_core::site::{OFF, SiteType};
use serde::Serialize;

use crate::words::Words;
pub(crate) use carried::Told;
pub use dye::World;
pub(crate) use dye::{Dyes, On};
use frame::Frame;
pub use look::Look;
pub(crate) use look::When;
use marks::Decor;
pub use piece::{Specimen, borrowed_pictures, specimens_of as specimens};
pub(crate) use seen::{Seen, Sight};
use shape::{Colour, Pos, Shape, pos};

/// A picture of a game in progress for one viewer.
#[derive(Clone, Debug, Serialize)]
pub struct Scene {
    /// Whether this scene is complete. If not, it leaves out the backdrops and drawings that the app
    /// already has from earlier scenes of the same session. If so, the app should drop those.
    pub complete: bool,
    /// The world of colours that the game is in. Nothing if the colours are the plain ones.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub world: Option<World>,
    /// What each colour of the scene is by night, also of the parts that it leaves out.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub night: BTreeMap<String, String>,
    /// How many times the board can be enlarged when it fills a small phone. A finger then fits
    /// every place.
    pub zoom: f32,
    /// The board first, and then hands, decks and dice.
    pub panels: Vec<Panel>,
    /// The pictures that the pieces in the panels refer to.
    pub drawings: Vec<Drawing>,
}

impl Default for Scene {
    fn default() -> Self {
        let (panels, drawings) = (vec![], vec![]);
        Self { complete: true, world: None, night: BTreeMap::new(), zoom: 1.0, panels, drawings }
    }
}

/// A picture of a piece, around the middle of a square from -0.5 to 0.5.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Drawing {
    /// What pieces call it. The same name always means the same picture within a game.
    pub name: String,
    /// What to paint, from back to front.
    pub shapes: Vec<Shape>,
    /// The number of the shape that is the body of the piece. Light falls on it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<usize>,
}

/// What a panel shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum PanelKind {
    /// The board.
    Board,
    /// Pieces waiting next to the board.
    Hand,
    /// Dice.
    Dice,
    /// A deck of cards.
    Deck,
}

/// One container and what is in it.
#[derive(Clone, Debug, Serialize)]
pub struct Panel {
    /// What it shows.
    pub kind: PanelKind,
    /// The player it belongs to. 0 means nobody in particular.
    pub owner: i32,
    /// What a screen reader calls it.
    pub label: String,
    /// Its width.
    pub width: f32,
    /// Its height.
    pub height: f32,
    /// The empty container, from back to front. It never changes during a round.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub backdrop: Option<Arc<Vec<Shape>>>,
    /// The numbers of the shapes of the backdrop that the board is made of. By night they are wood.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub grained: Vec<usize>,
    /// Whether it has no area of its own, so that apps lay a sheet below it.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub bare: bool,
    /// Marks under the pieces, such as the last move.
    pub under: Vec<Shape>,
    /// The pieces, from back to front.
    pub pieces: Vec<Sprite>,
    /// Marks over the pieces, such as where the player can go.
    pub over: Vec<Shape>,
    /// The places that can be touched and read out.
    pub spots: Vec<Spot>,
    /// Set when the panel shows only a part of its container, enlarged.
    #[serde(skip)]
    pub(crate) window: Option<board::Window>,
    /// How many of the first shapes under and of the last ones over belong to the board and are no
    /// marks of play.
    #[serde(skip)]
    pub(crate) of_board: (usize, usize),
}

/// The screen of a small phone, in points.
const PHONE: Pos = pos(375.0, 500.0);
/// How wide a place is that a finger can hit, in points.
const FINGER: f32 = 44.0;
/// How many times any board can be enlarged, and no board more than that.
const ZOOM: RangeInclusive<f32> = 4.0..=64.0;

impl Panel {
    /// How many times a panel that fills a small phone has to be enlarged, until a finger fits
    /// into a room that is this wide on it.
    fn zoom(&self, room: f32) -> f32 {
        let scale = (PHONE.x / self.width).min(PHONE.y / self.height);
        let needed = (FINGER / (room * scale)).ceil();
        needed.max(*ZOOM.start()).min(*ZOOM.end())
    }
}

/// One piece on a panel.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Sprite {
    /// The name of its picture.
    pub drawing: String,
    /// The site whose contents it shows.
    #[serde(skip)]
    pub place: Place,
    /// Which level of a stack it is on, or is written on.
    #[serde(skip)]
    pub level: usize,
    /// The level up to which a larger piece would hide one like this below it, as the author wants.
    #[serde(skip)]
    pub lid: usize,
    /// Where its middle is.
    pub at: Pos,
    /// How large its picture's square is.
    pub size: f32,
    /// How far it is turned clockwise, in degrees.
    #[serde(skip_serializing_if = "is_zero")]
    pub turn: f32,
    /// Where it was before the move that was just made.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<Origin>,
}

impl Sprite {
    fn new(drawing: String, level: usize, at: Pos, size: f32) -> Self {
        let place = Place::new(SiteType::Cell, OFF);
        Self { drawing, place, level, lid: 0, at, size, turn: 0.0, from: None }
    }

    /// Whether it lies unseen under a larger piece.
    pub fn is_covered(&self) -> bool {
        self.level < self.lid
    }
}

#[expect(clippy::trivially_copy_pass_by_ref, reason = "serde passes a reference")]
fn is_zero(number: &f32) -> bool {
    *number == 0.0
}

/// Where a piece came from.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Origin {
    /// The number of the panel.
    pub panel: usize,
    /// Where the piece was on it.
    pub at: Pos,
}

/// Why a player might touch a place now.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Use {
    /// Touching it does nothing.
    None,
    /// It has been picked. Touching it again lets go of it.
    Picked,
    /// It can be picked next.
    Open,
    /// It can be picked in place of what has been picked so far.
    Instead,
}

/// A place that can be touched.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Spot {
    /// What kind of site it is.
    #[serde(skip)]
    pub place: Place,
    /// Its middle.
    pub at: Pos,
    /// How far it reaches in every direction.
    pub reach: f32,
    /// What a screen reader says about it.
    pub label: String,
    /// Whether it can be touched now.
    #[serde(rename = "use")]
    pub usable: Use,
    /// Whether something can be seen on it.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub occupied: bool,
}

/// The places that stand out in a scene.
#[derive(Clone, Debug, Default)]
pub struct Marks {
    /// What the player has picked so far.
    pub picked: Vec<Place>,
    /// What the player can pick next.
    pub open: Vec<Place>,
    /// What the player can pick in place of what has been picked.
    pub instead: Vec<Place>,
    /// Where the last move went from and to.
    pub recent: Vec<Place>,
    /// The pieces that have just moved.
    pub moved: Vec<Moved>,
    /// Places that are spoken of, ringed like what has been picked.
    pub shown: Vec<Place>,
}

/// A piece that has just moved, or a whole stack.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Moved {
    /// Where it was.
    pub from: Place,
    /// Where it is.
    pub to: Place,
    /// Whether everything on the site moved.
    pub stack: bool,
}

impl Marks {
    fn usable(&self, place: Place) -> Use {
        let is = |&other: &Place| same_site(other, place);
        if self.picked.iter().chain(&self.shown).any(is) {
            Use::Picked
        } else if self.open.iter().any(is) {
            Use::Open
        } else if self.instead.iter().any(is) {
            Use::Instead
        } else {
            Use::None
        }
    }
}

/// Everything about how a game looks that does not change while it is played.
#[derive(Clone, Debug)]
pub struct Painter {
    panels: Vec<Base>,
    look: Look,
    /// What is written on pieces that look like others.
    tags: piece::Tags,
    /// The colour that lies under most pieces on the board.
    ground: Colour,
    /// How wide the room is that a finger has on each place of the board.
    room: f32,
    /// The pictures drawn so far.
    painted: piece::Painted,
    /// What colours become in scenes, if they are not the plain ones.
    dyes: Option<Dyes>,
}

/// What a player has chosen to see.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Preferences {
    /// Coordinates around the board.
    pub coordinates: bool,
    /// The colours of the world of the game in place of plain ones.
    pub dyed: bool,
}

/// What it takes to make the scene of one position.
struct Work<'a> {
    sight: Sight<'a>,
    marks: &'a Marks,
    words: Words<'a>,
    drawings: piece::Drawings<'a>,
    /// What the author adds to the board in this position.
    changing: Decor,
    /// Whether the numbers in the container that is being filled stand below the pieces.
    is_numbered_below: bool,
}

/// A container without its contents.
#[derive(Clone, Debug)]
struct Base {
    frame: Frame,
    /// How the container is laid out.
    form: board::Form,
    backdrop: Arc<Vec<Shape>>,
    /// The backdrop in the colours that it is shown in, and which of its shapes the board is made of.
    shown: Arc<Vec<Shape>>,
    grained: Vec<usize>,
    /// The colour of its owner, if it is a tray. The rows in use are painted anew in each position.
    strip: Option<Colour>,
    /// Where all sites that can be touched are, if some of them are closer together than usual.
    crowd: Vec<Pos>,
    /// The colours of its sites that say nothing about them.
    plain: BTreeSet<[u8; 3]>,
    /// The boxes around what is written on it, in the positions of the frame.
    writing: Vec<(Pos, Pos)>,
    /// Where the top left corner of the panel is in the positions of the frame.
    corner: Pos,
    size: Pos,
}

/// The board as it is before anything is put on it, with what the author adds to it.
fn empty(game: &Game, look: &Look, form: board::Form, frame: &Frame) -> Vec<Shape> {
    let mut decor = Decor::new(game, look, frame, None);
    let mut shapes = form.backdrop(game, frame, look, &decor);
    let colours = piece::site_colours(&shapes, frame, game.default_site);
    decor.part_from_lines(game, piece::ground(colours));
    shapes.extend(decor.over);
    shapes
}

/// How much room is left around a board, as a part of its size.
const MARGIN: f32 = 2.0;

/// The kinds of sites on the board that the rules of a game are about.
fn kinds_in_use(game: &Game) -> Vec<SiteType> {
    let named = |kind| match kind {
        SiteType::Cell => Flags::CELL,
        SiteType::Edge => Flags::EDGE,
        SiteType::Vertex => Flags::VERTEX,
    };
    let own = game.equipment.board.default_site;
    SiteType::ALL.into_iter().filter(|&kind| kind == own || game.flags.has(named(kind))).collect()
}

impl Painter {
    /// Works out where everything is and what the empty board looks like.
    pub fn new(game: &Game, look: &Look, preferences: Preferences) -> Self {
        let equipment = &game.equipment;
        let form = board::Form::of(&equipment.board, look);
        let mut board = form.frame(&equipment.board, look);
        let kinds = kinds_in_use(game);
        board.part_nested_cells(&kinds);
        let room = board.room_for_finger(&kinds);
        let mut panels = vec![];
        let mut ground = palette::PAPER;
        for (index, container) in equipment.containers.iter().enumerate() {
            let (form, frame, shapes, strip) = if index == 0 {
                let mut shapes = empty(game, look, form, &board);
                let kind = equipment.board.default_site;
                ground = piece::ground(piece::site_colours(&shapes, &board, kind));
                if preferences.coordinates && !look.board.hidden() {
                    let coordinates = coords::draw(&equipment.board, form, &board, &shapes);
                    shapes.extend(coordinates);
                }
                (form, board.clone(), shapes, None)
            } else {
                let has = |wanted: fn(&ComponentKind) -> bool| {
                    equipment.components.iter().any(|component| wanted(&component.kind))
                };
                let dominoes = has(|kind| matches!(kind, ComponentKind::Domino(..)));
                let tiles = has(|kind| matches!(kind, ComponentKind::Tile { .. }));
                let frame = Frame::beside(container, &board, dominoes);
                let players = game.layout.features().players as i32;
                let owner = Some(container.owner).filter(|owner| (1..=players).contains(owner));
                let strip = owner.map(|owner| look.players.colour(owner));
                let shapes = board::tray(&frame, strip, 1);
                // Seeds that wait off a mancala board look like those on it.
                let form = match form {
                    board::Form::Mancala => form,
                    _ => board::Form::Tray { is_square: tiles || dominoes },
                };
                (form, frame, shapes, strip)
            };
            let on_lines = index == 0
                && equipment.board.default_site != SiteType::Cell
                && matches!(form, board::Form::Plain | board::Form::Boxed);
            let reach = if on_lines { frame.radius } else { 0.0 };
            let (low, high) = frame.bounds;
            let sites = (low.moved(-reach, -reach), high.moved(reach, reach));
            let drawn = shapes.iter().filter_map(Shape::bounds);
            let (low, high) = drawn.fold(sites, shape::join);
            let margin = if index == 0 { MARGIN } else { 0.0 };
            let (low, high) = (low.moved(-margin, -margin), high.moved(margin, margin));
            let size = pos(high.x - low.x, high.y - low.y);
            let texts = shapes.iter().filter(|shape| matches!(shape, Shape::Text { .. }));
            let writing = texts.filter_map(Shape::bounds).collect();
            let kind = if index == 0 { equipment.board.default_site } else { SiteType::Cell };
            let plain = piece::plain_colours(&piece::site_colours(&shapes, &frame, kind));
            let shapes = shapes.iter().map(|shape| shape.map(|p| p.moved(-low.x, -low.y)));
            let backdrop = Arc::new(if index == 0 { shapes.collect() } else { vec![] });
            let is_crowded = index == 0 && room < frame.radius * 2.0;
            let crowd = if is_crowded { frame.spots(&kinds).collect() } else { vec![] };
            panels.push(Base {
                frame,
                form,
                shown: backdrop.clone(),
                backdrop,
                grained: vec![],
                strip,
                crowd,
                plain,
                writing,
                corner: low,
                size,
            });
        }
        let (look, tags) = (look.clone(), piece::tags(game, look));
        let mut dyes = preferences.dyed.then(|| Dyes::new(look.world));
        if let Some(dyes) = &mut dyes {
            for base in &mut panels {
                base.grained = dye::grained(&base.backdrop, base.size);
                base.shown = dyes.board(&base.backdrop).into();
            }
            for number in 1..=game.layout.features().players as i32 {
                dyes.ink(look.players.colour(number).into(), On::Piece);
            }
        }
        Self { panels, look, tags, ground, room, painted: piece::Painted::default(), dyes }
    }

    /// The empty container of a panel.
    pub fn backdrop(&self, panel: usize) -> &[Shape] {
        self.panels.get(panel).map_or(&[], |base| &base.backdrop)
    }

    /// The colour that lies under most pieces on the board.
    pub fn ground(&self) -> Colour {
        self.ground
    }

    /// The panel that a place is on, and where on it a touch means it.
    pub fn locate(&self, place: Place) -> Option<(usize, Pos)> {
        self.find(|frame| frame.spot(place.kind, place.site))
    }

    /// The panel with the frame that has a position, and where on it that is.
    fn find(&self, at: impl Fn(&Frame) -> Option<Pos>) -> Option<(usize, Pos)> {
        // Only the board has other sites than cells.
        self.panels.iter().enumerate().find_map(|(index, base)| {
            Some((index, at(&base.frame)?.moved(-base.corner.x, -base.corner.y)))
        })
    }

    /// Which of some places a touch means: the closest one, if it is close enough. `reach` widens
    /// what counts as close, but never beyond a tenth of a board.
    pub fn touched(&self, panel: usize, at: Pos, reach: f32, places: &[Place]) -> Option<Place> {
        let base = self.panels.get(panel)?;
        let at = at.moved(base.corner.x, base.corner.y);
        let near = places.iter().filter_map(|&place| {
            let away = base.frame.spot(place.kind, place.site)?.distance(at);
            let outlined = place.kind == SiteType::Cell
                && base.frame.outline(place.site).is_some_and(|outline| outline.contains(at));
            let zoned =
                base.frame.zone(place.kind, place.site).is_some_and(|zone| zone.contains(at));
            let is_close = away <= base.frame.radius.max(reach.clamp(0.0, frame::SPAN / 10.0));
            // Of two places above each other, the higher one is meant.
            let nearness = away - base.frame.height(place.kind, place.site) as f32 * 0.01;
            (outlined || zoned || is_close).then_some((nearness, place))
        });
        near.min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, place)| place)
    }

    /// The places of a panel that can be meant at some point: not those below another of them where
    /// a piece lies on top.
    pub(crate) fn uncovered(
        &self,
        panel: usize,
        at: Pos,
        mut places: Vec<Place>,
        has_piece: impl Fn(Place) -> bool,
    ) -> Vec<Place> {
        let Some(base) = self.panels.get(panel) else { return places };
        let at = at.moved(base.corner.x, base.corner.y);
        let height = |place: &Place| base.frame.height(place.kind, place.site);
        let covers = |place: &&Place| {
            let middle = base.frame.centre(place.kind, place.site);
            height(place) > 0
                && middle.is_some_and(|middle| middle.distance(at) <= base.frame.radius)
                && has_piece(**place)
        };
        let highest = places.iter().filter(covers).map(height).max().unwrap_or(0);
        places.retain(|place| height(place) >= highest);
        places
    }

    /// The scene of a position that nobody is playing, with nothing marked. It shows what is hidden
    /// from some players too.
    pub fn position(&self, game: &Game, trial: &MatchTrial) -> Scene {
        let sight = Sight { game, play: trial.play(), legal: trial.legal(), viewer: None };
        self.scene(sight, &Marks::default())
    }

    /// The scene of a position.
    pub(crate) fn scene(&self, sight: Sight<'_>, marks: &Marks) -> Scene {
        let words = Words { game: sight.game, look: &self.look };
        let Some(board) = self.panels.first().map(|base| &base.frame) else {
            return Scene::default();
        };
        let mut changing = Decor::new(sight.game, &self.look, board, Some(&sight.known()));
        changing.part_from_lines(sight.game, self.ground);
        let mut work = Work {
            sight,
            marks,
            words,
            drawings: piece::Drawings::new(
                &self.look,
                board,
                &self.tags,
                self.ground,
                &self.painted,
            ),
            changing,
            is_numbered_below: false,
        };
        let game = sight.game;
        let board = self.panels.first().map(|base| &base.frame);
        let checked = board.map_or(vec![], |frame| marks::checked(&sight, &self.look, frame));
        let taken = marks::taken(game, sight.play, sight.legal, &marks.picked);
        let decisive = marks::decisive(&sight);
        let containers = game.equipment.containers.iter().zip(&self.panels);
        let origin = |place: Place| {
            let moved = marks.moved.iter().find(|moved| same_site(moved.to, place))?;
            let (panel, at) = self.find(|frame| frame.centre(moved.from.kind, moved.from.site))?;
            Some((Origin { panel, at }, moved.stack))
        };
        let panels = containers.map(|(container, base)| {
            let kinds: &[SiteType] = match container.kind {
                ContainerKind::Board => &[SiteType::Cell, SiteType::Edge, SiteType::Vertex],
                _ => &[SiteType::Cell],
            };
            let mut panel = Panel {
                kind: match container.kind {
                    ContainerKind::Board => PanelKind::Board,
                    ContainerKind::Hand => PanelKind::Hand,
                    ContainerKind::Dice { .. } => PanelKind::Dice,
                    ContainerKind::Deck => PanelKind::Deck,
                },
                owner: container.owner,
                label: words.container(container),
                width: base.size.x,
                height: base.size.y,
                backdrop: Some(base.shown.clone()),
                grained: base.grained.clone(),
                bare: self.dyes.is_some() && dye::is_bare(&base.backdrop, base.size),
                under: vec![],
                pieces: vec![],
                over: vec![],
                spots: vec![],
                window: None,
                of_board: (0, 0),
            };
            panel.under = base.form.under(&work.sight, &base.frame, &self.look);
            work.is_numbered_below =
                panel.kind != PanelKind::Board && base.has_wide_number(&work.sight);
            for &kind in kinds {
                let mut sites: Vec<(i32, Pos)> = base.frame.sites(kind).collect();
                // Lower places first, so that higher pieces are painted over them.
                sites.sort_by_key(|&(site, _)| base.frame.height(kind, site));
                for (site, at) in sites {
                    let place = Place::new(kind, site);
                    let is_in = |places: &[Place]| places.iter().any(|&p| same_site(p, place));
                    let fate = Fate {
                        checked: is_in(&checked),
                        taken: is_in(&taken),
                        decisive: decisive.iter().find(|&&p| same_site(p, place)).map(|p| p.level),
                    };
                    base.fill(&mut panel, &mut work, place, at, origin(place), fate);
                }
            }
            if !panel.over.is_empty() {
                let written = piece::readable(&work.drawings, &panel.pieces);
                marks::open(&mut panel.over, &written, base.frame.radius * 0.06);
            }
            if panel.kind == PanelKind::Board {
                // Half of each line around a cell lies on it, and stays free of its new colour.
                let half = marks::line_width(game, &base.frame) / 2.0;
                let mut under = work.changing.cells(&base.frame, half).collect::<Vec<_>>();
                under.extend(work.changing.over.iter().cloned());
                let costs = marks::costs(&work.sight, &self.look, &base.frame);
                panel.of_board = (under.len(), costs.len());
                panel.under.splice(0..0, under);
                panel.over.extend(costs);
            } else {
                base.add_tray(&mut panel, marks);
            }
            panel.shift(base.corner);
            panel.window = base.form.finish(&work.sight, &base.frame, base.corner, &mut panel);
            panel.keep_inside(&work.drawings);
            panel
        });
        let mut panels: Vec<Panel> = panels.collect();
        // Positions on a board that is shown in part are those of the part.
        if let Some(window) = panels.first().and_then(|board| board.window) {
            let origins = panels.iter_mut().flat_map(|panel| &mut panel.pieces);
            for origin in origins.filter_map(|piece| piece.from.as_mut()).filter(|o| o.panel == 0) {
                origin.at = window.to_panel(origin.at);
            }
        }
        let zoom = panels.first().map_or(1.0, |board| board.zoom(self.room));
        let drawings = work.drawings.into_vec();
        let scene = Scene { zoom, panels, drawings, ..Scene::default() };
        match &self.dyes {
            Some(dyes) => dyes.clone().scene(scene),
            None => scene,
        }
    }
}

impl Base {
    /// Adds the pieces, marks and spot of one site.
    fn fill(
        &self,
        panel: &mut Panel,
        work: &mut Work<'_>,
        place: Place,
        middle: Pos,
        origin: Option<(Origin, bool)>,
        fate: Fate,
    ) {
        let kind = place.kind;
        let radius = self.frame.radius;
        let Work { sight, marks, words, drawings, changing, is_numbered_below } = work;
        let usable = marks.usable(place);
        let spot = self.frame.spot(kind, place.site).unwrap_or(middle);
        let mut pieces = self.form.pieces(sight, drawings, &self.frame, place, middle);
        let mut at = middle;
        // A piece that does not reach its spot would hide the one of the other site in the middle.
        let reaches_spot = |piece: &Sprite| piece.size / 2.0 >= spot.distance(middle);
        if spot != middle && !pieces.iter().any(reaches_spot) {
            at = spot;
            pieces = self.form.pieces(sight, drawings, &self.frame, place, at);
        }
        piece::drop_covered_marks(sight, drawings, &self.frame, place, &mut pieces);
        if let Some((origin, stack)) = origin {
            // Only the highest piece arrived, with any number that is written on it.
            let top = pieces.iter().map(|piece| piece.level).max();
            let arrived = pieces.iter_mut().filter(|piece| stack || Some(piece.level) == top);
            arrived.for_each(|piece| piece.from = Some(origin));
        }
        if *is_numbered_below {
            piece::number_below(&mut pieces, at, radius);
        }
        let is_used =
            kind == sight.game.equipment.board.default_site || panel.kind != PanelKind::Board;
        let is = |&other: &Place| same_site(other, place);
        let Fate { checked, taken, decisive } = fate;
        let recent = marks.recent.iter().any(is);
        if pieces.is_empty() && usable == Use::None && !is_used && !recent && !taken {
            return;
        }
        let look = drawings.look;
        let of_level = |level: i32| pieces.iter().find(|piece| piece.level as i32 == level);
        let anchor = match decisive.and_then(of_level) {
            Some(piece) if self.form == board::Form::Rack => piece.at,
            _ => self.form.anchor(sight, look, &self.frame, place, at),
        };
        let shown = match usable {
            _ if decisive.is_some() => Use::Picked,
            // Every empty site of a puzzle can be filled, so saying it of each one only hides the clues.
            Use::Open if sight.is_puzzle() => Use::None,
            usable => usable,
        };
        let on_pieces = |ring: f32| match shown {
            Use::None if !(recent || taken || checked) => 0.0,
            _ => piece::ring_covered(drawings, &pieces, anchor, radius * ring),
        };
        let covered = on_pieces(marks::RING);
        // A disc ends at one distance, but corners reach past several rings.
        let is_cut = |ring: &f32| (f32::EPSILON..1.0).contains(&on_pieces(*ring));
        let is_round =
            || (0..8).map(|step| marks::RING + 0.08 * step as f32).filter(is_cut).count() < 2;
        // Marks lie closer to small pieces if other sites are near.
        let is_near = !pieces.is_empty() && !self.crowd.is_empty();
        let is_free = |room: &f32| on_pieces(marks::RING * room / radius) == 0.0;
        let room = is_near.then(|| self.rooms(spot).find(is_free)).flatten();
        let is_marked = shown != Use::None || taken || checked || recent;
        let large = is_marked.then(|| piece::sides(sight, &self.frame, place)).flatten();
        let mark = marks::Mark {
            place,
            at: anchor,
            room: room.unwrap_or(radius),
            last: self.form.last(sight, look, &self.frame, place, middle),
            form: self.form,
            usable: shown,
            taken,
            checked,
            recent,
            is_coloured: recent && (changing.colours(place) || !self.is_plain(middle)),
            decisive: decisive.is_some(),
            pieces: &pieces,
            large: large.as_ref(),
            covered,
            is_round: recent && covered >= marks::HIDDEN && is_round(),
            has_corners: covered >= marks::HIDDEN
                && (f32::EPSILON..marks::ROUND).contains(&on_pieces(marks::CORNERS)),
            written_around: is_marked
                && piece::writing(drawings, &pieces).any(|writing| {
                    // The mark of an edge goes through its middle.
                    place.kind == SiteType::Edge
                        || farthest(writing, anchor) > radius * marks::WRITING
                }),
            written_below: self
                .writing
                .iter()
                .any(|&writing| closest(writing, anchor) < radius * marks::DOT),
        };
        marks::draw(panel, &self.frame, &mark);
        let mut label = words.site(sight, place, &pieces);
        if decisive.is_some() {
            label.push_str(", decided the game");
        }
        let occupied = !pieces.is_empty();
        panel.pieces.extend(pieces.into_iter().map(|piece| Sprite { place, ..piece }));
        panel.spots.push(Spot { place, at: spot, reach: radius, label, usable, occupied });
    }
}

impl Base {
    /// How far marks around a spot can reach, from half the way to the next spot up to the usual.
    fn rooms(&self, spot: Pos) -> impl Iterator<Item = f32> {
        const STEPS: u8 = 4;
        let radius = self.frame.radius;
        let others = self.crowd.iter().map(|other| other.distance(spot) / 2.0);
        let least = others.filter(|&room| room > radius * 0.01).fold(radius, f32::min);
        (0..STEPS).map(move |step| least + (radius - least) * f32::from(step) / f32::from(STEPS))
    }

    /// Whether the board has no colour at a position that could matter.
    fn is_plain(&self, at: Pos) -> bool {
        let at = at.moved(-self.corner.x, -self.corner.y);
        let seen = piece::colours_at(&self.backdrop, &[at], self.frame.radius);
        seen.keys().all(|rgb| self.plain.contains(rgb))
    }

    /// Whether some number of pieces has so many digits that it would cover most of a piece.
    fn has_wide_number(&self, sight: &Sight<'_>) -> bool {
        self.frame
            .sites(SiteType::Cell)
            .any(|(site, _)| sight.count(SiteType::Cell, site).is_some_and(|count| count >= 100))
    }

    /// Paints a tray with every row that something is or happens on. The rows below hold nothing
    /// but empty places and are left out, so that the rest can be larger.
    fn add_tray(&self, panel: &mut Panel, marks: &Marks) {
        let used = panel.spots.iter().filter(|spot| spot.occupied || spot.usable != Use::None);
        let moved = marks.moved.iter().map(|moved| moved.from);
        let busy = marks.recent.iter().copied().chain(moved);
        let busy = busy.filter_map(|place| self.frame.centre(place.kind, place.site));
        let rows = board::rows(&self.frame, used.map(|spot| spot.at).chain(busy));
        let below = board::below(&self.frame, rows);
        // The line around the strip needs as much room below as above.
        let line = self.frame.bounds.0.y - self.corner.y;
        panel.height = below + line - self.corner.y;
        panel.spots.retain(|spot| spot.at.y < below);
        let tray = board::tray(&self.frame, self.strip, rows);
        panel.under.splice(0..0, tray.into_iter().chain([board::places(&self.frame, rows)]));
    }
}

impl Panel {
    /// Moves pieces that would stick out of the panel back into it.
    fn keep_inside(&mut self, drawings: &piece::Drawings<'_>) {
        // Where the middle goes of something that reaches from `low` to `high`.
        let inside = |at: f32, low: f32, high: f32, room: f32| {
            if high - low > room { room / 2.0 } else { at + (-low).max(0.0).min(room - high) }
        };
        for piece in &mut self.pieces {
            let reach = piece.size * std::f32::consts::FRAC_1_SQRT_2;
            let is_inside = |at: f32, room: f32| at >= reach && at <= room - reach;
            if is_inside(piece.at.x, self.width) && is_inside(piece.at.y, self.height) {
                continue;
            }
            let placed = |shape: &Shape| shape.placed(piece.at, piece.size, piece.turn).bounds();
            let shapes = drawings.shapes(&piece.drawing).iter();
            if let Some((low, high)) = shapes.filter_map(placed).reduce(shape::join) {
                let x = inside(piece.at.x, low.x, high.x, self.width);
                piece.at = pos(x, inside(piece.at.y, low.y, high.y, self.height));
            }
        }
    }

    /// Where a position of this panel is on the whole container.
    pub fn whole(&self, at: Pos) -> Pos {
        self.window.map_or(at, |window| window.to_frame(at))
    }

    /// Where a position of the whole container is on this panel.
    pub(crate) fn part(&self, at: Pos) -> Pos {
        self.window.map_or(at, |window| window.to_panel(at))
    }

    /// Makes positions start at the top left corner. Those of the backdrop already do.
    fn shift(&mut self, corner: Pos) {
        let moved = |p: Pos| p.moved(-corner.x, -corner.y);
        for shape in self.under.iter_mut().chain(&mut self.over) {
            *shape = shape.map(moved);
        }
        for piece in &mut self.pieces {
            piece.at = moved(piece.at);
        }
        for spot in &mut self.spots {
            spot.at = moved(spot.at);
        }
    }
}

/// What threatens the pieces on one site, and whether they ended the game.
#[derive(Clone, Copy, Debug)]
struct Fate {
    checked: bool,
    taken: bool,
    /// The level of the piece that ended the game, or -1 for everything on the site.
    decisive: Option<i32>,
}

/// How far the farthest corner of a box is from a position.
fn farthest((low, high): (Pos, Pos), at: Pos) -> f32 {
    let far = |low: f32, high: f32, at: f32| (at - low).abs().max((high - at).abs());
    pos(far(low.x, high.x, at.x), far(low.y, high.y, at.y)).distance(pos(0.0, 0.0))
}

/// How far a box is from a position. It is 0 inside.
fn closest((low, high): (Pos, Pos), at: Pos) -> f32 {
    pos(at.x.max(low.x).min(high.x), at.y.max(low.y).min(high.y)).distance(at)
}

/// Whether two places are the same site, whatever the level.
fn same_site(a: Place, b: Place) -> bool {
    (a.kind, a.site) == (b.kind, b.site)
}
