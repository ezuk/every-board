//! The picture of one piece: what it is called, its colours, the picture that name finds, and what
//! the author puts under, over and on it.

use ludii_core::equipment::{Component, ComponentKind};
use ludii_core::game::Game;
use ludii_core::maths;
use ludii_core::play::Place;

use super::super::art::{self, Layer as ArtLayer, Part};
use super::super::look::{Colours, Corner, Layer, Look, Number, Style, Subject};
use super::super::seen::Seen;
use super::super::shape::{Colour, Ink, Path, Pos, Shape, join, pos};
use super::{Portrait, dice};
use crate::scene::palette;

/// The picture of a piece that covers one site.
pub(super) fn portrait(
    game: &Game,
    look: &Look,
    component: Option<&Component>,
    piece: Seen,
    subject: &Subject<'_>,
    ground: Colour,
) -> Portrait {
    let paint = colours(look, piece, component, subject, game.equipment.players).on(ground);
    fitted(drawn(game, look, component, piece, subject, paint))
}

/// The picture that the author gives a value of a deduction puzzle, in the place of its number.
pub(super) fn value(look: &Look, value: u32, place: Place, ground: Colour) -> Option<Portrait> {
    let number = value.to_string();
    // Java asks as if the value were a piece of the first player with this name.
    let site = Some((place.kind, place.site));
    let asked = Subject { owner: 1, name: &number, site, ..Subject::default() };
    let name = look.pieces.picture_name(&asked, &number);
    if name == number {
        return None;
    }
    let subject = Subject { name: &name, ..asked };
    let paint = Paint::of(look.players.colour(1), look.pieces.colours(&subject)).on(ground);
    // A number at the end of a piece's name is no part of its picture.
    let short = name.trim_end_matches(|c: char| c.is_ascii_digit());
    let shapes = picture(short, paint).unwrap_or_else(|| written(&name, paint));
    let (width, height) = look.pieces.scale(&subject);
    Some(fitted(shapes.iter().map(|shape| stretched(shape, width, height)).collect()))
}

/// Everything that is painted for a piece.
fn drawn(
    game: &Game,
    look: &Look,
    component: Option<&Component>,
    piece: Seen,
    subject: &Subject<'_>,
    paint: Paint,
) -> Vec<Shape> {
    let players = game.equipment.players;
    let layers = |over: bool| -> Vec<Shape> {
        let layers = look.pieces.layers(subject, over);
        layers.flat_map(|layer| added(look, layer, subject, players)).collect()
    };
    let numbers = [false, true].map(|value| look.pieces.number(subject, value));
    // The piece moves down to make room for a number above it.
    let room = numbers.iter().flatten().any(|number| number.room);
    let drop = pos(0.0, if room { 0.15 } else { 0.0 });
    let turn = turn(game, look, piece, subject);
    let own = own(game, look, component, piece, subject, paint);
    let mut shapes = layers(false);
    shapes.extend(turned(&own, turn).iter().map(|shape| shape.placed(drop, 1.0, 0.0)));
    shapes.extend(layers(true));
    for number in numbers.into_iter().flatten() {
        if let Some(shown) = told(component, piece, number) {
            shapes.push(written_number(shown, number, paint.secondary));
        }
    }
    shapes
}

/// The state or value that a number on a piece gives. A die shows its face, not the state of it.
fn told(component: Option<&Component>, piece: Seen, number: Number) -> Option<i32> {
    let is_die = component.is_some_and(Component::is_die);
    let shown = if number.value { piece.value } else { piece.state };
    shown.filter(|&shown| shown >= 0 && (number.value || !is_die))
}

/// Whether the author has the state of a piece, or its value, written on it.
pub(super) fn is_written(
    look: &Look,
    component: Option<&Component>,
    piece: Seen,
    subject: &Subject<'_>,
    value: bool,
) -> bool {
    let number = look.pieces.number(subject, value);
    number.is_some_and(|number| told(component, piece, number).is_some())
}

/// How far a piece is turned clockwise, in degrees: by the author, and by how it was played.
pub(super) fn turn(game: &Game, look: &Look, piece: Seen, subject: &Subject<'_>) -> f32 {
    let ways = game.layout.features().max_rotations.max(1);
    let played = piece.rotation.unwrap_or(0).max(0) as f32 * (360.0 / ways as f32);
    played + look.pieces.turn(subject) as f32
}

/// The picture of the piece itself, as large as the author asks and not yet turned.
fn own(
    game: &Game,
    look: &Look,
    component: Option<&Component>,
    piece: Seen,
    subject: &Subject<'_>,
    paint: Paint,
) -> Vec<Shape> {
    let style = component.and_then(|_| look.pieces.style(subject));
    let name = picture_name(look, component, subject);
    let mut shapes = match (component, &name) {
        (None, _) => unknown(look, paint),
        (Some(_), Name::Nothing) => vec![],
        (Some(_), Name::Of(name)) => match style {
            Some(Style::Text) => written(name, paint),
            Some(Style::ExtendedShogi) => shogi(name, paint),
            Some(Style::ExtendedXiangqi) => xiangqi(name, paint),
            Some(Style::NativeAmericanDice) => native(game, look, name, piece, subject),
            // A tile shows what the author puts on it, and no picture that goes with its name.
            Some(Style::Tile) if look.pieces.layers(subject, true).next().is_some() => vec![],
            _ => picture(name, paint).unwrap_or_else(|| {
                if is_replaced(look, subject) { vec![] } else { written(name, paint) }
            }),
        },
    };
    if let Some(component) = component
        && let ComponentKind::Die { faces, .. } = &component.kind
        && style != Some(Style::NativeAmericanDice)
        && look.pieces.layers(subject, true).next().is_none()
    {
        let face = piece.state.and_then(|state| usize::try_from(state).ok());
        let value = face.and_then(|face| faces.get(face).copied());
        shapes.extend(dice::face(name.text(), value, look.pieces.numbers_on_dice, paint.ink));
    }
    let (mut width, mut height) = look.pieces.scale(subject);
    // Beside the board the places touch each other, so nothing is larger than its place.
    if subject.container > 0 {
        (width, height) = (width.min(1.0), height.min(1.0));
    }
    shapes.iter().map(|shape| stretched(shape, width, height)).collect()
}

/// Whether the author puts a picture over a piece that is larger than the piece itself.
fn is_replaced(look: &Look, subject: &Subject<'_>) -> bool {
    let larger = |(a, b): (f32, f32)| a.max(b);
    let own = larger(look.pieces.scale(subject));
    look.pieces
        .layers(subject, true)
        .any(|layer| layer.image.is_some() && larger(layer.scale) > own)
}

/// A flat die with the lines on the side that it shows. The number is added in a game where another die
/// shows the same lines for another number.
fn native(game: &Game, look: &Look, name: &str, piece: Seen, subject: &Subject<'_>) -> Vec<Shape> {
    let mut shapes = dice::native(name, subject.state);
    let components = &game.equipment.components;
    let shown = |die: &Component, state: Option<i32>| {
        die.faces().get(usize::try_from(state?).ok()?).copied()
    };
    let die = piece.what.and_then(|what| components.get(what));
    let Some(number) = die.and_then(|die| shown(die, piece.state)) else { return shapes };
    let is_unclear = components.iter().filter(|die| die.is_die()).any(|die| {
        let subject = Subject { owner: die.owner, name: &die.name, ..*subject };
        let Name::Of(name) = picture_name(look, Some(die), &subject) else { return false };
        (0..die.faces().len() as i32).any(|state| {
            shown(die, Some(state)) != Some(number) && dice::native(&name, state) == shapes
        })
    });
    if is_unclear {
        shapes.push(Shape::text(number.to_string(), pos(0.0, 0.37), 0.26, palette::EDGE));
    }
    shapes
}

/// How bright a piece is at most to have light details. Plain red and dark green are brighter.
const DARK: f32 = 0.28;

/// The colours a piece is painted with.
#[derive(Clone, Copy, Debug)]
pub(super) struct Paint {
    /// Its silhouette.
    pub(super) fill: Colour,
    /// Its outline and details.
    pub(super) edge: Colour,
    /// Writing on it.
    pub(super) ink: Colour,
    /// Numbers on it.
    pub(super) secondary: Colour,
    /// A picture that is all lines, and whether it has an edge around it.
    pub(super) lines: (Colour, bool),
}

impl Paint {
    /// Any colours, for asking whether there is a picture.
    pub(super) const PLAIN: Self = Self {
        fill: palette::IVORY,
        edge: palette::EDGE,
        ink: palette::EDGE,
        secondary: palette::EDGE,
        lines: (palette::EDGE, false),
    };

    /// The colours that go with a silhouette of one colour. A dark piece has light details.
    pub(super) fn of(fill: Colour, named: Colours) -> Self {
        let fill = named.fill.unwrap_or(fill);
        let clear = fill.alpha < 128;
        let dark = fill.brightness() < DARK && !clear;
        let details = if dark { palette::PALE } else { palette::EDGE };
        let edge = named.edge.unwrap_or(details);
        let ink = fill.contrast();
        let secondary = named.secondary.unwrap_or(ink);
        // A picture that is all lines takes the colour of the piece. If that is nearly white, a named
        // colour of its edge is what tells whose it is.
        let pale = fill.brightness() > 0.9;
        let told = named.edge.filter(|edge| pale && edge.alpha > 128 && edge.brightness() > 0.15);
        let line = told.unwrap_or(if clear { edge } else { fill });
        Self { fill, edge, ink, secondary, lines: (line, true) }
    }

    /// Gives a piece without an outline one if it would be lost on what it lies on.
    pub(super) fn on(self, ground: Colour) -> Self {
        if self.edge.alpha > 0 || self.fill.alpha < 128 || !self.fill.is_near(ground) {
            return self;
        }
        Self { edge: self.fill.mixed(palette::EDGE, 0.5), ..self }
    }
}

fn colours(
    look: &Look,
    piece: Seen,
    component: Option<&Component>,
    subject: &Subject<'_>,
    players: i32,
) -> Paint {
    if piece.who.is_none() {
        return Paint::of(palette::NOBODY, Colours::default());
    }
    let owner = subject.owner.min(players + 1);
    let named = component.map_or_else(Colours::default, |_| look.pieces.colours(subject));
    let fill = look.players.colour(owner);
    // Dice and dominoes of everybody are pale, not the colour of a player.
    let fill = match component.map(|component| &component.kind) {
        Some(ComponentKind::Die { .. } | ComponentKind::Domino(..)) if owner > players => {
            palette::IVORY
        }
        _ => fill,
    };
    Paint::of(fill, named)
}

/// What a piece's picture is looked up by.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Name {
    /// The author asks for nothing to be seen.
    Nothing,
    Of(String),
}

impl Name {
    fn text(&self) -> &str {
        match self {
            Self::Nothing => "",
            Self::Of(name) => name,
        }
    }
}

/// Java's name for the shape of a die.
fn die_shape(faces: i32) -> &'static str {
    match faces {
        6 | 10 | 12 => "square",
        4 => "rectangle",
        2 => "paddle",
        _ => "triangle",
    }
}

/// The name that a component goes by when its picture is looked up.
pub(super) fn picture_name(
    look: &Look,
    component: Option<&Component>,
    subject: &Subject<'_>,
) -> Name {
    let Some(component) = component else { return Name::Nothing };
    let called = match &component.kind {
        ComponentKind::Die { count, .. } => die_shape(*count),
        _ => component.short_name.as_deref().unwrap_or(&component.name),
    };
    let mut name = look.pieces.picture_name(subject, called);
    if !component.is_die() {
        match look.pieces.family() {
            Some("Abstract") => name = "marker".to_owned(),
            Some("Defined" | "Themed" | "Basic" | "") | None => {}
            Some(family) => name = format!("{name}_{family}"),
        }
    }
    if name.eq_ignore_ascii_case("null") { Name::Nothing } else { Name::Of(name) }
}

/// The name of the picture that [`picture`] finds.
pub(super) fn found_name(name: &str) -> Option<String> {
    match name.to_lowercase() {
        own if matches!(own.as_str(), "marker" | "ball" | "seed" | "ring" | "chocolate") => {
            Some(own)
        }
        _ => art::name_for(name).map(str::to_owned),
    }
}

/// The picture that a name finds: one that is worked out, or one of Ludii's.
pub(super) fn picture(name: &str, paint: Paint) -> Option<Vec<Shape>> {
    match name.to_lowercase().as_str() {
        "marker" => Some(marker(paint)),
        "ball" => Some(ball(paint, 0.47)),
        "seed" => Some(ball(paint, 0.36)),
        "ring" => Some(ring(paint)),
        "chocolate" => Some(chocolate(paint)),
        _ => art::find(name).map(|layers| painted(&layers, paint)),
    }
}

/// A picture of Ludii's in some colours.
fn painted(layers: &[ArtLayer], paint: Paint) -> Vec<Shape> {
    // A picture without a silhouette is all lines, which take the colour of the piece so that the
    // players can be told apart.
    let solid = layers.iter().any(|layer| layer.part == Part::Fill);
    let (ink, edged) = paint.lines;
    let shape = |layer: &ArtLayer| match layer.part {
        _ if !solid && edged => Shape::filled(layer.path.clone(), ink).edged(paint.edge, 0.025),
        _ if !solid => Shape::filled(layer.path.clone(), ink),
        Part::Fill | Part::Inside => Shape::filled(layer.path.clone(), paint.fill),
        Part::Edge => Shape::filled(layer.path.clone(), paint.edge),
    };
    layers.iter().filter(|layer| layer.shows(paint.fill)).map(shape).collect()
}

fn disc(radius: f32, paint: Paint) -> Shape {
    Shape::filled(Path::circle(pos(0.0, 0.0), radius), paint.fill).edged(paint.edge, 0.04)
}

/// A flat counter with a ring near its rim.
fn marker(paint: Paint) -> Vec<Shape> {
    let inner = Path::circle(pos(0.0, 0.0), 0.34);
    let groove = paint.fill.mixed(paint.ink, 0.25);
    vec![disc(0.47, paint), Shape::lined(inner, groove, 0.035)]
}

/// A round bead with a shine.
fn ball(paint: Paint, radius: f32) -> Vec<Shape> {
    let shine = Path::circle(pos(-radius * 0.35, -radius * 0.35), radius * 0.24);
    let shine = Shape::filled(shine, paint.fill.mixed(palette::IVORY, 0.65));
    vec![disc(radius, paint), shine]
}

fn ring(paint: Paint) -> Vec<Shape> {
    let circle = Path::circle(pos(0.0, 0.0), 0.37);
    let rim = Shape::lined(circle.clone(), paint.edge, 0.2);
    vec![rim, Shape::lined(circle, paint.fill, 0.13)]
}

/// A bar of chocolate: a square cut into squares.
fn chocolate(paint: Paint) -> Vec<Shape> {
    let square = Path::rectangle(pos(-0.48, -0.48), 0.96, 0.96);
    let groove = paint.fill.mixed(paint.ink, 0.35);
    let mut shapes = vec![Shape::filled(square, paint.fill).edged(paint.edge, 0.03)];
    let block = Path::rectangle(pos(-0.34, -0.34), 0.68, 0.68);
    shapes.push(Shape::lined(block, groove, 0.04));
    let corners = [(-0.48, -0.48), (0.48, -0.48), (0.48, 0.48), (-0.48, 0.48)];
    let folds = corners.map(|(x, y)| Path::line([pos(x, y), pos(x * 0.708, y * 0.708)]));
    let folds = folds.into_iter().fold(Path::default(), Path::and);
    shapes.push(Shape::lined(folds, groove, 0.03));
    shapes
}

/// A piece without a picture: a counter with its name on it.
pub(super) fn written(name: &str, paint: Paint) -> Vec<Shape> {
    let name: String = name.chars().take(8).collect();
    let letters = name.chars().count().max(1) as f32;
    let size = (1.45 / letters).min(0.55);
    vec![disc(0.47, paint), Shape::text(name, pos(0.0, 0.0), size, paint.ink)]
}

/// Something that the viewer may not know the kind of.
fn unknown(look: &Look, paint: Paint) -> Vec<Shape> {
    let hidden = look.pieces.hidden.as_deref();
    match hidden {
        Some("null") => vec![],
        Some(name) => picture(name, paint).unwrap_or_else(|| written("?", paint)),
        None => written("?", paint),
    }
}

/// Characters on top of each other, around a point.
fn column(characters: &str, middle: Pos, size: f32, ink: Colour) -> impl Iterator<Item = Shape> {
    let many = characters.chars().count() as f32;
    characters.chars().enumerate().map(move |(row, character)| {
        let y = middle.y + (row as f32 - (many - 1.0) / 2.0) * size * 1.05;
        Shape::text(character, pos(middle.x, y), size, ink)
    })
}

/// A wedge of a large shogi game, with its characters.
fn shogi(name: &str, paint: Paint) -> Vec<Shape> {
    let Some(mut shapes) = picture("shogi_blank", paint) else { return written(name, paint) };
    let Some(characters) = art::shogi(name) else { return written(name, paint) };
    let many = characters.chars().count().max(1) as f32;
    let size = (0.66 / many).min(0.42);
    shapes.extend(column(characters, pos(0.0, 0.03), size, paint.ink));
    shapes
}

/// A disc with characters, or with a smaller picture for names that have none.
fn xiangqi(name: &str, paint: Paint) -> Vec<Shape> {
    let mut shapes = vec![disc(0.47, paint)];
    match art::xiangqi(name) {
        Some(characters) => {
            let many = characters.chars().count().max(1) as f32;
            shapes.extend(column(characters, pos(0.0, 0.0), (0.7 / many).min(0.5), paint.ink));
        }
        None => match picture(name, Paint { fill: paint.ink, edge: paint.fill, ..paint }) {
            Some(small) => shapes.extend(small.iter().map(|shape| stretched(shape, 0.66, 0.66))),
            None => return written(name, paint),
        },
    }
    shapes
}

/// A picture or text that the author puts under or over a piece.
pub(super) fn added(look: &Look, layer: &Layer, subject: &Subject<'_>, players: i32) -> Vec<Shape> {
    let fill = look.players.colour(subject.owner.min(players + 1));
    let edge = layer.colours.edge.unwrap_or(palette::EDGE);
    let paint = Paint::of(fill, Colours { edge: Some(edge), ..layer.colours });
    // A mark that is all lines takes the colour of edges, as in Java.
    let paint = Paint { lines: (edge, false), ..paint };
    let (width, height) = layer.scale;
    let at = pos(layer.offset.0 * (1.0 - width) / 2.0, layer.offset.1 * (1.0 - height) / 2.0);
    let image = layer.image.as_deref().and_then(|image| {
        let name = image.strip_suffix(".svg").unwrap_or(image);
        picture(name, paint).map(clear)
    });
    let mut shapes: Vec<Shape> = image
        .into_iter()
        .flatten()
        .map(|shape| stretched(&shape, width, height))
        .map(|shape| rotated(&shape, layer.turn as f32).placed(at, 1.0, 0.0))
        .collect();
    if let Some(text) = &layer.text {
        // As in Java it is black if the author names no colour, with a rim for dark pieces.
        let ink = layer.colours.fill.unwrap_or(palette::EDGE);
        shapes.push(Shape::sign(text.clone(), at, width.max(height), ink));
    }
    shapes
}

/// Leaves out what is painted with nothing.
fn clear(shapes: Vec<Shape>) -> Vec<Shape> {
    let visible = |ink: Ink| !matches!(ink, Ink::Colour(Colour { alpha: 0, .. }));
    let kept = shapes.into_iter().filter_map(|shape| match shape {
        Shape::Path { path, fill, stroke } => {
            let fill = fill.filter(|&fill| visible(fill));
            let stroke = stroke.filter(|stroke| visible(stroke.ink));
            (fill.is_some() || stroke.is_some()).then_some(Shape::Path { path, fill, stroke })
        }
        text @ Shape::Text { .. } => Some(text),
    });
    kept.collect()
}

/// The local state or the value of a piece, written where the author asks.
fn written_number(shown: i32, number: Number, colour: Colour) -> Shape {
    let scale = number.scale.min(2.0);
    let size = scale * if number.place == Corner::Middle { 0.5 } else { 0.32 };
    let edge = 0.5 - size / 2.0;
    let at = match number.place {
        Corner::Left => pos(-0.3, -edge),
        Corner::Right => pos(0.3, -edge),
        Corner::Top => pos(0.0, -edge),
        Corner::Middle | Corner::None => pos(0.0, 0.0),
    };
    let at = at.moved(number.offset.0 * scale, number.offset.1 * scale);
    Shape::sign(shown.to_string(), at, size, colour).within(0.95)
}

/// A shape made wider and taller.
pub(super) fn stretched(shape: &Shape, width: f32, height: f32) -> Shape {
    let mut shape = shape.map(|p| pos(p.x * width, p.y * height));
    let smaller = width.min(height);
    match &mut shape {
        Shape::Path { stroke: Some(stroke), .. } => stroke.width *= smaller,
        Shape::Text { size, .. } => *size *= smaller,
        Shape::Path { .. } => {}
    }
    shape
}

/// The shapes of a piece turned clockwise around the middle. What is written on it moves along as
/// one block, so that it still reads from top to bottom.
fn turned(shapes: &[Shape], degrees: f32) -> Vec<Shape> {
    let written = |shape: &Shape| match shape {
        Shape::Text { at, .. } => Some(*at),
        Shape::Path { .. } => None,
    };
    let places = shapes.iter().filter_map(written).map(|at| (at, at)).reduce(join);
    let middle = places.map_or(pos(0.0, 0.0), |(low, high)| low.towards(high, 0.5));
    let block = Shape::text("", middle, 0.0, palette::EDGE);
    let to = written(&rotated(&block, degrees)).unwrap_or(middle);
    let turned = shapes.iter().map(|shape| match shape {
        Shape::Text { .. } => shape.placed(pos(to.x - middle.x, to.y - middle.y), 1.0, 0.0),
        Shape::Path { .. } => rotated(shape, degrees),
    });
    turned.collect()
}

/// A shape turned clockwise around the middle. Text stays upright.
pub(super) fn rotated(shape: &Shape, degrees: f32) -> Shape {
    let degrees = degrees.rem_euclid(360.0);
    if degrees == 0.0 {
        return shape.clone();
    }
    let angle = maths::to_radians(f64::from(degrees));
    let (sin, cos) = (maths::sin(angle) as f32, maths::cos(angle) as f32);
    shape.map(|p| pos(p.x * cos - p.y * sin, p.x * sin + p.y * cos))
}

/// Shrinks shapes that reach outside their square, and says how much larger the square has to be.
pub(super) fn fitted(shapes: Vec<Shape>) -> Portrait {
    let bounds = shapes.iter().filter_map(|shape| match shape {
        Shape::Path { .. } => shape.bounds(),
        Shape::Text { .. } => None,
    });
    let reach = bounds
        .fold(0.5f32, |reach, (low, high)| reach.max(-low.x).max(-low.y).max(high.x).max(high.y));
    // A line along the edge of a square may stick out a little.
    let size = if reach > 0.56 { reach * 2.0 } else { 1.0 };
    let shapes = shapes.iter().map(|shape| stretched(shape, 1.0 / size, 1.0 / size)).collect();
    Portrait { shapes, size }
}
