//! Named pieces of text, `(define "Name" body)`, and the calls that stand for them.

use std::collections::HashSet;

use super::arguments::{LEFT_OUT, arguments, substitute, used};
use super::balance::unpaired;
use super::cursor::Cursor;
use super::files::{Job, Use};
use super::library::Library;
use super::scan::{self, closing_quote, find, matching_bracket};
use super::tracked::Text;
use super::{MAX_DEFINITIONS, MAX_EXPANSIONS, MAX_TEXT};
use crate::error::Error;

/// How many more sweeps than definitions are allowed, and how often the game's own definitions and
/// the shared ones may call for each other. Java has no such limits and never returns.
const SPARE_SWEEPS: usize = 100;
/// How many calls of definitions are remembered.
const MAX_NOTED: usize = 10_000;

/// One definition.
#[derive(Clone, Debug)]
pub(super) struct Define {
    /// The name with its quotes, as calls write it.
    pub(super) name: String,
    pub(super) body: Text,
}

impl Define {
    fn new(name: String) -> Self {
        Self { name, body: Text::default() }
    }

    /// How many arguments it uses.
    pub(super) fn takes(&self) -> usize {
        used(self.body.as_str())
    }
}

/// Reads the definition that starts at `start` and says where its closing bracket is.
fn read(job: &Job, text: &Text, start: usize) -> Result<(Define, usize), Error> {
    let string = text.as_str();
    let end = matching_bracket(string, start, true)
        .ok_or_else(|| unpaired(job, text, start, "This definition is never closed"))?;
    let inside = scan::trimmed(&string[start + 1..end]);
    let inside = start + 1 + inside.start..start + 1 + inside.end;
    let badly = || {
        let message = "A definition needs a name in quotes, as in (define \"Name\" ...)";
        job.files.error(text, start, message)
    };
    let open = find(&string[..inside.end], "\"", inside.start).ok_or_else(badly)?;
    let close = find(&string[..inside.end], "\"", open + 1).ok_or_else(badly)?;
    let rest = scan::trimmed(&string[close + 1..inside.end]);
    let body = text.slice(close + 1 + rest.start..close + 1 + rest.end);
    Ok((Define { name: string[open..=close].to_owned(), body }, end))
}

/// The definition in a `.def` file. Anything before or after it is a comment.
pub(super) fn read_file(job: &Job, text: &Text) -> Result<Define, Error> {
    let start = find(text.as_str(), "(define ", 0)
        .ok_or_else(|| job.files.error(text, 0, "This file has no (define ...) in it"))?;
    Ok(read(job, text, start)?.0)
}

/// Takes every definition out of the text, in order.
fn extract(job: &Job, text: &mut Text) -> Result<Vec<Define>, Error> {
    let mut found = vec![];
    while let Some(start) = find(text.as_str(), "(define ", 0) {
        job.scan(text.len())?;
        if found.len() == MAX_DEFINITIONS {
            return Err(job.files.too_large(text, start, "Too many definitions"));
        }
        let (define, end) = read(job, text, start)?;
        found.push(define);
        text.remove(start..end + 1);
    }
    Ok(found)
}

/// Which of `names` occur in the text. Every pair of neighbouring quotes may hold one.
fn present<'a>(
    job: &Job,
    text: &Text,
    names: &HashSet<&'a str>,
) -> Result<HashSet<&'a str>, Error> {
    job.scan(text.len())?;
    let string = text.as_str();
    let longest = names.iter().map(|name| name.len()).max().unwrap_or(0);
    let quotes: Vec<usize> = string.match_indices('"').map(|(at, _)| at).collect();
    let quoted = quotes.windows(2).filter(|pair| pair[1] - pair[0] < longest);
    Ok(quoted.filter_map(|pair| names.get(&string[pair[0]..=pair[1]]).copied()).collect())
}

/// Applies each definition in turn until none of them does anything more. Says whether any did.
fn apply_all(job: &Job, text: &mut Text, defines: &[&Define]) -> Result<bool, Error> {
    let names = defines.iter().map(|define| define.name.as_str()).collect();
    let mut called = present(job, text, &names)?;
    let mut any = false;
    // Each sweep settles at least one level of definitions that use each other.
    for _ in 0..defines.len() + SPARE_SWEEPS {
        let mut did = false;
        job.scan(defines.len())?;
        for define in defines {
            if called.contains(define.name.as_str()) && apply(job, text, define)? {
                called = present(job, text, &names)?;
                did = true;
            }
        }
        if !did {
            return Ok(any);
        }
        any = true;
    }
    Err(endless(job, text, defines))
}

/// The error for definitions that call each other in a circle, at a call that is left.
fn endless(job: &Job, text: &Text, defines: &[&Define]) -> Error {
    let call = defines.iter().find_map(|d| Some((find(text.as_str(), &d.name, 0)?, d)));
    let (at, name) = call.map_or((0, "A definition"), |(at, d)| (at, d.name.as_str()));
    job.files.too_large(text, at, format!("{name} never stops expanding"))
}

/// Expands every definition in the text.
pub(super) fn expand(job: &Job, library: &Library, text: &mut Text) -> Result<(), Error> {
    let player = player_settings(job, library, text)?;
    let shared = library.shared();
    for _ in 0..=MAX_EXPANSIONS {
        let before = text.as_str().to_owned();
        // What a definition expands to may define others, which the next pass finds.
        let own = extract(job, text)?;
        job.noted.borrow_mut().own.extend(own.iter().map(|define| define.name.clone()));
        let own: Vec<&Define> = own.iter().collect();
        expand_calls(job, &own, &shared, player.as_ref(), text)?;
        if before == text.as_str() {
            return Ok(());
        }
        if text.len() > MAX_TEXT {
            break;
        }
    }
    Err(job.files.too_large(text, 0, "Some definition never stops expanding"))
}

/// Expands the calls of the game's own definitions first, then those of the shared ones.
fn expand_calls(
    job: &Job,
    own: &[&Define],
    shared: &[&Define],
    player: Option<&Define>,
    text: &mut Text,
) -> Result<(), Error> {
    for _ in 0..SPARE_SWEEPS {
        let mut any = apply_all(job, text, own)?;

        // Shared definitions do not apply inside the metadata. Java also drops what follows it.
        let mut metadata = Text::default();
        if let Some(start) = find(text.as_str(), "(metadata", 0) {
            let end = matching_bracket(text.as_str(), start, true)
                .ok_or_else(|| unpaired(job, text, start, "(metadata is never closed"))?;
            metadata = text.slice(start..end + 1);
            text.remove(start..text.len());
        }
        any |= apply_all(job, text, shared)?;
        text.append(&metadata, 0..metadata.len());

        if let Some(player) = player
            && find(text.as_str(), &player.name, 0).is_some()
        {
            any |= apply(job, text, player)?;
        }
        if !any {
            return Ok(());
        }
    }
    Err(endless(job, text, &[own, shared].concat()))
}

/// The definition of the computer player that the metadata asks for, empty if there is none.
fn player_settings(job: &Job, library: &Library, text: &Text) -> Result<Option<Define>, Error> {
    let string = text.as_str();
    if !string.contains("(ai") || !string.contains("_ai") {
        return Ok(None);
    }
    let name = match find(string, "_ai\"", 0) {
        Some(end) => &string[string[..end].rfind('"').map_or(0, |quote| quote + 1)..end],
        None => match find(string, "(game ", 0) {
            None => "null",
            Some(game) => {
                let named = find(string, "\"", game + 5)
                    .and_then(|open| Some(&string[open + 1..closing_quote(string, open)?]));
                named.ok_or_else(|| job.files.error(text, game, "The game has no name"))?
            }
        },
    };
    let name = format!("{name}_ai");
    let found = library.player(&name).cloned();
    Ok(Some(found.unwrap_or_else(|| Define::new(format!("\"{name}\"")))))
}

/// Replaces every call of one definition. Says whether there was one.
fn apply(job: &Job, text: &mut Text, define: &Define) -> Result<bool, Error> {
    let name = define.name.as_str();
    let mut cursor = Cursor::new(std::mem::take(text));
    let mut did = false;
    for round in 1.. {
        let found = cursor.next(job, name)?;
        let at = found.unwrap_or(cursor.taken);
        if round > MAX_EXPANSIONS {
            let mut message = format!("{name} is expanded more than {MAX_EXPANSIONS} times");
            if define.body.as_str().contains(name) {
                message += ", because its own text has that name in it. If a variable, map, region or \
                            piece is meant there, give it another name than the definition";
            }
            return Err(job.files.too_large(&cursor.rest, at, message));
        }
        if cursor.len() > MAX_TEXT {
            let message = format!("Expanding {name} makes the text too large");
            return Err(job.files.too_large(&cursor.rest, at, message));
        }
        if found.is_none() {
            break;
        }
        cursor.take(at);
        if protected(job, cursor.done.as_str())? {
            cursor.from = at + 1;
            continue;
        }
        let mut call = at..at + name.len();
        if cursor.done.as_str().ends_with('(') {
            call.start = cursor.take_back_bracket(at);
            let end = cursor.closing(job, call.start)?.ok_or_else(|| {
                job.files.error(&cursor.rest, call.start, format!("{name} is never closed"))
            })?;
            call.end = end + 1;
        }
        let arguments = arguments(job, &cursor.rest, call.clone())?;
        note(job, &cursor.rest, call.start, define, arguments.len());
        let mut body = substitute(job, &cursor.rest, call.start, define, &arguments)?;
        body.set_used(cursor.rest.user_at(call.start));
        did = true;
        // The search goes on just after the start of what was put in, so calls inside it are
        // found, but not one that starts it.
        if find(body.as_str(), name, 1).is_some() {
            cursor.enter(body, call.end);
        } else {
            cursor.done.append(&body, 0..body.len());
            cursor.taken = call.end;
            cursor.from = call.end + usize::from(body.len() == 0);
        }
    }
    *text = cursor.finish();
    remove_all(job, text, LEFT_OUT)?;
    Ok(did)
}

/// Remembers a call that the author wrote in the game's file.
fn note(job: &Job, text: &Text, call: usize, define: &Define, given: usize) {
    let (at, _) = text.places(call);
    let uses = &mut job.noted.borrow_mut().uses;
    if at.file == 0 && uses.len() < MAX_NOTED {
        uses.push(Use { name: define.name.clone(), given, taken: define.takes(), at });
    }
}

/// Removes every occurrence of `piece`.
fn remove_all(job: &Job, text: &mut Text, piece: &str) -> Result<(), Error> {
    if find(text.as_str(), piece, 0).is_none() {
        return Ok(());
    }
    job.scan(text.len())?;
    let mut kept = Text::default();
    let mut from = 0;
    while let Some(at) = find(text.as_str(), piece, from) {
        kept.append(text, from..at);
        from = at + piece.len();
    }
    kept.append(text, from..text.len());
    *text = kept;
    Ok(())
}

/// Whether a name coming after `before` is the title of a game, match or instance, which is not
/// a call.
fn protected(job: &Job, before: &str) -> Result<bool, Error> {
    let bytes = before.as_bytes();
    let end = bytes.iter().rposition(|&b| scan::is_token_byte(b)).map_or(0, |last| last + 1);
    job.scan(bytes.len() - end)?;
    let titled = |word: &&str| {
        let start = end.checked_sub(word.len());
        let start = start.filter(|&start| bytes[start..end] == *word.as_bytes());
        start.is_some_and(|start| start > 0 && !scan::is_token_byte(bytes[start - 1]))
    };
    Ok(["game", "match", "instance"].iter().any(titled))
}
