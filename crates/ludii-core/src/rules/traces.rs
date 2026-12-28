//! Rules that leave something behind for those after them, because Java forgets to put it back.
//!
//! A short way to an answer passes over whatever does not matter for it. It must not pass over one
//! of these rules, because a later one can read what they leave in a variable or in the position.

use crate::language::{Arg, Call};

/// Whether a rule can leave something behind. `named` says whether the rules of pieces and regions
/// can, which other rules ask for without repeating them.
pub(crate) fn leaves_traces(call: &Call, named: bool) -> bool {
    forgets(call, named) || leaves_traces_inside(call, named)
}

/// Whether a rule inside this one can leave something behind.
pub(super) fn leaves_traces_inside(call: &Call, named: bool) -> bool {
    let parts = call.given().filter(|(part, _)| !is_apart(call, part.name));
    parts.flat_map(|(_, arg)| nested(arg)).any(|inner| leaves_traces(inner, named))
}

/// The calls in an argument, also in lists of lists.
fn nested(arg: &Arg) -> Vec<&Call> {
    match arg {
        Arg::Call(call) => vec![call],
        Arg::List(items) => items.iter().flat_map(nested).collect(),
        _ => vec![],
    }
}

/// Whether a part of a rule is only worked out after a move, or while looking ahead, which takes
/// everything back.
fn is_apart(call: &Call, part: &str) -> bool {
    match part {
        // A claim works out at once what follows from it.
        "then" => move_rule(call) != Some("Claim"),
        "ifAfterwards" => true,
        _ => false,
    }
}

/// The name of a rule for moves, whether or not a player chooses them.
fn move_rule(call: &Call) -> Option<&'static str> {
    let name = if call.name() == "Move" { call.word() } else { call.name() };
    call.path().starts_with("rules.play.moves.").then_some(name)
}

/// Whether the rule itself can leave something behind, whatever is inside it.
fn forgets(call: &Call, named: bool) -> bool {
    if let Some(name) = move_rule(call) {
        return moves_forget(call, name, named);
    }
    match (call.path(), call.word()) {
        // The last site that they looked at.
        ("functions.booleans.is.Is", "Line")
        | ("functions.ints.count.Count", "SizeBiggestLine")
        | ("functions.ints.size.Size", "Territory") => true,
        // The group for which the condition does not hold.
        ("functions.booleans.all.All", "Groups") => true,
        // Where they were in a puzzle, and the hint that they looked for.
        ("functions.booleans.deductionPuzzle.ForAll", _)
        | ("functions.booleans.deductionPuzzle.is.Is", _) => true,
        // Who is stuck, which sites were visited, and what a move leaves that was tried.
        ("functions.booleans.can.Can", "Move") | ("functions.booleans.no.No", "Moves") => true,
        // Whatever the rules leave that follow from the last move.
        ("functions.region.sites.Sites", "LastTo") => true,
        _ if names_owned_region(call) => named,
        _ => false,
    }
}

/// [`forgets`] for a rule for moves with this name.
fn moves_forget(call: &Call, name: &str, named: bool) -> bool {
    let end_gives =
        |end: &str, parts: &[&str]| call.peek(end).call().is_some_and(|end| gives_any(end, parts));
    match (name, call.word()) {
        // The last level that it looked at.
        ("ForEach", "Level") => true,
        // The last site, if no site has any moves.
        ("ForEach", "Site") => gives_any(call, &["noMoveYet"]),
        // The rules of the pieces.
        ("ForEach", "Piece") => named && !gives_any(call, &["specificMoves"]),
        // Where a piece is that cannot go.
        ("Step" | "Slide" | "Leap", _) => end_gives("from", &["if", "level"]),
        // The one site on which nothing can be put.
        ("Add", _) => end_gives("to", &["if"]) && !end_gives("to", &["region"]),
        // How far it came along the track.
        ("Sow", _) => true,
        _ => false,
    }
}

/// Whether a rule asks for the regions of a player, whose own rules are then followed again.
pub(super) fn names_owned_region(call: &Call) -> bool {
    call.path() == "functions.region.sites.Sites"
        && call.word().is_empty()
        && gives_any(call, &["player", "role"])
}

/// Whether the author gave one of these parts.
fn gives_any(call: &Call, parts: &[&str]) -> bool {
    parts.iter().any(|part| call.peek(part).is_given())
}
