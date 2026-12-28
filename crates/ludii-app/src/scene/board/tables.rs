//! Boards of the backgammon family: two rows of points with a bar in the middle, and checkers that
//! line up from the edge towards the centre.

use ludii_core::board::Board;
use ludii_core::play::Place;
use ludii_core::site::SiteType;

use super::geometry::all;
use crate::scene::frame::Frame;
use crate::scene::look::{BoardPart, Column, Look, Subject};
use crate::scene::piece::{self, Drawings};
use crate::scene::shape::{Colour, Path, Pos, Step, pos};
use crate::scene::{Shape, Sight, Sprite};

const WIDTH: f32 = 100.0;
const HEIGHT: f32 = 84.0;
/// The width of the frame around the board.
const RIM: f32 = 3.0;
/// The room between the checkers of the two rows.
const MIDDLE: f32 = 3.0;
/// How far a checker on top of others sticks out, compared with its size.
const LIFT: f32 = 0.2;
/// The most checkers drawn on one point.
const MOST: usize = 15;

const FRAME: Colour = Colour::hex(0x7A4A2B);
const FIELD: Colour = Colour::hex(0xD9BE92);
const DARK: Colour = Colour::hex(0x8C4A33);
const LIGHT: Colour = Colour::hex(0xF1E2C2);

/// The shape of the places for checkers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Points {
    /// Triangles, as on a backgammon board.
    Pointed,
    /// Long places with round ends, as on medieval boards.
    Rounded,
}

/// The column and row of every vertex, and the number of columns.
fn columns(board: &Board) -> Option<(Vec<(usize, usize)>, usize)> {
    let vertices = &board.topology.vertices;
    let low = vertices.iter().map(|v| v.centre.x).reduce(f64::min)?;
    let mut xs: Vec<f64> = vertices.iter().map(|v| v.centre.x).collect();
    xs.sort_by(f64::total_cmp);
    let step = xs.windows(2).map(|w| w[1] - w[0]).filter(|&d| d > 0.001).reduce(f64::min)?;
    let ys = || vertices.iter().map(|v| v.centre.y);
    let (bottom, top) = (ys().reduce(f64::min)?, ys().reduce(f64::max)?);
    let row = |y: f64| match y {
        y if (y - top).abs() < 0.001 => Some(0),
        y if (y - bottom).abs() < 0.001 => Some(1),
        _ => None,
    };
    let column = |x: f64| ((x - low) / step).round() as usize;
    let places: Vec<(usize, usize)> = vertices
        .iter()
        .map(|v| row(v.centre.y).map(|row| (column(v.centre.x), row)))
        .collect::<Option<_>>()?;
    let count = places.iter().map(|&(column, _)| column + 1).max()?;
    (top - bottom > 0.001 && count <= 30).then_some((places, count))
}

/// Whether a board has two rows of points.
pub(super) fn fits(board: &Board) -> bool {
    columns(board).is_some()
}

fn column_width(count: usize) -> f32 {
    (WIDTH - 2.0 * RIM) / count as f32
}

fn checker(count: usize) -> f32 {
    column_width(count).min(8.0) * 0.96
}

fn x_of(column: usize, count: usize) -> f32 {
    RIM + (column as f32 + 0.5) * column_width(count)
}

/// Puts the points along the top and bottom edges.
pub(super) fn arrange(board: &Board, frame: &mut Frame) {
    let Some((places, count)) = columns(board) else { return };
    let size = checker(count);
    let edge = [RIM + size / 2.0, HEIGHT - RIM - size / 2.0];
    let centres = places.iter().map(|&(column, row)| pos(x_of(column, count), edge[row]));
    frame.rearrange(SiteType::Vertex, centres.collect(), (pos(0.0, 0.0), pos(WIDTH, HEIGHT)));
    // A checker fills the circle that a piece of this radius has.
    frame.radius = size / 1.69;
    let width = column_width(count);
    let zone = |&(column, row): &(usize, usize)| {
        let left = x_of(column, count) - width / 2.0;
        Path::rectangle(pos(left, row as f32 * HEIGHT / 2.0), width, HEIGHT / 2.0)
    };
    frame.zones = places.iter().map(zone).collect();
}

/// The wooden board with its bar and points.
pub(super) fn draw(points: Points, board: &Board, look: &Look) -> Vec<Shape> {
    let Some((places, count)) = columns(board) else { return vec![] };
    let field = look.board.colour(BoardPart::Phase(0)).unwrap_or(FIELD);
    let frame = Path::rounded(pos(0.0, 0.0), WIDTH, HEIGHT, 3.0);
    let inner = Path::rectangle(pos(RIM, RIM), WIDTH - 2.0 * RIM, HEIGHT - 2.0 * RIM);
    let mut shapes = vec![Shape::filled(frame, FRAME), Shape::filled(inner, field)];
    let width = column_width(count);
    // The middle column of an odd number of them is the bar.
    let bar = (count % 2 == 1).then_some(count / 2);
    let length = HEIGHT / 2.0 - RIM - MIDDLE;
    let mut colours = [vec![], vec![]];
    for column in (0..count).filter(|&column| Some(column) != bar) {
        for row in 0..2 {
            let x = x_of(column, count);
            // A point is drawn wherever either row has one, which keeps both halves alike.
            if !places.iter().any(|&(other, _)| other == column) {
                continue;
            }
            let base = if row == 0 { RIM } else { HEIGHT - RIM };
            let inwards = if row == 0 { 1.0 } else { -1.0 };
            let tip = pos(x, base + inwards * length);
            let half = width * 0.45;
            let path = match points {
                Points::Pointed => Path::polygon([pos(x - half, base), pos(x + half, base), tip]),
                Points::Rounded => finger(x, base, half * 0.85, inwards * length),
            };
            colours[(column + row) % 2].push(path);
        }
    }
    let [dark, light] = colours;
    shapes.push(Shape::filled(all(dark), DARK));
    shapes.push(Shape::filled(all(light), LIGHT));
    if let Some(bar) = bar {
        let left = x_of(bar, count) - width / 2.0;
        let strip = Path::rectangle(pos(left, RIM), width, HEIGHT - 2.0 * RIM);
        shapes.push(Shape::filled(strip, FRAME));
    } else {
        let line = Path::line([pos(WIDTH / 2.0, RIM), pos(WIDTH / 2.0, HEIGHT - RIM)]);
        shapes.push(Shape::lined(line, FRAME, 1.5));
    }
    shapes
}

/// A strip from the edge with a round end.
fn finger(x: f32, base: f32, half: f32, reach: f32) -> Path {
    let end = base + reach;
    let shoulder = end - half * reach.signum();
    Path(vec![
        Step::Move(pos(x - half, base)),
        Step::Line(pos(x - half, shoulder)),
        Step::Cubic(pos(x - half, end), pos(x - half * 0.5, end), pos(x, end)),
        Step::Cubic(pos(x + half * 0.5, end), pos(x + half, end), pos(x + half, shoulder)),
        Step::Line(pos(x + half, base)),
        Step::Close,
    ])
}

/// How many checkers stand on a site.
fn standing(sight: &Sight<'_>, kind: SiteType, site: i32) -> usize {
    let counted = sight.count(kind, site).and_then(|count| usize::try_from(count).ok());
    sight.height(kind, site).max(counted.unwrap_or(0))
}

/// Where the checker at a level goes, out of a number of them that start on the edge at `at`.
fn slot(frame: &Frame, at: Pos, column: Column, level: usize, number: usize) -> Pos {
    let size = frame.radius * 1.69;
    let in_line = match column {
        Column::Line => MOST,
        Column::Rows(most) => most,
    };
    let level = level.min(MOST - 1);
    let (along, layer) = (level % in_line, level / in_line);
    let room = HEIGHT / 2.0 - RIM - MIDDLE / 2.0 - size;
    let gaps = number.min(in_line).saturating_sub(1).max(1);
    let step = (room / gaps as f32).min(size);
    let away = (step * along as f32 + size * LIFT * layer as f32).min(room);
    at.moved(0.0, if at.y < HEIGHT / 2.0 { away } else { -away })
}

/// How the checker at a level lies.
fn column(sight: &Sight<'_>, look: &Look, place: Place, level: usize) -> Column {
    let piece = sight.piece(place.kind, place.site, level);
    let subject = Subject {
        name: &sight.game.equipment.containers[0].name,
        state: piece.and_then(|piece| piece.state).unwrap_or(-1),
        value: piece.and_then(|piece| piece.value).unwrap_or(-1),
        site: Some((place.kind, place.site)),
        ..Subject::default()
    };
    look.pieces.column(&subject)
}

/// Where the highest checker of a point is, or would go.
pub(super) fn top(sight: &Sight<'_>, look: &Look, frame: &Frame, place: Place, at: Pos) -> Pos {
    let Place { kind, site, .. } = place;
    let number = standing(sight, kind, site);
    let level = sight.height(kind, site).saturating_sub(1);
    let column = column(sight, look, place, level);
    slot(frame, at, column, number.saturating_sub(1), number)
}

/// The checkers on one point.
pub(super) fn stack(
    sight: &Sight<'_>,
    drawings: &mut Drawings<'_>,
    frame: &Frame,
    place: Place,
    at: Pos,
) -> Vec<Sprite> {
    let Place { kind, site, .. } = place;
    let height = sight.height(kind, site);
    let number = standing(sight, kind, site);
    let shown = number.min(MOST);
    let mut sprites: Vec<Sprite> = (0..shown)
        .filter_map(|at_slot| {
            // A heap that is counted rather than stacked repeats its one piece.
            let level = (at_slot + height.saturating_sub(shown)).min(height.saturating_sub(1));
            let column = column(sight, drawings.look, place, level);
            let at = slot(frame, at, column, at_slot, shown);
            piece::at_level(sight, drawings, frame, place, level, at)
        })
        .collect();
    let written = match sight.count(kind, site) {
        None => Some("?".to_owned()),
        Some(_) if number > 5 => Some(number.to_string()),
        Some(_) => None,
    };
    if let (Some(text), Some(last)) = (written, sprites.last().map(|last| (last.level, last.at))) {
        sprites.push(piece::badge(drawings, text, last.0, last.1, frame.radius));
    }
    sprites
}
