//! Draws a position as a picture, in the colours and shapes that the apps use.

use std::fmt::Write;

use ludii_app::load::Loaded;
use ludii_app::scene::shape::{Colour, Dash, Ink, Pos, Role, Shape, Stroke, pos};
use ludii_app::scene::{Painter, PanelKind, Preferences, Scene};

use crate::playing::Playing;
use crate::raster;

/// How wide the board is in the picture.
const WIDTH: f32 = 600.0;
/// The room between panels.
const GAP: f32 = 12.0;
/// What lies behind everything.
pub(crate) const PAPER: [u8; 3] = [0xf4, 0xf4, 0xf1];

/// Works out the scene of a position, with coordinates around the board.
pub fn scene(loaded: &Loaded, playing: &Playing<'_>) -> Scene {
    let look = loaded.looks.get(playing.trial.round()).unwrap_or(&loaded.looks[0]);
    let painter = Painter::new(
        playing.game(),
        look,
        Preferences { coordinates: true, ..Preferences::default() },
    );
    painter.position(playing.game(), &playing.trial)
}

/// A whole scene as one SVG picture, with the board on top and everything else below it.
pub fn svg(scene: &Scene) -> String {
    let (width, height, shapes) = flat(scene);
    let mut body = String::new();
    shapes.iter().for_each(|shape| write_shape(&mut body, shape));
    let [r, g, b] = PAPER;
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}"><rect width="100%" height="100%" fill="#{r:02x}{g:02x}{b:02x}"/>{body}</svg>"##
    )
}

/// The same picture as a PNG file. Letters are drawn as thin lines, since there is no font.
pub fn png(scene: &Scene) -> Vec<u8> {
    let (width, height, shapes) = flat(scene);
    raster::png(width, height, &shapes)
}

/// Everything in a scene in one picture, with its width and height.
fn flat(scene: &Scene) -> (f32, f32, Vec<Shape>) {
    let (mut shapes, mut y, mut widest) = (vec![], GAP, WIDTH);
    for panel in &scene.panels {
        let scale = match panel.kind {
            PanelKind::Board => WIDTH / panel.width.max(panel.height),
            _ => (WIDTH / 100.0).min(WIDTH / panel.width.max(1.0)),
        };
        let mut add = |shape: &Shape| shapes.push(shape.placed(pos(GAP, y), scale, 0.0));
        let backdrop = panel.backdrop.iter().flat_map(|backdrop| backdrop.iter());
        backdrop.chain(&panel.under).for_each(&mut add);
        for piece in &panel.pieces {
            let drawing = scene.drawings.iter().find(|drawing| drawing.name == piece.drawing);
            for shape in drawing.iter().flat_map(|drawing| &drawing.shapes) {
                add(&shape.placed(piece.at, piece.size, piece.turn));
            }
        }
        panel.over.iter().for_each(&mut add);
        y += panel.height * scale + GAP;
        widest = widest.max(panel.width * scale);
    }
    (widest + 2.0 * GAP, y, shapes)
}

/// A colour and how solid it is.
pub(crate) fn paint(ink: Ink) -> (Colour, f32) {
    let role = |rgb: [u8; 3], solid: f32| (Colour { rgb, alpha: 255 }, solid);
    match ink {
        Ink::Colour(colour) => (colour, f32::from(colour.alpha) / 255.0),
        Ink::Role(Role::Selected) => role([0xf2, 0xb6, 0x32], 0.75),
        Ink::Role(Role::Target) => role([0x1f, 0x6f, 0xeb], 0.75),
        Ink::Role(Role::Danger | Role::Taken) => role([0xd1, 0x24, 0x2f], 0.75),
        Ink::Role(Role::Edge) => role([0xff, 0xff, 0xff], 0.84),
        Ink::Role(Role::Recent) => role([0xf2, 0xb6, 0x32], 0.4),
        Ink::Role(Role::Label) => role([0x44, 0x46, 0x4d], 1.0),
    }
}

/// How SVG writes a colour.
fn hex(ink: Ink) -> String {
    let [r, g, b] = paint(ink).0.rgb;
    format!("#{r:02x}{g:02x}{b:02x}")
}

fn write_shape(out: &mut String, shape: &Shape) {
    let _ = match shape {
        Shape::Path { path, fill, stroke } => {
            let (fill, solid) = fill.map_or(("none".into(), 1.0), |ink| (hex(ink), paint(ink).1));
            let line = stroke.map(line).unwrap_or_default();
            write!(out, r#"<path d="{path}" fill="{fill}" fill-opacity="{solid}"{line}/>"#)
        }
        Shape::Text { text, at, size, ink, rim, bold } => {
            let rim = rim.map_or(String::new(), |rim| {
                let width = size * 0.18;
                format!(r#" stroke="{}" stroke-width="{width}" stroke-linejoin="round" paint-order="stroke""#, hex(rim))
            });
            let weight = if *bold { "bold" } else { "normal" };
            let text = text.replace('&', "&amp;").replace('<', "&lt;");
            let (Pos { x, y }, fill) = (at.moved(0.0, size * 0.36), hex(*ink));
            write!(
                out,
                r#"<text x="{x}" y="{y}" font-size="{size}" font-family="Helvetica" font-weight="{weight}" text-anchor="middle" fill="{fill}"{rim}>{text}</text>"#
            )
        }
    };
}

fn line(Stroke { ink, width, dash }: Stroke) -> String {
    let (colour, solid) = (hex(ink), paint(ink).1);
    let dash = match dash {
        Dash::Solid => String::new(),
        Dash::Dashed => format!(r#" stroke-dasharray="{0} {0}""#, width * 3.0),
        Dash::Dotted => format!(r#" stroke-dasharray="0 {}""#, width * 2.5),
    };
    format!(
        r#" stroke="{colour}" stroke-opacity="{solid}" stroke-width="{width}" stroke-linecap="round" stroke-linejoin="round"{dash}"#
    )
}
