//! Numbers, panels, labels, spots and sizes.

use std::collections::HashSet;

use ludii_app::picker::Offer;
use ludii_app::scene::shape::{Ink, Pos, Role, Shape, Step};
use ludii_app::scene::{Painter, Panel, PanelKind, Scene, Spot, Use};
use ludii_app::session::View;
use ludii_core::board::BoardKind;
use ludii_core::play::Place;

use super::position::{Position, Site};
use super::{Cause, Findings, Report, json};

/// The screen of a small iPhone that a panel is fitted into, in points.
const SCREEN: (f32, f32) = (375.0, 500.0);
/// How far a player may have to zoom in on the board.
const CLOSEST: f32 = 64.0;
/// The same for hands, decks and dice.
const CLOSEST_BESIDE: f32 = 4.0;
/// The smallest thing to touch that Apple asks for, in points.
const TOUCHABLE: f32 = 44.0;
/// The largest scene that is sent to an app, with its backdrops and drawings.
const LARGEST: usize = 512 << 10;
/// The width of an average character of a system font, compared with the height of its letters.
const GLYPH: f32 = 0.55;
/// How much something may stick out of its place, in units of a board that is 100 wide.
const SLACK: f32 = 0.5;

impl Findings {
    /// Every choice, status, player and panel has words, and choices and players differ.
    pub(super) fn words(&mut self, view: &View) {
        let players = view.players.iter().map(|player| &player.name);
        let choices = view.choices.iter().map(|choice| &choice.label);
        let panels = view.scene.panels.iter().map(|panel| &panel.label);
        let mut all = players.clone().chain(choices.clone()).chain(panels);
        if view.status.is_empty() || all.any(String::is_empty) {
            self.add(Cause::NoLabel, || "a status, player, choice or panel".into());
        }
        for labels in [players.collect::<Vec<_>>(), choices.collect()] {
            let mut known = HashSet::new();
            if let Some(label) = labels.iter().find(|label| !known.insert(label.as_str())) {
                self.add(Cause::SameLabel, || (*label).clone());
            }
        }
    }
}

/// The checks made at every position.
pub(super) fn cheap(position: &Position<'_>, scene: &Scene, findings: &mut Findings) {
    // A number that is not finite cannot be written as JSON or painted.
    if !finite(scene) {
        findings.add(Cause::NotFinite, || "in the scene".into());
    }
    let boardless = position.game.equipment.board.kind == BoardKind::Boardless;
    let mut labels = HashSet::new();
    for (number, panel) in scene.panels.iter().enumerate() {
        let name = || format!("{} ({number})", panel.label);
        // An app cannot place or scale a panel without a size.
        if !(panel.width > 0.0 && panel.height > 0.0) {
            findings.add(Cause::NoSize, name);
        }
        // Without a backdrop the player sees no board. A tray changes with the rows in use, so it is
        // painted under the pieces instead.
        let bare = match panel.kind {
            PanelKind::Board => panel.backdrop.as_ref().is_none_or(|shapes| shapes.is_empty()),
            _ => {
                !panel.under.iter().any(|shape| matches!(shape, Shape::Path { fill: Some(_), .. }))
            }
        };
        let sites = position.game.equipment.containers.get(number).map_or(0, |c| c.sites);
        let is_open = panel.kind == PanelKind::Board && (boardless || position.board_is_hidden);
        if bare && sites > 0 && !is_open {
            findings.add(Cause::NoBackdrop, name);
        }
        let backdrop = panel.backdrop.iter().flat_map(|shapes| shapes.iter());
        if backdrop.chain(&panel.under).chain(&panel.over).any(|shape| shape.bounds().is_none()) {
            findings.add(Cause::NoOutline, name);
        }
        // Screen readers and keyboards know places by their labels alone.
        for spot in &panel.spots {
            if spot.label.is_empty() {
                findings.add(Cause::NoLabel, || format!("a spot of {}", name()));
            } else if !labels.insert(spot.label.as_str()) {
                findings.add(Cause::SameLabel, || spot.label.clone());
            }
        }
        // What sticks out of its panel is cut off or covers the panel next to it.
        if let Some(what) = outside(scene, panel) {
            findings.add(Cause::Outside, || format!("{what} in {}", name()));
        }
    }
}

/// The places marked for a touch are exactly those that the viewer can choose, and the last move
/// is not marked where the viewer may not know of a piece, unless it was their own move or they saw
/// a piece disappear there.
pub(super) fn marks(
    position: &Position<'_>,
    seen_before: Option<&HashSet<Site>>,
    scene: &Scene,
    offer: &Offer,
    findings: &mut Findings,
) {
    let site = |place: &Place| (place.kind, place.site);
    let spots = || scene.panels.iter().flat_map(|panel| &panel.spots);
    let marked = |usable: Use| -> HashSet<_> {
        spots().filter(|spot| spot.usable == usable).map(|spot| site(&spot.place)).collect()
    };
    let wanted = |places: &[Place]| -> HashSet<_> { places.iter().map(site).collect() };
    for (usable, places) in [(Use::Open, &offer.places), (Use::Instead, &offer.instead)] {
        let (marked, wanted) = (marked(usable), wanted(places));
        if let Some(other) = marked.symmetric_difference(&wanted).next() {
            findings.add(Cause::WrongMark, || format!("{usable:?}: {other:?}"));
        }
    }
    for (number, panel) in scene.panels.iter().enumerate() {
        let recent = panel.under.iter().chain(&panel.over).filter(|shape| is_recent(shape));
        let middles: Vec<Pos> =
            recent.filter_map(Shape::bounds).map(|(low, high)| low.towards(high, 0.5)).collect();
        for spot in &panel.spots {
            let site = (number, spot.place.kind, spot.place.site);
            let top = position.pieces.get(&site).and_then(|pieces| pieces.last());
            let hidden = top.is_some_and(|top| top.hidden.all);
            if hidden
                && !position.is_own_move
                && !seen_before.is_some_and(|seen| seen.contains(&site))
                && middles.iter().any(|at| at.distance(spot.at) < 0.5 * spot.reach)
            {
                findings.add(Cause::Leak, || format!("the last move at \"{}\"", spot.label));
            }
        }
    }
}

fn is_recent(shape: &Shape) -> bool {
    let recent = Ink::Role(Role::Recent);
    match shape {
        Shape::Path { fill, stroke, .. } => {
            *fill == Some(recent) || stroke.is_some_and(|stroke| stroke.ink == recent)
        }
        Shape::Text { .. } => false,
    }
}

/// The checks made at the opening, the middle and the end.
pub(super) fn thorough(painter: &Painter, scene: &Scene, report: &mut Report) {
    let findings = &mut report.findings;
    for (number, panel) in scene.panels.iter().enumerate() {
        let closest = closest(panel);
        // Two sites in one place cannot both be seen or touched.
        if let Some((apart, [one, other])) = closest
            && apart <= one.reach * 0.25
        {
            findings.add(Cause::SpotsCoincide, || format!("{} and {}", one.label, other.label));
        }
        touches(painter, number, panel, findings);
        wide(panel, findings);
        // A player has to be able to hit a site with a finger, and no other one, after zooming in as
        // far as they can.
        let scale = (SCREEN.0 / panel.width).min(SCREEN.1 / panel.height);
        let zoom = if number == 0 { scene.zoom.min(CLOSEST) } else { CLOSEST_BESIDE };
        let apart = closest.map_or(f32::INFINITY, |(apart, _)| apart);
        for spot in &panel.spots {
            let size = apart.min(2.0 * spot.reach) * scale * zoom;
            if size.is_finite() {
                report.smallest = Some(report.smallest.map_or(size, |small| small.min(size)));
            }
            if size < TOUCHABLE {
                findings
                    .add(Cause::SitesTooSmall, || format!("{size:.1} points in {}", panel.label));
            }
        }
    }
    // Text inside a drawing has to fit into its square.
    for drawing in &scene.drawings {
        for shape in &drawing.shapes {
            if let Shape::Text { text, size, .. } = shape
                && width(text, *size) > 1.0
            {
                findings.add(Cause::TextTooWide, || format!("\"{text}\" in {}", drawing.name));
            }
        }
    }
    // Every position is sent to the app as text, which has to stay quick to read.
    let bytes = json(scene).len();
    report.largest = report.largest.max(bytes);
    if bytes > LARGEST {
        report.findings.add(Cause::SceneTooLarge, || format!("{bytes} bytes"));
    }
}

fn width(text: &str, size: f32) -> f32 {
    GLYPH * size * text.chars().count() as f32
}

/// The two spots of different sites that are closest together, and how far apart they are.
fn closest(panel: &Panel) -> Option<(f32, [&Spot; 2])> {
    let mut spots: Vec<_> = panel.spots.iter().collect();
    spots.sort_by(|a, b| a.at.x.total_cmp(&b.at.x));
    let mut closest: Option<(f32, [&Spot; 2])> = None;
    for (number, one) in spots.iter().enumerate() {
        for other in &spots[number + 1..] {
            let most = closest.map_or(f32::INFINITY, |(apart, _)| apart);
            if other.at.x - one.at.x >= most {
                break;
            }
            let apart = other.at.distance(one.at);
            let same_site =
                one.place.kind == other.place.kind && one.place.site == other.place.site;
            if apart < most && !same_site {
                closest = Some((apart, [one, other]));
            }
        }
    }
    closest
}

/// A touch on the middle of a spot has to mean its site and level.
fn touches(painter: &Painter, number: usize, panel: &Panel, findings: &mut Findings) {
    let places: Vec<Place> = panel.spots.iter().map(|spot| spot.place).collect();
    for spot in &panel.spots {
        let touched = painter.touched(number, panel.whole(spot.at), 0.0, &places);
        if touched != Some(spot.place) {
            findings.add(Cause::TouchMisses, || format!("{} gives {touched:?}", spot.label));
            return;
        }
    }
}

/// Writing on a panel has to stay inside it, and writing on a site inside the site.
fn wide(panel: &Panel, findings: &mut Findings) {
    let backdrop = panel.backdrop.iter().flat_map(|shapes| shapes.iter());
    for shape in backdrop.chain(&panel.under).chain(&panel.over) {
        let Shape::Text { text, at, size, .. } = shape else { continue };
        let wide = width(text, *size);
        let site = panel.spots.iter().find(|spot| spot.at.distance(*at) < spot.reach * 0.5);
        let room = site.map_or(f32::INFINITY, |spot| 2.0 * spot.reach);
        let inside = at.x - wide / 2.0 >= -SLACK && at.x + wide / 2.0 <= panel.width + SLACK;
        if wide > room + SLACK || !inside {
            findings.add(Cause::TextTooWide, || format!("\"{text}\" in {}", panel.label));
        }
    }
}

/// The first thing that sticks out of a panel: a spot's middle or the painted part of a piece.
fn outside(scene: &Scene, panel: &Panel) -> Option<String> {
    let inside = |p: Pos| {
        (-SLACK..=panel.width + SLACK).contains(&p.x)
            && (-SLACK..=panel.height + SLACK).contains(&p.y)
    };
    if let Some(spot) = panel.spots.iter().find(|spot| !inside(spot.at)) {
        return Some(spot.label.clone());
    }
    panel.pieces.iter().find_map(|piece| {
        let drawing = scene.drawings.iter().find(|drawing| drawing.name == piece.drawing)?;
        let out = drawing.shapes.iter().any(|shape| {
            let placed = shape.placed(piece.at, piece.size, piece.turn);
            matches!(shape, Shape::Path { .. })
                && placed.bounds().is_some_and(|(low, high)| !inside(low) || !inside(high))
        });
        out.then(|| format!("piece {}", piece.drawing))
    })
}

fn finite_at(p: Pos) -> bool {
    p.x.is_finite() && p.y.is_finite()
}

fn finite_shape(shape: &Shape) -> bool {
    match shape {
        Shape::Path { path, stroke, .. } => {
            stroke.is_none_or(|stroke| stroke.width.is_finite())
                && path.0.iter().all(|step| match *step {
                    Step::Move(a) | Step::Line(a) => finite_at(a),
                    Step::Quad(a, b) => finite_at(a) && finite_at(b),
                    Step::Cubic(a, b, c) => finite_at(a) && finite_at(b) && finite_at(c),
                    Step::Close => true,
                })
        }
        Shape::Text { at, size, .. } => finite_at(*at) && size.is_finite(),
    }
}

fn finite(scene: &Scene) -> bool {
    let drawings = scene.drawings.iter().flat_map(|drawing| &drawing.shapes).all(finite_shape);
    drawings
        && scene.panels.iter().all(|panel| {
            let backdrop = panel.backdrop.iter().flat_map(|shapes| shapes.iter());
            panel.width.is_finite()
                && panel.height.is_finite()
                && backdrop.chain(&panel.under).chain(&panel.over).all(finite_shape)
                && panel.pieces.iter().all(|piece| {
                    finite_at(piece.at)
                        && piece.size.is_finite()
                        && piece.turn.is_finite()
                        && piece.from.is_none_or(|from| finite_at(from.at))
                })
                && panel.spots.iter().all(|spot| finite_at(spot.at) && spot.reach.is_finite())
        })
}
