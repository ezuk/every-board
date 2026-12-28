//! Numbers in the setup that Java works out when it compiles the game, before there is a position.

use crate::language::{Arg, Call};
use crate::rules::{Builder, Result};

/// Refuses a `(place ...)` with a number that looks at the position. Java crashes then, or goes on
/// without most of what it was to find out about the game.
pub(super) fn check(rule: &Call, b: &Builder<'_>) -> Result<()> {
    match (rule.path(), rule.word()) {
        ("rules.start.place.Place", word) => check_place(rule, word, b),
        // Java does not look into a loop over numbers.
        ("rules.start.forEach.ForEach", word) if word != "Value" => {
            rule.peek("startingRule").calls().try_for_each(|inner| check(inner, b))
        }
        _ => Ok(()),
    }
}

fn check_place(rule: &Call, word: &str, b: &Builder<'_>) -> Result<()> {
    // Where chance picks the sites, Java leaves the counts for later.
    let counts: &[_] = if word == "Random" { &[] } else { &["count", "counts"] };
    for name in counts.iter().chain(&["state", "rotation", "value"]) {
        // Java works out only the first of several counts.
        let first = rule.has_parameter(name).then(|| rule.peek(name).items().first()).flatten();
        let mut looks = false;
        first.into_iter().for_each(|arg| arg.visit(&mut |call| looks |= looks_at_position(call)));
        if looks {
            let message = format!("'{name}' has to be known before the game begins");
            return Err(b.invalid(rule, message));
        }
    }
    Ok(())
}

/// Whether a construct itself looks at the position.
fn looks_at_position(call: &Call) -> bool {
    let word = call.word();
    let is = |words: &[&str]| words.contains(&word);
    let by_itself = match call.path() {
        "functions.ints.value.Value" => is(&["Pending", "Piece", "Player"]),
        "functions.ints.count.Count" => is(&COUNTS),
        "functions.ints.size.Size" => word != "Array",
        "functions.ints.trackSite.TrackSite" => word == "Move",
        "functions.booleans.is.Is" => !is(&["Crossing", "Even", "In", "LastFrom", "LastTo", "Odd"]),
        "functions.region.sites.Sites" => is(&SITES),
        path => PATHS.iter().any(|start| path.starts_with(start)),
    };
    let turn = |arg: &Arg| matches!(arg, Arg::Word(word) if ROLES.contains(&word.name));
    by_itself || call.args.iter().any(turn)
}

/// Constructs that look at the position whatever is in them.
const PATHS: [&str; 10] = [
    "functions.booleans.all.",
    "functions.booleans.can.",
    "functions.booleans.no.",
    "functions.intArray.state.",
    "functions.ints.board.where.",
    "functions.ints.dice.",
    "functions.ints.stacking.",
    "functions.ints.state.",
    "functions.ints.tile.",
    "rules.play.moves.",
];

/// Words of `(count ...)` that look at the position.
const COUNTS: [&str; 15] = [
    "",
    "Groups",
    "LegalMoves",
    "Liberties",
    "MovesThisTurn",
    "Pieces",
    "Pips",
    "SitesPlatformBelow",
    "SizeBiggestGroup",
    "SizeBiggestLine",
    "Stack",
    "Steps",
    "StepsOnTrack",
    "Trials",
    "Turns",
];

/// Words of `(sites ...)` that look at the position.
const SITES: [&str; 19] = [
    "Around",
    "Crossing",
    "Distance",
    "Empty",
    "Group",
    "Hidden",
    "Incident",
    "LargePiece",
    "LineOfPlay",
    "LineOfSight",
    "Loop",
    "Occupied",
    "Pattern",
    "Pending",
    "Playable",
    "State",
    "Support",
    "ToClear",
    "Winning",
];

/// Players who depend on whose turn it is.
const ROLES: [&str; 3] = ["Mover", "Next", "Prev"];
