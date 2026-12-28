//! Puts every finished game through what authors of games use, which has to find nothing wrong.

use std::collections::BTreeMap;
use std::fmt::Write;
use std::fs;
use std::sync::Mutex;

use ludii_author::games::{self, Plan};
use ludii_author::meaning::meaning;
use ludii_author::playing::{Playing, dice};
use ludii_author::reading::{Level, Read, read};
use ludii_author::{compare, coverage, picture, scenario};
use ludii_core::budget::{Budget, CancelFlag};
use ludii_core::play::Move;
use ludii_core::text::{Library, Selection, Source};

use crate::{pack, reference, suite};

/// The work for each step of a game.
const WORK: u64 = 2_000_000_000;
/// The engine reads no files that are longer than this, but some games written out are.
const LONGEST: usize = 1_000_000;
/// The turns of a random game whose positions are set anew.
const TURNS: usize = 30;
/// The most moves that are played after a position was set, to give it a past.
const LAST: usize = 3;

/// Reads, describes, plays and draws every game, and compares it with its own text written out. Lists
/// the rules that never came into effect.
pub(crate) fn run(wanted: &[&str]) -> Result<bool, String> {
    let (library, texts) = library()?;
    let is_wanted = |name: &&String| wanted.is_empty() || wanted.iter().any(|w| name.contains(w));
    let names: Vec<&String> = texts.keys().filter(is_wanted).collect();
    let unused = Mutex::new(BTreeMap::new());
    let passed = suite::run("author", &names, ToString::to_string, |name| {
        let game = open(name, &texts[*name], &library)?;
        let budget = Budget::new(WORK, CancelFlag::new());
        meaning(&game, &budget).map_err(|e| e.to_string())?;
        let start = scenario::arrive(&game.loaded, "", &budget)?;
        let scene = picture::scene(&game.loaded, &start);
        if picture::svg(&scene).len() < 200 || picture::png(&scene).len() < 200 {
            return Err("there is no picture".to_owned());
        }
        let plan = Plan { random: 2, computer: 0, seed: 1, work: 80_000_000 };
        games::at_random(&game.loaded, plan);
        let found = coverage::unused(&game, name);
        unused.lock().map_err(|e| e.to_string())?.insert((*name).clone(), found);
        if game.loaded.game.has_rounds() || game.text.game.as_str().len() > LONGEST {
            return Ok(());
        }
        // The text with every definition filled in is the same game in other words.
        let again = open(name, game.text.game.as_str(), &library)?;
        let settings = compare::Settings { games: 2, work: 200_000_000, ..Default::default() };
        let found = compare::compare(&game.loaded, &again.loaded, &settings)?;
        if found.difference.is_none() { Ok(()) } else { Err(found.to_string()) }
    })?;
    let mut lines = String::new();
    for (name, unused) in unused.into_inner().map_err(|e| e.to_string())? {
        for one in unused {
            let _ = writeln!(lines, "{name}\t{}", one.to_string().replace(['\n', '\t'], " "));
        }
    }
    fs::write(reference::root().join("target/author-unused.tsv"), lines)
        .map_err(|e| e.to_string())?;
    Ok(passed)
}

/// Counts the fewest arguments that any finished game gives to each ready-made definition, and
/// compares that with what the checker knows. With `accept` it is written down anew.
pub(crate) fn arguments(accept: bool) -> Result<bool, String> {
    let (library, texts) = library()?;
    let names: Vec<&String> = texts.keys().collect();
    let results = suite::map(&names, |name| Ok(open(name, &texts[*name], &library)?.text))?;
    let shared: BTreeMap<&str, usize> =
        library.definitions().map(|found| (found.name, found.takes)).collect();
    let mut fewest: BTreeMap<String, usize> = BTreeMap::new();
    for text in results {
        // A game can have a definition of its own with the same name.
        let text = text?;
        for call in text.uses().filter(|call| shared.get(&*call.name) == Some(&call.taken)) {
            let given = fewest.entry(call.name).or_insert(usize::MAX);
            *given = call.given.min(*given);
        }
    }
    let mut table = String::from(
        "# The fewest arguments that a finished game of Ludii gives to a ready-made definition.\n\
         # Written by 'ludii check author arguments accept', do not edit.\n",
    );
    for (name, given) in fewest.iter().filter(|(_, given)| **given > 0) {
        let _ = writeln!(table, "{name}\t{given}");
    }
    let file = reference::root().join("crates/ludii-author/data/arguments.tsv");
    if accept {
        fs::write(&file, &table).map_err(|e| e.to_string())?;
    }
    let is_same = fs::read_to_string(&file).unwrap_or_default() == table;
    println!(
        "arguments: {} definitions, {}",
        fewest.len(),
        if is_same { "same" } else { "differ" }
    );
    Ok(is_same)
}

/// Sets positions of random games anew, piece by piece, and compares the legal moves with those of the
/// game. A set position has no past, so some games agree only if their last moves are played too.
pub(crate) fn positions() -> Result<bool, String> {
    let (library, texts) = library()?;
    let names: Vec<&String> = texts.keys().collect();
    let results = suite::map(&names, |name| {
        let game = open(name, &texts[*name], &library)?;
        if game.loaded.game.has_rounds() {
            return Ok(Set::Skipped("is a match"));
        }
        let (mut playing, mut luck) = (start(&game)?, dice(5));
        // The last positions, each with the move that was played there.
        let mut past: Vec<(Playing<'_>, String)> = vec![];
        let mut most = 0;
        for turn in 1..=TURNS {
            let budget = Budget::new(WORK / 10, CancelFlag::new());
            if playing.legal().is_empty() || playing.is_together() {
                break;
            }
            let choice = Playing::pick(&mut luck, playing.legal().len());
            past.push((playing.clone(), words(&playing.legal()[choice])));
            if past.len() > LAST {
                past.remove(0);
            }
            playing.make(&[choice], &budget).map_err(|e| e.to_string())?;
            if playing.trial.is_over() {
                break;
            }
            if turn % 5 != 0 {
                continue;
            }
            if !playing.thrown().is_empty() {
                return Ok(Set::Skipped("has dice"));
            }
            let agrees = |last: usize| {
                let played = &past[past.len() - last..];
                let from = played.first().map_or(&playing, |(before, _)| before);
                let steps = scenario::setup(from);
                let mut set = scenario::arrive(&game.loaded, &steps.join("; "), &budget)?;
                for (_, wanted) in played {
                    let choice = set.legal().iter().position(|m| words(m) == *wanted);
                    let Some(choice) = choice.filter(|_| !set.trial.is_over()) else {
                        return Ok(false);
                    };
                    set.make(&[choice], &budget).map_err(|e| e.to_string())?;
                }
                Ok::<_, String>(!set.trial.is_over() && moves(&set) == moves(&playing))
            };
            let mut found = None;
            for last in 0..=past.len() {
                match agrees(last) {
                    Ok(true) => {
                        found = Some(last);
                        break;
                    }
                    Ok(false) => {}
                    Err(error) => return Ok(Set::Refused(error)),
                }
            }
            match found {
                Some(last) => most = most.max(last),
                None => return Ok(Set::Differs(turn)),
            }
        }
        Ok(Set::Same(most))
    })?;
    let (mut lines, mut counts) = (String::new(), BTreeMap::<&str, usize>::new());
    for (name, result) in names.iter().zip(results) {
        let set = result.unwrap_or_else(Set::Refused);
        let (kind, detail) = match set {
            Set::Same(0) => ("same", String::new()),
            Set::Same(last) => ("same with last moves", last.to_string()),
            Set::Differs(turn) => ("differs", format!("after turn {turn}")),
            Set::Refused(why) => ("refused", why.replace(['\n', '\t'], " ")),
            Set::Skipped(why) => ("skipped", why.to_owned()),
        };
        *counts.entry(kind).or_default() += 1;
        let _ = writeln!(lines, "{kind}\t{name}\t{detail}");
    }
    let file = reference::root().join("target/author-positions.tsv");
    fs::write(&file, lines).map_err(|e| e.to_string())?;
    println!("positions: {counts:?}, listed in {}", file.display());
    Ok(true)
}

/// How a position that was set piece by piece compares with the one of the game.
enum Set {
    /// If so many of the last moves are played.
    Same(usize),
    /// After so many turns.
    Differs(usize),
    Refused(String),
    Skipped(&'static str),
}

fn start(game: &Read) -> Result<Playing<'_>, String> {
    let budget = Budget::new(WORK, CancelFlag::new());
    Playing::start(&game.loaded, dice(1), &budget).map_err(|e| e.to_string())
}

/// The legal moves without what makes them only easier to show.
fn moves(playing: &Playing<'_>) -> Vec<String> {
    let mut moves: Vec<String> = playing.legal().iter().map(words).collect();
    moves.sort_unstable();
    moves
}

fn words(m: &Move) -> String {
    format!("{:?} {:?}", m.actions, m.mover)
}

/// The ready-made definitions and all games, which the matches among them need, and the text of each
/// game by its name.
fn library() -> Result<(Library, BTreeMap<String, String>), String> {
    let mut library = pack::library()?;
    let mut texts = BTreeMap::new();
    for name in reference::games()? {
        let text = reference::read(&reference::root().join(format!("games/lud/{name}.lud")))?;
        library.add_game(&name, &text);
        texts.insert(name, text);
    }
    Ok((library, texts))
}

fn open(name: &str, text: &str, library: &Library) -> Result<Read, String> {
    let budget = Budget::new(WORK, CancelFlag::new());
    let reading = read(Source { name, text }, &Selection::default(), library, &budget);
    let mut errors = reading.findings.iter().filter(|finding| finding.level == Level::Error);
    match (errors.next(), reading.game) {
        (Some(error), _) => Err(error.to_string()),
        (None, Some(game)) => Ok(game),
        (None, None) => Err("it cannot be read, and nothing says why".to_owned()),
    }
}
