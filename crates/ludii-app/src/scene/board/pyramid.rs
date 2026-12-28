//! Pyramids of balls: each ball of a higher layer rests in the gap between four below it.

use ludii_core::board::Board;
use ludii_core::play::Place;
use ludii_core::site::SiteType;

use super::geometry::{all, closest, hull};
use crate::scene::frame::Frame;
use crate::scene::look::{BoardPart, Look};
use crate::scene::piece::{self, Drawings};
use crate::scene::shape::{Colour, Path, Pos, Shape, pos};
use crate::scene::{Sight, Sprite};

const WOOD: Colour = Colour::hex(0xC89A62);
const BLACK: Colour = Colour::hex(0x000000);

/// The middles of the places on the ground, and how far apart they are.
fn ground(board: &Board, frame: &Frame) -> (Vec<Pos>, f32) {
    let vertices = &board.topology.vertices;
    let low = frame.sites(SiteType::Vertex).zip(vertices).filter(|(_, v)| v.layer == 0);
    let centres: Vec<Pos> = low.map(|((_, at), _)| at).collect();
    let step = closest(&centres).unwrap_or(20.0);
    (centres, step)
}

/// Makes balls as wide as the step on the ground, and moves each layer up a little, as if the pyramid
/// was seen from the front and far above. Straight from above, a ball would hide the one that is two
/// layers below it.
pub(super) fn arrange(board: &Board, frame: &mut Frame) {
    let (_, step) = ground(board, frame);
    frame.radius = step * 0.52;
    frame.heights = board.topology.vertices.iter().map(|vertex| vertex.layer).collect();
    let rise = step * rise(frame.heights.iter().copied().max().unwrap_or(0));
    let places = frame.sites(SiteType::Vertex).zip(&frame.heights);
    let places = places.map(|((_, at), &height)| at.moved(0.0, -rise * height as f32)).collect();
    frame.rearrange(SiteType::Vertex, places, frame.bounds);
}

/// How far each layer is moved up from the one below it, in steps on the ground. In a high pyramid
/// it is less, so that the layers above a place spread evenly up to the next one behind it.
fn rise(highest: i32) -> f32 {
    let above = (highest / 2) as f32;
    (0.5 / (above + 1.0)).min(0.2)
}

/// The board that the lowest balls rest on, with a dimple for each.
pub(super) fn draw(board: &Board, frame: &Frame, look: &Look) -> Vec<Shape> {
    let wood = look.board.colour(BoardPart::Phase(0)).unwrap_or(WOOD);
    let (centres, step) = ground(board, frame);
    let body = hull(&centres);
    let rim = wood.mixed(BLACK, 0.4);
    let dimples = centres.iter().map(|&at| Path::circle(at, step * 0.3));
    vec![
        Shape::filled(body.clone(), rim).edged(rim, step * 1.24),
        Shape::filled(body, wood).edged(wood, step * 1.14),
        Shape::filled(all(dimples), wood.mixed(BLACK, 0.3)),
    ]
}

/// The ball on one place, with a shadow under it if it is raised.
pub(super) fn ball(
    sight: &Sight<'_>,
    drawings: &mut Drawings<'_>,
    frame: &Frame,
    place: Place,
    at: Pos,
) -> Vec<Sprite> {
    let mut balls = piece::on_site(sight, drawings, frame, place, at);
    let Some(top) = balls.last().map(|ball| ball.level) else { return balls };
    let size = balls.iter().map(|ball| ball.size).fold(0.0, f32::max);
    if frame.height(place.kind, place.site) > 0 {
        let shadow = "shadow".to_owned();
        drawings.plain(&shadow, || {
            vec![Shape::filled(Path::circle(pos(0.03, 0.05), 0.53), BLACK.faded(90))]
        });
        balls.insert(0, Sprite::new(shadow, top, at, size));
    }
    balls
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_place_of_a_pyramid_hides_another() {
        for highest in 0..10 {
            // How far up from a place on the ground the layers straight above it are.
            let above = (0..=highest / 2).map(|pair| (pair * 2) as f32 * rise(highest));
            let above: Vec<f32> = above.collect();
            for pair in above.windows(2) {
                assert!(pair[1] - pair[0] > 0.15, "{highest}: {above:?}");
            }
            assert!(above.last().is_some_and(|top| 1.0 - top > 0.15), "{highest}: {above:?}");
        }
    }
}
