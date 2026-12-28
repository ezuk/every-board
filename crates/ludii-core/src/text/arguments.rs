//! The arguments of a call, and how they fill `#1`, `#2` and so on in a definition.

use super::defines::Define;
use super::files::Job;
use super::scan::{self, clip, closing_quote, find, matching_bracket};
use super::tracked::Text;
use super::{MAX_ARGUMENTS, MAX_EXPANSIONS, MAX_TEXT};
use crate::error::Error;

/// Stands for an argument that was left out, until the whole definition has been applied.
pub(super) const LEFT_OUT: &str = "<DELETE_ME>";

/// The arguments of the call in `range`.
pub(super) fn arguments(
    job: &Job,
    text: &Text,
    range: std::ops::Range<usize>,
) -> Result<Vec<Text>, Error> {
    let string = &text.as_str()[..range.end];
    let trim = |from: usize, to: usize| {
        let kept = scan::trimmed(&string[from..to]);
        (from + kept.start, from + kept.end)
    };
    let unreadable = |at: usize| {
        let message = format!("Cannot read the argument '{}'", clip(&string[at..]));
        job.files.error(text, at, message)
    };
    let (mut from, mut to) = trim(range.start, range.end);
    if string.as_bytes().get(from) == Some(&b'(') {
        to = matching_bracket(&string[..to], from, true).ok_or_else(|| unreadable(from))?;
        from += 1;
    }
    // The first word is the definition's name, even when the name has spaces in it.
    let Some(space) = string[from..to].find(scan::is_whitespace) else {
        return Ok(vec![]);
    };
    (from, to) = trim(from + space, to);

    let mut arguments = vec![];
    while from < to {
        let rest = &string[from..to];
        let end = match rest.as_bytes()[0] {
            b'(' | b'{' | b'[' | b'<' => matching_bracket(rest, 0, true).map(|end| end + 1),
            b'"' => closing_quote(rest, 0).map(|end| end + 1),
            _ => word_argument(rest),
        };
        let end = end.filter(|&end| end > 0).ok_or_else(|| unreadable(from))?.min(rest.len());
        arguments.push(text.slice(from..from + end));
        (from, to) = trim(from + end, to);
    }
    Ok(arguments)
}

/// Where an argument that starts with a word ends: at a space, or after a bracket that follows a
/// colon.
fn word_argument(rest: &str) -> Option<usize> {
    for (at, character) in rest.char_indices() {
        if scan::is_whitespace(character) {
            return Some(at);
        }
        if character == ':' {
            match rest.as_bytes().get(at + 1)? {
                b'(' | b'{' | b'[' | b'<' => {
                    return matching_bracket(rest, at + 1, true).map(|end| end + 1);
                }
                _ => {}
            }
        }
    }
    Some(rest.len())
}

/// How many arguments a definition uses. A number that is left out ends the count.
pub(super) fn used(body: &str) -> usize {
    (1..=MAX_ARGUMENTS).take_while(|number| body.contains(&format!("#{number}"))).count()
}

/// The body with `#1`, `#2` and so on replaced by the arguments.
pub(super) fn substitute(
    job: &Job,
    text: &Text,
    call: usize,
    define: &Define,
    arguments: &[Text],
) -> Result<Text, Error> {
    let mut body = define.body.clone();
    let name = &define.name;
    for number in 0..MAX_ARGUMENTS {
        let marker = format!("#{}", number + 1);
        job.scan(body.len())?;
        // A number that is not used ends the search, so later ones stay as they are.
        if !body.as_str().contains(&marker) {
            break;
        }
        let given = arguments.get(number).filter(|a| a.as_str() != "~");
        let mut from = 0;
        for round in 1.. {
            let Some(at) = find(body.as_str(), &marker, from) else { break };
            job.scan(body.len())?;
            if round > MAX_EXPANSIONS || body.len() > MAX_TEXT {
                let message =
                    format!("Filling in the arguments of {name} makes it too large or never ends");
                return Err(job.files.too_large(text, call, message));
            }
            // Always two bytes, so `#10` is argument 1 followed by a zero.
            match given {
                Some(argument) => body.replace(at..at + 2, argument),
                None => {
                    let mut gap = Text::default();
                    gap.append_made(LEFT_OUT, text, call);
                    body.replace(at..at + 2, &gap);
                }
            }
            if given.is_some_and(|a| a.as_str().starts_with('#')) {
                break;
            }
            from = at.saturating_sub(marker.len() - 1);
        }
    }
    Ok(body)
}
