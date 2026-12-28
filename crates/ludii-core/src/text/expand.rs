//! The steps of expansion, in Java's order.

use std::collections::HashSet;

use super::files::{Job, invalid};
use super::library::Library;
use super::menu::read_menu;
use super::scan::{find, matching_bracket, trimmed};
use super::tracked::Text;
use super::{Expanded, ExpandedText, Selection, Source, job};
use super::{balance, defines, metadata, options, rewrite, rulesets, tokens};
use crate::budget::Budget;
use crate::error::{Error, ErrorKind, Stage};
use crate::spelling::nearest;

/// Turns an author's file into the full text of one game and of its metadata, for one selection.
pub fn expand(
    source: Source,
    selection: &Selection,
    library: &Library,
    budget: &Budget,
) -> Result<Expanded, Error> {
    let (expanded, unknown) = expand_anyway(source, selection, library, budget)?;
    unknown.into_iter().next().map_or(Ok(expanded), Err)
}

/// Does the same, but leaves calls of definitions that do not exist where they are. Says what is
/// wrong with each of them.
pub fn expand_anyway(
    source: Source,
    selection: &Selection,
    library: &Library,
    budget: &Budget,
) -> Result<(Expanded, Vec<Error>), Error> {
    let (job, loaded) = job(source, library.files(), budget)?;
    let bare = rewrite::remove_comments(&job, &loaded)?;
    check_source(&job, &loaded, &bare)?;
    let expanded = expand_bare(&job, bare.clone(), selection, library);
    expanded.map_err(|error| balance::or_bracket(&job, &bare, error))
}

/// Expands a text without comments.
fn expand_bare(
    job: &Job,
    mut text: Text,
    selection: &Selection,
    library: &Library,
) -> Result<(Expanded, Vec<Error>), Error> {
    let asked = ruleset_options(job, selection, &text)?;
    let categories = options::extract(job, &mut text)?;
    let chosen = options::choose(job, &categories, &selection.options, &asked)?;
    options::apply(job, &mut text, &categories, &chosen)?;
    let rulesets = rulesets::extract(job, &mut text)?;

    defines::expand(job, library, &mut text)?;
    text = rewrite::remove_comments(job, &text)?;
    text = rewrite::number_ranges(job, &text)?;
    text = rewrite::site_ranges(job, &text)?;

    let mut metadata = Text::default();
    if let Some(start) = find(text.as_str(), "(metadata", 0) {
        let end = matching_bracket(text.as_str(), start, true)
            .ok_or_else(|| balance::unpaired(job, &text, start, "(metadata is never closed"))?;
        metadata = text.slice(start..end + 1);
        text.remove(start..end + 1);

        let mut in_force = options::ids(&categories, &chosen);
        let ruleset = selection.ruleset.or_else(|| rulesets::matching(&rulesets, &in_force));
        in_force.extend(ruleset.and_then(|index| rulesets.get(index)?.name.as_deref()));
        let items = categories.iter().flat_map(|c| &c.items).map(|item| item.id.as_str());
        let offered: HashSet<&str> =
            items.chain(rulesets.iter().filter_map(|r| r.name.as_deref())).collect();
        metadata::filter(job, &mut metadata, &offered, &in_force)?;
    }

    text = rewrite::clean_up(job, &text)?;
    rewrite::double_brackets(job, &mut text)?;
    // A file may hold metadata alone.
    if trimmed(text.as_str()).is_empty() {
        text = metadata.clone();
    }
    let game = tokens::format(job, &text)?;
    balance::check(job, &game)?;

    let mapped = |text| ExpandedText { text, files: job.files.clone() };
    let metadata = (metadata.len() > 0).then(|| mapped(metadata));
    let unknown = unknown_definitions(job, library);
    let uses = job.noted.take().uses;
    Ok((Expanded { game: mapped(game), metadata, uses }, unknown))
}

/// What is wrong with the calls that name no definition.
fn unknown_definitions(job: &Job, library: &Library) -> Vec<Error> {
    let noted = job.noted.borrow();
    let shared = library.definitions().map(|definition| definition.name);
    let known: Vec<&str> =
        noted.own.iter().map(|name| name.trim_matches('"')).chain(shared).collect();
    let error = |(name, at): &(String, _)| {
        let near = nearest(name, known.iter().copied());
        let hint = near.map_or(String::new(), |near| format!(". Did you mean \"{near}\"?"));
        let message = format!("There is no definition called \"{name}\"{hint}");
        let kind = ErrorKind::MissingResource { name: name.clone() };
        Error::new(kind, Stage::Expanding, message).at(job.files.location(*at))
    };
    noted.unknown.iter().map(error).collect()
}

/// The checks Java makes on the file as written.
fn check_source(job: &Job, loaded: &Text, bare: &Text) -> Result<(), Error> {
    let end = find(bare.as_str(), "(metadata", 0).unwrap_or(bare.len());
    balance::check(job, &bare.slice(0..end))?;

    // Java fills in a game with `[...]` gaps by guessing, which is not part of this version.
    let string = loaded.as_str();
    let Some(start) = find(string, "(game", 0) else { return Ok(()) };
    let Some(end) = matching_bracket(string, start, true) else { return Ok(()) };
    let game = rewrite::remove_comments(job, &loaded.slice(start..end + 1))?;
    match (find(game.as_str(), "[", 0), game.as_str().contains(']')) {
        (Some(gap), true) => {
            let kind = ErrorKind::Unsupported { feature: "reconstruction".to_owned() };
            let message = "Games with [...] gaps to be reconstructed are not supported";
            Err(job.files.problem(kind, &game, gap, message))
        }
        _ => Ok(()),
    }
}

/// The options of the selected ruleset, which are those it has when read with the default choices.
fn ruleset_options(job: &Job, selection: &Selection, bare: &Text) -> Result<Vec<String>, Error> {
    let Some(index) = selection.ruleset else { return Ok(vec![]) };
    let ruleset = read_menu(job, bare.clone())?.rulesets.into_iter().nth(index);
    let ruleset = ruleset.ok_or_else(|| invalid("This game has no such ruleset"))?;
    if ruleset.name.is_empty() {
        return Err(invalid("This ruleset is badly written and cannot be used"));
    }
    Ok(ruleset.options)
}
