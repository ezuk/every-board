//! The board of Lasca: round places on a square of one colour.

use ludii_core::site::SiteType;

use super::geometry::all;
use crate::scene::frame::Frame;
use crate::scene::look::{BoardPart, Look};
use crate::scene::shape::{Colour, Path, Shape};

const BODY: Colour = Colour::hex(0xC8C8C8);
const PLACE: Colour = Colour::hex(0xFFFFFF);

pub(super) fn draw(frame: &Frame, look: &Look) -> Vec<Shape> {
    let radius = frame.radius;
    let (low, high) = frame.bounds;
    let corner = low.moved(-radius * 1.2, -radius * 1.2);
    let width = high.x - low.x + radius * 2.4;
    let height = high.y - low.y + radius * 2.4;
    let body = look.board.colour(BoardPart::Phase(0)).unwrap_or(BODY);
    let place = look.board.colour(BoardPart::Phase(3)).unwrap_or(PLACE);
    let places = frame.sites(SiteType::Vertex).map(|(_, at)| Path::circle(at, radius * 0.97));
    vec![
        Shape::filled(Path::rounded(corner, width, height, radius * 0.4), body),
        Shape::filled(all(places), place),
    ]
}
