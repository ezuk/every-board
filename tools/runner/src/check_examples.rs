//! Tries the examples in the documentation of the language with the engine.
//!
//! An example in `docs/language` is an indented text below a line that says what it stands for:
//!
//! ```text
//! Examples, as moves:
//!
//!     (move Add (to (sites Empty)))
//! ```
//!
//! `Not in this version, as moves:` heads texts that the engine has to turn down because it leaves
//! something out, and `Wrong, as moves:` texts that are not in the language at all. Each text is put
//! into the small game for its kind in `tools/language/frames.lud`, which is then read, built and
//! played. A block of code of the language `lud` is a game by itself.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write;
use std::path::{Path, PathBuf};
use std::{fs, io};

use ludii_app::chance::Dice;
use ludii_app::load::metadata;
use ludii_core::budget::{Budget, CancelFlag};
use ludii_core::chance::Chance;
use ludii_core::game::{Flags, Match};
use ludii_core::language::{Arg, Call, match_metadata};
use ludii_core::play::notation;
use ludii_core::text::{Library, Selection, Source};

use crate::{pack, reference, suite};

const DOCS: &str = "docs/language";
const FRAMES: &str = "tools/language/frames.lud";
/// What stands for the example in a frame.
const HOLE: &str = "EXAMPLE";
/// How many random games are played with an example, how many turns each has, and how much work.
const GAMES: u8 = 3;
const TURNS: usize = 60;
const WORK: u64 = 50_000_000;
/// How many games are named for each part of the language.
const NAMED: usize = 3;
/// Stands for any word in the rows about a whole group of rules.
const ANY: &str = "*";

/// What should happen to an example.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Wanted {
    /// It is read, built and played.
    Works,
    /// The engine says that this version leaves something out.
    LeftOut,
    /// The engine says that it is not right.
    Wrong,
}

/// A text in the documentation.
#[derive(Debug, PartialEq, Eq)]
struct Example {
    /// The file and line.
    place: String,
    /// What it stands for, which is the name of a frame. Nothing for a whole game.
    kind: Option<String>,
    text: String,
    wanted: Wanted,
}

/// Checks every example in the documentation.
pub(crate) fn run() -> Result<bool, String> {
    let library = pack::library()?;
    let frames = frames()?;
    let mut files = vec![];
    markdown(&reference::root().join(DOCS), &mut files).map_err(|e| format!("{DOCS}: {e}"))?;
    files.sort();
    let mut examples = vec![];
    for file in &files {
        let name = file.strip_prefix(reference::root()).unwrap_or(file).to_string_lossy();
        examples.append(&mut read(&name, &reference::read(file)?)?);
    }
    let count = |wanted| examples.iter().filter(|example| example.wanted == wanted).count();
    let whole = examples.iter().filter(|example| example.kind.is_none()).count();
    println!(
        "{} files, {} examples: {} to work ({whole} whole games), {} left out, {} wrong",
        files.len(),
        examples.len(),
        count(Wanted::Works),
        count(Wanted::LeftOut),
        count(Wanted::Wrong),
    );
    let title = |example: &Example| format!("{}: {}", example.place, example.text);
    suite::run("examples", &examples, title, |example| {
        let result = outcome(example.kind.as_deref(), &example.text, &frames, &library);
        match (example.wanted, result) {
            (Wanted::Works, result) => result.map(drop),
            (Wanted::LeftOut, Err(problem)) if is_left_out(&problem) => Ok(()),
            (Wanted::LeftOut, Err(problem)) => Err(format!("wrong, not left out: {problem}")),
            (Wanted::Wrong, Err(problem)) if !is_left_out(&problem) => Ok(()),
            (Wanted::Wrong, Err(problem)) => Err(format!("left out, not wrong: {problem}")),
            (_, Ok(_)) => Err("works".into()),
        }
    })
}

/// Tries texts from a file: a JSON list of pairs of a kind and a text. Writes a JSON list of what
/// came of each: what the engine says about it, which is nothing if it works, a digest of the games
/// played with it, and the first of them: the choices of each turn and the move that was made, and the
/// ranks of the players if it ended. Two texts with the same digest led to the same choices and
/// changes.
pub(crate) fn attempt(from: &str, to: &str) -> Result<bool, String> {
    let library = pack::library()?;
    let frames = frames()?;
    let texts: Vec<(String, String)> =
        serde_json::from_str(&reference::read(Path::new(from))?).map_err(|e| e.to_string())?;
    let results = suite::map(&texts, |(kind, text)| outcome(Some(kind), text, &frames, &library))?;
    let results: Vec<_> = results
        .into_iter()
        .map(|result| match result {
            Ok(Played { digest, turns }) => (String::new(), digest, turns),
            Err(problem) => (problem, String::new(), vec![]),
        })
        .collect();
    println!("{} of {} work", results.iter().filter(|r| r.0.is_empty()).count(), results.len());
    let text = serde_json::to_string(&results).map_err(|e| e.to_string())?;
    fs::write(to, text).map_err(|e| format!("{to}: {e}"))?;
    Ok(true)
}

fn is_left_out(problem: &str) -> bool {
    problem.contains("does not support")
}

/// The small games around examples, by what an example in them stands for.
fn frames() -> Result<HashMap<String, String>, String> {
    let text = reference::read(&reference::root().join(FRAMES))?;
    let mut frames = HashMap::<String, String>::new();
    for part in text.split("\n//// ").skip(1) {
        let (title, body) = part.split_once('\n').ok_or("a frame is empty")?;
        let (name, frame) = match title.split_once(", in ") {
            None => (title, body.to_owned()),
            Some((name, outer)) => {
                let outer = frames.get(outer).ok_or_else(|| format!("{FRAMES} has no {outer}"))?;
                (name, outer.replace(HOLE, body.trim()))
            }
        };
        frames.insert(name.to_owned(), frame);
    }
    Ok(frames)
}

/// Every Markdown file in a folder and the folders in it.
fn markdown(folder: &Path, found: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        if path.is_dir() {
            markdown(&path, found)?;
        } else if path.extension().is_some_and(|extension| extension == "md") {
            found.push(path);
        }
    }
    Ok(())
}

/// The examples in one file.
fn read(file: &str, text: &str) -> Result<Vec<Example>, String> {
    let mut examples = vec![];
    let mut heading = None;
    let mut lines = text.lines().enumerate();
    while let Some((number, line)) = lines.next() {
        let place = format!("{file}:{}", number + 1);
        if let Some(language) = line.strip_prefix("```") {
            let block: Vec<&str> =
                lines.by_ref().map(|(_, line)| line).take_while(|line| *line != "```").collect();
            let text = block.join("\n");
            if language == "lud" {
                examples.push(Example { place, kind: None, text, wanted: Wanted::Works });
            } else if text.contains("(game \"") {
                return Err(format!("{place}: a game has to be in a block of `lud`"));
            }
        } else if let Some(found) = heading_of(line) {
            heading = Some(found);
        } else if let Some(first) = line.strip_prefix("    ")
            && let Some((wanted, kind)) = &heading
        {
            let mut text = first.to_owned();
            while open(&text) > 0 {
                let (_, line) = lines.next().ok_or_else(|| format!("{place}: is not closed"))?;
                text.push('\n');
                text.push_str(line.trim_start());
            }
            examples.push(Example { place, kind: Some(kind.clone()), text, wanted: *wanted });
        } else if !line.trim().is_empty() {
            heading = None;
        }
    }
    Ok(examples)
}

/// What the texts below a line are, if it is a heading of examples.
fn heading_of(line: &str) -> Option<(Wanted, String)> {
    let (title, kind) = line.strip_suffix(':')?.split_once(", as ")?;
    let wanted = match title {
        "Example" | "Examples" => Wanted::Works,
        "Not in this version" => Wanted::LeftOut,
        "Wrong" => Wanted::Wrong,
        _ => return None,
    };
    Some((wanted, kind.to_owned()))
}

/// How many brackets are still open at the end of a text.
fn open(text: &str) -> i32 {
    let mut depth = 0;
    let mut quoted = false;
    for c in text.chars() {
        match c {
            '"' => quoted = !quoted,
            '(' | '{' if !quoted => depth += 1,
            ')' | '}' if !quoted => depth -= 1,
            _ => {}
        }
    }
    depth
}

/// What came of the games with an example.
struct Played {
    /// A digest of every choice and change.
    digest: String,
    /// The choices and moves of the first game, and the ranks at its end.
    turns: Vec<String>,
}

/// Reads, builds and plays a text in the frame of its kind.
fn outcome(
    kind: Option<&str>,
    text: &str,
    frames: &HashMap<String, String>,
    library: &Library,
) -> Result<Played, String> {
    let text = match kind {
        None => text.to_owned(),
        Some(kind) => {
            let frame = frames.get(kind).ok_or_else(|| format!("{FRAMES} has no {kind}"))?;
            frame.replace(HOLE, text)
        }
    };
    let source = Source { name: "example", text: &text };
    let loaded = pack::load_text(source, |_| Ok(Selection::default()), library)?;
    if let Some(metadata) = &loaded.reading.text.metadata {
        match_metadata(metadata.as_str(), &Budget::unlimited()).map_err(|e| e.to_string())?;
    }
    let game = pack::build_match(&loaded, library)?;
    let mut games = vec![vec![]; GAMES.into()];
    for (number, turns) in (0..).zip(&mut games) {
        play(&game, number, turns)?;
    }
    let digest = reference::digest(games.concat().concat().as_bytes());
    let turns = games.swap_remove(0);
    Ok(Played { digest, turns })
}

/// Plays some turns with random moves, and writes down the choices of each and what was done.
fn play(game: &Match, number: u8, turns: &mut Vec<String>) -> Result<(), String> {
    let budget = Budget::new(WORK, CancelFlag::new());
    let (mut dice, mut hand) = (Dice::new([number; 32]), Dice::new([number ^ 0x55; 32]));
    let mut trial = game.start(&mut dice, &budget).map_err(|e| e.to_string())?;
    for _ in 0..TURNS {
        if trial.is_over() || trial.legal().is_empty() {
            turns.push(format!("{:?}", trial.standing().ranks));
            break;
        }
        let standing = &trial.play().standing;
        let together = game.game(&trial).flags.has(Flags::SIMULTANEOUS) && standing.any_active();
        let movers: Vec<Option<i32>> = match together {
            true => standing.active_players().map(Some).collect(),
            false => vec![None],
        };
        turns.push(trial.legal().iter().map(notation::write_move).collect());
        let mut choices = vec![];
        for mover in movers {
            let legal = trial.legal().iter().enumerate();
            let theirs = legal.filter(|(_, m)| mover.is_none_or(|mover| m.mover == mover));
            let theirs: Vec<usize> = theirs.map(|(at, _)| at).collect();
            let bound = u32::try_from(theirs.len()).map_err(|e| e.to_string())?;
            if bound > 0 {
                choices.push(theirs[hand.below(bound) as usize]);
            }
        }
        let made = match choices[..] {
            [choice] => game.apply(&mut trial, choice, &mut dice, &budget),
            _ => game.apply_together(&mut trial, &choices, &mut dice, &budget),
        };
        let made = made.map_err(|e| format!("while playing: {e}"))?;
        turns.push(notation::write_move(&made));
    }
    Ok(())
}

/// A part of the language as games use it: the class, the word that says which rule of a group it is,
/// the number of the form, and the number of an argument that is given.
type Part = (&'static str, &'static str, Option<usize>, Option<usize>);

/// The games that use a part.
#[derive(Default)]
struct Users<'a> {
    /// The length and name of each that uses it by default.
    by_default: Vec<(usize, &'a str)>,
    /// How many use it only with an option or ruleset.
    chosen: usize,
}

/// Writes which games use which rules of the language, their forms and arguments. The rows hold the
/// class, the word, the form, the argument, how many games use it, how many more use it only with an
/// option or ruleset, and for a whole rule the shortest games that use it.
pub(crate) fn usage(file: &str) -> Result<bool, String> {
    let library = pack::library()?;
    let mut choices: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for row in reference::rows(&reference::root().join("fixtures/inventory.tsv"))? {
        let [game, kind, label, ..] = &row[..] else { return Err("a short row".into()) };
        let choices = choices.entry(game.clone()).or_insert_with(|| vec!["default".into()]);
        if kind != "game" {
            choices.push(format!("{kind} {label}"));
        }
    }
    let games: Vec<_> = choices.into_iter().collect();
    let used = suite::map(&games, |(game, choices)| {
        let mut length = 0;
        let mut parts = [BTreeSet::<Part>::new(), BTreeSet::new()];
        for (number, choice) in choices.iter().enumerate() {
            let loaded = pack::load(game, |menu| pack::selection(menu, choice), &library)?;
            let parts = &mut parts[number.min(1)];
            collect(&loaded.reading.call, parts);
            if let Some(metadata) = metadata(&loaded.reading.text, &Budget::unlimited()) {
                collect(&metadata, parts);
            }
            if number == 0 {
                length = loaded.reading.text.game.as_str().len();
            }
        }
        Ok((length, parts))
    })?;
    let mut found: BTreeMap<Part, Users> = BTreeMap::new();
    for (result, (game, _)) in used.into_iter().zip(&games) {
        let (length, [by_default, chosen]) = result?;
        for part in chosen.difference(&by_default) {
            found.entry(*part).or_default().chosen += 1;
        }
        for part in &by_default {
            found.entry(*part).or_default().by_default.push((length, game));
        }
    }
    let mut text = String::new();
    let number = |index: Option<usize>| index.map(|index| index.to_string()).unwrap_or_default();
    for ((class, word, form, argument), Users { mut by_default, chosen }) in found {
        by_default.sort_unstable();
        let names = if form.is_none() { shortest(&by_default) } else { String::new() };
        let (form, argument, count) = (number(form), number(argument), by_default.len());
        let _ = writeln!(text, "{class}\t{word}\t{form}\t{argument}\t{count}\t{chosen}\t{names}");
    }
    fs::write(file, text).map_err(|e| format!("{file}: {e}"))?;
    Ok(true)
}

/// The shortest games, from different folders where there are enough of them.
fn shortest(games: &[(usize, &str)]) -> String {
    let folder = |game: &str| game.rsplit_once('/').map_or("", |(folder, _)| folder).to_owned();
    let mut folders = BTreeSet::new();
    let (first, others): (Vec<_>, Vec<_>) =
        games.iter().map(|(_, game)| *game).partition(|game| folders.insert(folder(game)));
    let names: Vec<_> = first.into_iter().chain(others).take(NAMED).collect();
    names.join("|")
}

fn collect(call: &Call, parts: &mut BTreeSet<Part>) {
    call.visit(&mut |call| {
        let (class, word) = (call.class.name, call.word());
        let mut forms = call.class.constructors.iter();
        let form = forms.position(|form| std::ptr::eq(form, call.constructor));
        parts.extend([
            (class, ANY, None, None),
            (class, word, None, None),
            (class, word, form, None),
        ]);
        let given = call.args.iter().enumerate().filter(|(_, arg)| **arg != Arg::Missing);
        parts.extend(given.map(|(index, _)| (class, word, form, Some(index))));
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_examples_by_their_headings() {
        let text = "Text.\n\nExamples, as moves:\n\n    (a\n      (b \")\"))\n    c\n\n\
            Wrong, as a number:\n\n    (d)\n\nText.\n\n    (not one)\n\n```lud\n(game \"A\")\n```\n";
        let found = read("file.md", text).expect("it is well formed");
        let seen: Vec<_> = found
            .iter()
            .map(|e| (e.place.as_str(), e.kind.as_deref(), e.text.as_str(), e.wanted))
            .collect();
        assert_eq!(
            seen,
            [
                ("file.md:5", Some("moves"), "(a\n(b \")\"))", Wanted::Works),
                ("file.md:7", Some("moves"), "c", Wanted::Works),
                ("file.md:11", Some("a number"), "(d)", Wanted::Wrong),
                ("file.md:17", None, "(game \"A\")", Wanted::Works),
            ]
        );
    }

    #[test]
    fn names_the_shortest_games_of_different_folders() {
        let games = [(1, "a/one"), (2, "a/two"), (3, "b/three"), (4, "a/four")];
        assert_eq!(shortest(&games), "a/one|b/three|a/two");
    }
}
