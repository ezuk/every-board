//! Java's check that every text in quotes names something, which finds misspelt names.

use std::collections::BTreeSet;

use super::files::Job;
use super::scan::{closing_quote, find, matching_bracket};
use super::tracked::Text;
use crate::error::Error;
use crate::spelling::nearest;

/// Names that every game knows.
const USUAL: [&str; 6] = ["Player", "Board", "Hand", "Ball", "Bag", "Domino"];

/// How the clauses begin whose first text is a name from then on.
const NAMED: [&str; 10] = [
    "(game",
    "(match",
    "(phase",
    "(vote",
    "(move Vote",
    "(is Proposed",
    "(is Decided",
    "(note",
    "(trigger",
    "(is Trigger",
];

/// How the clauses begin that make names of all texts in them.
const NAMING: [&str; 9] = [
    "(subgame",
    "(players",
    "(equipment",
    "(trackSite",
    "(set Var",
    "(var",
    "(remember",
    "(set RememberValue",
    "(values Remembered",
];

/// Everything in quotes that is neither a coordinate nor like any name of the game.
pub(super) fn unknown(job: &Job, text: &Text) -> Result<Vec<Error>, Error> {
    let mut found = vec![];
    let string = text.as_str();
    let mut known = BTreeSet::from(USUAL);
    let (named, naming) =
        (NAMED.map(|clause| (clause, 1)), NAMING.map(|clause| (clause, usize::MAX)));
    for (clause, most) in named.into_iter().chain(naming) {
        job.scan(string.len())?;
        let mut at = 0;
        while let Some(start) = find(string, clause, at) {
            let end = matching_bracket(string, start, true).unwrap_or(string.len());
            job.scan(end - start)?;
            let names = quoted(&string[start..end]).map(|(_, name)| name);
            known.extend(names.filter(|name| !is_coordinate(name)).take(most));
            at = start + 1;
        }
    }
    for (at, name) in quoted(string) {
        if name.is_empty() {
            found.push(job.files.error(text, at, "A name cannot be empty"));
            continue;
        }
        if is_coordinate(name) || known.contains(name) {
            continue;
        }
        job.scan(known.iter().map(|known| known.len()).sum())?;
        if !known.iter().any(|known| is_like(name, known)) {
            let near = nearest(name, known.iter().copied());
            let hint =
                near.map_or_else(|| names_of(&known), |near| format!("Did you mean \"{near}\"?"));
            let message = format!("Nothing in this game is called \"{name}\". {hint}");
            found.push(job.files.error(text, at, message));
        }
    }
    Ok(found)
}

/// Lists what a game calls things, apart from the names that every game may use.
fn names_of(known: &BTreeSet<&str>) -> String {
    /// The most names that are listed.
    const MOST: usize = 12;
    let own: Vec<&str> =
        known.iter().copied().filter(|name| !USUAL.contains(name) && !name.is_empty()).collect();
    let more = if own.len() > MOST { " and others" } else { "" };
    let own: Vec<String> = own.iter().take(MOST).map(|name| format!("\"{name}\"")).collect();
    if own.is_empty() {
        return "It has no names at all".to_owned();
    }
    format!("It has {}{more}", own.join(", "))
}

/// The texts in quotes, without the quotes, and where they start.
fn quoted(text: &str) -> impl Iterator<Item = (usize, &str)> {
    let mut at = 0;
    std::iter::from_fn(move || {
        let start = find(text, "\"", at)?;
        let end = closing_quote(text, start)?;
        at = end + 1;
        Some((start, &text[start + 1..end]))
    })
}

/// Whether one name is the other with up to two more characters, such as the number of a player.
fn is_like(name: &str, known: &str) -> bool {
    let length = |text: &str| text.encode_utf16().count();
    length(name).abs_diff(length(known)) <= 2 && (known.contains(name) || name.contains(known))
}

/// Whether a text looks like a coordinate: digits, after up to three letters. The first two of three
/// are the same.
fn is_coordinate(text: &str) -> bool {
    let letters = text.trim_end_matches(|c: char| c.is_ascii_digit()).as_bytes();
    letters.len() < text.len()
        && letters.iter().all(u8::is_ascii_alphabetic)
        && match letters {
            [first, second, _] => first == second,
            _ => letters.len() < 3,
        }
}
