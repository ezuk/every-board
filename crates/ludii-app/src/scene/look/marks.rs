//! Settings of what is drawn on the board besides the board itself and the pieces.

use ludii_core::game::{Game, Shown, ShownNumber};
use ludii_core::language::{Arg, Call};
use ludii_core::rules::Role;
use ludii_core::site::SiteType;

use super::colour::colour;
use crate::scene::shape::{Colour, Dash};

/// What the author asks for on and around the board.
#[derive(Clone, Debug, Default)]
pub(crate) struct MarkLook {
    /// Symbols and words on sites, in the order they are painted.
    pub(crate) symbols: Vec<Symbol>,
    /// Extra lines between sites.
    pub(crate) lines: Vec<Line>,
    /// Sites with a colour of their own.
    pub(crate) regions: Vec<RegionColour>,
    /// Whether the sites of each player are shown in their colour.
    pub(crate) region_owner: bool,
    /// Whether the cost of each site is written on it.
    pub(crate) cost: bool,
    /// The pieces that are marked while they are in check.
    pub(crate) checks: Vec<Check>,
    scores: Vec<Score>,
}

/// The sites that a setting is about.
#[derive(Clone, Debug)]
pub(crate) enum Which {
    /// Sites by number.
    Sites(Vec<i32>),
    /// The regions with a name, of one owner or of all.
    Named(String, Option<i32>),
    /// The sites that a rule gives.
    Rule(Shown),
}

/// A picture or a few letters on some sites.
#[derive(Clone, Debug)]
pub(crate) struct Symbol {
    /// The name of a picture.
    pub(crate) image: Option<String>,
    /// Words to write.
    pub(crate) text: Option<String>,
    pub(crate) which: Which,
    pub(crate) kind: SiteType,
    pub(crate) fill: Option<Colour>,
    pub(crate) edge: Option<Colour>,
    /// Width and height, compared with the site.
    pub(crate) scale: (f32, f32),
    /// Degrees clockwise.
    pub(crate) turn: f32,
    /// How far right and down of the site it is, compared with the site.
    pub(crate) offset: (f32, f32),
}

/// An extra line between two sites.
#[derive(Clone, Debug)]
pub(crate) struct Line {
    pub(crate) ends: [i32; 2],
    pub(crate) kind: SiteType,
    /// The line is not drawn at all if `None`.
    pub(crate) style: Option<(Weight, Dash)>,
    pub(crate) colour: Option<Colour>,
    pub(crate) scale: f32,
    /// Two control points, as Java writes them.
    pub(crate) curve: Option<([f32; 4], Curve)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Weight {
    Thin,
    Thick,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Curve {
    /// The control points are directions from the ends.
    Spline,
    /// The control points are places on the board, from (0, 0) at the bottom left to (1, 1).
    Bezier,
}

/// A colour for some sites.
#[derive(Clone, Debug)]
pub(crate) struct RegionColour {
    pub(crate) which: Which,
    /// What is coloured.
    pub(crate) kind: SiteType,
    /// What the sites are. Cells whose edges are coloured give their outline.
    pub(crate) of: SiteType,
    /// Without one, edges take the colour of the player who owns them.
    pub(crate) colour: Option<Colour>,
    /// How thick edges are.
    pub(crate) scale: f32,
}

impl RegionColour {
    /// Whether it colours the edges around some cells.
    pub(crate) fn is_outline(&self) -> bool {
        (self.kind, self.of) == (SiteType::Edge, SiteType::Cell)
    }

    /// Whether it can give cells another colour during play.
    pub(crate) fn repaints(&self, game: &Game) -> bool {
        self.kind == SiteType::Cell
            && match &self.which {
                Which::Sites(_) => false,
                Which::Named(name, _) => game.region_changes(name),
                Which::Rule(rule) => rule.changes(),
            }
    }
}

/// Pieces that are marked while they are in check.
#[derive(Clone, Debug)]
pub(crate) struct Check {
    owner: Option<i32>,
    piece: Option<String>,
}

impl Check {
    /// Whether it is about a piece with this name and owner.
    pub(crate) fn covers(&self, name: &str, owner: i32) -> bool {
        let numbered = name.trim_end_matches(|c: char| c.is_ascii_digit());
        self.owner.is_none_or(|wanted| wanted == owner)
            && self.piece.as_deref().is_none_or(|piece| piece == name || piece == numbered)
    }
}

/// How the score of a player is shown.
#[derive(Clone, Debug)]
pub(crate) struct Score {
    /// The player it is about, or all of them.
    owner: Option<i32>,
    pub(crate) when: When,
    /// A number to show in place of the score.
    pub(crate) instead: Option<ShownNumber>,
    /// Words after the number.
    pub(crate) suffix: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum When {
    #[default]
    Always,
    Never,
    AtEnd,
}

impl MarkLook {
    /// How the author wants the score of a player, if they say.
    pub(crate) fn score(&self, player: i32) -> Option<&Score> {
        self.scores.iter().find(|score| score.owner.is_none_or(|owner| owner == player))
    }

    /// Reads a `(region Colour ...)` setting.
    pub(super) fn read_region(&mut self, item: &Call, game: &Game) {
        if item.word() != "Colour" {
            return;
        }
        let Some(which) = which(item, game) else { return };
        let kind = word_or(item.arg("graphElementType"), game.default_site);
        self.regions.push(RegionColour {
            which,
            kind,
            of: word_or(item.arg("regionSiteType"), game.default_site),
            colour: colour(item.arg("colour")),
            scale: float(item.arg("scale")).unwrap_or(1.0).clamp(0.1, 10.0),
        });
    }

    /// Reads a `(show ...)` setting.
    pub(super) fn read_show(&mut self, item: &Call, game: &Game) {
        let switched_on = !matches!(item.arg("value"), Arg::Bool(false));
        // Java reads these words in any case.
        match item.word().to_ascii_lowercase().as_str() {
            "symbol" => self.symbols.extend(symbol(item, game)),
            "line" => self.lines.extend(lines(item)),
            "regionowner" => self.region_owner = switched_on,
            "cost" => self.cost = switched_on,
            "check" => self.checks.push(Check {
                owner: owner(item.arg("roleType")),
                piece: text(item.arg("pieceName")),
            }),
            "score" => self.scores.push(Score {
                owner: owner(item.arg("roleType")),
                when: when(item.arg("whenScore")),
                instead: match item.arg("scoreReplacement") {
                    Arg::Missing => None,
                    number => game.shown_number(number).ok(),
                },
                suffix: text(item.arg("scoreSuffix")).unwrap_or_default(),
            }),
            _ => {}
        }
    }
}

/// The sites that a setting names: by number, by the name of a region or by a rule.
fn which(item: &Call, game: &Game) -> Option<Which> {
    let mut sites = ints(item.arg("sites"));
    if let Arg::Int(site) = item.arg("site") {
        sites.push(*site);
    }
    if !sites.is_empty() {
        return Some(Which::Sites(sites));
    }
    if let Some(name) = text(item.arg("region")) {
        return Some(Which::Named(name, owner(item.arg("roleType"))));
    }
    // A rule that this version cannot work out leaves the setting out.
    let rule = item.arg("regionFunction").call()?;
    game.shown_sites(rule).ok().map(Which::Rule)
}

fn symbol(item: &Call, game: &Game) -> Option<Symbol> {
    let number = |name| float(item.arg(name));
    let scale = number("scale").unwrap_or(1.0);
    // A scale other than 1 counts for both sides.
    let both = (scale - 1.0).abs() > 0.001;
    let side = |name| if both { scale } else { number(name).unwrap_or(1.0) };
    Some(Symbol {
        image: text(item.arg("imageName")),
        text: text(item.arg("text")),
        which: which(item, game)?,
        kind: word_or(item.arg("graphElementType"), game.default_site),
        fill: colour(item.arg("fillColour")),
        edge: colour(item.arg("edgeColour")),
        scale: (side("scaleX").clamp(0.0, 20.0), side("scaleY").clamp(0.0, 20.0)),
        turn: number("rotation").unwrap_or(0.0),
        offset: (number("offsetX").unwrap_or(0.0), number("offsetY").unwrap_or(0.0)),
    })
}

fn lines(item: &Call) -> Vec<Line> {
    let style = match item.arg("style") {
        Arg::Word(word) => line_style(word.name),
        _ => Some((Weight::Thick, Dash::Solid)),
    };
    let curve = match item.arg("curve") {
        Arg::List(numbers) => {
            let numbers: Vec<f32> = numbers.iter().filter_map(float).collect();
            <[f32; 4]>::try_from(numbers).ok()
        }
        _ => None,
    };
    let shape = match item.arg("curveType") {
        Arg::Word(word) if word.name == "Bezier" => Curve::Bezier,
        _ => Curve::Spline,
    };
    let line = |ends| Line {
        ends,
        kind: word_or(item.arg("siteType"), SiteType::Vertex),
        style,
        colour: colour(item.arg("colour")),
        scale: float(item.arg("scale")).unwrap_or(1.0).clamp(0.1, 10.0),
        curve: curve.map(|points| (points, shape)),
    };
    let Arg::List(pairs) = item.arg("lines") else { return vec![] };
    pairs.iter().filter_map(|pair| <[i32; 2]>::try_from(ints(pair)).ok()).map(line).collect()
}

fn line_style(name: &str) -> Option<(Weight, Dash)> {
    Some(match name {
        "Hidden" => return None,
        "Thin" => (Weight::Thin, Dash::Solid),
        "ThinDotted" => (Weight::Thin, Dash::Dotted),
        "ThinDashed" => (Weight::Thin, Dash::Dashed),
        "ThickDotted" => (Weight::Thick, Dash::Dotted),
        "ThickDashed" => (Weight::Thick, Dash::Dashed),
        _ => (Weight::Thick, Dash::Solid),
    })
}

fn when(arg: &Arg) -> When {
    match arg {
        Arg::Word(word) if word.name == "Never" => When::Never,
        Arg::Word(word) if word.name == "AtEnd" => When::AtEnd,
        _ => When::Always,
    }
}

/// The player that a word such as `P2` or `Neutral` means. `All` stands for every one of them.
fn owner(arg: &Arg) -> Option<i32> {
    let Arg::Word(word) = arg else { return None };
    match Role::from_name(word.name)? {
        Role::Neutral => Some(0),
        Role::Number(number) => Some(number),
        _ => None,
    }
}

fn text(arg: &Arg) -> Option<String> {
    match arg {
        Arg::Text(text) => Some(text.clone()),
        _ => None,
    }
}

fn float(arg: &Arg) -> Option<f32> {
    match arg {
        Arg::Float(number) => Some(*number),
        Arg::Int(number) => Some(*number as f32),
        _ => None,
    }
}

/// The whole numbers in a list.
fn ints(arg: &Arg) -> Vec<i32> {
    match arg {
        Arg::List(items) => items.iter().flat_map(ints).collect(),
        Arg::Int(number) => vec![*number],
        _ => vec![],
    }
}

/// A kind of site, or the usual one.
fn word_or(arg: &Arg, usual: SiteType) -> SiteType {
    let Arg::Word(word) = arg else { return usual };
    SiteType::ALL.into_iter().find(|kind| kind.name() == word.name).unwrap_or(usual)
}
