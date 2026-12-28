//! `(rulesets ...)`: named sets of option choices.

use std::collections::HashSet;

use super::MAX_RULESETS;
use super::files::Job;
use super::scan::{closing_quote, find, matching_bracket};
use super::tracked::Text;
use crate::error::Error;

/// One `(ruleset ...)`.
#[derive(Debug, Default)]
pub(super) struct Ruleset {
    /// Such as `Ruleset/Murray (Described)`. Missing if it cannot be read.
    pub(super) name: Option<String>,
    /// The option items it selects.
    pub(super) options: Vec<String>,
}

/// Takes the rulesets out of the text.
pub(super) fn extract(job: &Job, text: &mut Text) -> Result<Vec<Ruleset>, Error> {
    let mut rulesets = vec![];
    let Some(start) = find(text.as_str(), "(rulesets", 0) else {
        return Ok(rulesets);
    };
    let unclosed = |text: &Text, at| job.files.error(text, at, "These rulesets are never closed");
    let end = matching_bracket(text.as_str(), start, true).ok_or_else(|| unclosed(text, start))?;
    let body = start + "(rulesets".len()..end;
    let block = &text.as_str()[body.clone()];
    let mut from = 0;
    while let Some(found) = find(block, "(ruleset ", from) {
        let at = body.start + found;
        let close = matching_bracket(block, found, true)
            .ok_or_else(|| job.files.error(text, at, "This ruleset is never closed"))?;
        if rulesets.len() == MAX_RULESETS {
            return Err(job.files.too_large(text, at, "Too many rulesets"));
        }
        job.scan(close - found)?;
        rulesets.push(read(&block[found..=close]));
        from = close + 1;
    }
    text.remove(start..end + 1);

    // Further blocks are dropped, but Java leaves their closing brackets behind.
    while let Some(start) = find(text.as_str(), "(rulesets", 0) {
        job.scan(text.len())?;
        let end =
            matching_bracket(text.as_str(), start, true).ok_or_else(|| unclosed(text, start))?;
        text.remove(start..end);
    }
    Ok(rulesets)
}

/// Reads one ruleset, keeping whatever comes before the first thing that is wrong with it.
fn read(clause: &str) -> Ruleset {
    let mut ruleset = Ruleset::default();
    let mut text = clause.to_owned();
    if let Some(variations) = clause.find("variations:") {
        let Some(open) = find(clause, "{", variations + "variations:".len()) else {
            return ruleset;
        };
        let Some(close) = matching_bracket(clause, open, true) else {
            return ruleset;
        };
        // Java reads every quoted string from here to the end, and each needs a '/'.
        let mut quoted = clause[open + 1..].split('"').skip(1).step_by(2);
        if !quoted.all(|variation| variation.contains('/')) {
            return ruleset;
        }
        text.replace_range(variations..=close, "");
    }

    let Some(open) = text.find('"') else { return ruleset };
    let close = closing_quote(&text, open).unwrap_or(text.len());
    ruleset.name = Some(text[open + 1..close].to_owned());

    let mut rest = text.get(close + 1..).unwrap_or_default();
    while let Some(open) = rest.find('"') {
        let after = &rest[open + 1..];
        let close = after.find('"');
        ruleset.options.push(after[..close.unwrap_or(after.len())].to_owned());
        rest = close.map_or("", |close| &after[close + 1..]);
    }
    ruleset
}

/// The first ruleset whose options are all in force.
pub(super) fn matching(rulesets: &[Ruleset], in_force: &HashSet<&str>) -> Option<usize> {
    rulesets.iter().position(|ruleset| {
        let options = &ruleset.options;
        !options.is_empty() && options.iter().all(|option| in_force.contains(option.as_str()))
    })
}
