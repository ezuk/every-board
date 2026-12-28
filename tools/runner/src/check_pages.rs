//! Reads the page of every game and looks for what a player would see as broken.

use ludii_app::about::About;
use ludii_app::load::about;
use ludii_core::budget::Budget;
use ludii_core::text::{Library, Selection};

use crate::{pack, reference, suite};

/// A summary longer than this does not fit in the library.
const LONG: usize = 400;

pub(crate) fn run() -> Result<bool, String> {
    let library = pack::library()?;
    suite::run("pages", &reference::games()?, Clone::clone, |game| check(game, &library))
}

fn check(game: &str, library: &Library) -> Result<(), String> {
    let loaded = pack::load(game, |_| Ok(Selection::default()), library)?;
    let about = about(&loaded.reading.text, &Budget::unlimited());
    let problems = problems(&about);
    if problems.is_empty() { Ok(()) } else { Err(problems.join("; ")) }
}

/// Every text of a page under the name of its field.
fn texts(about: &About) -> Vec<(&'static str, &str)> {
    let mut texts = vec![
        ("description", about.description.as_str()),
        ("rules", &about.rules),
        ("origin", &about.origin),
        ("date", &about.date),
        ("author", &about.author),
        ("publisher", &about.publisher),
        ("credit", &about.credit),
    ];
    texts.extend(about.aliases.iter().map(|alias| ("alias", alias.as_str())));
    texts.extend(about.sources.iter().map(|source| ("source", source.text.as_str())));
    texts
}

fn problems(about: &About) -> Vec<String> {
    let mut problems = vec![];
    for (field, text) in texts(about) {
        if let Some(found) = leftover(text) {
            problems.push(format!("{field} has {found}"));
        }
        let mut parts: Vec<&str> = text.split("\n\n").filter(|part| part.len() > 100).collect();
        parts.sort_unstable();
        if parts.windows(2).any(|pair| pair[0] == pair[1]) {
            problems.push(format!("{field} repeats a paragraph"));
        }
    }
    if !about.description.is_empty() && about.description == about.rules {
        problems.push("the rules are the description again".to_owned());
    }
    // Some games say nothing about themselves, or only name their sources.
    if about.description.is_empty() && about.rules.is_empty() {
        return problems;
    }
    let summary = about.summary();
    if summary.trim().is_empty() {
        problems.push("no summary".to_owned());
    } else if summary.len() > LONG {
        problems.push(format!("summary of {} bytes", summary.len()));
    } else if summary.len() < 10 {
        problems.push(format!("summary is only {summary:?}"));
    }
    problems
}

/// The first leftover of markup or broken character in a text, with what is around it.
fn leftover(text: &str) -> Option<String> {
    let around = |at: usize| {
        let start = text[..at].char_indices().rev().nth(15).map_or(0, |(start, _)| start);
        format!("{:?}", text[start..].chars().take(40).collect::<String>())
    };
    text.char_indices().find_map(|(at, c)| {
        let rest = &text[at + c.len_utf8()..];
        let next = rest.chars().next();
        let broken = match c {
            '\u{fffd}' | '\\' => true,
            '<' => next.is_some_and(|next| next.is_ascii_alphabetic() || next == '/'),
            '&' => rest.split_once(';').is_some_and(|(name, _)| {
                (2..8).contains(&name.len())
                    && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '#')
            }),
            // Text that was read in the wrong encoding.
            'Ã' | 'â' => next.is_some_and(|next| !next.is_alphabetic() && !next.is_whitespace()),
            c => c.is_control() && c != '\n',
        };
        broken.then(|| around(at))
    })
}
