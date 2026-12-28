//! `ludii endings find`: looks for the missing endings and writes each line of play that is found,
//! with the jobs that let Java make it.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use ludii_core::text::Library;

use super::play::Play;
use super::table::Table;
use super::ways::{Attempt, WAYS, Way};
use super::{Need, kept};
use crate::{pack, reference, suite};

/// How long a game is searched on for a shorter line after the first find, at least.
const SHORTENING: Duration = Duration::from_secs(10);

struct Found {
    play: Play,
    way: Way,
}

/// What the search of one game came to.
struct Search {
    found: Option<Found>,
    /// How many lines each way has played.
    tried: [u64; WAYS.len()],
}

/// The shortest line that any way finds in this time.
fn search(table: &Table, time: Duration, round: u64) -> Result<Search, String> {
    let began = Instant::now();
    let mut until = began + time;
    let mut spent = [Duration::ZERO; WAYS.len()];
    let mut result = Search { found: None, tried: [0; WAYS.len()] };
    let mut number = round << 32;
    let ways: Vec<usize> = (0..WAYS.len()).filter(|&at| WAYS[at].suits(table)).collect();
    while Instant::now() < until {
        // The way that has had the smallest part of its share goes next, the cheaper one first.
        let owed = |&at: &usize| spent[at].as_secs_f64() / WAYS[at].share();
        let Some(&at) = ways.iter().min_by(|a, b| owed(a).total_cmp(&owed(b))) else { break };
        number += 1;
        let cap = result.found.as_ref().map_or(usize::MAX, |found| found.play.turns.len());
        // No way takes all the time at once, so that the others get their turn.
        let slice = Instant::now() + (time / 8).max(Duration::from_secs(1));
        let attempt = Attempt { table, way: WAYS[at], number, cap, until: slice.min(until) };
        let start = Instant::now();
        let ended = attempt.run();
        spent[at] += start.elapsed();
        result.tried[at] += 1;
        let Some(node) = ended else { continue };
        let play = table.play(&node)?;
        if result.found.is_none() {
            let more = (began.elapsed() * 2).max(SHORTENING);
            until = until.min(Instant::now() + more);
        }
        result.found = Some(Found { play, way: WAYS[at] });
    }
    Ok(result)
}

/// Searches one game and writes what it finds. Gives a line for the report.
fn one(
    game: &str,
    out: &Path,
    time: Duration,
    round: u64,
    library: &Library,
) -> Result<String, String> {
    let table = Table::of(game, library)?;
    let began = Instant::now();
    let Search { found, tried } = search(&table, time, round)?;
    let tries: Vec<String> =
        WAYS.iter().zip(tried).map(|(way, n)| format!("{} {n}", way.name())).collect();
    let tries = format!("{} in {} s", tries.join(", "), began.elapsed().as_secs());
    let Some(Found { play, way }) = found else {
        return Ok(format!("{game}\tnot found\t{tries}"));
    };
    kept::offer(&out.join(game).join("default.txt"), &play)?;
    let (turns, winner, how) = (play.turns.len(), play.end.winner, &play.end.how);
    Ok(format!("{game}\t{turns} turns, winner {winner}, {how}, by {}\t{tries}", way.name()))
}

/// Searches the games that miss an ending and have one of these texts in their name, each for so
/// many seconds. `round` picks other dice and choices for another go.
pub(crate) fn find(out: &str, seconds: &str, round: &str, wanted: &[&str]) -> Result<bool, String> {
    let number = |text: &str| text.parse::<u64>().map_err(|_| format!("{text} is not a number"));
    let (time, round) = (Duration::from_secs(number(seconds)?), number(round)?);
    let out = std::path::absolute(PathBuf::from(out)).map_err(|e| e.to_string())?;
    let mut games = reference::games()?;
    games.retain(|game| wanted.iter().any(|text| game.contains(text)));
    games.retain(|game| matches!(Need::of(game), Ok(Some(Need::Winner | Need::NaturalEnd))));
    // What this folder or the repository has already needs no new search.
    games.retain(|game| !kept::has_play(&out, game) && !kept::is_kept(game));
    let library = pack::library()?;
    let results = suite::map(&games, |game| {
        let line = one(game, &out, time, round, &library);
        let line = line.unwrap_or_else(|problem| format!("{game}\tproblem\t{problem}"));
        println!("{line}");
        Ok(line)
    })?;
    let found =
        results.iter().filter(|line| line.as_ref().is_ok_and(|line| line.contains(" turns, ")));
    println!("endings: {} of {} found", found.count(), games.len());
    kept::write_jobs(&out, &out).map(|()| true)
}
