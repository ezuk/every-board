//! Settings of the board.

use ludii_core::board::Relation;
use ludii_core::language::{Arg, Call};

use super::colour::colour;
use super::word;
use crate::scene::shape::Colour;

/// What the author asks for about the board.
#[derive(Clone, Debug, Default)]
pub(crate) struct BoardLook {
    /// How it is drawn. Without a style it depends on where pieces go.
    pub(crate) style: Option<BoardStyle>,
    colours: Vec<(BoardPart, Colour)>,
    thickness: Vec<(BoardPart, f32)>,
    chequered: Option<bool>,
    hidden: Option<bool>,
    straight: Option<bool>,
    curvature: Option<f32>,
    curves_shown: Option<bool>,
    straights_shown: Option<bool>,
    filled_cells: Option<bool>,
    /// How large the author makes the board within its view, compared with usual.
    placement: Option<f32>,
    /// Pictures behind and in front of the board, in the author's order.
    pub(crate) grounds: Vec<Ground>,
    edge_rules: Vec<EdgeRule>,
}

impl BoardLook {
    /// Reads one `board`, `show` or `no` setting. The first of a kind wins, as in Java.
    pub(super) fn read(&mut self, item: &Call) {
        let part = || word::<BoardPart>(item.arg("boardGraphicsType"));
        let yes = *item.arg("value") != Arg::Bool(false);
        match (item.name(), item.word()) {
            ("Board", "Style") => {
                self.style = self.style.or(word(item.arg("containerStyleType")));
                let filled = item.arg("replaceComponentsWithFilledCells");
                self.filled_cells.get_or_insert(*filled == Arg::Bool(true));
            }
            ("Board", "Colour") => {
                self.colours.extend(part().zip(colour(item.arg("colour"))));
            }
            ("Board", "StyleThickness") => {
                self.thickness.extend(part().zip(number(item.arg("thickness"))));
            }
            ("Board", "Checkered") => _ = self.chequered.get_or_insert(yes),
            ("Board", "Curvature") => {
                self.curvature = self.curvature.or(number(item.arg("curveOffset")));
            }
            ("Board", place @ ("Background" | "Foreground")) => {
                self.grounds.extend(Ground::read(item, place == "Foreground"));
            }
            ("Board", "Placement") => {
                self.placement = self.placement.or(number(item.arg("scale")));
            }
            ("No", "Board") => _ = self.hidden.get_or_insert(yes),
            ("No", "Curves") => _ = self.straight.get_or_insert(yes),
            ("Show", "CurvedEdges") => _ = self.curves_shown.get_or_insert(yes),
            ("Show", "StraightEdges") => _ = self.straights_shown.get_or_insert(yes),
            ("Show", "Edges") => self.edge_rules.extend(EdgeRule::read(item)),
            _ => {}
        }
    }

    /// The colour that the author gives a part of the board.
    pub(crate) fn colour(&self, part: BoardPart) -> Option<Colour> {
        self.colours.iter().find(|(given, _)| *given == part).map(|(_, colour)| *colour)
    }

    /// How many times as thick as usual a part is drawn. Points on the outline are as large as the
    /// others unless the author says so.
    pub(crate) fn thickness(&self, part: BoardPart) -> f32 {
        let given = |part| {
            let mut given = self.thickness.iter().filter(|(given, _)| *given == part);
            given.find(|(_, thickness)| (0.0..=100.0).contains(thickness))
        };
        let others = || given(BoardPart::InnerVertices);
        let found = match part {
            BoardPart::OuterVertices => given(part).or_else(others),
            _ => given(part),
        };
        found.map_or(1.0, |(_, thickness)| thickness.min(THICKEST))
    }

    /// Whether neighbouring spaces get different colours.
    pub(crate) fn chequered(&self) -> bool {
        self.chequered.unwrap_or(false)
    }

    /// Whether the board itself is left out.
    pub(crate) fn hidden(&self) -> bool {
        self.hidden.unwrap_or(false)
    }

    /// Whether curved lines are drawn straight.
    pub(crate) fn straight(&self) -> bool {
        self.straight.unwrap_or(false)
    }

    /// How far curves are pulled in the direction they leave in, as a part of their length, if the
    /// author says.
    pub(crate) fn curvature(&self) -> Option<f32> {
        self.curvature.map(|pull| pull.clamp(-2.0, 2.0))
    }

    /// Whether lines that are curved, or those that are not, are shown.
    pub(crate) fn shows(&self, curved: bool) -> bool {
        let shown = if curved { self.curves_shown } else { self.straights_shown };
        shown.unwrap_or(true)
    }

    /// Whether a space is filled with the colour of its owner instead of having a piece on it.
    pub(crate) fn fills_cells(&self) -> bool {
        self.filled_cells.unwrap_or(false)
    }

    /// How much of the square that Java paints in the board's own longer side takes up, where the
    /// usual part is given. Pictures are cut off at the edge of that square.
    pub(crate) fn part_of_view(&self, usual: f32) -> f32 {
        let scale = self.placement.filter(|scale| *scale > 0.0).unwrap_or(1.0);
        (usual * scale).clamp(0.1, 2.0)
    }

    /// How the author wants a group of lines. Nothing means as the style usually does.
    pub(crate) fn edges(&self, wanted: Lines) -> Option<(LineStyle, Option<Colour>)> {
        let rule = self.edge_rules.iter().find(|rule| rule.covers(wanted))?;
        Some((rule.style, rule.colour))
    }
}

/// The most that a part can be thickened.
const THICKEST: f32 = 10.0;

/// A number written with or without a fraction.
fn number(arg: &Arg) -> Option<f32> {
    match arg {
        Arg::Float(number) if number.is_finite() => Some(*number),
        Arg::Int(number) => Some(*number as f32),
        _ => None,
    }
}

/// A picture that lies behind or in front of the board. Sizes and offsets are parts of the longer
/// side of the board.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Ground {
    /// Whether it is in front.
    pub(crate) front: bool,
    /// The name of its shape, in small letters without `.svg`. Without one it is a plain slab
    /// around the board.
    pub(crate) image: Option<String>,
    /// What fills it.
    pub(crate) fill: Option<Colour>,
    /// The line around it.
    pub(crate) edge: Option<Colour>,
    /// Its width and height.
    pub(crate) scale: (f32, f32),
    /// How far it is from the middle of the board, to the right and down.
    pub(crate) offset: (f32, f32),
    /// How far it is turned clockwise, in degrees.
    pub(crate) turn: f32,
}

impl Ground {
    /// Reads a setting. One with sizes out of Java's range is left out.
    fn read(item: &Call, front: bool) -> Option<Self> {
        let or = |name: &str, default: f32| number(item.arg(name)).unwrap_or(default);
        let both = or("scale", 1.0);
        let scale = if (both - 1.0).abs() > 1e-4 {
            (both, both)
        } else {
            (or("scaleX", 1.0), or("scaleY", 1.0))
        };
        let offset = (or("offsetX", 0.0), or("offsetY", 0.0));
        let turn = or("rotation", 0.0);
        let fits = [scale.0, scale.1].iter().all(|side| (0.0..=100.0).contains(side))
            && [offset.0, offset.1].iter().all(|away| (-1.0..=1.0).contains(away))
            && (0.0..=360.0).contains(&turn);
        let image = match item.arg("image") {
            Arg::Text(name) => Some(name.to_lowercase().trim_end_matches(".svg").to_owned()),
            _ => None,
        };
        let (fill, edge) = (colour(item.arg("fillColour")), colour(item.arg("edgeColour")));
        fits.then_some(Self { front, image, fill, edge, scale, offset, turn })
    }
}

/// A group of lines that `(show Edges ...)` can speak about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Lines {
    /// Whether they are inside the board, on its outline or either.
    pub(crate) side: Side,
    /// Which neighbours they join.
    pub(crate) relation: Relation,
    /// Whether they join the middles of cells.
    pub(crate) connection: bool,
}

/// Where lines are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Side {
    All,
    Inner,
    Outer,
}

impl TryFrom<&str> for Side {
    type Error = ();

    fn try_from(name: &str) -> Result<Self, ()> {
        match name {
            "All" => Ok(Self::All),
            "Inner" => Ok(Self::Inner),
            "Outer" => Ok(Self::Outer),
            _ => Err(()),
        }
    }
}

/// How a line looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LineStyle {
    Thin,
    Thick,
    ThinDotted,
    ThickDotted,
    ThinDashed,
    ThickDashed,
    Hidden,
}

impl TryFrom<&str> for LineStyle {
    type Error = ();

    fn try_from(name: &str) -> Result<Self, ()> {
        Ok(match name {
            "Thin" => Self::Thin,
            "Thick" => Self::Thick,
            "ThinDotted" => Self::ThinDotted,
            "ThickDotted" => Self::ThickDotted,
            "ThinDashed" => Self::ThinDashed,
            "ThickDashed" => Self::ThickDashed,
            "Hidden" => Self::Hidden,
            _ => return Err(()),
        })
    }
}

/// One `(show Edges ...)`.
#[derive(Clone, Copy, Debug)]
struct EdgeRule {
    lines: Lines,
    style: LineStyle,
    colour: Option<Colour>,
}

impl EdgeRule {
    fn read(item: &Call) -> Option<Self> {
        let relation = match item.arg("relationType") {
            Arg::Word(word) => {
                Relation::ALL.into_iter().find(|relation| format!("{relation:?}") == word.name)?
            }
            _ => Relation::All,
        };
        let lines = Lines {
            side: word(item.arg("type")).unwrap_or(Side::All),
            relation,
            connection: *item.arg("connection") == Arg::Bool(true),
        };
        let style = word(item.arg("style")).unwrap_or(LineStyle::ThinDotted);
        let colour = colour(item.arg("colour"));
        Some(Self { lines, style, colour })
    }

    /// Whether this rule speaks about a group of lines.
    fn covers(&self, wanted: Lines) -> bool {
        let relation = self.lines.relation;
        let related = relation == wanted.relation
            || relation == Relation::All
            || (relation == Relation::Adjacent && wanted.relation == Relation::Orthogonal);
        let sided = self.lines.side == Side::All || self.lines.side == wanted.side;
        related && sided && self.lines.connection == wanted.connection
    }
}

/// The parts of a board that can have a colour or a thickness of their own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BoardPart {
    /// Lines between spaces.
    InnerEdges,
    /// Lines around the board.
    OuterEdges,
    /// Spaces with this number, from 0 to 5. On a chequered board neighbours have different numbers.
    Phase(usize),
    /// Marks that belong to the board.
    Symbols,
    /// Points inside the board.
    InnerVertices,
    /// Points on its outline.
    OuterVertices,
}

impl TryFrom<&str> for BoardPart {
    type Error = ();

    fn try_from(name: &str) -> Result<Self, ()> {
        Ok(match name {
            "InnerEdges" => Self::InnerEdges,
            "OuterEdges" => Self::OuterEdges,
            "Symbols" => Self::Symbols,
            "InnerVertices" => Self::InnerVertices,
            "OuterVertices" => Self::OuterVertices,
            _ => {
                let number = name.strip_prefix("Phase").and_then(|number| number.parse().ok());
                Self::Phase(number.ok_or(())?)
            }
        })
    }
}

/// The ways to draw a board that authors can ask for by name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BoardStyle {
    Backgammon,
    Board,
    Boardless,
    Chess,
    Connect4,
    ConnectiveGoal,
    Futoshiki,
    Go,
    Graph,
    Hashi,
    HoundsAndJackals,
    Isometric,
    Janggi,
    Kakuro,
    Lasca,
    Mancala,
    PenAndPaper,
    Puzzle,
    Shibumi,
    Shogi,
    SnakesAndLadders,
    Spiral,
    Sudoku,
    Surakarta,
    Table,
    Tafl,
    UltimateTicTacToe,
    Xiangqi,
}

impl TryFrom<&str> for BoardStyle {
    type Error = ();

    fn try_from(name: &str) -> Result<Self, ()> {
        Ok(match name {
            "Backgammon" => Self::Backgammon,
            "Board" => Self::Board,
            "Boardless" => Self::Boardless,
            "Chess" => Self::Chess,
            "Connect4" => Self::Connect4,
            "ConnectiveGoal" => Self::ConnectiveGoal,
            "Futoshiki" => Self::Futoshiki,
            "Go" => Self::Go,
            "Graph" => Self::Graph,
            "Hashi" => Self::Hashi,
            "HoundsAndJackals" => Self::HoundsAndJackals,
            "Isometric" => Self::Isometric,
            "Janggi" => Self::Janggi,
            "Kakuro" => Self::Kakuro,
            "Lasca" => Self::Lasca,
            "Mancala" => Self::Mancala,
            "PenAndPaper" => Self::PenAndPaper,
            "Puzzle" => Self::Puzzle,
            "Shibumi" => Self::Shibumi,
            "Shogi" => Self::Shogi,
            "SnakesAndLadders" => Self::SnakesAndLadders,
            "Spiral" => Self::Spiral,
            "Sudoku" => Self::Sudoku,
            "Surakarta" => Self::Surakarta,
            "Table" => Self::Table,
            "Tafl" => Self::Tafl,
            "UltimateTicTacToe" => Self::UltimateTicTacToe,
            "Xiangqi" => Self::Xiangqi,
            _ => return Err(()),
        })
    }
}

#[cfg(test)]
mod tests {
    use ludii_core::budget::Budget;
    use ludii_core::language::match_metadata;

    use super::*;

    fn read(graphics: &str) -> BoardLook {
        let text = format!("(metadata (graphics {{ {graphics} }}))");
        let metadata = match_metadata(&text, &Budget::unlimited()).unwrap().unwrap();
        let mut look = BoardLook::default();
        crate::scene::look::items(Some(&metadata)).for_each(|item| look.read(item));
        look
    }

    #[test]
    fn the_first_setting_of_a_kind_counts() {
        let look = read(
            "(board Checkered True) (board Checkered False) (no Board False) (no Board)
             (no Curves) (no Curves False) (board Style Graph replaceComponentsWithFilledCells:True)
             (board Style Chess) (board Curvature 0.5) (board Curvature 0.1)
             (show CurvedEdges False) (show CurvedEdges)",
        );
        assert!(look.chequered() && !look.hidden() && look.straight());
        assert_eq!((look.style, look.fills_cells()), (Some(BoardStyle::Graph), true));
        assert_eq!(look.curvature(), Some(0.5));
        assert!(!look.shows(true) && look.shows(false));
    }

    #[test]
    fn a_thickness_out_of_range_is_passed_over() {
        let look = read(
            "(board StyleThickness InnerEdges -1.0) (board StyleThickness InnerEdges 2.5)
             (board StyleThickness InnerVertices 0) (board StyleThickness OuterEdges 100)",
        );
        assert_eq!(look.thickness(BoardPart::InnerEdges), 2.5);
        assert_eq!(look.thickness(BoardPart::OuterEdges), THICKEST);
        assert_eq!(look.thickness(BoardPart::OuterVertices), 0.0, "as the points inside");
        assert_eq!(look.thickness(BoardPart::Symbols), 1.0);
    }

    fn lines(side: Side, relation: Relation) -> Lines {
        Lines { side, relation, connection: false }
    }

    #[test]
    fn a_rule_for_lines_covers_the_groups_inside_it() {
        let rule = |side, relation| EdgeRule {
            lines: lines(side, relation),
            style: LineStyle::Hidden,
            colour: None,
        };
        let everything = rule(Side::All, Relation::All);
        assert!(everything.covers(lines(Side::Inner, Relation::Orthogonal)));
        assert!(everything.covers(lines(Side::All, Relation::Diagonal)));
        let diagonals = rule(Side::All, Relation::Diagonal);
        assert!(!diagonals.covers(lines(Side::Inner, Relation::Orthogonal)));
        let inner = rule(Side::Inner, Relation::Adjacent);
        assert!(inner.covers(lines(Side::Inner, Relation::Orthogonal)));
        assert!(!inner.covers(lines(Side::Outer, Relation::Orthogonal)));
        assert!(!inner.covers(lines(Side::All, Relation::Diagonal)));
    }
}
