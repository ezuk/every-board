//! Whether everything that is written in a scene can be read.

use ludii_app::scene::shape::{Ink, Pos, Role, Shape};
use ludii_app::scene::{Panel, Scene};

use super::picture::Painted;
use super::{Cause, Findings};

/// How much of the letters may be painted over.
const COVERED: f32 = 0.2;

/// Something written in a panel.
struct Writing {
    text: String,
    /// The corners of the box that its letters fill.
    bounds: (Pos, Pos),
    /// What of its own piece is painted over it.
    above: Vec<Shape>,
    /// How many of the pieces are painted before it.
    pieces: usize,
    /// Whether it has nearly the colour of what it is written on.
    faint: bool,
}

/// Marks and other pieces of a site have to leave numbers and letters free. Those that lie under a
/// piece as a whole do not count.
pub(super) fn check(scene: &Scene, findings: &mut Findings) {
    for panel in &scene.panels {
        let marks: Vec<&Shape> = panel.over.iter().filter(|shape| is_mark(shape)).collect();
        for writing in on_board(panel).chain(on_pieces(scene, panel)) {
            if is_under_piece(scene, panel, &writing) {
                continue;
            }
            let above = writing.above.iter().chain(marks.iter().copied());
            if writing.faint || covered(writing.bounds, above) > COVERED {
                findings
                    .add(Cause::Unreadable, || format!("\"{}\" in {}", writing.text, panel.label));
            }
        }
    }
}

/// Whether a shape is a mark for the player.
fn is_mark(shape: &Shape) -> bool {
    let has_role = |ink: Ink| matches!(ink, Ink::Role(role) if role != Role::Label);
    match shape {
        Shape::Path { fill, stroke, .. } => {
            fill.is_some_and(has_role) || stroke.is_some_and(|stroke| has_role(stroke.ink))
        }
        Shape::Text { .. } => false,
    }
}

fn on_board(panel: &Panel) -> impl Iterator<Item = Writing> {
    let backdrop = panel.backdrop.iter().flat_map(|shapes| shapes.iter());
    backdrop.chain(&panel.under).filter_map(|shape| Writing::new(shape, vec![], 0))
}

fn on_pieces(scene: &Scene, panel: &Panel) -> impl Iterator<Item = Writing> {
    panel.pieces.iter().enumerate().flat_map(|(number, piece)| {
        let drawing = scene.drawings.iter().find(|drawing| drawing.name == piece.drawing);
        let shapes = drawing.map_or(&[][..], |drawing| &drawing.shapes);
        let placed = |shape: &Shape| shape.placed(piece.at, piece.size, piece.turn);
        let write = move |(at, shape): (usize, &Shape)| {
            let above = || shapes[at + 1..].iter().map(placed).collect();
            let is_text = matches!(shape, Shape::Text { .. });
            let writing =
                is_text.then(|| Writing::new(&placed(shape), above(), number + 1)).flatten()?;
            Some(Writing { faint: is_faint(shape, &shapes[..at]), ..writing })
        };
        shapes.iter().enumerate().filter_map(write).collect::<Vec<_>>()
    })
}

impl Writing {
    fn new(shape: &Shape, above: Vec<Shape>, pieces: usize) -> Option<Self> {
        /// How much of the box around a text its letters fill, across and down.
        const FILLED: (f32, f32) = (0.8, 0.7);
        let Shape::Text { text, .. } = shape else { return None };
        let (low, high) = shape.bounds()?;
        let middle = low.towards(high, 0.5);
        let half = ((high.x - low.x) / 2.0 * FILLED.0, (high.y - low.y) / 2.0 * FILLED.1);
        let bounds = (middle.moved(-half.0, -half.1), middle.moved(half.0, half.1));
        Some(Self { text: text.clone(), bounds, above, pieces, faint: false })
    }
}

/// Whether text without a rim has nearly the colour of the shape under it.
fn is_faint(text: &Shape, below: &[Shape]) -> bool {
    /// How far apart two parts of a colour have to be.
    const APART: u8 = 40;
    let Shape::Text { at, ink: Ink::Colour(ink), rim: None, .. } = text else { return false };
    let fill = below.iter().rev().find_map(|shape| match shape {
        Shape::Path { path, fill: Some(Ink::Colour(fill)), .. } if fill.alpha > 128 => {
            path.contains(*at).then_some(fill.rgb)
        }
        _ => None,
    });
    fill.is_some_and(|fill| ink.rgb.iter().zip(fill).all(|(&a, b)| a.abs_diff(b) < APART))
}

/// Whether the middle of something written lies under a piece that is painted later.
fn is_under_piece(scene: &Scene, panel: &Panel, writing: &Writing) -> bool {
    let middle = writing.bounds.0.towards(writing.bounds.1, 0.5);
    panel.pieces.iter().skip(writing.pieces).any(|piece| {
        let near = piece.at.distance(middle) < piece.size;
        let drawing = scene.drawings.iter().find(|drawing| drawing.name == piece.drawing);
        near && drawing.is_some_and(|drawing| {
            let placed = |shape: &Shape| shape.placed(piece.at, piece.size, piece.turn);
            drawing.shapes.iter().map(placed).any(|shape| Painted::new(&shape).covers(middle))
        })
    })
}

/// How much of a box is painted over, from 0 to 1.
fn covered<'a>((low, high): (Pos, Pos), above: impl Iterator<Item = &'a Shape>) -> f32 {
    /// How many places are looked at across and down.
    const PLACES: usize = 8;
    let touches = |shape: &&Shape| {
        shape
            .bounds()
            .is_some_and(|(l, h)| l.x <= high.x && h.x >= low.x && l.y <= high.y && h.y >= low.y)
    };
    let above: Vec<_> = above.filter(touches).map(Painted::new).collect();
    if above.is_empty() {
        return 0.0;
    }
    let along = |low: f32, high: f32, place: usize| {
        low + (high - low) * (place as f32 + 0.5) / PLACES as f32
    };
    let place = |place| Pos {
        x: along(low.x, high.x, place % PLACES),
        y: along(low.y, high.y, place / PLACES),
    };
    let places = (0..PLACES * PLACES).map(place);
    let painted = places.filter(|&at| above.iter().any(|shape| shape.covers(at))).count();
    painted as f32 / (PLACES * PLACES) as f32
}
