//! `(option ...)` blocks: the choices an author offers, and the markers they fill in.

use std::collections::HashSet;
use std::ops::Range;

use super::files::{Job, invalid};
use super::scan::{self, clip, find, matching_bracket};
use super::tracked::Text;
use super::{MAX_EXPANSIONS, MAX_OPTION_ITEMS, MAX_TEXT};
use crate::error::Error;

/// One `(option ...)` block.
#[derive(Debug)]
pub(super) struct Category {
    pub(super) heading: String,
    tag: String,
    pub(super) items: Vec<Item>,
}

/// One `(item ...)` of a block.
#[derive(Debug)]
pub(super) struct Item {
    /// `Heading/Item`, which is how a selection names it.
    pub(super) id: String,
    pub(super) label: String,
    pub(super) description: String,
    /// The number of asterisks.
    pub(super) priority: u32,
    /// Argument name and the text it stands for.
    arguments: Vec<(String, Text)>,
}

/// Takes every option block out of the text.
pub(super) fn extract(job: &Job, text: &mut Text) -> Result<Vec<Category>, Error> {
    let mut categories = vec![];
    let mut items = 0;
    while let Some(start) = find(text.as_str(), "(option \"", 0) {
        job.scan(text.len())?;
        let end = matching_bracket(text.as_str(), start, true)
            .ok_or_else(|| job.files.error(text, start, "This option is never closed"))?;
        categories.push(category(job, text, start..end + 1, &mut items)?);
        text.remove(start..end + 1);
    }
    Ok(categories)
}

/// Reads one block: a heading, a tag, the argument names and the items.
fn category(
    job: &Job,
    text: &Text,
    block: Range<usize>,
    count: &mut usize,
) -> Result<Category, Error> {
    let string = &text.as_str()[..block.end];
    let wrong = |at: usize, what: &str| {
        let message = format!("Badly written option: {what}");
        job.files.error(text, at.min(block.end - 1), message)
    };

    let open = find(string, "\"", block.start).ok_or_else(|| wrong(block.start, "no heading"))?;
    let close = find(string, "\"", open + 1).ok_or_else(|| wrong(open, "no heading"))?;
    let heading = string[open + 1..close].to_owned();

    let open = find(string, "<", close + 1).ok_or_else(|| wrong(close, "no <Tag>"))?;
    let close = matching_bracket(string, open, true).ok_or_else(|| wrong(open, "no <Tag>"))?;
    let tag = string[open + 1..close].to_owned();
    // Java skips the character after the tag as well.
    let rest = (close + 2).min(block.end);

    if find(string, "args:", rest).is_none() {
        return Err(wrong(rest, "no args:{...}"));
    }
    let open = find(string, "{", rest).ok_or_else(|| wrong(rest, "no args:{...}"))?;
    let close = matching_bracket(string, open, true).ok_or_else(|| wrong(open, "unclosed {"))?;
    let mut names = vec![];
    let mut from = open;
    while let Some(start) = find(&string[..close], "<", from) {
        let end = matching_bracket(&string[..close], start, true)
            .ok_or_else(|| wrong(start, "unclosed <"))?;
        names.push(string[start + 1..end].to_owned());
        from = end + 1;
    }

    let open = find(string, "{", close + 1).ok_or_else(|| wrong(close, "no list of items"))?;
    let close = matching_bracket(string, open, true).ok_or_else(|| wrong(open, "unclosed {"))?;
    let mut items = vec![];
    let mut from = open + 1;
    // A search that restarts just inside each item also finds items nested in it, as Java does.
    while let Some(start) = find(&string[..close], "(item ", from) {
        let end = matching_bracket(&string[..close], start, true)
            .ok_or_else(|| wrong(start, "unclosed (item"))?;
        let stars = string[end + 1..close].bytes().take_while(|&b| b == b'*').count();
        *count += 1;
        if *count > MAX_OPTION_ITEMS {
            return Err(job.files.too_large(text, start, "Too many option items"));
        }
        job.scan(end - start)?;
        items.push(item(job, text, start..end + 1, stars, &heading, &names)?);
        from = start + 1;
    }
    if items.is_empty() {
        return Err(wrong(block.start, "no items"));
    }
    Ok(Category { heading, tag, items })
}

/// Reads `(item "Name" <argument>... "Description")`.
fn item(
    job: &Job,
    text: &Text,
    range: Range<usize>,
    stars: usize,
    heading: &str,
    names: &[String],
) -> Result<Item, Error> {
    let wrong = |at: usize, what: &str| {
        let message = format!("Badly written option item: {what}");
        job.files.error(text, at, message)
    };
    let string = &text.as_str()[..range.end - 1];
    let trim = |from: usize, to: usize| {
        let kept = scan::trimmed(&string[from..to]);
        from + kept.start..from + kept.end
    };
    let inside = trim(range.start + 1, range.end - 1);

    let open = find(&string[..inside.end], "\"", inside.start)
        .ok_or_else(|| wrong(range.start, "no name"))?;
    let close = find(&string[..inside.end], "\"", open + 1)
        .ok_or_else(|| wrong(open, "no closing quote"))?;
    let label = string[open + 1..close].to_owned();
    let id = format!("{heading}/{label}");
    if heading.contains('/') || label.contains('/') {
        return Err(wrong(open, "a heading may not contain '/'"));
    }
    let inside = trim(close + 1, inside.end);

    let end =
        string[inside.clone()].rfind('"').ok_or_else(|| wrong(range.start, "no description"))?;
    let start = string[inside.start..inside.start + end]
        .rfind('"')
        .ok_or_else(|| wrong(inside.start + end, "no opening quote"))?;
    let description = string[inside.start + start + 1..inside.start + end].to_owned();
    let mut rest = trim(inside.start, inside.start + start);

    let mut arguments = vec![];
    while let Some(open) = find(&string[..rest.end], "<", rest.start) {
        // `(<` is a comparison inside an argument.
        if open > rest.start && string.as_bytes()[open - 1] == b'(' {
            rest = trim(open + 1, rest.end);
            continue;
        }
        // The first `>` ends the argument, even when brackets are nested.
        let close = matching_bracket(&string[..rest.end], open, false)
            .ok_or_else(|| wrong(open, "an argument is never closed with '>'"))?;
        // Java stops at an argument that has no name, keeping those before it.
        let Some(name) = names.get(arguments.len()) else { break };
        arguments.push((name.clone(), text.slice(open + 1..close.max(open + 1))));
        rest = trim(close + 1, rest.end);
    }
    let priority = u32::try_from(stars).unwrap_or(u32::MAX);
    Ok(Item { id, label, description, priority, arguments })
}

/// The category and item that `id` names.
fn locate(job: &Job, categories: &[Category], id: &str) -> Result<(usize, usize), Error> {
    job.scan(id.len() * categories.iter().map(|category| category.items.len()).sum::<usize>())?;
    let mut found = categories.iter().enumerate().filter_map(|(index, category)| {
        Some((index, category.items.iter().position(|item| item.id == id)?))
    });
    match (found.next(), found.next()) {
        (Some(place), None) => Ok(place),
        (None, _) => Err(invalid(format!("This game has no option \"{id}\""))),
        (_, Some(_)) => Err(invalid(format!("The option \"{id}\" is offered twice"))),
    }
}

/// The item in force in each category: what the player selected, then what the ruleset asks for,
/// then what the author recommends most.
pub(super) fn choose(
    job: &Job,
    categories: &[Category],
    selected: &[String],
    ruleset: &[String],
) -> Result<Vec<usize>, Error> {
    let mut chosen = vec![None; categories.len()];
    for id in selected {
        let (category, item) = locate(job, categories, id)?;
        if chosen[category].replace(item).is_some() {
            let heading = &categories[category].heading;
            return Err(invalid(format!("Two choices were made for \"{heading}\"")));
        }
    }
    let open: Vec<bool> = chosen.iter().map(Option::is_none).collect();
    for id in ruleset {
        let (category, item) = locate(job, categories, id)?;
        if open[category] && chosen[category].replace(item).is_some_and(|other| other != item) {
            let heading = &categories[category].heading;
            return Err(invalid(format!("The ruleset makes two choices for \"{heading}\"")));
        }
    }
    let default = |category: &Category| {
        let first_of_best = |(at, item): &(usize, &Item)| (item.priority, std::cmp::Reverse(*at));
        category.items.iter().enumerate().max_by_key(first_of_best).map_or(0, |(at, _)| at)
    };
    let items = chosen.into_iter().zip(categories);
    Ok(items.map(|(item, category)| item.unwrap_or_else(|| default(category))).collect())
}

/// The identifiers of the chosen items.
pub(super) fn ids<'a>(categories: &'a [Category], chosen: &[usize]) -> HashSet<&'a str> {
    let id = |(category, &index): (&'a Category, &usize)| category.items.get(index);
    categories.iter().zip(chosen).filter_map(id).map(|item| item.id.as_str()).collect()
}

/// Fills in the markers of the chosen items, category by category.
pub(super) fn apply(
    job: &Job,
    text: &mut Text,
    categories: &[Category],
    chosen: &[usize],
) -> Result<(), Error> {
    for (category, &index) in categories.iter().zip(chosen) {
        let Some(item) = category.items.get(index) else { continue };
        // An item with no arguments ends the work: later categories stay as written.
        let Some((_, first)) = item.arguments.first() else {
            return Ok(());
        };
        for (name, value) in &item.arguments {
            fill(job, text, &format!("<{}:{name}>", category.tag), value)?;
        }
        fill(job, text, &format!("<{}>", category.tag), first)?;
    }
    Ok(())
}

/// Replaces the marker until it is gone, including any that the replacement brings in.
fn fill(job: &Job, text: &mut Text, marker: &str, value: &Text) -> Result<(), Error> {
    let mut from = 0;
    for round in 1.. {
        job.scan(text.len())?;
        let Some(at) = find(text.as_str(), marker, from) else { break };
        if round > MAX_EXPANSIONS || text.len() > MAX_TEXT {
            let message =
                format!("Filling in {} makes the text too large or never ends", clip(marker));
            return Err(job.files.too_large(text, at, message));
        }
        let mut value = value.clone();
        value.set_used(text.user_at(at));
        text.replace(at..at + marker.len(), &value);
        from = at.saturating_sub(marker.len() - 1);
    }
    Ok(())
}
