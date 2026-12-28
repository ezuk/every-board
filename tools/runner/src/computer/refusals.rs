//! The games that the computer does not play, with the reason.

use std::fs;

use ludii_ai::can_play;

use super::build;
use crate::{pack, reference, suite};

const FILE: &str = "fixtures/no-computer.tsv";
const HEAD: &str = "# Games for people only, and why. Written by: ludii opponents accept\n";

/// Every game that the computer does not play, with the reason in words for the player.
fn refusals() -> Result<Vec<(String, String)>, String> {
    let (games, library) = (reference::games()?, pack::library()?);
    let reasons = suite::map(&games, |game| {
        Ok(can_play(&build(game, &library)?).err().map(|reason| reason.to_string()))
    })?;
    let mut refused = vec![];
    for (game, reason) in games.into_iter().zip(reasons) {
        if let Some(reason) = reason.map_err(|problem| format!("{game}: {problem}"))? {
            refused.push((game, reason));
        }
    }
    Ok(refused)
}

/// Compares the list with the file, or writes it.
pub(crate) fn run(accept: bool) -> Result<bool, String> {
    let refused = refusals()?;
    let lines = refused.iter().map(|(game, reason)| format!("{game}\t{reason}\n"));
    let text = HEAD.to_owned() + &lines.collect::<String>();
    println!("{} games are for people only", refused.len());
    let path = reference::root().join(FILE);
    if accept {
        fs::write(&path, text).map_err(|e| format!("{FILE}: {e}"))?;
        return Ok(true);
    }
    let same = reference::read(&path)? == text;
    if !same {
        println!("{FILE} is not up to date. Write it again with: ludii opponents accept");
    }
    Ok(same)
}
