//! A standing rack that pieces fall into, seen from the front.

use ludii_core::board::Board;
use ludii_core::play::Place;
use ludii_core::site::SiteType;

use super::geometry::all;
use crate::scene::frame::Frame;
use crate::scene::look::{BoardPart, Look};
use crate::scene::piece::{self, Drawings};
use crate::scene::shape::{Colour, Path, Pos, Shape, pos};
use crate::scene::{Sight, Sprite};

/// How many holes each column has.
const ROWS: usize = 6;
const RIM: f32 = 3.0;
/// How large a piece is in its hole, compared with one that lies on a site.
const SIZE: f32 = 0.9;
const PLASTIC: Colour = Colour::hex(0x3D5A73);
const HOLE: Colour = Colour::hex(0xE9EEE6);

fn column_width(frame: &Frame) -> f32 {
    frame.radius * 1.9
}

/// Puts each column's site in its lowest hole.
pub(super) fn arrange(board: &Board, frame: &mut Frame) {
    let kind = board.default_site;
    let xs: Vec<f32> = frame.sites(kind).map(|(_, at)| at.x).collect();
    let width = (100.0 - 2.0 * RIM) / xs.len().max(1) as f32;
    let height = ROWS as f32 * width + 2.0 * RIM;
    let mut order: Vec<usize> = (0..xs.len()).collect();
    order.sort_by(|&a, &b| xs[a].total_cmp(&xs[b]));
    let mut centres = vec![pos(0.0, 0.0); xs.len()];
    for (column, &site) in order.iter().enumerate() {
        centres[site] = pos(RIM + (column as f32 + 0.5) * width, height - RIM - width / 2.0);
    }
    frame.zones = centres
        .iter()
        .map(|at| Path::rectangle(pos(at.x - width / 2.0, 0.0), width, height))
        .collect();
    frame.rearrange(kind, centres, (pos(0.0, 0.0), pos(100.0, height)));
    frame.radius = width / 1.9;
}

/// The rack with its empty holes.
pub(super) fn draw(frame: &Frame, look: &Look) -> Vec<Shape> {
    let width = column_width(frame);
    let body = look.board.colour(BoardPart::Phase(0)).unwrap_or(PLASTIC);
    let (low, high) = frame.bounds;
    let rack = Path::rounded(low, high.x - low.x, high.y - low.y, width * 0.3);
    let columns = frame.sites(SiteType::Cell);
    let holes = columns.flat_map(|(_, at)| {
        (0..ROWS).map(move |row| Path::circle(at.moved(0.0, -(row as f32) * width), width * 0.4))
    });
    vec![Shape::filled(rack, body), Shape::filled(all(holes), HOLE)]
}

/// The hole at a level of a column.
fn hole(at: Pos, level: usize, radius: f32) -> Pos {
    at.moved(0.0, -(level as f32) * radius * 1.9)
}

/// Where the next piece of a column lands.
pub(super) fn landing(sight: &Sight<'_>, kind: SiteType, site: i32, at: Pos, radius: f32) -> Pos {
    hole(at, sight.height(kind, site).min(ROWS - 1), radius)
}

/// Where the highest piece of a column is.
pub(super) fn top(sight: &Sight<'_>, kind: SiteType, site: i32, at: Pos, radius: f32) -> Pos {
    hole(at, sight.height(kind, site).clamp(1, ROWS) - 1, radius)
}

/// The pieces that have fallen into a column. If there are more than it has holes, their number is
/// written on the highest.
pub(super) fn column(
    sight: &Sight<'_>,
    drawings: &mut Drawings<'_>,
    frame: &Frame,
    place: Place,
    at: Pos,
) -> Vec<Sprite> {
    let height = sight.height(place.kind, place.site);
    let first = height.saturating_sub(ROWS);
    let mut pieces: Vec<Sprite> = (first..height)
        .filter_map(|level| {
            let at = hole(at, level - first, frame.radius);
            let piece = piece::at_level(sight, drawings, frame, place, level, at)?;
            Some(Sprite { size: piece.size * SIZE, ..piece })
        })
        .collect();
    if let Some(top) = pieces.last().filter(|_| first > 0).map(|piece| piece.at) {
        pieces.push(piece::badge(drawings, height.to_string(), height - 1, top, frame.radius));
    }
    pieces
}
