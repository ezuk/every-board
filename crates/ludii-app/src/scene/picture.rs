//! Small pictures of boards for the library, which need no session and no engine to be shown.

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;

use super::brief::{brief, dots, is_lost};
use super::piece;
use super::shape::{Pos, Shape, pos};
use super::{Panel, Scene, Sprite, World, dye};

/// How many pictures are in one file, in the order of the library.
pub const TOGETHER: usize = 48;

/// How many units of a picture make one of a board, so that whole numbers are fine enough for it.
const FINE: f32 = 10.0;

/// How thick a piece is, compared with the square of its drawing.
const THICK: f32 = 0.18;

/// Which of the shapes of a picture are pieces. A board that lies on a table raises them.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Raised {
    /// The number of the first of them.
    pub first: usize,
    /// How many there are.
    pub count: usize,
    /// How thick they are, in units of the picture.
    pub height: f32,
}

/// A board with its pieces, as shapes only. Most circles are written as a very short line, whose
/// round ends make the circle.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Picture {
    /// Its width.
    pub width: f32,
    /// Its height.
    pub height: f32,
    /// What to paint, from back to front.
    pub shapes: Vec<Shape>,
    /// The world of colours that it is in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub world: Option<World>,
    /// What each colour is by night.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub night: BTreeMap<String, String>,
    /// The numbers of the shapes that the board is made of. By night they are wood.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub grained: Vec<usize>,
    /// Whether it shows a board without any area, so that apps lay a sheet below it.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub bare: bool,
    /// Its pieces, if it has any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub raised: Option<Raised>,
}

impl Scene {
    /// The board of this scene without anything that shows what can be done. In place of a table
    /// with nothing on it, it shows the first pieces that lie next to it.
    pub fn picture(&self) -> Option<Picture> {
        let board = self.panels.first()?;
        let is_drawn = board.backdrop.as_ref().is_some_and(|shapes| !shapes.is_empty());
        if !is_drawn && board.pieces.is_empty() {
            let beside = self.panels.iter().find(|panel| !panel.pieces.is_empty());
            return Some(self.picture_of(beside.unwrap_or(board)));
        }
        Some(self.picture_of(board))
    }

    fn picture_of(&self, board: &Panel) -> Picture {
        let mut backdrop = board.backdrop.iter().flat_map(|shapes| shapes.iter().cloned());
        let (first, last) = board.of_board;
        let under = board.under.iter().take(first).cloned();
        let over = board.over.iter().skip(board.over.len() - last).cloned();
        let mut pieces = self.pieces(board).filter_map(piece::small);
        let [width, height] = [board.width, board.height].map(|side| (side * FINE).round());
        let small = |shapes: &mut dyn Iterator<Item = Shape>| -> Vec<Shape> {
            let shapes = together(shapes.flat_map(|shape| dots(whole(&shape))));
            shapes.into_iter().flat_map(brief).collect()
        };
        let world = self.world;
        let (mut shapes, mut grained, mut bare) = (vec![], vec![], false);
        if world.is_some() {
            shapes = small(&mut backdrop);
            grained = dye::grained(&shapes, pos(width, height));
            bare = !shapes.is_empty() && dye::is_bare(&shapes, pos(width, height));
        }
        // The pieces are joined among themselves only, so that they can be told from the board.
        shapes.extend(small(&mut backdrop.chain(under)));
        let first = shapes.len();
        shapes.extend(small(&mut pieces));
        let count = shapes.len() - first;
        let thick = thickness(&board.pieces);
        let raised = (count > 0).then_some(Raised { first, count, height: thick });
        shapes.extend(small(&mut { over }));
        let inks: BTreeSet<_> =
            shapes.iter().flat_map(Shape::inks).map(|i| i.to_string()).collect();
        let night = self.night.iter().filter(|(day, _)| inks.contains(*day));
        let night = night.map(|(day, night)| (day.clone(), night.clone())).collect();
        Picture { width, height, shapes, world, night, grained, bare, raised }
    }

    /// The pieces of a panel, each painted where it is.
    fn pieces<'a>(&'a self, panel: &'a Panel) -> impl Iterator<Item = Shape> + 'a {
        panel.pieces.iter().flat_map(|piece| {
            let drawing = self.drawings.iter().find(|drawing| drawing.name == piece.drawing);
            let shapes = drawing.map_or(&[][..], |drawing| &drawing.shapes);
            shapes.iter().map(|shape| shape.placed(piece.at, piece.size, piece.turn))
        })
    }
}

/// How thick the pieces of a board are: by the middle one of their sizes.
fn thickness(pieces: &[Sprite]) -> f32 {
    let mut sizes: Vec<f32> = pieces.iter().map(|piece| piece.size).collect();
    sizes.sort_by(f32::total_cmp);
    sizes.get(sizes.len() / 2).map_or(0.0, |size| (size * THICK * FINE).round().max(1.0))
}

/// A shape of a board in the units of a picture, with whole numbers only.
fn whole(shape: &Shape) -> Shape {
    let shape = shape.placed(pos(0.0, 0.0), FINE, 0.0);
    let mut shape = shape.map(|at| pos(at.x.round(), at.y.round()));
    match &mut shape {
        Shape::Path { stroke: Some(stroke), .. } => stroke.width = stroke.width.round().max(1.0),
        Shape::Text { size, .. } => *size = size.round(),
        Shape::Path { .. } => {}
    }
    shape
}

/// How many shapes back a shape may be joined with.
const REACH: usize = 96;

/// Makes one shape of those that are painted the same way, where that changes nothing: a shape only
/// moves back past shapes that it does not touch.
fn together(shapes: impl Iterator<Item = Shape>) -> Vec<Shape> {
    let mut joined: Vec<(Shape, Vec<(Pos, Pos)>)> = vec![];
    for shape in shapes {
        let Some(area) = shape.bounds() else { continue };
        if joined.last().is_some_and(|(last, _)| is_lost(&shape, last)) {
            continue;
        }
        let mut into = None;
        for (index, (earlier, areas)) in joined.iter().enumerate().rev().take(REACH) {
            if same_paint(earlier, &shape) {
                let is_covered = areas.iter().any(|&other| covers(area, other));
                into = (!is_covered).then_some(index);
                break;
            }
            if areas.iter().any(|&other| overlap(area, other)) {
                break;
            }
        }
        match (into.and_then(|index| joined.get_mut(index)), shape) {
            (Some((Shape::Path { path: last, .. }, areas)), Shape::Path { path, .. }) => {
                last.0.extend(path.0);
                areas.push(area);
            }
            (_, shape) => joined.push((shape, vec![area])),
        }
    }
    joined.into_iter().map(|(shape, _)| shape).collect()
}

fn same_paint(a: &Shape, b: &Shape) -> bool {
    match (a, b) {
        (Shape::Path { fill: a, stroke: c, .. }, Shape::Path { fill: b, stroke: d, .. }) => {
            (a, c) == (b, d)
        }
        _ => false,
    }
}

fn overlap(a: (Pos, Pos), b: (Pos, Pos)) -> bool {
    a.0.x < b.1.x && b.0.x < a.1.x && a.0.y < b.1.y && b.0.y < a.1.y
}

/// Whether one of two boxes lies on a good part of the other, as pieces of a stack do. Joined, the
/// outline of the lower one would show through the upper one. The boxes of neighbours touch or
/// share a corner.
fn covers(a: (Pos, Pos), b: (Pos, Pos)) -> bool {
    let size = |(low, high): (Pos, Pos)| (high.x - low.x).max(0.0) * (high.y - low.y).max(0.0);
    let shared = (pos(a.0.x.max(b.0.x), a.0.y.max(b.0.y)), pos(a.1.x.min(b.1.x), a.1.y.min(b.1.y)));
    size(shared) > size(a).min(size(b)) * 0.3
}

#[cfg(test)]
mod tests {
    use crate::scene::shape::{Colour, Path};

    use super::*;

    #[test]
    fn neighbours_that_look_the_same_become_one_shape() {
        let square = |x: f32, colour| {
            Shape::filled(Path::rectangle(pos(x, 0.0), 1.0, 1.0), Colour::hex(colour))
        };
        let shapes = [square(0.0, 1), square(1.0, 1), square(2.0, 2), square(3.0, 1)];
        // The last one does not touch the one of the other colour, so it can join the first two.
        assert_eq!(together(shapes.into_iter()).len(), 2);
        let shapes = [square(0.0, 1), square(0.5, 2), square(0.7, 1)];
        assert_eq!(together(shapes.into_iter()).len(), 3);
    }

    #[test]
    fn pieces_on_top_of_each_other_stay_apart() {
        let disc = |y: f32| {
            let disc = Shape::filled(Path::circle(pos(5.0, y), 5.0), Colour::hex(0xFFFFFF));
            disc.edged(Colour::hex(0), 0.4)
        };
        assert_eq!(together([disc(5.0), disc(8.0)].into_iter()).len(), 2);
        assert_eq!(together([disc(5.0), disc(15.0)].into_iter()).len(), 1);
    }

    #[test]
    fn pictures_have_whole_numbers() {
        let line = Path::line([pos(0.12, 0.0), pos(5.04, 10.0)]);
        let Shape::Path { path, stroke, .. } = whole(&Shape::lined(line, Colour::hex(0), 0.123))
        else {
            panic!("not a path")
        };
        assert_eq!(path.to_string(), "M1 0L50 100");
        assert_eq!(stroke.unwrap().width, 1.0);
    }

    #[test]
    fn a_placed_shape_is_turned_clockwise_and_grows_with_its_lines() {
        let line = Path::line([pos(0.0, 0.0), pos(0.5, 0.0)]);
        let placed = Shape::lined(line, Colour::hex(0), 0.1).placed(pos(10.0, 10.0), 4.0, 90.0);
        let Shape::Path { path, stroke, .. } = placed else { panic!("not a path") };
        assert_eq!(path.to_string(), "M10 10L10 12");
        assert_eq!(stroke.unwrap().width, 0.4);
    }
}
