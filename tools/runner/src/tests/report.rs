//! The report of a run: a file of lines that is only added to, so that a run can be interrupted at
//! any moment and go on later.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs::{self, File};
use std::io::Write as _;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use super::Case;
use super::play::Outcome;

/// How often a recording may be started without an outcome before it counts as failed.
const TRIES: usize = 2;

/// A recording, by its game and name.
pub(super) type Key = (String, String);

pub(super) fn key(game: &str, recording: &str) -> Key {
    (game.to_owned(), recording.to_owned())
}

/// The line of a report that says a recording is about to run, or was stopped by the player.
#[derive(Debug, Serialize, Deserialize)]
struct Started {
    game: String,
    recording: String,
    started: bool,
}

/// The line that takes a start back, if the line is a start.
pub(super) fn taken_back(line: &str) -> Option<String> {
    let start: Started = serde_json::from_str(line).ok().filter(|start: &Started| start.started)?;
    serde_json::to_string(&Started { started: false, ..start }).ok()
}

/// What an earlier run of the same tests left in a report.
#[derive(Debug, Default)]
pub(super) struct Earlier {
    pub(super) done: Vec<Outcome>,
    /// How often each recording was started and neither finished nor stopped by the player.
    started: HashMap<Key, usize>,
}

impl Earlier {
    /// Reads the lines after the header. A line that was cut off by an interruption does not parse.
    /// Of two outcomes of a recording the first counts, as in the apps.
    pub(super) fn read(text: &str) -> Self {
        let mut earlier = Self::default();
        let mut known = HashSet::new();
        for line in text.lines().skip(1) {
            if let Ok(outcome) = serde_json::from_str::<Outcome>(line) {
                if known.insert(key(&outcome.game, &outcome.recording)) {
                    earlier.done.push(outcome);
                }
            } else if let Ok(start) = serde_json::from_str::<Started>(line) {
                let starts = earlier.started.entry((start.game, start.recording)).or_default();
                *starts = if start.started { *starts + 1 } else { starts.saturating_sub(1) };
            }
        }
        earlier
    }

    /// Whether a recording ended the program every time it was tried.
    pub(super) fn has_crashed(&self, case: &Case) -> bool {
        let starts = self.started.get(&key(&case.game, &case.recording));
        starts.is_some_and(|&starts| starts >= TRIES)
    }
}

/// A report that lines are added to.
pub(super) struct Report(Mutex<File>);

impl Report {
    /// Opens a report to add to, and reads what it holds. A report of other tests or of another
    /// build is started again.
    pub(super) fn open(path: &str, header: &str) -> Result<(Self, Earlier), String> {
        let failed = |e: std::io::Error| format!("{path}: {e}");
        let mut before = match fs::read(path) {
            Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(e) => return Err(failed(e)),
        };
        if before.lines().next() != Some(header) {
            before = format!("{header}\n");
            fs::write(path, &before).map_err(failed)?;
        }
        let mut file = File::options().append(true).open(path).map_err(failed)?;
        if !before.ends_with('\n') {
            file.write_all(b"\n").map_err(failed)?;
        }
        Ok((Self(Mutex::new(file)), Earlier::read(&before)))
    }

    pub(super) fn start(&self, case: &Case) -> Result<(), String> {
        let (game, recording) = key(&case.game, &case.recording);
        self.append(&Started { game, recording, started: true })
    }

    pub(super) fn append(&self, line: &impl Serialize) -> Result<(), String> {
        let line = serde_json::to_string(line).map_err(|e| e.to_string())? + "\n";
        let mut file = self.0.lock().map_err(|e| e.to_string())?;
        file.write_all(line.as_bytes()).map_err(|e| e.to_string())
    }
}

/// How many games and recordings pass one of the three tests.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Count {
    pub(super) test: &'static str,
    pub(super) games: usize,
    pub(super) recordings: usize,
}

/// Counts what passes. A game passes when all of its recordings have run and passed.
pub(super) fn count(outcomes: &[Outcome], cases: &[Case]) -> Vec<Count> {
    type Test = fn(&Outcome) -> bool;
    let tests: [(&str, Test); 3] =
        [("match", |o| o.matches), ("display", |o| o.display), ("touch", |o| o.touch)];
    let by_key: HashMap<Key, &Outcome> =
        outcomes.iter().map(|o| (key(&o.game, &o.recording), o)).collect();
    let count = |(test, passed): (&'static str, Test)| {
        let mut by_game = BTreeMap::<&str, bool>::new();
        let mut recordings = 0;
        for case in cases {
            let good = by_key.get(&key(&case.game, &case.recording)).is_some_and(|o| passed(o));
            recordings += usize::from(good);
            *by_game.entry(&case.game).or_insert(true) &= good;
        }
        let games = by_game.values().filter(|&&good| good).count();
        Count { test, games, recordings }
    };
    tests.into_iter().map(count).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_report_is_read_back_up_to_a_cut_off_line() {
        let text = "header\n\
            {\"game\":\"a\",\"recording\":\"1\",\"started\":true}\n\
            {\"game\":\"a\",\"recording\":\"1\",\"match\":true,\"touch\":true,\"display\":false,\"problem\":\"x\"}\n\
            {\"game\":\"b\",\"recording\":\"1\",\"started\":true}\n\
            {\"game\":\"b\",\"recording\":\"1\",\"started\":true}\n\
            {\"game\":\"b\",\"rec";
        let earlier = Earlier::read(text);
        assert_eq!(earlier.done.len(), 1);
        assert!(!earlier.done[0].display);
        assert_eq!(earlier.started.get(&key("b", "1")), Some(&2));
    }

    #[test]
    fn a_later_outcome_does_not_replace_the_first() {
        let line = |good: bool| {
            format!(
                "{{\"game\":\"a\",\"recording\":\"1\",\"match\":{good},\"touch\":true,\
                 \"display\":true,\"problem\":\"\"}}\n"
            )
        };
        let earlier = Earlier::read(&format!("header\n{}{}", line(false), line(true)));
        assert_eq!(earlier.done.len(), 1);
        assert!(!earlier.done[0].matches);
    }

    #[test]
    fn a_recording_stopped_by_the_player_has_not_crashed() {
        let line = |started: bool| {
            format!("{{\"game\":\"a\",\"recording\":\"1\",\"started\":{started}}}\n")
        };
        let starts = |lines: &[bool]| {
            let lines: String = lines.iter().map(|&started| line(started)).collect();
            Earlier::read(&format!("header\n{lines}")).started[&key("a", "1")]
        };
        assert_eq!(starts(&[true, false, true]), 1);
        assert_eq!(starts(&[true, true]), TRIES);
        assert_eq!(starts(&[false, true, false, true, true]), TRIES);
    }
}
