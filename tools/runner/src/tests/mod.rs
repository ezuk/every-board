//! The all-games test that runs inside both apps: writing its test pack, and running it on this
//! machine through the same commands that the apps send.
//!
//! `docs/TESTING.md` describes the format and the run.

mod join;
mod play;
mod records;
mod report;
mod run;
mod same;
#[cfg(test)]
mod trial;
mod write;

use serde::{Deserialize, Serialize};

use crate::touch::Step;

pub(crate) use join::join;
pub(crate) use records::records;
pub(crate) use run::{Break, check, tally};
pub(crate) use same::same;
pub(crate) use write::write;

/// The number of the test pack format.
const FORMAT: u32 = 2;

/// What a test pack holds.
#[derive(Debug, Serialize, Deserialize)]
struct Index {
    format: u32,
    /// The version of the commands and answers.
    protocol: u32,
    /// The 64-bit FNV-1a hash of the `pack.json` that the tests were written with.
    pack: String,
    /// How many games there are in all.
    games: usize,
    /// How many recordings the files hold.
    recordings: usize,
    /// The files with the tests.
    files: Vec<TestFile>,
}

/// One file of tests.
#[derive(Debug, Serialize, Deserialize)]
struct TestFile {
    name: String,
    /// The hash of its bytes.
    digest: String,
    recordings: usize,
}

/// One recording to play, which is one line of a file.
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Case {
    game: String,
    recording: String,
    options: Vec<String>,
    /// The number of the ruleset. Only a test pack of Java's records names one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    ruleset: Option<usize>,
    /// The chance results, 16 hexadecimal digits each.
    chance: String,
    /// The digest of the position before the first turn.
    start: String,
    turns: Vec<Turn>,
    /// How the game stands after the last turn.
    end: End,
    /// Why the recording could not be played to its end when the test was written. It then fails.
    #[serde(skip_serializing_if = "Option::is_none")]
    problem: Option<String>,
}

/// One recorded move: what to do, and the digest afterwards.
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Turn {
    #[serde(rename = "do")]
    steps: Vec<Step>,
    digest: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
struct End {
    over: bool,
    /// What the status line says.
    status: String,
}
