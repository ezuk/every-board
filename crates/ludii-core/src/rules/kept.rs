//! Answers that Java keeps from when it compiled the game.
//!
//! Every rule of Java says whether its answer can change. Java works out most of those that cannot only once:
//! on the empty board, before the setup, with the first player to move. Some rules say so although
//! they look at the pieces or at whose turn it is, and then the rules around them go on with what
//! was true at that moment. An author's game plays that way in Java, so it has to here as well.

use std::sync::OnceLock;

use super::{Builder, Context, Vars};
use crate::language::{Arg, Call};
use crate::play::Play;
use crate::state::State;

/// A rule whose answer Java keeps from when it compiled the game.
#[derive(Clone, Debug)]
pub struct Kept<R, A> {
    /// The rule itself.
    pub(super) rule: R,
    answer: OnceLock<A>,
}

impl<R, A: Clone> Kept<R, A> {
    /// The rule if Java keeps an answer of it that can be wrong later.
    pub(super) fn new(rule: R, call: &Call, b: &Builder<'_>) -> Result<Self, R> {
        let kept = b.prepared && (b.listed || keeps_its_answer(call)) && can_be_wrong(call);
        if kept { Ok(Self { rule, answer: OnceLock::new() }) } else { Err(rule) }
    }

    /// What the rule gave at the start.
    pub(super) fn eval(
        &self,
        ctx: &mut Context<'_>,
        eval: impl Fn(&R, &mut Context<'_>) -> A,
    ) -> A {
        if let Some(answer) = self.answer.get() {
            return answer.clone();
        }
        let answer = ctx.when_compiled(|ctx| eval(&self.rule, ctx));
        if ctx.budget.is_spent() {
            return answer;
        }
        self.answer.get_or_init(|| answer).clone()
    }
}

impl Context<'_> {
    /// Evaluates something as Java does when it compiles the game.
    fn when_compiled<T>(&mut self, look: impl FnOnce(&mut Context<'_>) -> T) -> T {
        let (inside_regions, inside_wins) = (self.vars.inside_regions, self.vars.inside_wins);
        let vars = Vars { inside_regions, inside_wins, ..Vars::default() };
        let mut play = Play::new(State::new(self.game.layout.clone()));
        let (game, budget) = (self.game, self.budget);
        look(&mut Context { game, play: &mut play, chance: &mut *self.chance, budget, vars })
    }
}

/// Whether Java takes the answer of a rule to never change, but something inside it can.
fn can_be_wrong(call: &Call) -> bool {
    let mut wrong = false;
    call.visit(&mut |inner| wrong |= looks_at_the_game(inner) && never_changes(inner));
    wrong && never_changes(call)
}

/// Whether Java turns an argument into a list of sites. It works that list out only once if it never
/// changes, even where the rule in the argument would be asked again. `around` says whether the call
/// is itself in such a place.
pub(super) fn is_listed(call: &Call, name: &str, around: bool) -> bool {
    let names: &[&str] = match (call.path(), call.word()) {
        ("functions.booleans.is.Is", "Related") => &["siteB", "region"],
        ("functions.booleans.is.Is", "Threatened" | "Within") => &["at", "in"],
        ("functions.intArray.math.Results", _) => &["from", "to"],
        ("functions.ints.board.Cost", _) => &["at", "in"],
        ("functions.ints.count.Count", "Pieces" | "Pips" | "SitesPlatformBelow") => &[],
        ("functions.ints.count.Count", "Stack") => &["at", "to"],
        ("functions.ints.count.Count", "Steps") => &["site2", "region2"],
        ("functions.ints.count.Count", _) => &["at", "in"],
        ("functions.ints.size.Size", "LargePiece" | "Stack") => &["at", "in"],
        ("functions.region.math.Expand", _) => &["origin", "region"],
        ("functions.region.sites.Sites", "Direction") => &["from"],
        ("functions.region.sites.Sites", "Group") => &["at", "from"],
        ("rules.play.moves.decision.Move", "Remove")
        | ("rules.play.moves.nonDecision.effect.Remove", _) => {
            &["locationFunction", "regionFunction"]
        }
        ("rules.play.moves.decision.Move", "Select")
        | ("rules.play.moves.nonDecision.effect.Select", _) => &["from", "to"],
        ("rules.play.moves.nonDecision.effect.set.Set", "Hidden") => &["at", "region"],
        ("rules.play.moves.nonDecision.effect.take.Take", "Control") => &["at", "to"],
        ("rules.start.set.Set", "Count") => &["at", "to"],
        ("rules.start.set.Set", "Hidden") => &["at", "region"],
        ("rules.start.set.Set", "RememberValue") => &["value", "regionValue"],
        // This is up to the rule around it.
        ("util.moves.From" | "util.moves.To", _) if around => &["loc", "region"],
        _ => &[],
    };
    names.contains(&name)
}

/// Whether Java works a rule out only once if it never changes.
fn keeps_its_answer(call: &Call) -> bool {
    let word = call.word();
    match call.path() {
        "functions.region.sites.Sites" => match word {
            "Around" => !given(call, &["type"]),
            word => !matches!(word, "Between" | "Direction" | "From" | "To"),
        },
        "functions.booleans.is.Is" => {
            matches!(word, "Crossing" | "Even" | "Hidden" | "Odd" | "Related")
        }
        "functions.ints.count.Count" => !matches!(word, "Steps" | "StepsOnTrack" | "Value"),
        "functions.ints.trackSite.TrackSite" => word != "Move",
        path => {
            let once = [
                "functions.booleans.math.",
                "functions.intArray.math.",
                "functions.ints.board.",
                "functions.ints.math.",
                "functions.range.math.",
                "functions.region.math.",
            ];
            let always = ["Ahead", "If", "Max", "Min", "Phase"];
            once.iter().any(|start| path.starts_with(start)) && !always.contains(&call.name())
        }
    }
}

/// Whether a rule reads the position although Java may take it to never change.
fn looks_at_the_game(call: &Call) -> bool {
    match (call.path(), call.word()) {
        ("functions.region.sites.Sites", "Around") => given(call, &["type"]),
        ("functions.region.sites.Sites", "Incident") => given(call, &["owner", "roleOwner"]),
        // These go by the track that an enclosing rule goes through.
        ("functions.region.sites.Sites", "Track") => true,
        ("functions.booleans.is.Is", word) => {
            matches!(word, "Enemy" | "Friend" | "Hidden" | "PipsMatch" | "Visited")
        }
        ("functions.booleans.all.All", word) => word == "Different",
        ("functions.ints.count.Count", "Sites") => given(call, &["at"]),
        ("functions.ints.count.Count", word) => word == "StepsOnTrack",
        // Where tracks cross themselves, these go by how often a piece has been on a site.
        ("functions.ints.trackSite.TrackSite", "Move") => true,
        ("functions.ints.trackSite.TrackSite", "FirstSite") => given(call, &["from"]),
        // The setup can give a site another phase.
        ("functions.ints.board.Phase", _) => true,
        _ => false,
    }
}

fn given(call: &Call, names: &[&str]) -> bool {
    names.iter().any(|name| *call.peek(name) != Arg::Missing)
}

/// Whether Java takes everything in an argument to be the same for the whole game.
pub(super) fn is_fixed(arg: &Arg) -> bool {
    match arg {
        Arg::Call(call) => never_changes(call),
        Arg::List(items) => items.iter().all(is_fixed),
        Arg::Word(word) => match word.class {
            "game.types.play.RoleType" => {
                matches!(word.name, "Neutral" | "Shared" | "All" | "Each")
                    || word.name.ends_with(|c: char| c.is_ascii_digit())
            }
            class => class != "game.util.directions.RelativeDirection",
        },
        _ => true,
    }
}

/// Whether Java takes the answer of a rule to be the same for the whole game.
fn never_changes(call: &Call) -> bool {
    let word = call.word();
    let can_be_fixed = match call.path() {
        "functions.region.sites.Sites" => match word {
            "" => {
                call.args.iter().any(|arg| *arg != Arg::Missing) && !given(call, &["possibleSteps"])
            }
            "Track" => given(call, &["pid", "role"]),
            "Distance" => !given(call, &["stepMove", "newRotation"]),
            word => FIXED_SITES.contains(&word),
        },
        "functions.booleans.is.Is" => FIXED_TESTS.contains(&word),
        "functions.booleans.all.All" => matches!(word, "Different" | "Sites" | "Values"),
        "functions.ints.count.Count" => match word {
            // The size of a container, even if the rule for its number can change.
            "Sites" if given(call, &["at", "name"]) => return true,
            "Sites" | "Orthogonal" => given(call, &["in", "at"]),
            "Steps" => !given(call, &["stepMove"]),
            "StepsOnTrack" => given(call, &["role", "player"]),
            word => FIXED_COUNTS.contains(&word),
        },
        "functions.ints.trackSite.TrackSite" => match word {
            "Move" => given(call, &["from"]) && given(call, &["player", "role"]),
            // Java forgets that the start can change.
            "FirstSite" => {
                return ["player", "role", "if"].iter().all(|name| is_fixed(call.peek(name)));
            }
            _ => true,
        },
        "functions.ints.size.Size" => word == "Array",
        "functions.ints.board.Ahead" => given(call, &["directions"]),
        "functions.intArray.math.Results"
        | "functions.ints.board.Cost"
        | "functions.ints.board.where.Where" => false,
        "functions.region.foreach.ForEach" => word != "Level" && !given(call, &["players"]),
        "functions.directions.Directions" => {
            given(call, &["absoluteDirection", "absoluteDirections"])
        }
        path => FIXED_PATHS.iter().any(|start| path.starts_with(start)),
    };
    can_be_fixed && call.args.iter().all(is_fixed)
}

/// Rules that never change if nothing inside them does.
const FIXED_PATHS: [&str; 14] = [
    "functions.booleans.ToBool",
    "functions.booleans.math.",
    "functions.directions.",
    "functions.floats.ToFloat",
    "functions.intArray.array.",
    "functions.intArray.math.",
    "functions.intArray.state.",
    "functions.ints.ToInt",
    "functions.ints.board.",
    "functions.ints.math.",
    "functions.ints.trackSite.",
    "functions.range.",
    "functions.region.math.",
    "util.",
];

/// Words of `(sites ...)` that never change if nothing inside them does.
const FIXED_SITES: [&str; 23] = [
    "Around",
    "Between",
    "Board",
    "Bottom",
    "Centre",
    "Column",
    "Corners",
    "Direction",
    "From",
    "Hand",
    "Incident",
    "Inner",
    "Layer",
    "Left",
    "Outer",
    "Perimeter",
    "Phase",
    "Right",
    "Row",
    "Side",
    "Start",
    "To",
    "Top",
];

/// Words of `(is ...)` that never change if nothing inside them does.
const FIXED_TESTS: [&str; 10] = [
    "Crossing",
    "Enemy",
    "Even",
    "Friend",
    "Hidden",
    "In",
    "Odd",
    "PipsMatch",
    "Related",
    "Visited",
];

/// Words of `(count ...)` that never change if nothing inside them does.
const FIXED_COUNTS: [&str; 6] = ["Cells", "Columns", "Players", "Rows", "Value", "Vertices"];
