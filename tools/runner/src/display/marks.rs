//! Whether the marks of play can be seen beside the pieces that they lie under.

use ludii_app::scene::shape::{Ink, Pos, Role, Shape};
use ludii_app::scene::{Panel, Scene};

use super::picture::{Painted, Picture};
use super::{Cause, Findings};

/// How much of a line has to show beside the pieces.
const SEEN: f32 = 0.05;

/// The lines around what can be chosen, what is picked and what the last move changed have to show.
/// Tints do not count, as they are hard to see beside a piece that nearly fills its place.
pub(super) fn check(scene: &Scene, findings: &mut Findings) {
    for panel in &scene.panels {
        for line in panel.under.iter().filter(|shape| is_line(shape)) {
            let Some(bounds) = line.bounds() else { continue };
            if seen(line, &pieces_near(scene, panel, bounds)) < SEEN {
                findings.add(Cause::HiddenMark, || {
                    let (x, y) = (bounds.0.x, bounds.0.y);
                    format!("the line that starts at {x:.0}, {y:.0} in {}", panel.label)
                });
            }
        }
    }
}

fn is_line(shape: &Shape) -> bool {
    let marks = [Role::Target, Role::Selected, Role::Taken, Role::Danger];
    match shape {
        Shape::Path { stroke: Some(stroke), .. } => {
            marks.iter().any(|&role| stroke.ink == Ink::Role(role))
        }
        _ => false,
    }
}

/// What the pieces paint whose pictures reach into a box.
fn pieces_near(scene: &Scene, panel: &Panel, (low, high): (Pos, Pos)) -> Vec<Painted> {
    let pictures = panel.pieces.iter().filter_map(|sprite| {
        let drawing = scene.drawings.iter().find(|drawing| drawing.name == sprite.drawing)?;
        Some(Picture::new(sprite, &drawing.shapes))
    });
    let is_near = |picture: &Picture<'_>| {
        picture
            .bounds()
            .is_some_and(|(l, h)| l.x <= high.x && h.x >= low.x && l.y <= high.y && h.y >= low.y)
    };
    pictures.filter(is_near).flat_map(|picture| picture.painted()).collect()
}

/// How much of a line lies beside some pieces, from 0 to 1.
fn seen(line: &Shape, pieces: &[Painted]) -> f32 {
    let points = Painted::new(line).points();
    let free = points.iter().filter(|&&at| !pieces.iter().any(|piece| piece.covers(at))).count();
    free as f32 / points.len().max(1) as f32
}
