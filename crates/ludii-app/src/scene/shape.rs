//! The few kinds of things that an app has to be able to paint.

use std::fmt::Write;

use ludii_core::maths;
use serde::{Serialize, Serializer};

/// The width of an average letter compared with the size of the text.
const LETTER: f32 = 0.55;

/// A position in a panel. `y` grows downwards.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
pub struct Pos {
    /// Across.
    pub x: f32,
    /// Down.
    pub y: f32,
}

/// A position from its two coordinates.
pub const fn pos(x: f32, y: f32) -> Pos {
    Pos { x, y }
}

impl Pos {
    /// The point `reach` away, at `degrees` clockwise from the direction of x.
    pub(crate) fn toward(self, degrees: f32, reach: f32) -> Self {
        let angle = f64::from(degrees).to_radians();
        let step = |part: f64| (part * f64::from(reach)) as f32;
        self.moved(step(ludii_core::maths::cos(angle)), step(ludii_core::maths::sin(angle)))
    }

    /// The point `part` of the way from here to `other`.
    pub fn towards(self, other: Self, part: f32) -> Self {
        pos(self.x + (other.x - self.x) * part, self.y + (other.y - self.y) * part)
    }

    /// Moved by some amount.
    pub fn moved(self, dx: f32, dy: f32) -> Self {
        pos(self.x + dx, self.y + dy)
    }

    /// The point so far away in a direction, given as an angle clockwise from the right. The same on
    /// every platform.
    pub fn out(self, turn: f32, distance: f32) -> Self {
        let turn = f64::from(turn);
        self.moved(maths::cos(turn) as f32 * distance, maths::sin(turn) as f32 * distance)
    }

    /// The distance to another position.
    pub fn distance(self, other: Self) -> f32 {
        let (dx, dy) = (self.x - other.x, self.y - other.y);
        (dx * dx + dy * dy).sqrt()
    }

    /// The distance to the nearest point of a straight line between two positions.
    pub(crate) fn distance_to_line(self, from: Self, to: Self) -> f32 {
        let (dx, dy) = (to.x - from.x, to.y - from.y);
        let length = dx * dx + dy * dy;
        let along = (self.x - from.x) * dx + (self.y - from.y) * dy;
        let part = if length > 0.0 { (along / length).clamp(0.0, 1.0) } else { 0.0 };
        self.distance(from.towards(to, part))
    }
}

/// A colour of the game itself, the same in light and dark surroundings.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Colour {
    /// Red, green and blue.
    pub rgb: [u8; 3],
    /// How solid it is, from 0 to 255.
    pub alpha: u8,
}

impl Colour {
    /// A solid colour written as `0xRRGGBB`.
    pub const fn hex(rgb: u32) -> Self {
        Self { rgb: [(rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8], alpha: 255 }
    }

    /// The same colour, partly see-through.
    pub const fn faded(self, alpha: u8) -> Self {
        Self { alpha, ..self }
    }

    /// Mixed with another colour. 0 leaves it as it is and 1 gives the other one.
    pub fn mixed(self, other: Self, part: f32) -> Self {
        let mix = |at: usize| {
            let (from, to) = (f32::from(self.rgb[at]), f32::from(other.rgb[at]));
            (from + (to - from) * part).round().clamp(0.0, 255.0) as u8
        };
        Self { rgb: [mix(0), mix(1), mix(2)], alpha: self.alpha }
    }

    /// How bright it looks, from 0 to 1.
    pub fn brightness(self) -> f32 {
        let [r, g, b] = self.rgb.map(f32::from);
        (0.299 * r + 0.587 * g + 0.114 * b) / 255.0
    }

    /// Whether it is about as bright as another colour, so that one is hard to see on the other.
    pub fn is_near(self, other: Self) -> bool {
        (self.brightness() - other.brightness()).abs() < 0.18
    }

    /// Black or white, whichever is easier to see on it.
    pub fn contrast(self) -> Self {
        if self.brightness() >= 0.5 { Self::hex(0x1B1C1F) } else { Self::hex(0xFFFFFF) }
    }
}

/// What to paint with.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Ink {
    /// A colour of the game.
    Colour(Colour),
    /// A colour that each app picks to go with its light or dark surroundings.
    Role(Role),
}

/// What a colour picked by the app is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Role {
    /// Around what the player has picked.
    Selected,
    /// Where the player can go or what can be picked.
    Target,
    /// What the player would take.
    Taken,
    /// The edge of a mark in one of the last two colours, light enough to show it on any board.
    Edge,
    /// A piece that is in check.
    Danger,
    /// The last move.
    Recent,
    /// Writing outside the board.
    Label,
}

impl From<Colour> for Ink {
    fn from(colour: Colour) -> Self {
        Self::Colour(colour)
    }
}

impl From<Role> for Ink {
    fn from(role: Role) -> Self {
        Self::Role(role)
    }
}

/// Written as `#rrggbb`, `#rrggbbaa` or the name of a role.
impl Serialize for Ink {
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        to.collect_str(self)
    }
}

impl std::fmt::Display for Ink {
    fn fmt(&self, to: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Colour(Colour { rgb: [r, g, b], alpha: 255 }) => {
                write!(to, "#{r:02x}{g:02x}{b:02x}")
            }
            Self::Colour(Colour { rgb: [r, g, b], alpha }) => {
                write!(to, "#{r:02x}{g:02x}{b:02x}{alpha:02x}")
            }
            Self::Role(role) => to.write_str(match role {
                Role::Selected => "selected",
                Role::Target => "target",
                Role::Taken => "taken",
                Role::Edge => "edge",
                Role::Danger => "danger",
                Role::Recent => "recent",
                Role::Label => "label",
            }),
        }
    }
}

/// One step of an outline.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    /// Starts a new line here.
    Move(Pos),
    /// Goes straight here.
    Line(Pos),
    /// Goes here in a curve pulled towards one point.
    Quad(Pos, Pos),
    /// Goes here in a curve pulled towards two points.
    Cubic(Pos, Pos, Pos),
    /// Goes back to the start of the line.
    Close,
}

impl Step {
    /// The point some part of the way along this step, which begins at `from`.
    pub(crate) fn along(self, from: Pos, part: f32) -> Pos {
        match self {
            Self::Move(_) | Self::Close => from,
            Self::Line(p) => from.towards(p, part),
            Self::Quad(a, p) => from.towards(a, part).towards(a.towards(p, part), part),
            Self::Cubic(a, b, p) => {
                let middle = a.towards(b, part);
                let first = from.towards(a, part).towards(middle, part);
                first.towards(middle.towards(b.towards(p, part), part), part)
            }
        }
    }
}

/// An outline made of lines and curves.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Path(pub Vec<Step>);

/// How far the control points of a quarter circle are from its ends, for a radius of 1.
const QUARTER: f32 = 0.552_284_8;

impl Path {
    /// A line through some points.
    pub fn line(points: impl IntoIterator<Item = Pos>) -> Self {
        let mut points = points.into_iter();
        let first = points.next().map(Step::Move);
        Self(first.into_iter().chain(points.map(Step::Line)).collect())
    }

    /// A closed shape with some corners.
    pub fn polygon(corners: impl IntoIterator<Item = Pos>) -> Self {
        let mut path = Self::line(corners);
        path.0.push(Step::Close);
        path
    }

    /// A rectangle from its top left corner.
    pub fn rectangle(at: Pos, width: f32, height: f32) -> Self {
        Self::polygon([at, at.moved(width, 0.0), at.moved(width, height), at.moved(0.0, height)])
    }

    /// A rectangle whose corners are quarter circles.
    pub fn rounded(at: Pos, width: f32, height: f32, radius: f32) -> Self {
        let r = radius.min(width / 2.0).min(height / 2.0);
        let pull = r * (1.0 - QUARTER);
        let (left, top, right, bottom) = (at.x, at.y, at.x + width, at.y + height);
        Self(vec![
            Step::Move(pos(left + r, top)),
            Step::Line(pos(right - r, top)),
            Step::Cubic(pos(right - pull, top), pos(right, top + pull), pos(right, top + r)),
            Step::Line(pos(right, bottom - r)),
            Step::Cubic(
                pos(right, bottom - pull),
                pos(right - pull, bottom),
                pos(right - r, bottom),
            ),
            Step::Line(pos(left + r, bottom)),
            Step::Cubic(pos(left + pull, bottom), pos(left, bottom - pull), pos(left, bottom - r)),
            Step::Line(pos(left, top + r)),
            Step::Cubic(pos(left, top + pull), pos(left + pull, top), pos(left + r, top)),
            Step::Close,
        ])
    }

    /// An ellipse around a point.
    pub fn ellipse(centre: Pos, rx: f32, ry: f32) -> Self {
        let at = |x: f32, y: f32| centre.moved(x * rx, y * ry);
        let q = QUARTER;
        Self(vec![
            Step::Move(at(1.0, 0.0)),
            Step::Cubic(at(1.0, q), at(q, 1.0), at(0.0, 1.0)),
            Step::Cubic(at(-q, 1.0), at(-1.0, q), at(-1.0, 0.0)),
            Step::Cubic(at(-1.0, -q), at(-q, -1.0), at(0.0, -1.0)),
            Step::Cubic(at(q, -1.0), at(1.0, -q), at(1.0, 0.0)),
            Step::Close,
        ])
    }

    /// A circle around a point.
    pub fn circle(centre: Pos, radius: f32) -> Self {
        Self::ellipse(centre, radius, radius)
    }

    /// Adds another outline. Together they are painted as one shape.
    #[must_use]
    pub fn and(mut self, other: Self) -> Self {
        self.0.extend(other.0);
        self
    }

    /// The outline with every position changed.
    #[must_use]
    pub fn map(&self, change: impl Fn(Pos) -> Pos) -> Self {
        let step = |step: &Step| match *step {
            Step::Move(p) => Step::Move(change(p)),
            Step::Line(p) => Step::Line(change(p)),
            Step::Quad(a, p) => Step::Quad(change(a), change(p)),
            Step::Cubic(a, b, p) => Step::Cubic(change(a), change(b), change(p)),
            Step::Close => Step::Close,
        };
        Self(self.0.iter().map(step).collect())
    }

    /// The separate outlines it is made of.
    pub(crate) fn parts(&self) -> impl Iterator<Item = &[Step]> {
        self.0.chunk_by(|_, next| !matches!(next, Step::Move(_)))
    }

    /// The straight lines that it is made of, with a few for each curve.
    pub(crate) fn lines(&self) -> Vec<(Pos, Pos)> {
        /// How many straight lines stand for a curve.
        const PARTS: u8 = 4;
        let mut lines = vec![];
        let (mut start, mut last) = (pos(0.0, 0.0), pos(0.0, 0.0));
        for &step in &self.0 {
            match step {
                Step::Move(p) => (start, last) = (p, p),
                Step::Line(p) => lines.push((last, p)),
                Step::Close => lines.push((last, start)),
                Step::Quad(..) | Step::Cubic(..) => {
                    let points = (0..=PARTS).map(|part| f32::from(part) / f32::from(PARTS));
                    let points: Vec<Pos> = points.map(|part| step.along(last, part)).collect();
                    lines.extend(points.windows(2).map(|two| (two[0], two[1])));
                }
            }
            last = match (step, lines.last()) {
                (Step::Move(p), _) => p,
                (_, Some(&(_, end))) => end,
                (_, None) => last,
            };
        }
        lines
    }

    /// The positions it passes through or is pulled towards.
    pub fn positions(&self) -> impl Iterator<Item = Pos> {
        let of_step = |step: &Step| match *step {
            Step::Move(p) | Step::Line(p) => [Some(p), None, None],
            Step::Quad(a, p) => [Some(a), Some(p), None],
            Step::Cubic(a, b, p) => [Some(a), Some(b), Some(p)],
            Step::Close => [None; 3],
        };
        self.0.iter().flat_map(of_step).flatten()
    }

    /// Whether any part of it is curved.
    pub fn is_curved(&self) -> bool {
        self.0.iter().any(|step| matches!(step, Step::Quad(..) | Step::Cubic(..)))
    }

    /// The area of its closed parts together, taking curves as straight lines.
    pub fn area(&self) -> f32 {
        let (mut total, mut part, mut start, mut last) = (0.0_f32, 0.0_f32, None, None);
        for step in &self.0 {
            let next = match *step {
                Step::Move(p) => {
                    total += part.abs();
                    (part, start, last) = (0.0, Some(p), Some(p));
                    continue;
                }
                Step::Line(p) | Step::Quad(_, p) | Step::Cubic(_, _, p) => Some(p),
                Step::Close => start,
            };
            if let (Some(a), Some(b)) = (last, next) {
                part += (a.x * b.y - b.x * a.y) / 2.0;
            }
            last = next;
        }
        total + part.abs()
    }

    /// Whether a position is inside, taking curves as straight lines.
    pub fn contains(&self, at: Pos) -> bool {
        let (mut inside, mut start, mut last) = (false, None, None);
        let mut cross = |a: Option<Pos>, b: Pos| {
            let Some(a) = a else { return };
            if (a.y > at.y) != (b.y > at.y) && at.x < (b.x - a.x) * (at.y - a.y) / (b.y - a.y) + a.x
            {
                inside = !inside;
            }
        };
        for step in &self.0 {
            let next = match *step {
                Step::Move(p) => {
                    (start, last) = (Some(p), Some(p));
                    continue;
                }
                Step::Line(p) | Step::Quad(_, p) | Step::Cubic(_, _, p) => p,
                Step::Close => match start {
                    Some(start) => start,
                    None => continue,
                },
            };
            cross(last, next);
            last = Some(next);
        }
        inside
    }
}

/// Written the way SVG writes it, with only `M`, `L`, `Q`, `C` and `Z` and no relative positions.
impl Serialize for Path {
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        to.serialize_str(&self.to_string())
    }
}

impl std::fmt::Display for Path {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for step in &self.0 {
            match *step {
                Step::Move(p) => write!(f, "M{}", Short(&[p]))?,
                Step::Line(p) => write!(f, "L{}", Short(&[p]))?,
                Step::Quad(a, p) => write!(f, "Q{}", Short(&[a, p]))?,
                Step::Cubic(a, b, p) => write!(f, "C{}", Short(&[a, b, p]))?,
                Step::Close => f.write_char('Z')?,
            }
        }
        Ok(())
    }
}

/// Positions with no more digits than a screen can show.
struct Short<'a>(&'a [Pos]);

impl std::fmt::Display for Short<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (index, p) in self.0.iter().enumerate() {
            let gap = if index == 0 { "" } else { " " };
            // Adding zero turns -0 into 0.
            let short = |v: f32| (v * 1000.0).round() / 1000.0 + 0.0;
            write!(f, "{gap}{} {}", short(p.x), short(p.y))?;
        }
        Ok(())
    }
}

/// How a line is broken up.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Dash {
    /// Not at all.
    #[default]
    Solid,
    /// Dashes three times as long as the line is wide, with gaps of the same length.
    Dashed,
    /// Round dots, two and a half times the width apart.
    Dotted,
}

/// A line along an outline.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Stroke {
    /// Its colour.
    pub ink: Ink,
    /// How wide it is.
    pub width: f32,
    /// How it is broken up.
    #[serde(skip_serializing_if = "is_solid")]
    pub dash: Dash,
}

fn is_solid(dash: &Dash) -> bool {
    *dash == Dash::Solid
}

/// One thing to paint.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Shape {
    /// An outline, filled where its lines wind around, with round line ends and corners.
    Path {
        /// The outline.
        path: Path,
        /// What to fill it with.
        #[serde(skip_serializing_if = "Option::is_none")]
        fill: Option<Ink>,
        /// The line along it.
        #[serde(skip_serializing_if = "Option::is_none")]
        stroke: Option<Stroke>,
    },
    /// A line of text in the system's own font, with its middle on a point.
    Text {
        /// What it says.
        text: String,
        /// Where its middle is.
        at: Pos,
        /// How high its letters are, from the lowest to the highest.
        size: f32,
        /// Its colour.
        ink: Ink,
        /// A thin rim around the letters that keeps them legible on any background.
        #[serde(skip_serializing_if = "Option::is_none")]
        rim: Option<Ink>,
        /// Whether it is bold.
        #[serde(skip_serializing_if = "std::ops::Not::not")]
        bold: bool,
    },
}

impl Shape {
    /// A filled outline.
    pub fn filled(path: Path, fill: impl Into<Ink>) -> Self {
        Self::Path { path, fill: Some(fill.into()), stroke: None }
    }

    /// A line along an outline.
    pub fn lined(path: Path, ink: impl Into<Ink>, width: f32) -> Self {
        let stroke = Stroke { ink: ink.into(), width, dash: Dash::Solid };
        Self::Path { path, fill: None, stroke: Some(stroke) }
    }

    /// The same shape with a line along it, or with a different one.
    #[must_use]
    pub fn edged(mut self, ink: impl Into<Ink>, width: f32) -> Self {
        if let Self::Path { stroke, .. } = &mut self {
            *stroke = Some(Stroke { ink: ink.into(), width, dash: Dash::Solid });
        }
        self
    }

    /// The same shape with its line broken up.
    #[must_use]
    pub fn broken(mut self, how: Dash) -> Self {
        if let Self::Path { stroke: Some(stroke), .. } = &mut self {
            stroke.dash = how;
        }
        self
    }

    /// Text with its middle on a point.
    pub fn text(text: impl Into<String>, at: Pos, size: f32, ink: impl Into<Ink>) -> Self {
        Self::Text { text: text.into(), at, size, ink: ink.into(), rim: None, bold: false }
    }

    /// Bold text with a rim in the colour that stands out most from it.
    pub fn sign(text: impl Into<String>, at: Pos, size: f32, colour: Colour) -> Self {
        let rim = Some(colour.contrast().into());
        Self::Text { text: text.into(), at, size, ink: colour.into(), rim, bold: true }
    }

    /// Text no wider than `room`, made smaller if it has to be. Other shapes stay as they are.
    #[must_use]
    pub fn within(mut self, room: f32) -> Self {
        if let Self::Text { text, size, .. } = &mut self {
            let letters = text.chars().count().max(1) as f32;
            *size = size.min(room / (LETTER * letters));
        }
        self
    }

    /// The shape with every position changed.
    #[must_use]
    pub fn map(&self, change: impl Fn(Pos) -> Pos) -> Self {
        let mut shape = self.clone();
        match &mut shape {
            Self::Path { path, .. } => *path = path.map(change),
            Self::Text { at, .. } => *at = change(*at),
        }
        shape
    }

    /// The shape so many times paler. The colours of roles stay as they are.
    #[must_use]
    pub(crate) fn faded(mut self, times: u8) -> Self {
        let pale = |ink: &mut Ink| {
            if let Ink::Colour(colour) = ink {
                *colour = colour.faded(colour.alpha / times);
            }
        };
        match &mut self {
            Self::Path { fill, stroke, .. } => {
                fill.iter_mut().for_each(pale);
                stroke.iter_mut().for_each(|stroke| pale(&mut stroke.ink));
            }
            Self::Text { ink, rim, .. } => {
                pale(ink);
                rim.iter_mut().for_each(pale);
            }
        }
        self
    }

    /// A shape drawn around the middle of a small square, put somewhere, turned clockwise by some
    /// degrees and made as large as `size`. Text stays upright.
    #[must_use]
    pub fn placed(&self, middle: Pos, size: f32, turn: f32) -> Self {
        // Quarter turns are exact. Pictures need no more than that from other angles.
        let (sin, cos) = match turn.rem_euclid(360.0) {
            0.0 => (0.0, 1.0),
            90.0 => (1.0, 0.0),
            180.0 => (0.0, -1.0),
            270.0 => (-1.0, 0.0),
            turn => {
                let turn = maths::to_radians(f64::from(turn));
                (maths::sin(turn) as f32, maths::cos(turn) as f32)
            }
        };
        let grown = size;
        let place =
            |p: Pos| middle.moved((p.x * cos - p.y * sin) * grown, (p.x * sin + p.y * cos) * grown);
        let mut shape = self.map(place);
        match &mut shape {
            Self::Path { stroke: Some(stroke), .. } => stroke.width *= grown,
            Self::Text { size, .. } => *size *= grown,
            Self::Path { .. } => {}
        }
        shape
    }

    /// Everything that it is painted with.
    pub(crate) fn inks(&self) -> impl Iterator<Item = Ink> + use<> {
        let inks = match self {
            Self::Path { fill, stroke, .. } => [*fill, stroke.map(|stroke| stroke.ink)],
            Self::Text { ink, rim, .. } => [Some(*ink), *rim],
        };
        inks.into_iter().flatten()
    }

    /// The smallest box around it, as its top left and bottom right corners.
    pub fn bounds(&self) -> Option<(Pos, Pos)> {
        match self {
            Self::Path { path, stroke, .. } => {
                let edge = stroke.map_or(0.0, |stroke| stroke.width / 2.0);
                let around = |p: Pos| (p.moved(-edge, -edge), p.moved(edge, edge));
                path.positions().map(around).reduce(join)
            }
            Self::Text { text, at, size, .. } => {
                let half = size * 0.35 * text.chars().count() as f32;
                Some((at.moved(-half, -size / 2.0), at.moved(half, size / 2.0)))
            }
        }
    }
}

/// Whether a position is between the straight lines around something.
pub(crate) fn is_between(lines: &[(Pos, Pos)], at: Pos) -> bool {
    let crosses = |&&(a, b): &&(Pos, Pos)| {
        (a.y > at.y) != (b.y > at.y) && at.x < (b.x - a.x) * (at.y - a.y) / (b.y - a.y) + a.x
    };
    lines.iter().filter(crosses).count() % 2 == 1
}

/// The smallest box around two boxes.
pub(crate) fn join(a: (Pos, Pos), b: (Pos, Pos)) -> (Pos, Pos) {
    (pos(a.0.x.min(b.0.x), a.0.y.min(b.0.y)), pos(a.1.x.max(b.1.x), a.1.y.max(b.1.y)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_are_written_as_svg() {
        let path = Path::polygon([pos(0.0, 0.0), pos(1.0 / 3.0, -0.000_01), pos(2.5, 4.0)]);
        assert_eq!(path.to_string(), "M0 0L0.333 0L2.5 4Z");
        assert_eq!(Path(vec![Step::Quad(pos(1.0, 2.0), pos(3.0, 4.0))]).to_string(), "Q1 2 3 4");
    }

    #[test]
    fn text_shrinks_to_its_room() {
        let size = |text: &str| match Shape::text(text, pos(0.0, 0.0), 0.5, Role::Label).within(0.8)
        {
            Shape::Text { size, .. } => size,
            Shape::Path { .. } => panic!("text"),
        };
        assert_eq!((size(""), size("12")), (0.5, 0.5));
        assert!((size("1234567890") * LETTER * 10.0 - 0.8).abs() < 1e-6);
    }

    #[test]
    fn steps_have_points_along_them() {
        let (from, to) = (pos(0.0, 0.0), pos(4.0, 0.0));
        assert_eq!(Step::Line(to).along(from, 0.25), pos(1.0, 0.0));
        assert_eq!(Step::Quad(pos(2.0, 2.0), to).along(from, 0.5), pos(2.0, 1.0));
        let cubic = Step::Cubic(pos(0.0, 4.0), pos(4.0, 4.0), to);
        assert_eq!([0.0, 0.5, 1.0].map(|part| cubic.along(from, part)), [from, pos(2.0, 3.0), to]);
    }

    #[test]
    fn inside_means_within_the_outline() {
        let ring = Path::circle(pos(5.0, 5.0), 4.0).and(Path::circle(pos(5.0, 5.0), 2.0));
        assert!(!ring.contains(pos(5.0, 5.0)), "in the hole");
        assert!(ring.contains(pos(7.2, 5.0)), "in the ring");
        assert!(!ring.contains(pos(9.5, 5.0)), "outside");
        assert!(Path::rectangle(pos(0.0, 0.0), 2.0, 1.0).contains(pos(1.9, 0.9)));
    }

    #[test]
    fn the_area_of_parts_is_added_up_whichever_way_they_run() {
        let square = Path::rectangle(pos(3.0, 3.0), 2.0, 2.0);
        let turned = Path::polygon([pos(0.0, 0.0), pos(0.0, 1.0), pos(1.0, 1.0), pos(1.0, 0.0)]);
        assert!((square.and(turned).area() - 5.0).abs() < 1e-5);
    }

    #[test]
    fn letters_on_a_colour_can_be_read() {
        assert_eq!(Colour::hex(0xFFFFFF).contrast(), Colour::hex(0x1B1C1F));
        assert_eq!(Colour::hex(0x203040).contrast(), Colour::hex(0xFFFFFF));
    }
}
