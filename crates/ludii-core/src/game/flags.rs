//! What a game needs, worked out from its text.
//!
//! Java asks every rule for its flags and stores and hashes a position by them. Some of its rules
//! forget to pass on the flags of the rules inside them. That decides, for example, whether pieces
//! have a state, so it is copied here.

mod asked;

use std::ops::BitOr;

use asked::{Asked, asked, is_bag};

use crate::board::{Relation, Track};
use crate::language::{Arg, Call};
use crate::site::SiteType;

/// Defines the flags in Java's order, with Java's names.
macro_rules! flags {
    ($($name:ident = $java:ident),* $(,)?) => {
        enum Bit { $($java),* }

        impl Flags {
            $(#[doc = concat!("Java's `", stringify!($java), "`.")]
            pub const $name: Self = Self(1 << Bit::$java as u32);)*

            const NAMES: &[&str] = &[$(stringify!($java)),*];
        }
    };
}

/// Collects the flags of rules.
#[derive(Clone, Copy)]
struct Collector {
    /// Whether one player plays alone.
    alone: bool,
    /// The flags of the pieces' own rules, for the rules that ask every piece for its moves.
    pieces: Flags,
}

/// A set of Java's `GameType` flags.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Flags(u64);

flags! {
    USES_FROM = UsesFromPositions, SITE_STATE = SiteState, COUNT = Count, HIDDEN = HiddenInfo,
    STACKING = Stacking, BOARDLESS = Boardless, STOCHASTIC = Stochastic,
    PUZZLE = DeductionPuzzle, SCORE = Score, VISITED = Visited, SIMULTANEOUS = Simultaneous,
    THREE_DIMENSIONS = ThreeDimensions, NOT_ALL_PASS = NotAllPass, CARD = Card,
    LARGE_PIECE = LargePiece, SEQUENCE_CAPTURE = SequenceCapture, TRACK = Track,
    ROTATION = Rotation, TEAM = Team, BET = Bet, HASH_SCORES = HashScores,
    HASH_AMOUNTS = HashAmounts, HASH_PHASES = HashPhases, GRAPH = Graph, VERTEX = Vertex,
    CELL = Cell, EDGE = Edge, DOMINOES = Dominoes, LINE_OF_PLAY = LineOfPlay,
    MOVE_AGAIN = MoveAgain, VALUE = Value, VOTE = Vote, NOTE = Note, LOOPS = Loops,
    STEP_ADJACENT = StepAdjacentDistance, STEP_ORTHOGONAL = StepOrthogonalDistance,
    STEP_DIAGONAL = StepDiagonalDistance, STEP_OFF_DIAGONAL = StepOffDistance,
    STEP_ALL = StepAllDistance, INTERNAL_LOOP = InternalLoopInTrack, SWAP_RULE = UsesSwapRule,
    REPEAT_POSITIONAL = RepeatPositionalInGame, REPEAT_POSITIONAL_IN_TURN = RepeatPositionalInTurn,
    PENDING = PendingValues, MAP_VALUE = MapValue, REMEMBERING = RememberingValues,
    PAYOFF = Payoff, REPEAT_SITUATIONAL = RepeatSituationalInGame,
    REPEAT_SITUATIONAL_IN_TURN = RepeatSituationalInTurn, CYCLE_DETECTION = CycleDetection,
}

impl Flags {
    /// Whether all flags of `other` are here too.
    pub fn has(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }

    /// The names of the flags, in Java's order.
    pub fn names(self) -> impl Iterator<Item = &'static str> {
        let on = move |&(bit, _): &(usize, &&str)| self.0 >> bit & 1 != 0;
        Self::NAMES.iter().enumerate().filter(on).map(|(_, name)| *name)
    }

    /// The one way of counting steps that the whole game uses, if any rule counts them. Java keeps one
    /// table of distances and fills it for the first of these that a rule asks for.
    pub fn step_relation(self) -> Option<Relation> {
        let order = [
            (Self::STEP_ADJACENT, Relation::Adjacent),
            (Self::STEP_ALL, Relation::All),
            (Self::STEP_OFF_DIAGONAL, Relation::OffDiagonal),
            (Self::STEP_DIAGONAL, Relation::Diagonal),
            (Self::STEP_ORTHOGONAL, Relation::Orthogonal),
        ];
        order.into_iter().find(|&(flag, _)| self.has(flag)).map(|(_, relation)| relation)
    }

    /// Adds the flag that depends on the finished board: whether a track crosses itself.
    pub fn with_tracks(self, tracks: &[Track]) -> Self {
        let loops = tracks.iter().any(|track| track.crosses_itself);
        if loops { self | Self::INTERNAL_LOOP } else { self }
    }

    /// The flags of a whole game, given as a call to `game.Game`.
    ///
    /// [`with_tracks`](Self::with_tracks) adds what only the board can tell, and compiling the game adds
    /// what the setup needs.
    pub fn of_game(game: &Call) -> Self {
        let items = match game.peek("equipment") {
            Arg::Call(equipment) => equipment.peek("items"),
            _ => &Arg::Missing,
        };
        let board = items.calls().find(|item| item.path().contains("container.board."));
        let alone = players(game) == 1;
        let mut collect = Collector { alone, pieces: Self::default() };
        collect.pieces = items
            .calls()
            .fold(Self::default(), |flags, item| flags | collect.arg(item.peek("generator")));
        let mut flags = site(board.map_or(SiteType::Cell, usual_site))
            | collect.arg(game.peek("rules"))
            | collect.arg(items);
        let mut given = |condition: bool, flag| {
            if condition {
                flags |= flag;
            }
        };
        if let Arg::Call(mode) = game.peek("mode") {
            let together = word(mode.peek("mode")) == Some("Simultaneous");
            given(together && !alone, Self::SIMULTANEOUS);
        }
        for item in items.calls() {
            match item.path() {
                "equipment.container.other.Hand" => given(true, Self::CELL),
                "equipment.container.other.Dice" => {
                    given(true, Self::CELL | Self::STOCHASTIC | Self::NOT_ALL_PASS);
                }
                _ => {
                    let large = ["walk", "walks"].iter().any(|name| is_given(item, name))
                        || item.name() == "Dominoes";
                    given(large, Self::LARGE_PIECE);
                }
            }
        }
        flags
    }
}

impl Collector {
    /// The flags of a rule and of every rule inside it, except those that Java forgets.
    fn call(self, call: &Call) -> Flags {
        let mut flags = own(call) | named_sites(call);
        let effect = "rules.play.moves.nonDecision.effect.Pass";
        let is_move = call.path() == "rules.play.moves.decision.Move";
        if self.alone && (call.path() == effect || is_move && call.word() == "Pass") {
            flags |= Flags::NOT_ALL_PASS;
        }
        if asks_pieces(call) {
            flags |= self.pieces;
        }
        for (parameter, arg) in call.constructor.parameters.iter().zip(&call.args) {
            match (asked(call, parameter.name), arg) {
                (Asked::All, _) => flags |= self.arg(arg),
                (Asked::Parts(parts), Arg::Call(inner)) => {
                    parts.iter().for_each(|part| flags |= self.part(inner, part));
                }
                _ => {}
            }
        }
        flags
    }

    fn arg(self, arg: &Arg) -> Flags {
        arg.calls().fold(Flags::default(), |flags, call| flags | self.call(call))
    }

    /// The flags of one part of `(from ...)`, `(between ...)`, `(to ...)` or `(piece ...)`, by the
    /// names of [`Asked::Parts`].
    fn part(self, call: &Call, part: &str) -> Flags {
        match (part, call.peek("range"), call.peek("effect")) {
            ("type", ..) => named_sites(call),
            ("most", Arg::Call(range), _) => {
                let limits = range.constructor.parameters.iter().zip(&range.args);
                // `(range 3)` is a range from 3 to 3.
                let open = is_given(range, "max") || !range.has_parameter("max");
                let most = limits.filter(|(limit, _)| limit.name != "min" || !open);
                most.fold(Flags::default(), |flags, (_, limit)| flags | self.arg(limit))
            }
            ("outcome", _, Arg::Call(effect)) => self.arg(effect.peek("effect")),
            ("most" | "outcome", ..) => Flags::default(),
            _ => self.arg(call.peek(part)),
        }
    }
}

/// Whether a rule asks every piece for the moves of its own rule.
fn asks_pieces(call: &Call) -> bool {
    call.path() == "rules.play.moves.nonDecision.operators.foreach.ForEach"
        && call.word() == "Piece"
        && !is_given(call, "specificMoves")
}

/// The first rule inside a part of a game that asks every piece for its moves.
pub(super) fn first_that_asks_pieces(part: &Call) -> Option<&Call> {
    let mut first = None;
    part.visit(&mut |call| first = first.or(asks_pieces(call).then_some(call)));
    first
}

/// The flags for the kinds of site that a rule names. When a rule leaves the kind open, Java has not
/// filled it in yet.
fn named_sites(call: &Call) -> Flags {
    let parameters = call.constructor.parameters.iter().zip(&call.args);
    let named = parameters.filter(|(parameter, _)| parameter.class == "game.types.board.SiteType");
    let kinds = named.filter_map(|(_, arg)| word(arg).and_then(SiteType::from_name));
    let flags = kinds.map(site).reduce(Flags::bitor).unwrap_or_default();
    let on_graphs = || if flags.has(Flags::GRAPH) { Flags::GRAPH } else { Flags::default() };
    match (call.path(), call.word()) {
        ("functions.booleans.is.Is", "Line") | ("functions.region.math.Expand", _) => on_graphs(),
        ("functions.booleans.is.Is", "Path") => Flags::default(),
        ("functions.ints.count.Count", word) => match word {
            "SitesPlatformBelow" => on_graphs(),
            "Sites" | "Active" | "Cells" | "Edges" | "LegalMoves" | "Moves" | "MovesThisTurn"
            | "Phases" | "Pips" | "Players" | "Trials" | "Turns" | "Vertices" => Flags::default(),
            _ if is_bag(call) => Flags::default(),
            _ => flags,
        },
        ("functions.region.sites.Sites", word) => match word {
            // Java forgets the kind of site when no container is named.
            "Empty" if !is_given(call, "index") => Flags::default(),
            "Hand" | "Winning" | "Playable" | "LineOfPlay" | "LineOfSight" | "Pending"
            | "ToClear" => Flags::default(),
            _ if call.has_parameter("siteType") => Flags::default(),
            _ => flags,
        },
        ("rules.start.set.Set", _) if is_given(call, "loc") => Flags::default(),
        (path, _) if path.contains("deductionPuzzle") => Flags::default(),
        _ => flags,
    }
}

impl BitOr for Flags {
    type Output = Self;

    fn bitor(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}

impl std::ops::BitOrAssign for Flags {
    fn bitor_assign(&mut self, other: Self) {
        *self = *self | other;
    }
}

/// The word that was given for an argument.
fn word(arg: &Arg) -> Option<&'static str> {
    match arg {
        Arg::Word(word) => Some(word.name),
        _ => None,
    }
}

/// The kind of site that pieces go on unless a rule says otherwise.
fn usual_site(board: &Call) -> SiteType {
    match word(board.peek("use")).and_then(SiteType::from_name) {
        Some(kind) => kind,
        _ if board.path().contains(".custom.") => SiteType::Vertex,
        _ => SiteType::Cell,
    }
}

/// The flag for a kind of site.
fn site(kind: SiteType) -> Flags {
    match kind {
        SiteType::Vertex => Flags::VERTEX | Flags::GRAPH,
        SiteType::Edge => Flags::EDGE | Flags::GRAPH,
        SiteType::Cell => Flags::CELL,
    }
}

/// Whether an argument has been given.
fn is_given(call: &Call, name: &str) -> bool {
    *call.peek(name) != Arg::Missing
}

/// The flags that a rule sets by itself.
fn own(call: &Call) -> Flags {
    let given = |name: &str| is_given(call, name);
    let when = |condition: bool, flags: Flags| if condition { flags } else { Flags::default() };
    let word_of = |name: &str| word(call.peek(name)).unwrap_or("");
    // `(functions.booleans.deductionPuzzle.is.Is ...)` and others share these two shapes.
    let puzzle = when(call.path().contains("deductionPuzzle"), Flags::PUZZLE);
    let steps = || match word_of("relation") {
        _ if given("stepMove") => Flags::default(),
        "All" => Flags::STEP_ALL,
        "Diagonal" => Flags::STEP_DIAGONAL,
        "OffDiagonal" => Flags::STEP_OFF_DIAGONAL,
        "Orthogonal" => Flags::STEP_ORTHOGONAL,
        _ => Flags::STEP_ADJACENT,
    };
    let repeats = || match word_of("repetitionType") {
        "Situational" => Flags::REPEAT_SITUATIONAL,
        "PositionalInTurn" => Flags::REPEAT_POSITIONAL_IN_TURN,
        "SituationalInTurn" => Flags::REPEAT_SITUATIONAL_IN_TURN,
        _ => Flags::REPEAT_POSITIONAL,
    };
    let own = match (call.path(), call.word()) {
        ("equipment.container.board.Boardless", _) => Flags::BOARDLESS,
        ("rules.meta.PassEnd", _) if word_of("type") == "NoEnd" => Flags::NOT_ALL_PASS,
        ("rules.meta.Swap", _) => Flags::SWAP_RULE,
        ("rules.meta.no.No", "Repeat") => repeats(),
        ("rules.end.ByScore" | "util.end.Score", _) => Flags::SCORE,
        ("util.end.Payoff", _) => Flags::PAYOFF,
        ("functions.booleans.all.All", "Passed") => Flags::NOT_ALL_PASS,
        ("functions.booleans.all.All", "DiceEqual" | "DiceUsed") => Flags::STOCHASTIC,
        ("functions.booleans.is.Is", word) => match word {
            "Hidden" => Flags::HIDDEN,
            "AnyDie" => Flags::STOCHASTIC,
            "PipsMatch" => Flags::DOMINOES | Flags::LARGE_PIECE,
            "Crossing" => Flags::EDGE | Flags::GRAPH,
            "Visited" => Flags::VISITED,
            "Path" | "RegularGraph" | "Tree" | "SpanningTree" | "CaterpillarTree"
            | "TreeCentre" => Flags::GRAPH,
            "Repeat" => repeats(),
            "Cycle" => Flags::CYCLE_DETECTION,
            "Decided" | "Proposed" => Flags::VOTE,
            _ => Flags::default(),
        },
        ("functions.directions.Directions", _) if word_of("type") == "Random" => Flags::STOCHASTIC,
        ("functions.intArray.state.Rotations" | "functions.ints.state.Rotation", _) => {
            Flags::ROTATION
        }
        ("functions.intArray.values.Values", "Remembered") => Flags::REMEMBERING,
        ("functions.ints.board.HandSite", _) => Flags::COUNT,
        ("functions.ints.board.Cost", _) if !given("type") => Flags::CELL,
        ("functions.ints.board.Layer", _) => Flags::THREE_DIMENSIONS,
        ("functions.ints.board.where.Where", word) => {
            when(word == "Level", Flags::STACKING) | when(given("state"), Flags::SITE_STATE)
        }
        ("functions.ints.count.Count", word) => match word {
            "Pieces" if *call.peek("name") == Arg::Text("Bag".into()) => {
                Flags::DOMINOES | Flags::LARGE_PIECE
            }
            "Pips" => Flags::STOCHASTIC,
            "Cells" => Flags::CELL,
            "Edges" => Flags::EDGE,
            "Vertices" => Flags::VERTEX,
            "Stack" => Flags::STACKING,
            "Steps" => steps(),
            // A count of a site is meant when nothing else is.
            "" => Flags::COUNT,
            _ => Flags::default(),
        },
        ("functions.ints.iterator.Level" | "functions.ints.stacking.TopLevel", _) => {
            Flags::STACKING
        }
        ("functions.ints.size.Size", "Stack") => Flags::STACKING,
        ("functions.ints.state.Amount", _) => Flags::BET,
        ("functions.ints.state.Score", _) => Flags::SCORE,
        ("functions.ints.state.State", _) => Flags::SITE_STATE,
        ("functions.ints.state.Var", _) => Flags::MAP_VALUE,
        ("functions.ints.value.Value", word) => match word {
            "Piece" => Flags::VALUE,
            "Random" => Flags::STOCHASTIC,
            "Pending" => Flags::PENDING,
            _ => Flags::default(),
        },
        ("functions.region.sites.Sites", word) => match word {
            "Distance" => steps(),
            "Hidden" => Flags::HIDDEN,
            "Random" => Flags::STOCHASTIC,
            "LineOfPlay" => Flags::LINE_OF_PLAY,
            "Pending" => Flags::PENDING,
            "ToClear" => Flags::SEQUENCE_CAPTURE,
            _ => Flags::default(),
        },
        ("rules.start.Deal", _) if word_of("type") == "Dominoes" => {
            Flags::LARGE_PIECE | Flags::DOMINOES | Flags::STOCHASTIC | Flags::HIDDEN
        }
        ("rules.start.place.Place", "Stack") => Flags::STACKING,
        ("rules.start.place.Place", "Random") => {
            Flags::STOCHASTIC | when(given("where"), Flags::STACKING)
        }
        ("rules.start.set.Set", word) => match word {
            "Hidden" => Flags::HIDDEN,
            "Score" => Flags::SCORE,
            "Team" => Flags::TEAM,
            "RememberValue" => Flags::REMEMBERING,
            "Count" => Flags::COUNT,
            "Amount" => Flags::BET,
            _ => Flags::default(),
        },
        ("equipment.container.board.Track", _) => Flags::TRACK,
        ("equipment.container.board.custom.SurakartaBoard", _) => Flags::TRACK,
        (path, _) => match path.strip_prefix("rules.play.moves.") {
            Some(path) => moves(call, path),
            None => Flags::default(),
        },
    };
    puzzle | own
}

/// The name of a rule for moves and the word that follows it.
fn move_name<'a>(call: &Call, path: &'a str) -> (&'a str, &'a str) {
    let effect = path.strip_prefix("nonDecision.effect.").unwrap_or(path);
    let mut words = call.words();
    // A decision, `(move Step ...)`, has the flags of the effect it is made of, `(step ...)`.
    let name = match effect {
        "decision.Move" => words.next().unwrap_or("FromTo"),
        "set.Set" => "Set",
        "state.swap.Swap" => "Swap",
        _ => effect,
    };
    (name, words.next().unwrap_or(""))
}

/// The flags that a rule for moves sets by itself.
fn moves(call: &Call, path: &str) -> Flags {
    let given = |name: &str| *call.peek(name) != Arg::Missing;
    let when = |condition: bool, flags: Flags| if condition { flags } else { Flags::default() };
    let stacks = when(*call.peek("stack") == Arg::Bool(true), Flags::STACKING);
    let (name, word) = move_name(call, path);
    let has_level = |name: &str| match call.peek(name) {
        Arg::Call(place) => *place.peek("level") != Arg::Missing,
        _ => false,
    };
    match name {
        "Attract" | "Custodial" | "Intervene" | "Leap" | "Shoot" => Flags::USES_FROM,
        "Hop" | "Slide" | "Step" => Flags::USES_FROM | stacks,
        "FromTo" => {
            let turns = match call.peek("to") {
                Arg::Call(to) => *to.peek("rotations") != Arg::Missing,
                _ => false,
            };
            Flags::USES_FROM
                | stacks
                | when(has_level("from"), Flags::STACKING)
                | when(turns, Flags::ROTATION)
        }
        "Sow" => Flags::USES_FROM | Flags::COUNT,
        "Select" => when(given("to"), Flags::USES_FROM),
        "Add" => {
            let one = matches!(call.peek("count"), Arg::Missing | Arg::Int(1));
            let piles = *call.peek("stack") == Arg::Bool(true);
            let state = match call.peek("what") {
                Arg::Call(piece) => *piece.peek("state") != Arg::Missing,
                _ => false,
            };
            when(piles || has_level("to"), Flags::STACKING)
                | when(!piles && !one, Flags::COUNT)
                | when(state, Flags::SITE_STATE)
        }
        "Remove" => when(given("at"), Flags::SEQUENCE_CAPTURE),
        "Roll" => Flags::STOCHASTIC | Flags::SITE_STATE,
        "Random" | "random.Random" => Flags::STOCHASTIC,
        "Bet" => Flags::BET,
        "Propose" | "Vote" => Flags::VOTE,
        "Note" => Flags::NOTE,
        "Flip" => Flags::SITE_STATE,
        "Satisfy" => Flags::PUZZLE,
        "state.AddScore" => Flags::SCORE | Flags::HASH_SCORES,
        "state.MoveAgain" => Flags::MOVE_AGAIN,
        "state.forget.Forget" | "state.remember.Remember" if word == "Value" => Flags::REMEMBERING,
        "Swap" if word == "Pieces" => Flags::USES_FROM,
        "take.Take" if word == "Domino" => Flags::LARGE_PIECE | Flags::DOMINOES,
        "Set" => match word {
            "Rotation" => Flags::ROTATION,
            "Hidden" => Flags::HIDDEN,
            "Pending" => Flags::PENDING,
            "Score" => Flags::SCORE | Flags::HASH_SCORES,
            "State" => Flags::SITE_STATE,
            "Value" => when(given("at"), Flags::VALUE),
            "Var" => Flags::MAP_VALUE,
            "TrumpSuit" => Flags::NOT_ALL_PASS,
            "Team" => Flags::TEAM,
            _ => Flags::default(),
        },
        "nonDecision.operators.foreach.ForEach" if word == "Piece" => {
            when(given("top"), Flags::STACKING)
        }
        _ => Flags::default(),
    }
}

/// How many players the game has that a [`Call`] describes.
pub fn players(game: &Call) -> i32 {
    match game.peek("players") {
        Arg::Call(players) => match (players.peek("numPlayers"), players.peek("players")) {
            (Arg::Int(count), _) => *count,
            (_, Arg::List(list)) => list.len() as i32,
            _ => 2,
        },
        _ => 2,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::budget::Budget;
    use crate::language::match_game;

    /// The flags of a game with a row of cells and these moves.
    fn flags_of(moves: &str) -> Flags {
        let text = format!(
            "(game \"Test\" (players 2) (equipment {{(board (rectangle 1 5)) (piece \"Ball\" Each)}})
             (rules (play {moves}) (end (if (is Even 1) (result Mover Win)))))"
        );
        Flags::of_game(&match_game(&text, &Budget::unlimited()).expect("a game"))
    }

    #[test]
    fn a_rule_for_each_direction_forgets_what_it_does_not_use() {
        let moves = |from: &str, between: &str, to: &str| {
            flags_of(&format!(
                "(forEach Direction (from {from}) (directions Random Orthogonal num:1)
                 (between {between}) (to (apply if:(= 0 (state at:(to))) {to})))"
            ))
        };
        let forgotten = moves("0 if:(is In 0 (sites Random))", "(apply (set Pending))", "(pass)");
        assert_eq!(forgotten.names().collect::<Vec<_>>(), ["Cell"]);
        let kept = moves("0", "if:(= 0 (state at:0))", "(set Pending)");
        assert_eq!(kept.names().collect::<Vec<_>>(), ["SiteState", "Cell", "PendingValues"]);
    }

    #[test]
    fn names_the_flags_in_java_order() {
        let flags = Flags::CYCLE_DETECTION | Flags::USES_FROM | Flags::NOTE;
        let names: Vec<&str> = flags.names().collect();
        assert_eq!(names, ["UsesFromPositions", "Note", "CycleDetection"]);
        assert_eq!(Flags::CYCLE_DETECTION.0, 1 << 49);
        assert!(flags.has(Flags::NOTE) && !flags.has(Flags::NOTE | Flags::EDGE));
    }
}
