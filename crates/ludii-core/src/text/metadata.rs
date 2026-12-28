//! `(useFor ...)`: parts of the metadata that belong to some choices only.

use std::collections::HashSet;

use super::files::Job;
use super::scan::{clip, closing_quote, find, matching_bracket};
use super::tracked::Text;
use crate::error::Error;

/// Keeps the parts whose requirements are all met and removes the others. A requirement names one
/// of the options and rulesets that the game has `offered`, and is met if that is `in_force`.
pub(super) fn filter(
    job: &Job,
    text: &mut Text,
    offered: &HashSet<&str>,
    in_force: &HashSet<&str>,
) -> Result<(), Error> {
    while let Some(start) = find(text.as_str(), "(useFor ", 0) {
        job.scan(text.len())?;
        let string = text.as_str();
        let wrong = |what: &str| {
            job.files.error(text, start, format!("{what} in '{}'", clip(&string[start..])))
        };
        let end = matching_bracket(string, start, true)
            .ok_or_else(|| wrong("(useFor is never closed"))?;
        let quote = find(&string[..end], "\"", start)
            .ok_or_else(|| wrong("(useFor does not name an option or ruleset"))?;
        // The requirement is one string, or several between curly brackets.
        let curly = find(&string[..quote], "{", start);
        let last = match curly {
            Some(open) => matching_bracket(&string[..end], open, true)
                .ok_or_else(|| wrong("A '{' is never closed"))?,
            None => closing_quote(&string[..end], quote)
                .ok_or_else(|| wrong("A quote is never closed"))?,
        };

        let mut met = true;
        let mut rest = &string[curly.unwrap_or(quote)..=last];
        while let Some(open) = rest.find('"') {
            let close =
                closing_quote(rest, open).ok_or_else(|| wrong("A quote is never closed"))?;
            let required = &rest[open + 1..close];
            if !offered.contains(required) {
                return Err(wrong(&format!("No option or ruleset is called \"{required}\"")));
            }
            // Java compares without the quotes that a ruleset's name may hold.
            met &= in_force.contains(required.replace('"', "").as_str());
            rest = &rest[close + 1..];
        }
        if met {
            text.remove(end..end + 1);
            // After a single string, Java also removes the next character.
            let next = text.as_str()[last + 1..].chars().next().filter(|_| curly.is_none());
            text.remove(start..last + 1 + next.map_or(0, char::len_utf8));
        } else {
            text.remove(start..end + 1);
        }
    }
    Ok(())
}
