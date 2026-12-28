//! `ludii check boards`: builds the board, containers and components of every game, option and
//! ruleset, and of every round of a match, and compares them with Java.
//!
//! Java's side is `boards.tsv`, written by `tools/oracle/boards.sh` with one digest for each section
//! of its dump. The quick form needs no Java: it compares one board of each distinct shape with
//! `fixtures/boards.tsv`, which `check boards accept` writes after the full check has passed.
//!
//! [`odd`] does the same for random boards that no game has.

pub(crate) mod odd;
#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;
use std::time::Instant;

use ludii_app::load::Reading;
use ludii_core::budget::{Budget, CancelFlag};
use ludii_core::equipment::Equipment;
use ludii_core::game::Match;
use ludii_core::text::Library;

use ludii_app::testing::boards::{SECTIONS, combined, digests, section};

use crate::{pack, reference, suite};

/// Far more work than any real board needs.
const WORK: u64 = 4_000_000_000;

/// One board: a game, one way of choosing its options, and for a match one of its rounds.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Key {
    game: String,
    /// `default`, `option Heading/Item` or `ruleset Heading`.
    choice: String,
    /// Counted from 1. A game that is not a match has one round.
    round: usize,
}

impl Key {
    /// Reads the choice column of the reference, where later rounds end in ` (round N)`.
    fn new(game: &str, label: &str) -> Self {
        let round = label
            .strip_suffix(')')
            .and_then(|rest| rest.rsplit_once(" (round "))
            .and_then(|(choice, round)| Some((choice, round.parse().ok()?)));
        let (choice, round) = round.unwrap_or((label, 1));
        Self { game: game.to_owned(), choice: choice.to_owned(), round }
    }

    fn label(&self) -> String {
        match self.round {
            1 => self.choice.clone(),
            n => format!("{} (round {n})", self.choice),
        }
    }

    fn title(&self) -> String {
        format!("{} [{}]", self.game, self.label())
    }
}

/// What Java wrote for one board: a digest for each section, or why it has none.
type Java = Result<BTreeMap<String, String>, String>;

/// Reads what follows the name of a board in the reference.
fn java(fields: &[String]) -> Java {
    match fields {
        [fail, why] if fail == "FAIL" => Err(format!("Java could not build it: {why}")),
        _ => Ok(fields
            .iter()
            .filter_map(|field| field.split_once('='))
            .map(|(name, digest)| (name.to_owned(), digest.to_owned()))
            .collect()),
    }
}

/// The rows of `boards.tsv`.
fn java_rows() -> Result<Vec<(Key, Java)>, String> {
    let row = |fields: Vec<String>| match &fields[..] {
        [game, label, rest @ ..] => Ok((Key::new(game, label), java(rest))),
        _ => Err(format!("a row of {} fields", fields.len())),
    };
    reference::rows(&reference::oracle("boards.tsv"))?.into_iter().map(row).collect()
}

/// Every game, and every option and ruleset that the inventory lists, as `(game, choice)`.
fn inventory() -> Result<Vec<(String, String)>, String> {
    let rows = reference::rows(&reference::root().join("fixtures/inventory.tsv"))?;
    let choice = |row: Vec<String>| match &row[..] {
        [game, kind, ..] if kind == "game" => Some((game.clone(), "default".to_owned())),
        [game, kind, label, _] => Some((game.clone(), format!("{kind} {label}"))),
        _ => None,
    };
    Ok(rows.into_iter().filter_map(choice).collect())
}

/// Builds the equipment of one board.
fn build(key: &Key, library: &Library) -> Result<Equipment, String> {
    let choose = |menu: &_| pack::selection(menu, &key.choice);
    let mut reading = pack::load(&key.game, choose, library)?.reading;
    let rounds = Match::round_names(&reading.call);
    let count = rounds.len().max(1);
    if let Some(round) = rounds.into_iter().nth(key.round.wrapping_sub(1)) {
        reading = pack::load_round(round, library)?;
    } else if key.round != 1 {
        return Err(format!("there are {count} rounds"));
    }
    equipment(&reading)
}

fn equipment(reading: &Reading) -> Result<Equipment, String> {
    let budget = Budget::new(WORK, CancelFlag::new());
    Equipment::build(&reading.call, &budget).map_err(|e| e.to_string())
}

/// The boards that each choice needs: one, or one for every round of a match.
fn expected(library: &Library) -> Result<BTreeSet<Key>, String> {
    let choices = inventory()?;
    let rounds = suite::map(&choices, |(game, choice)| {
        // Only a match has more than one, and its file says `(match`.
        let file = reference::root().join(format!("games/lud/{game}.lud"));
        if !reference::read(&file)?.contains("(match") {
            return Ok(1);
        }
        let loaded = pack::load(game, |menu| pack::selection(menu, choice), library)?;
        Ok(Match::round_names(&loaded.reading.call).len().max(1))
    })?;
    let mut keys = BTreeSet::new();
    for ((game, choice), rounds) in choices.iter().zip(rounds) {
        for round in 1..=rounds? {
            keys.insert(Key { game: game.clone(), choice: choice.clone(), round });
        }
    }
    Ok(keys)
}

/// The sections whose digests are not the expected ones.
fn differences<'a>(
    ours: &BTreeMap<String, String>,
    java: &'a BTreeMap<String, String>,
) -> Vec<&'a str> {
    let ours_only = SECTIONS.iter().filter(|&&name| !java.contains_key(name));
    let mut wrong: Vec<&str> = ours_only.copied().collect();
    wrong.extend(java.iter().filter(|(name, d)| ours.get(*name) != Some(d)).map(|(n, _)| &**n));
    wrong
}

/// Java's full dump of a board, if `Boards one` wrote it to `board-text`. In a file name, `/`
/// becomes `_`.
fn full_text(key: &Key) -> PathBuf {
    let label = key.label().replace('/', "_");
    reference::oracle(&format!("board-text/{}/{label}.txt", key.game))
}

/// The first line of a section that differs from Java's full dump.
fn first_difference(ours: &str, java: &str, section: &str) -> String {
    let mut java = java.lines().filter(|line| line.split('\t').next() == Some(section));
    let mut ours = ours.lines();
    for n in 1.. {
        match (ours.next(), java.next()) {
            (None, None) => break,
            (a, b) if a == b => {}
            (a, b) => {
                let (a, b) = (a.unwrap_or("(nothing)"), b.unwrap_or("(nothing)"));
                return format!("line {n} of {section}: {}", suite::difference(a, b));
            }
        }
    }
    format!("{section} differs, but not from the full dump given")
}

fn compare(key: &Key, java: &Java, equipment: &Equipment) -> Result<(), String> {
    let java = java.as_ref()?;
    let ours = digests(equipment);
    let wrong = differences(&ours, java);
    let Some(first) = wrong.first() else { return Ok(()) };
    let mut problem = format!("differs in {}", wrong.join(", "));
    if let Ok(text) = reference::read(&full_text(key)) {
        let ours = section(equipment, first);
        problem = format!("{problem}: {}", first_difference(&ours, &text, first));
    }
    Err(problem)
}

/// Compares every board with Java's `boards.tsv`.
pub(crate) fn check() -> Result<bool, String> {
    full(false)
}

/// The full check, and if it passes, the new fixture of the quick one.
pub(crate) fn accept() -> Result<bool, String> {
    full(true)
}

fn fixture() -> PathBuf {
    reference::root().join("fixtures/boards.tsv")
}

fn full(accept: bool) -> Result<bool, String> {
    let start = Instant::now();
    let library = pack::library()?;
    let rows = java_rows()?;
    let found: BTreeSet<&Key> = rows.iter().map(|(key, _)| key).collect();
    let expected = expected(&library)?;
    let missing: Vec<&Key> = expected.iter().filter(|key| !found.contains(key)).collect();
    for key in missing.iter().take(20) {
        println!("{}: Java has no board", key.title());
    }
    let title = |(key, _): &(Key, Java)| key.title();
    let passed = suite::run("boards", &rows, title, |(key, java)| {
        compare(key, java, &build(key, &library)?)
    })?;
    let games: BTreeSet<&str> = rows.iter().map(|(key, _)| &*key.game).collect();
    let rounds = rows.iter().filter(|(key, _)| key.round > 1).count();
    println!("games: {}, boards: {}, later rounds: {rounds}", games.len(), rows.len());
    println!("boards that Java's file lacks: {}", missing.len());
    println!("sections compared: {}", SECTIONS.join(", "));
    println!("took {:.0?}", start.elapsed());
    let passed = passed && missing.is_empty();
    if accept && passed {
        write_fixture(&rows)?;
    }
    Ok(passed)
}

/// The sections that make up the shape of a board.
const SHAPE: [&str; 4] = ["size", "cells", "vertices", "edges"];

/// Writes the first board of every distinct shape, with the digest of all its sections.
fn write_fixture(rows: &[(Key, Java)]) -> Result<(), String> {
    let mut seen = BTreeSet::new();
    let mut text = String::from(
        "# One board for each distinct shape, with Java's digest. Written by: ludii check boards accept\n",
    );
    for (key, java) in rows {
        let java = java.as_ref()?;
        if seen.insert(SHAPE.map(|name| java.get(name))) {
            text += &format!("{}\t{}\t{}\n", key.game, key.label(), combined(java));
        }
    }
    println!("distinct shapes written: {}", seen.len());
    fs::write(fixture(), text).map_err(|e| e.to_string())
}

/// Compares one board of every distinct shape, and the odd boards, with the accepted digests,
/// without Java.
pub(crate) fn quick() -> Result<bool, String> {
    let library = pack::library()?;
    let row = |fields: Vec<String>| match &fields[..] {
        [game, label, digest] => Ok((Key::new(game, label), digest.clone())),
        _ => Err(format!("a row of {} fields", fields.len())),
    };
    let rows = reference::rows(&fixture())?.into_iter().map(row);
    let rows = rows.collect::<Result<Vec<(Key, String)>, String>>()?;
    let title = |(key, _): &(Key, String)| key.title();
    let passed = suite::run("boards-quick", &rows, title, |(key, digest)| {
        if combined(&digests(&build(key, &library)?)) == *digest {
            Ok(())
        } else {
            Err("differs from the accepted board".to_owned())
        }
    })?;
    Ok(odd::quick()? && passed)
}

/// Writes our full dump of one board, to set beside the one of `Boards one`.
pub(crate) fn write_one(game: &str, label: &str, file: &str) -> Result<bool, String> {
    write(&build(&Key::new(game, label), &pack::library()?)?, file)
}

fn write(equipment: &Equipment, file: &str) -> Result<bool, String> {
    let text: String = SECTIONS.iter().map(|name| section(equipment, name)).collect();
    fs::write(file, text).map_err(|e| format!("{file}: {e}"))?;
    Ok(true)
}
