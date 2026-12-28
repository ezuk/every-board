//! Settings of pieces, and of the stacks they stand in.
//!
//! Most settings apply only under some conditions: to the pieces of one player, to one kind of piece,
//! in one container, or in one state. The first setting whose conditions hold wins, as in Java,
//! except that every background and foreground is drawn.

use ludii_core::language::{Arg, Call};
use ludii_core::site::SiteType;

use super::colour::colour;
use super::player::owner;
use crate::scene::shape::Colour;

/// The thing a setting is asked about.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Subject<'a> {
    /// The owner of the piece, or of the container for a stack.
    pub(crate) owner: i32,
    /// The full name of the piece, such as `Pawn1`, or the name of the container for a stack.
    pub(crate) name: &'a str,
    /// The number of the container.
    pub(crate) container: usize,
    /// The local state.
    pub(crate) state: i32,
    /// The value.
    pub(crate) value: i32,
    /// The kind of site, and its number.
    pub(crate) site: Option<(SiteType, i32)>,
}

/// When a setting applies.
#[derive(Clone, Debug, Default, PartialEq)]
struct Condition {
    owner: Option<i32>,
    name: Option<String>,
    container: Option<i32>,
    state: Option<i32>,
    value: Option<i32>,
    kind: Option<SiteType>,
    sites: Option<Vec<i32>>,
}

impl Condition {
    fn read(item: &Call, players: i32) -> Self {
        let text = |name| match item.arg(name) {
            Arg::Text(text) => Some(text.clone()),
            _ => None,
        };
        let sites = match (item.arg("sites"), int(item.arg("site"))) {
            (Arg::List(sites), _) => Some(sites.iter().filter_map(int).collect()),
            (_, site) => site.map(|site| vec![site]),
        };
        let kind = match item.arg("graphElementType") {
            Arg::Word(word) => SiteType::ALL.into_iter().find(|kind| kind.name() == word.name),
            _ => None,
        };
        Self {
            owner: owner(item.arg("roleType"), players),
            // The name is the piece's in some settings, and the container's in others.
            name: text("pieceName")
                .or_else(|| text("piece"))
                .or_else(|| (item.name() == "StackType").then(|| text("name")).flatten()),
            container: int(item.arg("container")).or_else(|| int(item.arg("index"))),
            state: int(item.arg("state")),
            value: int(item.arg("value")),
            kind,
            sites,
        }
    }

    /// Whether this is about something of that owner, name and container, whatever its state.
    fn covers(&self, subject: &Subject<'_>) -> bool {
        let is = |wanted: Option<i32>, given: i32| wanted.is_none_or(|wanted| wanted == given);
        let named = |name: &String| {
            let short = subject.name.trim_end_matches(|c: char| c.is_ascii_digit());
            name == subject.name || name == short
        };
        is(self.owner, subject.owner)
            && self.name.as_ref().is_none_or(named)
            && is(self.container, subject.container as i32)
    }

    fn holds(&self, subject: &Subject<'_>) -> bool {
        let is = |wanted: Option<i32>, given: i32| wanted.is_none_or(|wanted| wanted == given);
        self.covers(subject)
            && is(self.state, subject.state)
            && is(self.value, subject.value)
            && self.kind.is_none_or(|kind| subject.site.is_some_and(|(given, _)| given == kind))
            && self
                .sites
                .as_ref()
                .is_none_or(|sites| subject.site.is_some_and(|(_, site)| sites.contains(&site)))
    }
}

/// How one kind of thing is painted differently from what its name says.
#[derive(Clone, Debug, PartialEq)]
enum Setting {
    Scale(f32, f32),
    Turn(i32),
    Rename(String),
    Extend(String),
    AddState,
    Colours(Colours),
    Layer(Layer),
    Number(Number),
    Style(Style),
}

/// The colours of a piece. Those not named stay as they are.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Colours {
    pub(crate) fill: Option<Colour>,
    pub(crate) edge: Option<Colour>,
    pub(crate) secondary: Option<Colour>,
}

/// A picture or a text under or over a piece.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Layer {
    /// Whether it goes over the piece.
    pub(crate) over: bool,
    pub(crate) image: Option<String>,
    pub(crate) text: Option<String>,
    pub(crate) colours: Colours,
    /// Its width and height, compared with the piece.
    pub(crate) scale: (f32, f32),
    /// How far it is turned clockwise, in degrees.
    pub(crate) turn: i32,
    /// How far it is moved, as a part of the room around it.
    pub(crate) offset: (f32, f32),
}

/// Where a number is written on a piece.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Corner {
    None,
    Left,
    Right,
    Top,
    Middle,
}

impl TryFrom<&str> for Corner {
    type Error = ();

    fn try_from(name: &str) -> Result<Self, ()> {
        Ok(match name {
            "None" => Self::None,
            "CornerLeft" => Self::Left,
            "CornerRight" => Self::Right,
            "Top" => Self::Top,
            "Middle" => Self::Middle,
            _ => return Err(()),
        })
    }
}

/// The local state or the value written on a piece. It always has a rim, whether or not the author
/// asks for one, since it can lie on any picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Number {
    /// Whether it is the value rather than the local state.
    pub(crate) value: bool,
    pub(crate) place: Corner,
    /// Whether the picture moves down to make room.
    pub(crate) room: bool,
    pub(crate) scale: f32,
    pub(crate) offset: (f32, f32),
}

/// A way of drawing a piece that has its own rules.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Style {
    Piece,
    Text,
    Die,
    Domino,
    Tile,
    ExtendedShogi,
    ExtendedXiangqi,
    NativeAmericanDice,
}

impl TryFrom<&str> for Style {
    type Error = ();

    fn try_from(name: &str) -> Result<Self, ()> {
        Ok(match name {
            "Piece" => Self::Piece,
            "Text" => Self::Text,
            "Die" => Self::Die,
            "Domino" => Self::Domino,
            "Tile" | "LargePiece" => Self::Tile,
            "ExtendedShogi" => Self::ExtendedShogi,
            "ExtendedXiangqi" => Self::ExtendedXiangqi,
            "NativeAmericanDice" => Self::NativeAmericanDice,
            _ => return Err(()),
        })
    }
}

/// How the levels of a stack are spread out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum StackShape {
    #[default]
    Default,
    Ground,
    GroundDynamic,
    Reverse,
    Fan,
    FanAlternating,
    None,
    Backgammon,
    Count,
    DefaultAndCount,
    CountColoured,
    Ring,
    TowardsCenter,
}

impl TryFrom<&str> for StackShape {
    type Error = ();

    fn try_from(name: &str) -> Result<Self, ()> {
        Ok(match name {
            "Default" => Self::Default,
            "Ground" => Self::Ground,
            "GroundDynamic" => Self::GroundDynamic,
            "Reverse" => Self::Reverse,
            "Fan" => Self::Fan,
            "FanAlternating" => Self::FanAlternating,
            "None" => Self::None,
            "Backgammon" => Self::Backgammon,
            "Count" => Self::Count,
            "DefaultAndCount" => Self::DefaultAndCount,
            "CountColoured" => Self::CountColoured,
            "Ring" => Self::Ring,
            "TowardsCenter" => Self::TowardsCenter,
            _ => return Err(()),
        })
    }
}

/// How a stack is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Stack {
    pub(crate) shape: StackShape,
    /// How far apart the levels are, compared with what is usual.
    pub(crate) scale: f32,
    /// How many pieces are in one column of a backgammon point, if the author says so.
    pub(crate) limit: Option<usize>,
}

impl Default for Stack {
    fn default() -> Self {
        Self { shape: StackShape::Default, scale: 1.0, limit: None }
    }
}

impl Stack {
    /// Whether all pieces lie in one place, each on the one below.
    pub(crate) fn is_nested(self) -> bool {
        self.shape == StackShape::None || self.scale <= 0.0
    }
}

/// How the pieces on a point of a backgammon board lie.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Column {
    /// Side by side, as many as there are.
    Line,
    /// So many side by side, and the next ones on top of them.
    Rows(usize),
}

/// How large a piece is compared with its site, if the author says nothing.
pub(crate) const SCALE: f32 = 0.9;

/// Everything an author asks for about pieces.
#[derive(Clone, Debug, Default)]
pub(crate) struct PieceLook {
    settings: Vec<(Condition, Setting)>,
    stacks: Vec<(Condition, Stack)>,
    /// The sets of pictures the author offers, the usual one first.
    families: Vec<String>,
    /// The picture for a piece whose kind may not be known.
    pub(crate) hidden: Option<String>,
    /// Whether dice show numbers instead of dots.
    pub(crate) numbers_on_dice: bool,
}

impl PieceLook {
    /// Reads one setting of pieces.
    pub(super) fn read(&mut self, item: &Call, players: i32) {
        let word = item.word();
        if word == "Families" {
            if let Arg::List(families) = item.arg("pieceFamilies")
                && self.families.is_empty()
            {
                let text = |arg: &Arg| match arg {
                    Arg::Text(text) => Some(text.clone()),
                    _ => None,
                };
                self.families = families.iter().filter_map(text).collect();
            }
            return;
        }
        let text = |name| match item.arg(name) {
            Arg::Text(text) => text.clone(),
            _ => String::new(),
        };
        let setting = match word {
            "Scale" => {
                let one = float(item.arg("scale")).filter(|scale| (scale - 1.0).abs() > 1e-4);
                let side = |name| one.or_else(|| float(item.arg(name))).unwrap_or(1.0);
                let given = ["scale", "scaleX", "scaleY"].map(|name| float(item.arg(name)));
                if given == [None; 3] {
                    None
                } else {
                    Some(Setting::Scale(side("scaleX"), side("scaleY")))
                }
            }
            "Rotate" => int(item.arg("degrees")).map(Setting::Turn),
            "Rename" => Some(Setting::Rename(text("name"))),
            "ExtendName" => Some(Setting::Extend(text("name"))),
            "AddStateToName" => Some(Setting::AddState),
            "Colour" => Some(Setting::Colours(colours(item))),
            "Background" | "Foreground" => Some(Setting::Layer(layer(item))),
            "Style" => word_of(item.arg("componentStyleType")).map(Setting::Style),
            _ => None,
        };
        let condition = Condition::read(item, players);
        self.settings.extend(setting.map(|setting| (condition, setting)));
    }

    /// Reads `(show Piece State ...)` or `(show Piece Value ...)`.
    pub(super) fn read_number(&mut self, item: &Call, players: i32) {
        let value = match item.words().nth(1) {
            Some("State") => false,
            Some("Value") => true,
            _ => return,
        };
        let number = |name| float(item.arg(name)).unwrap_or(0.0).clamp(-1.0, 1.0);
        let number = Number {
            value,
            place: word_of(item.arg("location")).unwrap_or(Corner::Left),
            room: *item.arg("offsetImage") == Arg::Bool(true),
            scale: float(item.arg("scale")).unwrap_or(1.0).clamp(0.0, 100.0),
            offset: (number("offsetX"), number("offsetY")),
        };
        self.settings.push((Condition::read(item, players), Setting::Number(number)));
    }

    /// Reads `(stackType ...)`.
    pub(super) fn read_stack(&mut self, item: &Call, players: i32) {
        let Some(shape) = word_of(item.arg("stackType")) else { return };
        let scale = float(item.arg("scale")).filter(|scale| (0.0..=100.0).contains(scale));
        let limit = int(item.arg("limit")).filter(|limit| (1..=10).contains(limit));
        let stack =
            Stack { shape, scale: scale.unwrap_or(1.0), limit: limit.map(|limit| limit as usize) };
        self.stacks.push((Condition::read(item, players), stack));
    }

    fn matching<'a>(&'a self, subject: &'a Subject<'a>) -> impl Iterator<Item = &'a Setting> {
        let holds = |(condition, _): &&(Condition, Setting)| condition.holds(subject);
        self.settings.iter().filter(holds).map(|(_, setting)| setting)
    }

    /// The width and height of a piece, compared with its site.
    pub(crate) fn scale(&self, subject: &Subject<'_>) -> (f32, f32) {
        let found = self.matching(subject).find_map(|setting| match *setting {
            Setting::Scale(x, y) => Some((x, y)),
            _ => None,
        });
        let (x, y) = found.unwrap_or((SCALE, SCALE));
        (x.clamp(0.0, 4.0), y.clamp(0.0, 4.0))
    }

    /// How far the author turns a piece, in degrees.
    pub(crate) fn turn(&self, subject: &Subject<'_>) -> i32 {
        let turn = self.matching(subject).find_map(|setting| match *setting {
            Setting::Turn(degrees) => Some(degrees),
            _ => None,
        });
        turn.unwrap_or(0)
    }

    /// Whether some setting applies to some sites and not to others.
    pub(crate) fn asks_where(&self) -> bool {
        self.settings.iter().any(|(when, _)| when.kind.is_some() || when.sites.is_some())
    }

    /// What to look up the picture of a piece by, given what it is called.
    pub(crate) fn picture_name(&self, subject: &Subject<'_>, called: &str) -> String {
        let extension = self.matching(subject).find_map(|setting| match setting {
            Setting::Extend(extension) => Some(extension.as_str()),
            _ => None,
        });
        let replacement = self.matching(subject).find_map(|setting| match setting {
            Setting::Rename(name) => Some(name.as_str()),
            _ => None,
        });
        let mut name = match replacement {
            Some(replacement) => replacement.to_owned(),
            None => format!("{called}{}", extension.unwrap_or("")),
        };
        if self.matching(subject).any(|setting| *setting == Setting::AddState) {
            name = format!("{name}{}", subject.state);
        }
        name
    }

    /// The set of pictures to use, or nothing for the plain ones. That is the first, but counters
    /// go before all others. Another choice only has to be made here.
    pub(crate) fn family(&self) -> Option<&str> {
        let counters = self.families.iter().find(|family| *family == "Abstract");
        counters.or(self.families.first()).map(String::as_str)
    }

    /// The colours the author names, each from the first setting of colours that holds.
    pub(crate) fn colours(&self, subject: &Subject<'_>) -> Colours {
        let found = self.matching(subject).find_map(|setting| match *setting {
            Setting::Colours(colours) => Some(colours),
            _ => None,
        });
        found.unwrap_or_default()
    }

    /// The pictures and texts under a piece, or over it.
    pub(crate) fn layers<'a>(
        &'a self,
        subject: &'a Subject<'a>,
        over: bool,
    ) -> impl Iterator<Item = &'a Layer> {
        self.matching(subject).filter_map(move |setting| match setting {
            Setting::Layer(layer) if layer.over == over => Some(layer),
            _ => None,
        })
    }

    /// How the local state, or the value, is written on a piece.
    pub(crate) fn number(&self, subject: &Subject<'_>, value: bool) -> Option<Number> {
        let found = self.matching(subject).find_map(|setting| match *setting {
            Setting::Number(number) if number.value == value => Some(number),
            _ => None,
        });
        found.filter(|number| number.place != Corner::None)
    }

    /// The style the author gives a piece.
    pub(crate) fn style(&self, subject: &Subject<'_>) -> Option<Style> {
        self.matching(subject).find_map(|setting| match *setting {
            Setting::Style(style) => Some(style),
            _ => None,
        })
    }

    /// How the pieces on a site are stacked.
    pub(crate) fn stack(&self, subject: &Subject<'_>) -> Stack {
        let found = self.stacks.iter().find(|(condition, _)| condition.holds(subject));
        found.map_or_else(Stack::default, |(_, stack)| *stack)
    }

    /// Whether any stacks have all their pieces in one place.
    pub(crate) fn nests(&self) -> bool {
        self.stacks.iter().any(|(_, stack)| stack.is_nested())
    }

    /// How a piece lies on a point. Pieces lie in lines unless the author says something about the
    /// stacks of the board, and then those that no setting is about are on a pile.
    pub(crate) fn column(&self, subject: &Subject<'_>) -> Column {
        let stack = self.stack(subject);
        match stack.shape {
            StackShape::Backgammon => stack.limit.map_or(Column::Line, Column::Rows),
            _ if self.stacks.iter().any(|(condition, _)| condition.covers(subject)) => {
                Column::Rows(1)
            }
            _ => Column::Line,
        }
    }
}

fn colours(item: &Call) -> Colours {
    let edge = colour(item.arg("strokeColour")).or_else(|| colour(item.arg("edgeColour")));
    Colours {
        fill: colour(item.arg("fillColour")),
        edge,
        secondary: colour(item.arg("secondaryColour")),
    }
}

fn layer(item: &Call) -> Layer {
    let text = |name| match item.arg(name) {
        Arg::Text(text) => Some(text.clone()),
        _ => None,
    };
    let one = float(item.arg("scale"));
    let side = |name| float(item.arg(name)).or(one).unwrap_or(1.0).clamp(0.0, 4.0);
    let offset = |name| float(item.arg(name)).unwrap_or(0.0).clamp(-4.0, 4.0);
    Layer {
        over: item.word() == "Foreground",
        image: text("image"),
        text: text("text"),
        colours: colours(item),
        scale: (side("scaleX"), side("scaleY")),
        turn: int(item.arg("rotation")).unwrap_or(0),
        offset: (offset("offsetX"), offset("offsetY")),
    }
}

fn int(arg: &Arg) -> Option<i32> {
    match *arg {
        Arg::Int(number) => Some(number),
        _ => None,
    }
}

fn float(arg: &Arg) -> Option<f32> {
    match *arg {
        Arg::Int(number) => Some(number as f32),
        Arg::Float(number) => Some(number).filter(|number| number.is_finite()),
        _ => None,
    }
}

/// One of a set of words, as one of our values.
fn word_of<T: TryFrom<&'static str>>(arg: &Arg) -> Option<T> {
    super::word(arg)
}

#[cfg(test)]
mod tests {
    use ludii_core::budget::Budget;
    use ludii_core::language::match_metadata;

    use super::*;

    fn read(graphics: &str) -> PieceLook {
        let text = format!("(metadata (graphics {{ {graphics} }}))");
        let metadata = match_metadata(&text, &Budget::unlimited()).unwrap().unwrap();
        let mut look = PieceLook::default();
        let graphics = metadata.arg("graphics").call().unwrap();
        for arg in &graphics.args {
            let Arg::List(items) = arg else { continue };
            for item in items.iter().filter_map(Arg::call) {
                match item.name() {
                    "Piece" => look.read(item, 2),
                    "Show" => look.read_number(item, 2),
                    "StackType" => look.read_stack(item, 2),
                    _ => {}
                }
            }
        }
        look
    }

    fn pawn(owner: i32) -> Subject<'static> {
        Subject { owner, name: "Pawn2", state: 1, ..Subject::default() }
    }

    #[test]
    fn the_first_setting_that_holds_wins() {
        let look = read(
            r#"(piece Scale P1 "Pawn" 0.5) (piece Scale "Pawn" scaleX:.7 scaleY:.6)
               (piece Rotate P2 degrees:180) (piece Scale 2)"#,
        );
        assert_eq!(look.scale(&pawn(1)), (0.5, 0.5));
        assert_eq!(look.scale(&pawn(2)), (0.7, 0.6));
        assert_eq!(look.turn(&pawn(2)), 180);
        assert_eq!(look.turn(&pawn(1)), 0);
    }

    #[test]
    fn the_state_of_a_point_says_how_its_checkers_lie() {
        let look = read(
            "(stackType state:1 Backgammon limit:2) (stackType 1 Fan) (stackType state:2 Backgammon)",
        );
        let on_board = |state| Subject { name: "Board", state, ..Subject::default() };
        assert_eq!(look.column(&on_board(0)), Column::Rows(1));
        assert_eq!(look.column(&on_board(1)), Column::Rows(2));
        assert_eq!(look.column(&on_board(2)), Column::Line);
        assert_eq!(read("(stackType 1 Fan)").column(&on_board(0)), Column::Line, "only in a hand");
    }

    #[test]
    fn names_are_extended_replaced_and_given_the_state() {
        let look = read(r#"(piece ExtendName P1 "Big") (piece Rename P2 "Rook")"#);
        assert_eq!(look.picture_name(&pawn(1), "Pawn"), "PawnBig");
        assert_eq!(look.picture_name(&pawn(2), "Pawn"), "Rook");
        let look = read("(piece AddStateToName)");
        assert_eq!(look.picture_name(&pawn(1), "hand"), "hand1");
    }

    #[test]
    fn counters_go_before_other_sets_of_pictures() {
        let family = |graphics| read(graphics).family().map(str::to_owned);
        assert_eq!(family(r#"(piece Scale 0.5)"#), None);
        assert_eq!(family(r#"(piece Families { "Defined" "Study" })"#).unwrap(), "Defined");
        assert_eq!(family(r#"(piece Families { "Themed" "Abstract" })"#).unwrap(), "Abstract");
        let twice = r#"(piece Families { "Study" }) (piece Families { "Western" })"#;
        assert_eq!(family(twice).unwrap(), "Study");
    }

    #[test]
    fn colours_numbers_and_stacks_are_read() {
        let look = read(
            r#"(piece Colour P2 fillColour:(colour Red) strokeColour:(colour Black))
               (show Piece Value "Pawn" Middle scale:0.5)
               (stackType 0 Ring 0.5) (stackType Backgammon limit:3)"#,
        );
        assert_eq!(look.colours(&pawn(2)).fill, Some(Colour::hex(0xFF0000)));
        assert_eq!(look.colours(&pawn(1)), Colours::default());
        let number = look.number(&pawn(1), true).unwrap();
        assert_eq!((number.place, number.scale), (Corner::Middle, 0.5));
        assert!(look.number(&pawn(1), false).is_none());
        let board = Subject::default();
        assert_eq!(look.stack(&board).shape, StackShape::Ring);
        let hand = Subject { container: 1, ..Subject::default() };
        assert_eq!(
            (look.stack(&hand).shape, look.stack(&hand).limit),
            (StackShape::Backgammon, Some(3))
        );
    }
}
