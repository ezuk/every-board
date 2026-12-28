//! `ludii endings whole`: comes to every position of a small game without chance, to show which
//! endings it can have at all. It writes lines that together make every move of every position, so
//! that Java can play them as well.

use std::collections::{BTreeMap, HashSet};
use std::path::PathBuf;

use ludii_core::play::notation;
use ludii_core::text::Library;

use super::kept;
use super::play::job;
use super::table::{Node, Table};
use crate::{pack, position, reference, replay::ending_name};

/// The most positions that a check looks at on its own.
const MOST: usize = 100_000;

/// The fields of a position that only say how long the game has gone on.
const CLOCKS: [&str; 3] = ["counter", "numTurn", "numTurnSamePlayer"];

/// The ends of the lines that together make every move of every position.
struct Lines {
    positions: usize,
    /// Those where the game is over.
    over: Vec<Node>,
    /// Those that come back to a position of another line.
    back: Vec<Node>,
}

/// Tells one position from another by all that Java records of it, apart from the clocks, and by the
/// legal moves.
fn key(table: &Table, node: &Node) -> String {
    let mut text = String::new();
    for (name, value) in position::fields(&table.game, &node.trial) {
        if !CLOCKS.contains(&name) {
            text += &format!("{name}={value}\n");
        }
    }
    for legal in node.trial.legal() {
        text += &notation::write_move(legal);
    }
    reference::digest(text.as_bytes())
}

/// Makes every move of every position once. Gives up past `most` positions.
fn walk(table: &Table, most: usize) -> Result<Lines, String> {
    let start = table.start([0; 8])?;
    let dice = start.dice();
    let mut seen = HashSet::new();
    let (mut lines, mut open) = (Lines { positions: 0, over: vec![], back: vec![] }, vec![start]);
    while let Some(node) = open.pop() {
        if node.dice() != dice {
            return Err("the game uses chance".into());
        }
        if node.trial.is_over() {
            lines.over.push(node);
            continue;
        }
        if !seen.insert(key(table, &node)) {
            lines.back.push(node);
            continue;
        }
        if seen.len() > most {
            return Err(format!("more than {most} positions"));
        }
        if table.is_together(&node) {
            return Err("the players move at once".into());
        }
        for choice in 0..node.trial.legal().len() {
            let next = table.after(&node, vec![choice]);
            open.push(next.ok_or("a legal move cannot be made")?);
        }
    }
    lines.positions = seen.len();
    Ok(lines)
}

/// Checks that no position of a small game leads to the ending that its recordings miss.
pub(super) fn cannot_happen(game: &str, library: &Library) -> Result<(), String> {
    let table = Table::of(game, library)?;
    match walk(&table, MOST)?.over.iter().any(|end| table.is_met(end)) {
        true => Err("a line of play has the ending that is said not to happen".into()),
        false => Ok(()),
    }
}

/// Comes to every position of one game, if it has no more than `most`, prints how it can end, and
/// writes into `out` the jobs that let Java make every move of every position.
pub(crate) fn whole(game: &str, most: &str, out: &str) -> Result<bool, String> {
    let most = most.parse().map_err(|_| format!("{most} is not a number"))?;
    let out = std::path::absolute(PathBuf::from(out)).map_err(|e| e.to_string())?;
    let table = Table::of(game, &pack::library()?)?;
    let lines = walk(&table, most)?;
    let mut ends = BTreeMap::<(i32, &str), u64>::new();
    for node in &lines.over {
        let outcome = node.trial.standing().outcome.ok_or("over without an outcome")?;
        *ends.entry((outcome.winner, ending_name(outcome.ending))).or_default() += 1;
    }
    for ((winner, how), lines) in ends {
        println!("winner {winner}, {how}: {lines} lines");
    }
    println!("{} lines come back to a position of another", lines.back.len());
    println!("{} positions in all", lines.positions);
    let jobs = lines.over.iter().chain(&lines.back).enumerate().map(|(number, node)| {
        let trace = out.join(game).join(format!("{number}.jsonl"));
        job(game, "default", [0; 8], &node.choices(), &trace)
    });
    kept::write(&out.join("jobs.tsv"), &jobs.collect::<String>()).map(|()| true)
}
