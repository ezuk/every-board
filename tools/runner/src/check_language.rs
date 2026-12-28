//! Matches the expanded text of every game and compares the call trees with Java's.
//!
//! [`check`] covers the default choice of each game, from the expanded text that Java wrote, and
//! shows where a difference starts. [`check_choices`] covers every choice in `calls.tsv`, which
//! holds only digests, from the text that we expand.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use ludii_core::budget::{Budget, CancelFlag};
use ludii_core::language::{Problem, java_record_of_game, match_metadata};
use ludii_core::text::Library;

use crate::{pack, reference, suite, tree};

/// Far more work than any game needs, so that a runaway search fails instead of hanging.
const WORK: u64 = 1 << 30;

/// How many of the slowest games to list.
const SLOWEST: usize = 20;

/// What `tools/oracle/CallTrees.java` puts between the game and its metadata.
const DIVIDER: &str = "\n=====\n";

/// The two call trees of one choice as text.
struct Trees {
    game: String,
    metadata: String,
}

/// Matches both expanded texts and writes their trees as Java's tool does.
fn trees(game: &str, metadata: &str) -> Result<Trees, String> {
    let budget = Budget::new(WORK, CancelFlag::new());
    let place = |text: &str, problem: Problem| {
        let start = (problem.span().start as usize).min(text.len());
        let near: String = text.get(start..).unwrap_or_default().chars().take(100).collect();
        format!("{problem} at byte {start}: {}", near.escape_debug())
    };
    let call = java_record_of_game(game, &budget).map_err(|p| place(game, p))?;
    let found = match_metadata(metadata, &budget).map_err(|p| place(metadata, p))?;
    Ok(Trees {
        game: tree::write(&call),
        metadata: found.map_or_else(|| "-".to_owned(), |call| tree::write(&call)),
    })
}

fn compare(ours: &str, java: &str, what: &str) -> Result<(), String> {
    if ours == java { Ok(()) } else { Err(format!("{what} {}", suite::difference(ours, java))) }
}

/// Checks the choices of every game whose name holds one of some texts, or of all games without any.
pub(crate) fn check_choices(wanted: &[&str]) -> Result<bool, String> {
    let library = pack::library_as_java()?;
    let mut rows = reference::rows(&reference::oracle("calls.tsv"))?;
    let named = |game: &String| wanted.is_empty() || wanted.iter().any(|text| game.contains(text));
    rows.retain(|row| row.first().is_some_and(named));
    let title = |row: &Vec<String>| row.iter().take(2).cloned().collect::<Vec<_>>().join(", ");
    suite::run("language-choices", &rows, title, |row| check_choice(row, &library))
}

/// Compares the trees of one choice with the digests of Java's.
fn check_choice(row: &[String], library: &Library) -> Result<(), String> {
    let [game, choice, java @ ..] = row else { return Err("a short row".into()) };
    let [game_tree, metadata_tree, ..] = java else {
        return Err(format!("Java did not compile it: {}", java.join(" ")));
    };
    let text = pack::load(game, |menu| pack::selection(menu, choice), library)?.reading.text;
    let metadata = text.metadata.as_ref().map_or("", |metadata| metadata.as_str());
    let ours = trees(text.game.as_str(), metadata)?;
    for (what, ours, java) in
        [("game", &ours.game, game_tree), ("metadata", &ours.metadata, metadata_tree)]
    {
        if reference::digest(ours.as_bytes()) != *java {
            return Err(format!("the {what} tree differs"));
        }
    }
    Ok(())
}

/// Checks the default choice of every game.
pub(crate) fn check() -> Result<bool, String> {
    let games = reference::games()?;
    let times = Mutex::new(Vec::<(Duration, usize, String)>::new());
    let passed = suite::run("language", &games, Clone::clone, |game| {
        let expanded = reference::read(&reference::oracle(&format!("expanded/{game}.txt")))?;
        let java = reference::read(&reference::oracle(&format!("calls/{game}.txt")))?;
        let (text, metadata) = expanded.split_once(DIVIDER).ok_or("no divider in expanded text")?;
        let metadata = metadata.strip_suffix('\n').unwrap_or(metadata);
        let metadata = if metadata == "-" { "" } else { metadata };
        let started = Instant::now();
        let ours = trees(text, metadata)?;
        let taken = started.elapsed();
        times.lock().map_err(|e| e.to_string())?.push((taken, expanded.len(), game.clone()));
        let lines: Vec<_> = java.lines().collect();
        let [java_game, java_metadata] = lines[..] else {
            return Err(format!("Java's trees take {} lines, not 2", lines.len()));
        };
        compare(&ours.game, java_game, "game")?;
        compare(&ours.metadata, java_metadata, "metadata")
    })?;
    report(times.into_inner().map_err(|e| e.to_string())?);
    Ok(passed)
}

/// Prints how long matching took, including writing the trees.
fn report(mut times: Vec<(Duration, usize, String)>) {
    times.sort_unstable_by(|a, b| b.cmp(a));
    let Some((median, ..)) = times.get(times.len() / 2) else { return };
    let total: Duration = times.iter().map(|(time, ..)| *time).sum();
    println!("matched {} games in {total:.1?}, median {median:.2?}", times.len());
    for (time, bytes, game) in times.iter().take(SLOWEST) {
        println!("  {time:>9.2?} {:>6} KB  {game}", bytes / 1024);
    }
}
