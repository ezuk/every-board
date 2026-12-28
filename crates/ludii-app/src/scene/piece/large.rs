//! Tiles, large pieces and dominoes, which take the shape of the cells they cover.

use std::collections::BTreeMap;

use ludii_core::budget::{Budget, CancelFlag};
use ludii_core::equipment::{Component, ComponentKind, TilePath};
use ludii_core::game::Game;
use ludii_core::play::Place;

use super::super::frame::Frame;
use super::super::look::{Colours, Look, Style, Subject};
use super::super::seen::{Seen, Sight};
use super::super::shape::{Path, Pos, Shape, Step, join, pos};
use super::face::{self, Paint, rotated, stretched};
use super::{Portrait, Site, dice, kind_name, look_at};
use crate::scene::palette;

/// Far more work than finding the cells of any piece.
const WORK: u64 = 1 << 20;

/// Whether a piece is drawn as the cells it covers.
pub(super) fn covers_cells(component: &Component) -> bool {
    component.is_large() || matches!(component.kind, ComponentKind::Tile { .. })
}

/// The cells a piece covers where it is, or where it would fit for one that waits beside the board.
fn cells(
    game: &Game,
    board: &Frame,
    component: &Component,
    state: i32,
    place: &Site<'_>,
) -> Vec<i32> {
    let topology = &game.equipment.board.topology;
    let budget = Budget::new(WORK, CancelFlag::new());
    let on_board = place.container == 0;
    if !component.is_large() {
        // A tile covers its own cell. One that waits takes the shape of a cell of the board.
        let cell = if on_board { place.site } else { 0 };
        return board.outline(cell).map(|_| vec![cell]).unwrap_or_default();
    }
    if on_board {
        return component.covers(topology, place.site, state, &budget);
    }
    let tried = 0..topology.cells.len() as i32;
    let whole = |start| Some(component.covers(topology, start, state, &budget));
    tried.filter_map(whole).find(|covered| !covered.is_empty()).unwrap_or_default()
}

/// The sides of a piece on the board that covers more than its own site, if the highest one on a
/// site is such a piece.
pub(crate) fn sides(sight: &Sight<'_>, board: &Frame, place: Place) -> Option<Path> {
    let (_, piece) = sight.levels(place.kind, place.site).last()?;
    let component = look_at(sight, piece).filter(|component| component.is_large())?;
    let site = Site::new(sight.game, board, place, pos(0.0, 0.0));
    if site.container != 0 {
        return None;
    }
    let cells = cells(sight.game, board, component, piece.state.unwrap_or(0), &site);
    let cells: Vec<Path> =
        cells.into_iter().filter_map(|cell| board.outline(cell)).cloned().collect();
    Some(outline(&cells)).filter(|sides| !sides.0.is_empty())
}

/// The square of a picture, laid over the cells that a piece covers.
#[derive(Clone, Copy)]
struct Square {
    /// The point of the board in its middle.
    middle: Pos,
    /// How long its sides are on the board.
    span: f32,
    /// The box around the cells, in the square.
    low: Pos,
    high: Pos,
}

impl Square {
    /// The square for a box around some cells. It has the site in its middle, if there is one.
    fn over(low: Pos, high: Pos, site: Option<Pos>) -> Self {
        let middle = site.unwrap_or_else(|| low.towards(high, 0.5));
        let reach = |low: f32, high: f32, middle: f32| (middle - low).max(high - middle) * 2.0;
        let across = reach(low.x, high.x, middle.x);
        let span = across.max(reach(low.y, high.y, middle.y)).max(0.01);
        let empty = Self { middle, span, low, high };
        Self { low: empty.unit(low), high: empty.unit(high), ..empty }
    }

    /// A point of the board, in the square from -0.5 to 0.5.
    fn unit(&self, at: Pos) -> Pos {
        pos((at.x - self.middle.x) / self.span, (at.y - self.middle.y) / self.span)
    }
}

/// A piece that is being drawn over the cells it covers.
struct Cover<'a> {
    game: &'a Game,
    look: &'a Look,
    piece: Seen,
    subject: Subject<'a>,
    paint: Paint,
    square: Square,
    /// The radius of a cell, in the square.
    radius: f32,
}

/// The picture of a tile or large piece. Its square is as large as the cells it covers.
pub(super) fn portrait(
    game: &Game,
    look: &Look,
    board: &Frame,
    component: &Component,
    piece: Seen,
    place: &Site<'_>,
) -> Portrait {
    let subject = place.subject(Some(component), piece);
    let paint = paint(game, look, component, piece, &subject);
    let cells = cells(game, board, component, piece.state.unwrap_or(0), place);
    let outlines: Vec<&Path> = cells.into_iter().filter_map(|cell| board.outline(cell)).collect();
    let around = outlines.iter().flat_map(|path| path.positions()).map(|p| (p, p)).reduce(join);
    let Some((low, high)) = around else {
        return Portrait { shapes: face::written(kind_name(component), paint), size: 1.0 };
    };
    let on_board = place.container == 0;
    let site = board.centre(place.kind, place.site).filter(|_| on_board);
    let square = Square::over(low, high, site);
    let radius = board.radius / square.span;
    let cover = Cover { game, look, piece, subject, paint, square, radius };
    let shapes = match &component.kind {
        ComponentKind::Domino(first, second) => cover.domino([*first, *second]),
        kind => cover.tile(kind, &outlines),
    };
    let on_site = cover.square.span / (place.frame.radius * 2.0);
    let (size, shrink) = if on_board { (on_site, 1.0) } else { (1.0, waiting(&shapes)) };
    let shapes = shapes.iter().map(|shape| stretched(shape, shrink, shrink)).collect();
    Portrait { shapes, size }
}

/// How much a piece is shrunk that waits beside the board, so that it has a little room around it.
/// The lines of a tile can end outside its cell. They have to fit as well.
fn waiting(shapes: &[Shape]) -> f32 {
    const PART: f32 = 0.92;
    let paths = shapes.iter().filter(|shape| matches!(shape, Shape::Path { .. }));
    let painted = paths.filter_map(Shape::bounds).reduce(join);
    let reach = painted.map_or(0.0, |(low, high)| {
        [-low.x, -low.y, high.x, high.y].into_iter().fold(0.0, f32::max)
    });
    if 2.0 * reach * PART > 1.0 { PART / (2.0 * reach) } else { PART }
}

fn paint(
    game: &Game,
    look: &Look,
    component: &Component,
    piece: Seen,
    subject: &Subject<'_>,
) -> Paint {
    if piece.who.is_none() {
        return Paint::of(palette::NOBODY, Colours::default());
    }
    let players = game.equipment.players;
    let shared = subject.owner > players;
    let fill = match component.kind {
        ComponentKind::Domino(..) if shared => palette::IVORY,
        _ => look.players.colour(subject.owner.min(players + 1)),
    };
    let named = look.pieces.colours(subject);
    // The details of a dark tile are light, but its edge lies on the board.
    Paint { edge: named.edge.unwrap_or(palette::EDGE), ..Paint::of(fill, named) }
}

impl Cover<'_> {
    /// How far the piece is turned clockwise, in degrees.
    fn turn(&self) -> f32 {
        face::turn(self.game, self.look, self.piece, &self.subject)
    }

    /// What the author puts under or over the piece. It is as large as a cell and turns with it.
    fn layers(&self, over: bool) -> impl Iterator<Item = Shape> {
        let players = self.game.equipment.players;
        let layers = self.look.pieces.layers(&self.subject, over);
        let shapes =
            layers.flat_map(move |layer| face::added(self.look, layer, &self.subject, players));
        let (turn, side) = (self.turn(), self.radius * 2.0);
        shapes.map(move |shape| rotated(&stretched(&shape, side, side), turn))
    }

    /// Two halves with dots. The second half comes first when the piece lies the other way round.
    fn domino(&self, [first, second]: [i32; 2]) -> Vec<Shape> {
        let turned = self.piece.state.is_some_and(|state| state >= 2);
        let values = if turned { [second, first] } else { [first, second] };
        let mut shapes = halves(self.square.low, self.square.high, values, self.paint);
        if self.look.pieces.style(&self.subject) == Some(Style::Tile) {
            shapes.extend(self.layers(true));
        }
        shapes
    }

    /// The cells as one area, with any lines that a tile has on it.
    fn tile(&self, kind: &ComponentKind, outlines: &[&Path]) -> Vec<Shape> {
        let Self { square, paint, .. } = self;
        let cells: Vec<Path> = outlines.iter().map(|path| path.map(|p| square.unit(p))).collect();
        let edge = Shape::lined(outline(&cells), paint.edge, self.radius * 0.14);
        let whole = cells.into_iter().fold(Path::default(), Path::and);
        let mut shapes = vec![Shape::filled(whole, paint.fill), edge];
        shapes.extend(self.layers(false));
        if let ComponentKind::Tile { paths: Some(lines), .. } = kind {
            let drawn = tile_paths(self.look, lines, square.high.x - square.low.x, *paint);
            shapes.extend(drawn.iter().map(|shape| rotated(shape, self.turn())));
        }
        shapes.extend(self.layers(true));
        shapes
    }
}

/// The sides of some cells that only one of them has.
fn outline(cells: &[Path]) -> Path {
    let key = |p: Pos| ((p.x * 1000.0).round() as i32, (p.y * 1000.0).round() as i32);
    let mut sides = BTreeMap::new();
    for cell in cells {
        let (mut start, mut last) = (None, None);
        for &step in &cell.0 {
            let (end, step) = match step {
                Step::Move(p) => {
                    (start, last) = (Some(p), Some(p));
                    continue;
                }
                Step::Line(p) | Step::Quad(_, p) | Step::Cubic(_, _, p) => (p, step),
                Step::Close => match start {
                    Some(start) => (start, Step::Line(start)),
                    None => continue,
                },
            };
            if let Some(from) = last.filter(|&from| key(from) != key(end)) {
                let ends = (key(from).min(key(end)), key(from).max(key(end)));
                sides.entry(ends).and_modify(|side| *side = None).or_insert(Some((from, step)));
            }
            last = Some(end);
        }
    }
    let side = |(from, step): (Pos, Step)| Path(vec![Step::Move(from), step]);
    sides.into_values().flatten().map(side).fold(Path::default(), Path::and)
}

/// The lines of a tile whose sides are as long as `side`, joining the middles of its four sides.
fn tile_paths(look: &Look, lines: &[TilePath], side: f32, paint: Paint) -> Vec<Shape> {
    let half = side / 2.0;
    let middles = [pos(0.0, -half), pos(half, 0.0), pos(0.0, half), pos(-half, 0.0)];
    let middle = |side: i32| usize::try_from(side).ok().and_then(|side| middles.get(side).copied());
    let centre = pos(0.0, 0.0);
    let lines = lines.iter().filter_map(|line| {
        let (from, to) = (middle(line.from)?, middle(line.to)?);
        let pulled = |end: Pos| end.towards(centre, 0.666);
        let curve = Path(vec![Step::Move(from), Step::Cubic(pulled(from), pulled(to), to)]);
        let colour = look.players.colour(line.colour);
        let under = Shape::lined(curve.clone(), paint.ink, side * 0.24);
        Some([under, Shape::lined(curve, colour, side * 0.17)])
    });
    lines.flatten().collect()
}

/// A domino over the box from `low` to `high`, with the dots of each half.
fn halves(low: Pos, high: Pos, values: [i32; 2], paint: Paint) -> Vec<Shape> {
    let (width, height) = (high.x - low.x, high.y - low.y);
    let short = width.min(height);
    let inset = short * 0.05;
    let corner = low.moved(inset, inset);
    let body = Path::rounded(corner, width - inset * 2.0, height - inset * 2.0, short * 0.16);
    let mut shapes = vec![Shape::filled(body, paint.fill).edged(palette::EDGE, short * 0.06)];
    let middle = low.towards(high, 0.5);
    let wide = width >= height;
    let across = if wide { pos(0.0, short * 0.35) } else { pos(short * 0.35, 0.0) };
    let divider =
        Path::line([middle.moved(-across.x, -across.y), middle.moved(across.x, across.y)]);
    shapes.push(Shape::lined(divider, paint.ink, short * 0.04));
    let long = width.max(height);
    for (half, value) in values.into_iter().enumerate() {
        let along = (half as f32 - 0.5) * long / 2.0;
        let at = if wide { middle.moved(along, 0.0) } else { middle.moved(0.0, along) };
        let square = short.min(long / 2.0);
        let dots = pips(value, paint);
        shapes.extend(dots.iter().map(|dot| stretched(dot, square, square).placed(at, 1.0, 0.0)));
    }
    shapes
}

/// The dots of one half of a domino, up to nine, or else the number.
fn pips(value: i32, paint: Paint) -> Vec<Shape> {
    if value <= 6 {
        return dice::face("square", Some(value), false, paint.ink);
    }
    if value > 9 {
        return dice::face("square", Some(value), true, paint.ink);
    }
    let mut places = vec![(-1.0, -1.0), (0.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (0.0, 1.0)];
    places.push((1.0, 1.0));
    match value {
        7 => places.push((0.0, 0.0)),
        8 => places.extend([(-1.0, 0.0), (1.0, 0.0)]),
        _ => places.extend([(-1.0, 0.0), (1.0, 0.0), (0.0, 0.0)]),
    }
    let dot = |&(x, y): &(f32, f32)| Path::circle(pos(x * 0.24, y * 0.24), 0.065);
    let path = places.iter().map(dot).fold(Path::default(), Path::and);
    vec![Shape::filled(path, paint.ink)]
}
