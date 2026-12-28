//! The trays for hands, decks and dice next to the board.

use ludii_core::site::SiteType;

use super::geometry::all;
use crate::scene::frame::Frame;
use crate::scene::palette;
use crate::scene::shape::{Colour, Path, Pos, Shape, pos};

/// A tray with some rows of sites. A strip on its left has the colour of the player it belongs to.
pub(crate) fn draw(frame: &Frame, owner: Option<Colour>, rows: usize) -> Vec<Shape> {
    let radius = frame.radius;
    let (low, high) = (frame.bounds.0, pos(frame.bounds.1.x, below(frame, rows)));
    let tray = Path::rounded(low, high.x - low.x, high.y - low.y, radius * 0.4);
    let mut shapes = vec![Shape::filled(tray, palette::CELLS[2])];
    if let Some(colour) = owner {
        let left = pos(low.x - radius * 0.6, low.y);
        let strip = Path::rounded(left, radius * 0.4, high.y - low.y, radius * 0.2);
        shapes.push(Shape::filled(strip, colour).edged(palette::EDGE, radius * 0.06));
    }
    shapes
}

/// How many rows of a tray there are down to the last position in use, and at least one.
pub(crate) fn rows(frame: &Frame, used: impl Iterator<Item = Pos>) -> usize {
    let row = |at: Pos| ((at.y - frame.bounds.0.y) / (frame.radius * 2.0)).max(0.0) as usize;
    used.map(row).max().unwrap_or(0) + 1
}

/// Where the first rows of a tray end.
pub(crate) fn below(frame: &Frame, rows: usize) -> f32 {
    frame.bounds.0.y + rows as f32 * frame.radius * 2.0
}

/// The places in the first rows of a tray.
pub(crate) fn places(frame: &Frame, rows: usize) -> Shape {
    let below = below(frame, rows);
    let sites = frame.sites(SiteType::Cell).filter(|&(_, at)| at.y < below);
    let places = sites.map(|(_, at)| Path::circle(at, frame.radius * 0.82));
    Shape::filled(all(places), palette::CELLS[5])
}
