//! The language: its constructs, and game text matched to them.

mod call;
mod checks;
mod diagnose;
mod instead;
mod literal;
mod matcher;
mod names;
mod problem;
mod table;
#[cfg(test)]
mod tests;
mod tokens;

pub use call::{Arg, Call, Word};
pub use instead::{INSTEAD, Instead, Place};
pub use names::keyword;
pub use problem::Problem;
pub use table::{Check, Class, Constructor, Kind, Parameter, Table, table};

use crate::budget::Budget;
use crate::order::by_number;
use crate::text::Span;
use matcher::{Matcher, Wanted};

const GAME: &str = "game.Game";
const METADATA: &str = "metadata.Metadata";

/// Matches the expanded text of a game or a match.
///
/// A [`Call`] is what Java records, which is the first constructor to take the arguments. Where a
/// second one takes them too, Java builds its object from that one, so whoever builds from the call
/// has to read these as Java does:
///
/// - `Sites` with a player, role, site type and name: all missing means the sites of the context,
///   and a site type alone means every site of that type (`(sites Cell)`, `(sites Edge)`).
/// - `Sites` with a list of walks: an empty list means an empty set of sites.
/// - `Directions` with nothing given means the adjacent directions.
pub fn match_game(text: &str, budget: &Budget) -> Result<Call, Problem> {
    game(text, budget, false)
}

/// Like [`match_game`], but as Java records the compile, for comparing with it. Where two
/// constructors take an item of a list, Java's record has the item twice, though its game has it
/// once.
pub fn java_record_of_game(text: &str, budget: &Budget) -> Result<Call, Problem> {
    game(text, budget, true)
}

fn game(text: &str, budget: &Budget, as_java_records: bool) -> Result<Call, Problem> {
    let call = match_root(text, GAME, budget, as_java_records)?
        .ok_or_else(|| Problem::invalid("There is no game here", Span::default()))?;
    checks::one_of_each_group(&call)?;
    Ok(call)
}

/// The most problems that are looked for in one text.
const MOST_PROBLEMS: usize = 30;

/// Everything that can be found wrong with the expanded text of a game in one go, or of its metadata.
/// A part that something is wrong with passes for whatever was expected there, so that what is
/// around it can be read. There is always something if [`match_game`] or [`match_metadata`] fails.
pub fn problems(text: &str, budget: &Budget) -> Vec<Problem> {
    let (tree, root) = match tokens::read(text, budget) {
        Ok(read) => read,
        Err(problem) => return vec![problem],
    };
    let Some(root) = root else {
        return vec![Problem::invalid("There is no game here", Span::default())];
    };
    let is_metadata = matches!(tree.node(root).kind, tokens::Kind::Call("metadata"));
    let class = if is_metadata { METADATA } else { GAME };
    let wanted = Wanted { class, depth: 0 };
    let mut matcher = Matcher::new(&tree, budget, false);
    let mut found = diagnose::unknown_words(&mut matcher, MOST_PROBLEMS);
    let unknown = found.len();
    while found.len() < MOST_PROBLEMS && !matcher.matches(root, wanted) && !budget.is_spent() {
        let next = diagnose::explain(&mut matcher, root, &[wanted], "");
        if !matcher.excuse(next.node) {
            break;
        }
        found.push(next);
    }
    diagnose::clarify(&mut matcher, root, wanted, &mut found[..unknown]);
    if let Some(stopped) = Problem::stopped(budget) {
        return vec![stopped];
    }
    if found.is_empty()
        && !is_metadata
        && let Some(Arg::Call(call)) = matcher.build(root, wanted)
        && let Err(problem) = checks::one_of_each_group(&call)
    {
        return vec![problem];
    }
    let problems = found.into_iter().map(|found| found.problem).collect();
    by_number(problems, |problem: &Problem| problem.span().start as usize)
}

/// Matches the expanded text of a game's metadata. `None` when there is none.
pub fn match_metadata(text: &str, budget: &Budget) -> Result<Option<Call>, Problem> {
    match_root(text, METADATA, budget, false)
}

fn match_root(
    text: &str,
    class: &'static str,
    budget: &Budget,
    as_java_records: bool,
) -> Result<Option<Call>, Problem> {
    let (tree, root) = tokens::read(text, budget)?;
    let Some(root) = root else { return Ok(None) };
    let wanted = Wanted { class, depth: 0 };
    let node = tree.node(root);
    if !matches!(node.kind, tokens::Kind::Call(_)) {
        let message = format!("Expected {} at the start", names::describe(wanted));
        return Err(Problem::invalid(message, node.span));
    }
    let mut matcher = Matcher::new(&tree, budget, as_java_records);
    let mut unknown = diagnose::unknown_words(&mut matcher, MOST_PROBLEMS);
    diagnose::clarify(&mut matcher, root, wanted, unknown.get_mut(..1).unwrap_or_default());
    if let Some(found) = unknown.into_iter().next() {
        return Err(found.problem);
    }
    let built = if matcher.matches(root, wanted) { matcher.build(root, wanted) } else { None };
    let result = match built {
        Some(Arg::Call(call)) => Ok(Some(call)),
        _ => Err(diagnose::explain(&mut matcher, root, &[wanted], "").problem),
    };
    // Whatever was found after the work ran out is not to be trusted.
    Problem::stopped(budget).map_or(result, Err)
}
