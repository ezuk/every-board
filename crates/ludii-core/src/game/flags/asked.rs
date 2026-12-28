//! What Java leaves out when it asks a rule for the flags of the rules inside it.

use super::{is_given, move_name};
use crate::language::{Arg, Call};

/// How much of an argument Java asks for its flags.
#[derive(Clone, Copy)]
pub(super) enum Asked {
    All,
    Nothing,
    /// Only some parts of `(from ...)`, `(between ...)`, `(to ...)` or `(piece ...)`. A `type` stands
    /// for the kind of site that it names, `most` for the upper limit of a range, and `outcome` for an
    /// effect without its condition.
    Parts(&'static [&'static str]),
}

use Asked::{All, Nothing, Parts};

/// How much of an argument Java asks for its flags.
pub(super) fn asked(call: &Call, parameter: &str) -> Asked {
    match call.path().strip_prefix("rules.play.moves.") {
        Some(path) => of_moves(move_name(call, path), parameter),
        None if parameter == "pid" && call.word() == "Start" => Parts(&["component"]),
        None if forgets(call, parameter) => Nothing,
        None => All,
    }
}

/// The same for a rule that generates moves, given by its name and the word that follows it.
fn of_moves((name, word): (&str, &str), parameter: &str) -> Asked {
    match (name, parameter) {
        ("Hop" | "Slide" | "Step" | "Enclose" | "Directional" | "Push", "directions") => Nothing,
        ("Leap", "forward") | ("Remove", "level") | ("Promote", "who") => Nothing,

        ("Add" | "Claim", "what") => Parts(&["component", "components"]),
        ("Promote", "what") | ("Surround", "with") => Parts(&["component"]),
        ("Shoot", "what") => Nothing,

        ("Hop", "from") => Parts(&["type", "loc", "if"]),
        ("Leap", "from") => Parts(&["type", "loc", "if"]),
        ("Slide", "from") => Parts(&["type", "loc", "level", "if"]),
        ("FromTo", "from") => Parts(&["type", "region", "loc", "if"]),
        ("Enclose", "from") => Parts(&["loc"]),
        (
            "Attract" | "Custodial" | "Directional" | "Intervene" | "Push" | "Shoot" | "Surround",
            "from",
        ) => Parts(&["type", "loc"]),

        ("Hop", "between") => Parts(&["before", "range", "after", "if", "effect"]),
        ("Slide", "between") => Parts(&["most", "if", "trail", "effect"]),
        ("Custodial", "between") => Parts(&["most", "if", "effect"]),
        ("Intervene", "between") => Parts(&["range"]),
        ("Enclose" | "Surround", "between") => Parts(&["if", "effect"]),
        ("Shoot", "between") => Parts(&["if"]),

        ("Hop" | "Shoot" | "Custodial" | "Surround", "to") => Parts(&["if"]),
        ("Slide" | "Step" | "Leap" | "Intervene" | "Directional", "to") => Parts(&["if", "effect"]),
        ("Add", "to") => Parts(&["type", "region", "loc", "level", "if", "effect"]),
        ("Claim", "to") => Parts(&["type", "region", "loc", "if"]),
        ("Select", "to") => Parts(&["type", "region", "loc", "level", "if"]),
        ("Set", "to") if word == "Rotation" => Parts(&["type", "loc"]),
        ("Set", "level") if word == "Count" => Nothing,

        ("nonDecision.operators.foreach.ForEach", _) => of_each(word, parameter),
        _ => All,
    }
}

/// The same for `(forEach ...)` in the rules for moves.
fn of_each(word: &str, parameter: &str) -> Asked {
    match (word, parameter) {
        ("Direction" | "Group", "directions") | ("Piece", "container") => Nothing,
        ("Direction", "from") => Parts(&["type", "loc"]),
        ("Direction", "between") => Parts(&["range", "if"]),
        ("Direction", "to") => Parts(&["if", "outcome"]),
        _ => All,
    }
}

/// Whether Java forgets about an argument of any other rule.
fn forgets(call: &Call, parameter: &str) -> bool {
    let is = |names: &[&str]| names.contains(&parameter);
    match (call.path(), call.word()) {
        ("equipment.component.Piece" | "equipment.component.tile.Tile", _) => is(&["generator"]),
        ("equipment.component.tile.Domino" | "equipment.component.Die", _) => is(&["generator"]),
        ("equipment.other.Regions", _) => is(&["regionFn", "regionsFn"]),
        ("equipment.container.board.Board", _) => is(&["graphFn", "values", "valuesArray"]),

        ("rules.start.forEach.ForEach", "Value") => is(&["startingRule"]),
        ("rules.start.set.Set", "Cost" | "Phase") => is(&["at", "to"]),
        ("rules.start.set.Set", "Score") => true,
        ("rules.start.set.Set" | "rules.start.place.Place", _) => is(&["locs"]),

        ("functions.booleans.all.All", "Groups") => is(&["directions"]),
        ("functions.booleans.is.Is", "Line") => is(&["contiguous"]),
        ("functions.booleans.is.Is", "Loop") => is(&["directions"]),
        ("functions.booleans.is.Is", "Connected" | "Blocked") => is(&["at", "directions"]),
        ("functions.booleans.is.Is", "Target") => is(&["containerIdFn"]),
        ("functions.booleans.is.Is", "Within") => is(&["specificMoves"]),
        ("functions.booleans.is.Is", "Pattern") => is(&["froms"]),
        ("functions.booleans.is.Is", "PyramidCorners") => is(&["what", "whats"]),

        ("functions.ints.count.Count", "Pieces") => is(&["if"]) || is_bag(call),
        ("functions.ints.count.Count", "Pips") => is(&["in", "if"]),
        ("functions.ints.count.Count", "Groups") => is(&["directions", "throughAny", "isVisible"]),
        ("functions.ints.count.Count", "SizeBiggestGroup") => is(&["min"]),
        ("functions.ints.count.Count", "SitesPlatformBelow") => is(&["in"]),
        ("functions.ints.count.Count", "Liberties") => is(&["directions"]),
        ("functions.ints.count.Count", _) => is(&["what", "whats"]),
        ("functions.ints.size.Size", "Group") => is(&["directions"]),
        ("functions.intArray.sizes.Sizes", _) => is(&["directions"]),

        ("functions.region.sites.Sites", "Between" | "Group" | "LineOfSight" | "Loop") => {
            is(&["directions"])
        }
        ("functions.region.sites.Sites", "Hand") => is(&["moves"]),
        // Only the last of these counts.
        ("functions.region.sites.Sites", "Track") => {
            let owned = is_given(call, "pid") || is_given(call, "role");
            owned && is(&["from", "to"]) || is_given(call, "to") && is(&["from"])
        }
        ("functions.region.foreach.ForEach", "Level") => is(&["startAt"]),
        ("functions.region.math.Expand", _) => is(&["containerIdFn"]),

        ("functions.floats.math.Abs" | "functions.floats.math.Add", _) => false,
        (path, _) => path.starts_with("functions.floats.math."),
    }
}

/// Whether a rule counts the dominoes in the bag. Java looks at nothing else then.
pub(super) fn is_bag(call: &Call) -> bool {
    call.path() == "functions.ints.count.Count"
        && call.word() == "Pieces"
        && *call.peek("name") == Arg::Text("Bag".into())
}
