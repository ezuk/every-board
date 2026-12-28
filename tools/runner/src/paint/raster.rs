//! Paints scenes and pictures into images, as the apps should paint them. Text is left out, because
//! every platform has a font of its own, and is listed instead.

use std::collections::BTreeMap;

use ludii_app::scene::picture::Picture;
use ludii_app::scene::shape::{Colour, Dash, Ink, Path, Pos, Role, Shape, Step, pos};
use ludii_app::scene::{Panel, Scene};
use serde::{Deserialize, Serialize};
use tiny_skia::{
    Color, FillRule, LineCap, LineJoin, Mask, Paint, PathBuilder, Pixmap, Rect, Stroke, StrokeDash,
    Transform,
};

/// What boards lie on, in the light and in the dark.
const GROUND: [Colour; 2] = [Colour::hex(0xFFFFFF), Colour::hex(0x260F20)];
/// What a panel or a picture without a large area of its own lies on.
const BARE: [Colour; 2] = [Colour::hex(0xFFFFFF), Colour::hex(0xB98A5C)];
/// How wide the line around letters is, for a size of 1.
const RIM: f32 = 0.18;

/// Where something is in an image: the pixel of its origin, and how many pixels make one unit.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(super) struct Spot {
    pub(super) x: f32,
    pub(super) y: f32,
    pub(super) scale: f32,
}

/// A line of text in an image.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(super) struct Writing {
    pub(super) text: String,
    /// Its middle.
    pub(super) x: f32,
    pub(super) y: f32,
    pub(super) size: f32,
    /// Its colour as red, green and blue, unless it is see-through.
    pub(super) ink: Option<[u8; 3]>,
    /// How wide the line around its letters is.
    pub(super) rim: f32,
    /// The colour of that line.
    pub(super) edge: Option<[u8; 3]>,
    pub(super) bold: bool,
    /// Whether something was painted over it.
    pub(super) covered: bool,
}

impl Writing {
    /// The part of the image that its letters may touch in any font: left, top, right and bottom.
    pub(super) fn zone(&self) -> [f32; 4] {
        let across = 0.5 * self.size * self.text.chars().map(widest).sum::<f32>();
        let (across, down) =
            (across + self.rim / 2.0 + 2.0, 0.75 * self.size + self.rim / 2.0 + 2.0);
        [self.x - across, self.y - down, self.x + across, self.y + down]
    }

    /// Whether the letters of another text may be where those of this one are.
    pub(super) fn touches(&self, other: &Self) -> bool {
        let ([left, top, right, bottom], other) = (self.zone(), other.zone());
        other[0] < right && other[2] > left && other[1] < bottom && other[3] > top
    }

    /// Whether all of its zone is in an image of this size.
    pub(super) fn is_within(&self, width: f32, height: f32) -> bool {
        let [left, top, right, bottom] = self.zone();
        left >= 0.0 && top >= 0.0 && right <= width && bottom <= height
    }
}

/// How wide a letter is in the widest fonts, for a size of 1.
fn widest(letter: char) -> f32 {
    match letter {
        _ if !letter.is_ascii() => 1.3,
        'M' | 'W' | 'm' | 'w' | '%' | '@' => 1.05,
        _ if letter.is_ascii_uppercase() => 0.85,
        _ => 0.72,
    }
}

/// An image being painted.
pub(super) struct Canvas {
    pub(super) image: Pixmap,
    pub(super) writings: Vec<Writing>,
    dark: bool,
    /// What colours become in the dark.
    night: BTreeMap<String, String>,
}

impl Canvas {
    pub(super) fn new(width: u32, height: u32, dark: bool) -> Result<Self, String> {
        let mut image = Pixmap::new(width, height).ok_or("the image is too large")?;
        image.fill(colour(GROUND[usize::from(dark)]));
        Ok(Self { image, writings: vec![], dark, night: BTreeMap::new() })
    }

    /// Paints a library picture. Nothing leaves its sides.
    pub(super) fn picture(&mut self, picture: &Picture, spot: Spot) -> Result<(), String> {
        let mut inside = Mask::new(self.image.width(), self.image.height()).ok_or("no mask")?;
        let sides = [picture.width, picture.height].map(|side| side * spot.scale);
        let sides =
            Rect::from_xywh(spot.x, spot.y, sides[0], sides[1]).ok_or("an empty picture")?;
        let sides = PathBuilder::from_rect(sides);
        inside.fill_path(&sides, FillRule::Winding, true, Transform::identity());
        self.night.clone_from(&picture.night);
        if picture.bare {
            self.ground(picture.width, picture.height, spot);
        }
        picture.shapes.iter().for_each(|shape| self.shape(shape, spot, Some(&inside)));
        Ok(())
    }

    /// Paints a panel of a scene with everything on it. Pieces may stick out.
    pub(super) fn panel(&mut self, scene: &Scene, panel: &Panel, spot: Spot) {
        self.night.clone_from(&scene.night);
        if panel.bare {
            self.ground(panel.width, panel.height, spot);
        }
        let shapes = panel.backdrop.iter().flat_map(|backdrop| backdrop.iter()).chain(&panel.under);
        shapes.for_each(|shape| self.shape(shape, spot, None));
        for piece in &panel.pieces {
            let drawing = scene.drawings.iter().find(|drawing| drawing.name == piece.drawing);
            for shape in drawing.iter().flat_map(|drawing| &drawing.shapes) {
                self.shape(&shape.placed(piece.at, piece.size, piece.turn), spot, None);
            }
        }
        panel.over.iter().for_each(|shape| self.shape(shape, spot, None));
    }

    /// Paints a sheet of paper or a plank with round corners.
    fn ground(&mut self, width: f32, height: f32, spot: Spot) {
        let corner = 8.0_f32.min(width / 8.0).min(height / 8.0);
        let path = Path::rounded(pos(0.0, 0.0), width, height, corner);
        self.shape(&Shape::filled(path, BARE[usize::from(self.dark)]), spot, None);
    }

    /// The colour that both apps give to an ink (docs/APPS.md).
    fn rgba(&self, ink: Ink) -> Colour {
        let tone = |light, dark| Colour::hex(if self.dark { dark } else { light });
        match ink {
            Ink::Colour(day) if self.dark => {
                self.night.get(&ink.to_string()).and_then(|night| read(night)).unwrap_or(day)
            }
            Ink::Colour(day) => day,
            Ink::Role(Role::Target) => tone(0x2B2140, 0xFF9B85),
            Ink::Role(Role::Selected) => tone(0xFFC43A, 0xFFD9A0),
            Ink::Role(Role::Recent) if self.dark => Colour::hex(0xFF9B85).faded(0x66),
            Ink::Role(Role::Recent) => Colour::hex(0xFFD23F).faded(0x99),
            Ink::Role(Role::Taken) => tone(0xE2341D, 0xFF6A52),
            Ink::Role(Role::Danger) => tone(0xB3261E, 0xFF8A7A),
            Ink::Role(Role::Edge) => tone(0xFFFFFF, 0x2A1210).faded(0xE6),
            Ink::Role(Role::Label) => tone(0x655B7B, 0xCDB3A9),
        }
    }

    fn paint(&self, ink: Ink) -> Paint<'static> {
        let mut paint = Paint::default();
        paint.set_color(colour(self.rgba(ink)));
        paint
    }

    fn shape(&mut self, shape: &Shape, Spot { x, y, scale }: Spot, inside: Option<&Mask>) {
        let shape = shape.placed(Pos { x, y }, scale, 0.0);
        if let Some((low, high)) = shape.bounds() {
            for before in &mut self.writings {
                let [left, top, right, bottom] = before.zone();
                let is_over = low.x < right && high.x > left && low.y < bottom && high.y > top;
                before.covered |= is_over;
            }
        }
        match shape {
            Shape::Path { path, fill, stroke } => {
                let Some(path) = outline(&path.0) else { return };
                if let Some(fill) = fill {
                    let paint = self.paint(fill);
                    let rule = FillRule::Winding;
                    self.image.fill_path(&path, &paint, rule, Transform::identity(), inside);
                }
                if let Some(line) = stroke {
                    let dash = match line.dash {
                        Dash::Solid => None,
                        Dash::Dashed => StrokeDash::new(vec![3.0 * line.width; 2], 0.0),
                        Dash::Dotted => StrokeDash::new(vec![0.0, 2.5 * line.width], 0.0),
                    };
                    let (line_cap, line_join) = (LineCap::Round, LineJoin::Round);
                    let width = line.width;
                    let stroke = Stroke { width, line_cap, line_join, dash, ..Stroke::default() };
                    let paint = self.paint(line.ink);
                    self.image.stroke_path(&path, &paint, &stroke, Transform::identity(), inside);
                }
            }
            Shape::Text { text, at, size, ink, rim, bold } => {
                let solid = |ink| Some(self.rgba(ink)).filter(|ink| ink.alpha == u8::MAX);
                let writing = Writing {
                    text: text.trim().to_owned(),
                    x: at.x,
                    y: at.y,
                    size,
                    ink: solid(ink).map(|ink| ink.rgb),
                    rim: rim.map_or(0.0, |_| RIM * size),
                    edge: rim.and_then(solid).map(|rim| rim.rgb),
                    bold,
                    covered: false,
                };
                self.writings.push(writing);
            }
        }
    }
}

fn outline(steps: &[Step]) -> Option<tiny_skia::Path> {
    let mut path = PathBuilder::new();
    for step in steps {
        match *step {
            Step::Move(p) => path.move_to(p.x, p.y),
            Step::Line(p) => path.line_to(p.x, p.y),
            Step::Quad(a, p) => path.quad_to(a.x, a.y, p.x, p.y),
            Step::Cubic(a, b, p) => path.cubic_to(a.x, a.y, b.x, b.y, p.x, p.y),
            Step::Close => path.close(),
        }
    }
    path.finish()
}

fn colour(Colour { rgb: [red, green, blue], alpha }: Colour) -> Color {
    Color::from_rgba8(red, green, blue, alpha)
}

/// Reads `#rrggbb` or `#rrggbbaa`.
fn read(text: &str) -> Option<Colour> {
    let digits = text.strip_prefix('#')?;
    let value = u32::from_str_radix(digits, 16).ok()?;
    match digits.len() {
        6 => Some(Colour::hex(value)),
        8 => Some(Colour::hex(value >> 8).faded(value as u8)),
        _ => None,
    }
}
