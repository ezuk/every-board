//! The colours that a game is shown in, by day and by night.
//!
//! Boards and pieces are first drawn in plain colours. Then every colour is changed by one rule, which
//! gives the games of a family a world of their own. Lighter colours stay lighter than darker ones, so
//! what could be told apart before still can be.

use std::collections::BTreeMap;

use ludii_core::language::{Arg, Call};
use serde::{Deserialize, Serialize};

use super::shape::{Colour, Ink, Pos, Shape};
use super::{Drawing, Scene};

/// The world of colours that games of one family share.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum World {
    /// Chess and its relatives.
    Coral,
    /// Draughts, and other games of jumping.
    Pink,
    /// Other games of war.
    Brick,
    /// Games of a king and his guards.
    Steel,
    /// Hunts.
    Teal,
    /// Races.
    Amber,
    /// Races to a place, such as Chinese Checkers.
    Lilac,
    /// Games of sowing.
    Clay,
    /// Games of lines.
    Sun,
    /// Games of connection.
    Sky,
    /// Games of territory.
    Mint,
    /// Games of blocking.
    Leaf,
    /// Puzzles, and everything else.
    #[default]
    Iris,
}

impl World {
    /// The world that goes with what a game says about its family, such as `board/race/escape`.
    pub fn new(metadata: Option<&Call>) -> Self {
        let info = metadata.and_then(|metadata| metadata.arg("info").call());
        let items = info.into_iter().flat_map(|info| &info.args).flat_map(|arg| match arg {
            Arg::List(items) => items.iter().filter_map(Arg::call).collect(),
            Arg::Call(item) => vec![item],
            _ => vec![],
        });
        let family = items.filter(|item| item.name() == "Classification").find_map(|item| {
            item.args.iter().find_map(|arg| match arg {
                Arg::Text(text) => Some(text.trim()),
                _ => None,
            })
        });
        family.map_or_else(Self::default, Self::of)
    }

    fn of(family: &str) -> Self {
        const FAMILIES: [(&str, World); 15] = [
            ("board/war/replacement/checkmate", World::Coral),
            ("board/war/leaping", World::Pink),
            ("board/war/custodial", World::Steel),
            ("board/war", World::Brick),
            ("board/hunt", World::Teal),
            ("board/race/reach", World::Lilac),
            ("board/race", World::Amber),
            ("board/sow", World::Clay),
            ("board/space/line", World::Sun),
            ("board/space/pattern", World::Sun),
            ("board/space/connection", World::Sky),
            ("board/space/group", World::Sky),
            ("board/space/territory", World::Mint),
            ("board/space/blocking", World::Leaf),
            ("experimental/graph_theory", World::Sky),
        ];
        let found = FAMILIES.iter().find(|(start, _)| family.starts_with(start));
        found.map_or_else(Self::default, |&(_, world)| world)
    }

    /// The light spaces, the dark spaces and the lines of a board, by day and by night.
    const fn board(self) -> [[u32; 3]; 2] {
        match self {
            Self::Coral => [[0xFFF4EA, 0xE8765C, 0xB9482F], [0xDDB283, 0x74402A, 0x4A2417]],
            Self::Pink => [[0xFFF3F8, 0xDD74A2, 0xA23B6B], [0xE0B58C, 0x7C3436, 0x4C1C20]],
            Self::Brick => [[0xFFF2EE, 0xDB6F6A, 0x9C3A3E], [0xD8AB80, 0x6B3330, 0x43191A]],
            Self::Steel => [[0xF3F9FB, 0x6FA0B8, 0x3B6B82], [0xD4B48D, 0x4B4C50, 0x2A2A2F]],
            Self::Teal => [[0xF2FBF9, 0x55AFA6, 0x22756E], [0xD7B283, 0x42524A, 0x22302B]],
            Self::Amber => [[0xFFF8E6, 0xE59A37, 0xA8621A], [0xE2B67F, 0x7E4A22, 0x4E2810]],
            Self::Lilac => [[0xF8F5FF, 0x9A83DE, 0x634BAB], [0xDDB48E, 0x5C3A55, 0x371F34]],
            Self::Clay => [[0xFFF5EC, 0xDF8550, 0x9C4F26], [0xDBAC78, 0x74401F, 0x47230F]],
            Self::Sun => [[0xFFFBEA, 0xD9A72A, 0x94700F], [0xE4BC84, 0x7A5426, 0x493012]],
            Self::Sky => [[0xF1F8FE, 0x5F9FDC, 0x2C669F], [0xDAB48B, 0x46495F, 0x272838]],
            Self::Mint => [[0xF1FAF5, 0x5DB389, 0x2A7A55], [0xDDB585, 0x4C5136, 0x2B2E1C]],
            Self::Leaf => [[0xF7FBEE, 0x8DB356, 0x567A25], [0xDCB681, 0x565028, 0x322D13]],
            Self::Iris => [[0xF5F5FE, 0x8088DE, 0x474EA6], [0xDDB58D, 0x4E3E5E, 0x2D2238]],
        }
    }
}

/// How colours are changed for one time of the day and one kind of thing.
#[derive(Clone, Debug)]
struct Dye {
    /// What greys become, by their brightness, from the darkest.
    greys: [(f32, u32); 7],
    /// What the purest colours become, every 30 degrees from red.
    pure: [u32; 12],
    /// What white and black become where they are mixed into a colour.
    white: u32,
    black: u32,
    /// How much more colourful than others a nearly white colour has to be to keep its colour.
    pale: f32,
    /// What they become in shades of orange, which are those of wood.
    cream: u32,
    brown: u32,
}

/// Bright and friendly colours for the day.
const DAY: [u32; 12] = [
    0xEA452F, 0xF58A3A, 0xFFD02E, 0xA9CF45, 0x2FB36B, 0x22B394, 0x25B7D3, 0x3B86F0, 0x3F5FE0,
    0x8A5FE6, 0xE26BC4, 0xF0609A,
];
/// Gems and brass for the night.
const NIGHT: [u32; 12] = [
    0xC93F44, 0xC9763A, 0xE8B65C, 0x94A84A, 0x4A9A50, 0x2F9486, 0x46A8BE, 0x4170C6, 0x4156B4,
    0x7A52B0, 0xAA5296, 0xC24F74,
];

/// How colourful a colour is, over red, green and blue, up to which it counts as grey, and from which
/// it does not at all.
const GREY: [f32; 2] = [0.14, 0.18];
/// How much livelier dull colours become.
const LIVELY: f32 = 1.2;

fn mix(from: u32, to: u32, part: f32) -> u32 {
    let mixed = Colour::hex(from).mixed(Colour::hex(to), part).rgb.map(u32::from);
    mixed[0] << 16 | mixed[1] << 8 | mixed[2]
}

impl Dye {
    /// For a board and what is drawn on it.
    fn board(world: World, night: bool) -> Self {
        let [light, dark, line] = world.board()[usize::from(night)];
        let (white, black) = if night { (0xEFD7B4, 0x1C0E12) } else { (0xFFFFFF, 0x2B2140) };
        // By night boards of one colour are of plain wood.
        let middle = if night { mix(0xC4935F, dark, 0.12) } else { mix(dark, light, 0.62) };
        Self {
            greys: [
                (0.0, black),
                (0.3, mix(line, black, 0.5)),
                (0.47, line),
                (0.625, dark),
                (0.79, middle),
                (0.885, light),
                (1.0, white),
            ],
            pure: if night { NIGHT } else { DAY },
            white,
            cream: if night { white } else { 0xFFEDC8 },
            pale: if night { 0.25 } else { 0.0 },
            black,
            brown: if night { 0x2A120A } else { 0x6B3310 },
        }
    }

    /// For pieces, which are the same in every world.
    fn piece(night: bool) -> Self {
        let greys = if night {
            [0x0E070C, 0x24121A, 0x34212C, 0x6E5058, 0xA98A86, 0xD6BDA8, 0xFFFAEE]
        } else {
            [0x1B1330, 0x2F2447, 0x3E3160, 0x6E5F98, 0x9D90BE, 0xD3CBE0, 0xFFFEFD]
        };
        let [a, b, c, d, e, f, g] = greys;
        Self {
            greys: [(0.0, a), (0.11, b), (0.207, c), (0.4, d), (0.57, e), (0.8, f), (1.0, g)],
            pure: if night { NIGHT } else { DAY },
            white: g,
            cream: g,
            pale: 0.0,
            black: a,
            brown: if night { 0x2A120A } else { 0x5A2A10 },
        }
    }

    fn change(&self, colour: Colour) -> Colour {
        let [r, g, b] = colour.rgb.map(|part| f32::from(part) / 255.0);
        let (most, least) = (r.max(g).max(b), r.min(g).min(b));
        let pure = most - least;
        let pale = self.pale * ((least - 0.6) / 0.4).max(0.0);
        let part = ((pure - pale - GREY[0]) / (GREY[1] - GREY[0])).clamp(0.0, 1.0);
        let grey = self.grey(colour.brightness());
        if part == 0.0 {
            return Colour { alpha: colour.alpha, ..grey };
        }
        // In steps of 30 degrees.
        let hue = if most == r {
            (2.0 * (g - b) / pure).rem_euclid(12.0)
        } else if most == g {
            4.0 + 2.0 * (b - r) / pure
        } else {
            8.0 + 2.0 * (r - g) / pure
        };
        let at = hue as usize % 12;
        let own = Colour::hex(self.pure[at])
            .mixed(Colour::hex(self.pure[(at + 1) % 12]), hue - hue.floor());
        let warm = (1.0 - (hue - 1.2).abs() / 0.8).clamp(0.0, 1.0);
        let black = Colour::hex(self.black).mixed(Colour::hex(self.brown), warm);
        let white = Colour::hex(self.white).mixed(Colour::hex(self.cream), warm);
        // Dull colours become livelier, except those of wood, at the cost of white and black alike.
        let lively = pure + LIVELY * (1.0 - warm) * pure * (1.0 - pure);
        let rest = if pure < 1.0 { (1.0 - lively) / (1.0 - pure) } else { 0.0 };
        let sum = |index: usize| {
            let of = |colour: Colour| f32::from(colour.rgb[index]);
            let mixed = of(white) * least + of(black) * (1.0 - most);
            (of(own) * lively + mixed * rest).round() as u8
        };
        let coloured = Colour { rgb: [sum(0), sum(1), sum(2)], alpha: 255 };
        Colour { alpha: colour.alpha, ..grey.mixed(coloured, part) }
    }

    fn grey(&self, brightness: f32) -> Colour {
        let pair = self.greys.windows(2).find(|pair| brightness <= pair[1].0);
        let &[(low, from), (high, to)] = pair.unwrap_or(&self.greys[5..]) else {
            return Colour::hex(self.white);
        };
        let part = ((brightness - low) / (high - low)).clamp(0.0, 1.0);
        Colour::hex(from).mixed(Colour::hex(to), part)
    }
}

/// What colours become by day, and for each of those what it is by night.
#[derive(Clone, Debug)]
pub(crate) struct Dyes {
    world: World,
    board: [Dye; 2],
    piece: [Dye; 2],
    night: BTreeMap<String, String>,
}

/// What a colour is painted on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum On {
    Board,
    Piece,
}

impl Dyes {
    pub(crate) fn new(world: World) -> Self {
        Self {
            world,
            board: [false, true].map(|night| Dye::board(world, night)),
            piece: [false, true].map(Dye::piece),
            night: BTreeMap::new(),
        }
    }

    pub(crate) fn ink(&mut self, ink: Ink, on: On) -> Ink {
        let Ink::Colour(colour) = ink else { return ink };
        let [day, night] = match on {
            On::Board => &self.board,
            On::Piece => &self.piece,
        };
        let (day, night) = (Ink::Colour(day.change(colour)), Ink::Colour(night.change(colour)));
        self.night.entry(day.to_string()).or_insert_with(|| night.to_string());
        day
    }

    fn shapes(&mut self, shapes: &mut [Shape], on: On) {
        for shape in shapes {
            match shape {
                Shape::Path { fill, stroke, .. } => {
                    fill.iter_mut().for_each(|fill| *fill = self.ink(*fill, on));
                    stroke.iter_mut().for_each(|line| line.ink = self.ink(line.ink, on));
                }
                Shape::Text { ink, rim, .. } => {
                    *ink = self.ink(*ink, on);
                    rim.iter_mut().for_each(|rim| *rim = self.ink(*rim, on));
                }
            }
        }
    }

    /// Changes the colours of an empty board.
    pub(crate) fn board(&mut self, shapes: &[Shape]) -> Vec<Shape> {
        let mut shapes = shapes.to_vec();
        self.shapes(&mut shapes, On::Board);
        shapes
    }

    /// Changes all colours of a scene except those of its backdrops.
    pub(crate) fn scene(mut self, mut scene: Scene) -> Scene {
        for panel in &mut scene.panels {
            self.shapes(&mut panel.under, On::Board);
            self.shapes(&mut panel.over, On::Board);
        }
        for drawing in &mut scene.drawings {
            drawing.body = body(drawing);
            self.shapes(&mut drawing.shapes, On::Piece);
        }
        Scene { world: Some(self.world), night: self.night, ..scene }
    }

    /// Changes the colours of a piece.
    pub(crate) fn piece(&mut self, shapes: &[Shape]) -> Vec<Shape> {
        let mut shapes = shapes.to_vec();
        self.shapes(&mut shapes, On::Piece);
        shapes
    }

    /// Adds the colours seen so far to those of a scene.
    pub(crate) fn add_to(self, scene: &mut Scene) {
        for (day, night) in self.night {
            scene.night.entry(day).or_insert(night);
        }
    }
}

/// Whether a colour hides what is under it.
fn is_solid(ink: Ink) -> bool {
    matches!(ink, Ink::Colour(Colour { alpha: 255, .. }))
}

/// How large an area is at least that makes a board, as a part of the whole.
const LARGE: f32 = 0.12;

/// Whether the inside of a shape is painted, and the box around it is large.
fn is_area(shape: &Shape, size: Pos) -> bool {
    let is_filled = matches!(shape, Shape::Path { fill: Some(_), .. });
    is_filled
        && shape.bounds().is_some_and(|(low, high)| {
            (high.x - low.x) * (high.y - low.y) >= size.x * size.y * LARGE
        })
}

/// The numbers of the shapes that a board is made of: all large areas that nothing shines through.
pub(crate) fn grained(backdrop: &[Shape], size: Pos) -> Vec<usize> {
    let shapes = backdrop.iter().enumerate().filter(|(_, shape)| match shape {
        Shape::Path { fill: Some(fill), .. } => is_solid(*fill) && is_area(shape, size),
        _ => false,
    });
    shapes.map(|(number, _)| number).collect()
}

/// Whether a board is made of thin lines only, or of nothing. A very thick line is an area too:
/// round boards are dots.
pub(crate) fn is_bare(backdrop: &[Shape], size: Pos) -> bool {
    !backdrop.iter().any(|shape| match shape {
        Shape::Path { stroke: Some(stroke), .. }
            if stroke.width * stroke.width >= size.x * size.y * LARGE =>
        {
            true
        }
        _ => is_area(shape, size),
    })
}

/// The number of the shape that is the body of a piece: the first large area.
fn body(drawing: &Drawing) -> Option<usize> {
    drawing.shapes.iter().position(|shape| {
        let Shape::Path { path, fill: Some(fill), .. } = shape else { return false };
        is_solid(*fill) && path.area() >= 0.12
    })
}

#[cfg(test)]
mod tests {
    use super::super::shape::{Dash, Path, Stroke, pos};
    use super::*;

    const WORLDS: [World; 13] = [
        World::Coral,
        World::Pink,
        World::Brick,
        World::Steel,
        World::Teal,
        World::Amber,
        World::Lilac,
        World::Clay,
        World::Sun,
        World::Sky,
        World::Mint,
        World::Leaf,
        World::Iris,
    ];

    fn dyes() -> impl Iterator<Item = (World, bool, Dye)> {
        let boards = WORLDS
            .into_iter()
            .flat_map(|world| [false, true].map(|night| (world, night, Dye::board(world, night))));
        boards.chain([false, true].map(|night| (World::Iris, night, Dye::piece(night))))
    }

    #[test]
    fn lighter_greys_stay_lighter() {
        for (world, night, dye) in dyes() {
            let shades: Vec<f32> = (0..=255u32)
                .map(|grey| dye.change(Colour::hex(grey * 0x01_01_01)).brightness())
                .collect();
            // Rounding to whole numbers may take back a little.
            let is_lighter = |two: &[f32]| two[1] >= two[0] - 0.005;
            assert!(shades.windows(2).all(is_lighter), "{world:?}, night: {night}");
            assert!(shades[255] - shades[0] > 0.6, "{world:?}, night: {night}");
        }
    }

    #[test]
    fn a_board_of_lines_is_bare_and_a_round_one_is_not() {
        let size = pos(100.0, 100.0);
        let line = |ends: [Pos; 2], width: f32| Shape::Path {
            path: Path::line(ends),
            fill: None,
            stroke: Some(Stroke { ink: Colour::hex(0).into(), width, dash: Dash::Solid }),
        };
        let grid = line([pos(0.0, 0.0), pos(100.0, 100.0)], 2.0);
        let round = line([pos(50.0, 50.0), pos(50.0, 50.1)], 90.0);
        let glass = Shape::filled(
            Path::rectangle(pos(0.0, 0.0), 90.0, 90.0),
            Colour::hex(0x4BA1E8).faded(0x78),
        );
        assert!(is_bare(&[], size) && is_bare(std::slice::from_ref(&grid), size));
        assert!(!is_bare(&[grid, round], size) && !is_bare(&[glass], size));
    }

    #[test]
    fn plain_colours_that_can_be_told_apart_still_can_be() {
        // Greys take the colour of the board, so they may come closer to others than those do to
        // each other. By night they are as brown as brown itself, which is not among these.
        const GREY: u32 = 0x969696;
        let colours = [
            0xFF0000, 0xFF7F00, 0xFFF500, 0x00C800, 0x00FFFF, 0x007FFF, 0x00007F, 0x7F007F,
            0xFF00FF, 0xFFFFFF, 0x000000, GREY,
        ];
        for (world, night, dye) in dyes() {
            for (index, &one) in colours.iter().enumerate() {
                for &other in &colours[index + 1..] {
                    let [a, b] = [one, other].map(|rgb| dye.change(Colour::hex(rgb)).rgb);
                    let apart: u32 = a.iter().zip(b).map(|(a, b)| u32::from(a.abs_diff(b))).sum();
                    let least = if other == GREY { 40 } else { 60 };
                    assert!(
                        apart > least,
                        "{world:?}, {night}: {one:06x} and {other:06x}: {apart}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_family_has_the_world_of_its_nearest_name() {
        assert_eq!(World::of("board/war/replacement/checkmate/chess"), World::Coral);
        assert_eq!(World::of("board/war/replacement/eliminate/all"), World::Brick);
        assert_eq!(World::of("board/race/reach"), World::Lilac);
        assert_eq!(World::of("board/race/escape"), World::Amber);
        assert_eq!(World::of("something new"), World::Iris);
    }
}
