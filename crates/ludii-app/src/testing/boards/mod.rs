//! The digest of a board as `fixtures/boards.tsv` holds it: one hash over the hashes of every
//! section of Java's dump of the board, containers and components.

mod dump;

use std::collections::BTreeMap;

use ludii_core::budget::Budget;
use ludii_core::equipment::Equipment;
use ludii_core::error::{Error, ErrorKind, Stage};
use ludii_core::game::Match;
use ludii_core::text::{self, Library, Menu, Selection, Source};

use super::digest::fnv;
use crate::load::Reading;

pub use dump::{SECTIONS, section};

/// The digest of every section of a board.
pub fn digests(equipment: &Equipment) -> BTreeMap<String, String> {
    let digest = |name: &str| format!("{:016x}", fnv(&section(equipment, name)));
    SECTIONS.iter().map(|&name| (name.to_owned(), digest(name))).collect()
}

/// One digest for a whole board, from the digests of its sections.
pub fn combined(digests: &BTreeMap<String, String>) -> String {
    let joined: String = SECTIONS
        .iter()
        .map(|&name| format!("{name}={};", digests.get(name).map_or("-", String::as_str)))
        .collect();
    format!("{:016x}", fnv(&joined))
}

/// The selection that a label such as `default`, `option Board/3x3`, `options Board/3x3|Pieces/2`
/// or `ruleset Ruleset/Old` stands for.
pub fn selection(menu: &Menu, label: &str) -> Result<Selection, String> {
    let mut selection = Selection::default();
    if let Some(id) = label.strip_prefix("option ") {
        selection.options.push(id.to_owned());
    } else if let Some(ids) = label.strip_prefix("options ") {
        selection.options.extend(ids.split('|').map(str::to_owned));
    } else if let Some(name) = label.strip_prefix("ruleset ") {
        let found = menu.rulesets.iter().position(|r| r.name == name);
        selection.ruleset = Some(found.ok_or_else(|| format!("no {label} in the menu"))?);
    } else if label != "default" {
        return Err(format!("unknown choice {label}"));
    }
    Ok(selection)
}

/// A choice and the round of a match, counted from 1, as in `default (round 2)`.
fn round_of(label: &str) -> (&str, usize) {
    let round = label
        .strip_suffix(')')
        .and_then(|rest| rest.rsplit_once(" (round "))
        .and_then(|(choice, round)| Some((choice, round.parse().ok()?)));
    round.unwrap_or((label, 1))
}

/// The digest of the board of a game, with the choice written as in the second column of
/// `fixtures/boards.tsv`.
pub(crate) fn digest(
    source: Source<'_>,
    label: &str,
    library: &Library,
    budget: &Budget,
) -> Result<String, Error> {
    let wrong = |message: String| Error::new(ErrorKind::Invalid, Stage::Building, message);
    let (label, round) = round_of(label);
    let menu = text::menu(source, budget)?;
    let chosen = selection(&menu, label).map_err(wrong)?;
    let mut reading = Reading::new(source, &chosen, library, budget)?;
    let mut rounds = Match::round_names(&reading.call).into_iter();
    if rounds.len() > 0 {
        let round = rounds.nth(round.wrapping_sub(1));
        let round = round.ok_or_else(|| wrong("The match has no such round".to_owned()))?;
        reading = Reading::of_round(round, library, budget)?;
    } else if round != 1 {
        return Err(wrong("The game has no rounds".to_owned()));
    }
    let equipment = Equipment::build(&reading.call, budget)
        .map_err(|error| error.locate(|span| reading.text.game.location(span)))?;
    Ok(combined(&digests(&equipment)))
}
