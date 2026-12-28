//! The pictures that come with Ludii, made into outlines by `ludii art`, and the way a name finds one.
//!
//! Every picture is in the square from -0.5 to 0.5. A layer is either the silhouette, which takes the
//! colour of the piece, or the lines and details, which take the colour of its edge.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use super::shape::{Colour, Path, Pos, Step, pos};

/// The pictures, as written by `ludii art`.
static DATA: &[u8] = include_bytes!("art.bin");

/// How many steps a coordinate of the data has for each unit.
pub const UNITS: f32 = 1000.0;

/// The first bytes of the data.
pub const MAGIC: &[u8] = b"LART1";

/// What a layer of a picture is painted with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// The colour of the piece.
    Fill,
    /// The colour of its edge.
    Edge,
    /// The colour of the piece, inside another outline that has it as well. It only shows if light
    /// comes through that colour.
    Inside,
}

impl Part {
    /// Every part, each at the place of its number, which stands for it in the data.
    pub const ALL: [Self; 3] = [Self::Fill, Self::Edge, Self::Inside];
}

/// One outline of a picture.
#[derive(Clone, Debug)]
pub struct Layer {
    /// What it is painted with.
    pub part: Part,
    /// The outline, which is filled.
    pub path: Path,
}

impl Layer {
    /// Whether anyone can see it on a piece of this colour.
    pub(crate) fn shows(&self, fill: Colour) -> bool {
        self.part != Part::Inside || fill.alpha < 255
    }
}

/// The characters on a shogi or xiangqi piece, and the names that ask for them.
#[derive(Clone, Debug)]
struct Characters {
    name: String,
    romaji: String,
    english: String,
    kanji: String,
}

/// The data, read once when a picture is first needed.
struct Library {
    /// The names, in the order Ludii looks through them.
    names: Vec<&'static str>,
    layers: BTreeMap<&'static str, &'static [u8]>,
    shogi: Vec<Characters>,
    xiangqi: Vec<Characters>,
}

/// The name among `names` that stands for a piece called `wanted`: the same name, or else the longest
/// one inside it. Names of one character only count when they are the whole name, so that a piece
/// without a picture is written out instead of shown as one of its letters.
pub fn best_match<'a>(wanted: &str, names: &[&'a str]) -> Option<&'a str> {
    let wanted = wanted.to_lowercase();
    if let Some(&same) = names.iter().find(|name| name.to_lowercase() == wanted) {
        return Some(same);
    }
    let mut best: Option<&str> = None;
    for &name in names {
        let longer = best.is_none_or(|best| name.len() > best.len());
        if name.len() > 1 && longer && wanted.contains(&name.to_lowercase()) {
            best = Some(name);
        }
    }
    best
}

/// The name of the picture that a piece called `wanted` gets, if there is one.
pub fn name_for(wanted: &str) -> Option<&'static str> {
    best_match(wanted, &library().names)
}

/// The picture for a piece called `wanted`, if there is one.
pub(crate) fn find(wanted: &str) -> Option<Vec<Layer>> {
    let mut bytes = Bytes(library().layers.get(name_for(wanted)?)?);
    let mut layers = vec![];
    for _ in 0..bytes.number()? {
        let part = *Part::ALL.get(usize::from(bytes.byte()?))?;
        let length = bytes.number()?;
        layers.push(Layer { part, path: read_path(bytes.take(length)?)? });
    }
    Some(layers)
}

/// The characters of the shogi piece that a name asks for.
pub(crate) fn shogi(name: &str) -> Option<&'static str> {
    characters(&library().shogi, name)
}

/// The characters of the xiangqi piece that a name asks for.
pub(crate) fn xiangqi(name: &str) -> Option<&'static str> {
    characters(&library().xiangqi, name)
}

fn characters(table: &'static [Characters], name: &str) -> Option<&'static str> {
    let lower = name.to_lowercase();
    let asked = |row: &&Characters| {
        row.english == name || row.kanji == name || row.romaji == lower || row.name == lower
    };
    table.iter().find(asked).map(|row| row.kanji.as_str())
}

fn library() -> &'static Library {
    static LIBRARY: OnceLock<Library> = OnceLock::new();
    LIBRARY.get_or_init(|| {
        read(DATA).unwrap_or_else(|| Library {
            names: vec![],
            layers: BTreeMap::new(),
            shogi: vec![],
            xiangqi: vec![],
        })
    })
}

/// Reads the table of contents. The outlines are only read when asked for.
fn read(data: &'static [u8]) -> Option<Library> {
    let mut bytes = Bytes(data.strip_prefix(MAGIC)?);
    let (mut names, mut layers) = (vec![], BTreeMap::new());
    for _ in 0..bytes.number()? {
        let name = bytes.text()?;
        let length = bytes.number()?;
        names.push(name);
        layers.insert(name, bytes.take(length)?);
    }
    let shogi = table(&mut bytes)?;
    let xiangqi = table(&mut bytes)?;
    Some(Library { names, layers, shogi, xiangqi })
}

fn table(bytes: &mut Bytes) -> Option<Vec<Characters>> {
    let rows = bytes.number()?;
    (0..rows)
        .map(|_| {
            let mut text = || bytes.text().map(str::to_owned);
            Some(Characters { name: text()?, romaji: text()?, english: text()?, kanji: text()? })
        })
        .collect()
}

/// Reads numbers and texts from the start of the data.
struct Bytes(&'static [u8]);

impl Bytes {
    fn byte(&mut self) -> Option<u8> {
        let (&first, rest) = self.0.split_first()?;
        self.0 = rest;
        Some(first)
    }

    /// A number written with seven bits in each byte, the lowest first.
    fn number(&mut self) -> Option<usize> {
        let mut value = 0;
        for shift in (0..32).step_by(7) {
            let byte = self.byte()?;
            value |= usize::from(byte & 0x7F) << shift;
            if byte < 0x80 {
                return Some(value);
            }
        }
        None
    }

    fn take(&mut self, length: usize) -> Option<&'static [u8]> {
        let (first, rest) = self.0.split_at_checked(length)?;
        self.0 = rest;
        Some(first)
    }

    fn text(&mut self) -> Option<&'static str> {
        let length = self.number()?;
        std::str::from_utf8(self.take(length)?).ok()
    }
}

/// Reads an outline whose positions are each written as the way from the one before.
fn read_path(data: &'static [u8]) -> Option<Path> {
    let mut bytes = Bytes(data);
    let (mut x, mut y) = (0i32, 0i32);
    let mut point = |bytes: &mut Bytes| -> Option<Pos> {
        let mut step = || {
            let code = i32::try_from(bytes.number()?).ok()?;
            Some((code >> 1) ^ -(code & 1))
        };
        x = x.checked_add(step()?)?;
        y = y.checked_add(step()?)?;
        Some(pos(x as f32 / UNITS, y as f32 / UNITS))
    };
    let mut steps = vec![];
    while !bytes.0.is_empty() {
        steps.push(match bytes.byte()? {
            0 => Step::Close,
            1 => Step::Move(point(&mut bytes)?),
            2 => Step::Line(point(&mut bytes)?),
            3 => Step::Quad(point(&mut bytes)?, point(&mut bytes)?),
            4 => Step::Cubic(point(&mut bytes)?, point(&mut bytes)?, point(&mut bytes)?),
            _ => return None,
        });
    }
    Some(Path(steps))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_finds_its_picture_as_in_java() {
        let names = ["general", "i", "a", "pawn", "rook", "goat"];
        assert_eq!(best_match("Pawn", &names), Some("pawn"));
        assert_eq!(best_match("GoldGeneral", &names), Some("general"));
        assert_eq!(best_match("A", &names), Some("a"));
        assert_eq!(best_match("Zorp", &names), None);
        assert_eq!(best_match("Vizier", &names), None);
    }

    #[test]
    fn what_a_solid_colour_covers_is_left_out() {
        let layers = find("circletwo").unwrap_or_default();
        let shown = |alpha| {
            let fill = Colour { rgb: [250, 250, 250], alpha };
            layers.iter().filter(|layer| layer.shows(fill)).count()
        };
        assert!(shown(255) < 5, "{} of {}", shown(255), layers.len());
        assert_eq!(shown(254), layers.len());
    }

    #[test]
    fn the_data_holds_the_common_pictures() {
        for name in ["pawn", "king", "queen", "disc", "shogi_blank", "square", "star"] {
            let layers = find(name).unwrap_or_default();
            assert!(!layers.is_empty(), "{name}");
            let inside = |p: Pos| p.x.abs() <= 0.52 && p.y.abs() <= 0.52;
            assert!(layers.iter().all(|layer| layer.path.positions().all(inside)), "{name}");
        }
        assert_eq!(shogi("King"), Some("玉将"));
        assert_eq!(xiangqi("King"), Some("周"));
    }
}
