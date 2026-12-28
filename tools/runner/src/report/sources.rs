//! Reads what the checks have written about each game.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde_json::Value;

use super::state::State;
use crate::reference;

/// The newest file of a name, and its rows.
pub(super) struct Source {
    pub(super) path: PathBuf,
    /// The line at the top that says how it was made.
    pub(super) made: String,
    lines: Vec<String>,
}

impl Source {
    /// The newest file of this name in some folders. None if no folder has one.
    pub(super) fn newest(name: &str, folders: &[PathBuf]) -> Result<Option<Self>, String> {
        let time = |path: &Path| fs::metadata(path).and_then(|data| data.modified());
        let there = folders.iter().map(|folder| folder.join(name));
        let there = there.filter_map(|path| Some((time(&path).ok()?, path)));
        let Some((_, path)) = there.max_by_key(|(time, _): &(SystemTime, _)| *time) else {
            return Ok(None);
        };
        Ok(Some(Self::parse(&reference::read(&path)?, path)))
    }

    pub(super) fn parse(text: &str, path: PathBuf) -> Self {
        let (made, lines): (Vec<&str>, Vec<&str>) =
            text.lines().partition(|line| line.starts_with('#') || line.contains("\"format\""));
        let made = made.first().map(|line| line.trim_start_matches("# ").to_owned());
        let lines = lines.into_iter().map(str::to_owned).collect();
        Self { path, made: made.unwrap_or_default(), lines }
    }

    /// The columns after the name of the game, for each row of a game.
    fn by_game(&self) -> BTreeMap<&str, Vec<Vec<&str>>> {
        let mut games = BTreeMap::<&str, Vec<Vec<&str>>>::new();
        for line in &self.lines {
            let mut fields = line.split('\t');
            let game = fields.next().unwrap_or_default();
            games.entry(game).or_default().push(fields.collect());
        }
        games
    }
}

/// What a source says about each game.
pub(super) type States = BTreeMap<String, State>;

fn states(source: &Source, read: impl Fn(&[Vec<&str>]) -> State) -> States {
    source.by_game().into_iter().map(|(game, rows)| (game.to_owned(), read(&rows))).collect()
}

fn at<'a>(row: &[&'a str], column: usize) -> &'a str {
    row.get(column).copied().unwrap_or_default()
}

/// Whether Java could replay the recordings, from the survey.
pub(super) fn java(survey: &Source) -> States {
    states(survey, |rows| match at(&rows[0], 5).split(':').next().unwrap_or_default() {
        "OK" => State::Yes("Java replays its recordings".into()),
        "no-trial" => State::Skipped("it has no recordings of random play".into()),
        "skipped-kind" => State::Skipped("the survey does not replay this kind of game".into()),
        "CAPPED" => State::Timeout,
        "NOT_REACHED" => State::Unknown,
        other => State::Upstream(other.to_owned()),
    })
}

/// One of the steps that `ludii score` tries: compile, start, match, display, touch.
pub(super) fn score(score: &Source, step: usize) -> States {
    states(score, |rows| match at(&rows[0], step) {
        "yes" => State::yes(),
        problem => State::No(problem.to_owned()),
    })
}

/// How the plays of a game went that Java made for us: the columns of `records.tsv` after the game.
struct Plays<'a>(&'a [Vec<&'a str>]);

impl Plays<'_> {
    const TURNS: usize = 3;
    const STOP: usize = 4;
    const RESULT: usize = 5;

    fn count(&self, fits: impl Fn(&[&str]) -> bool) -> usize {
        self.0.iter().filter(|row| fits(row)).count()
    }

    /// The first difference among the plays that a function picks.
    fn problem(&self, fits: impl Fn(&[&str]) -> bool) -> Option<State> {
        let differs = |row: &&Vec<&str>| at(row, Self::RESULT) != "agrees" && fits(row);
        let row = self.0.iter().find(differs)?;
        Some(State::No(format!("{}: {}", at(row, 0), at(row, Self::RESULT))))
    }

    /// The reason if Java could not make a single play.
    fn upstream(&self) -> Option<State> {
        let why = |row: &Vec<&str>| at(row, Self::STOP).strip_prefix("Java: ").map(str::to_owned);
        let stopped = |row: &&[&str]| why(&row.to_vec()).is_some() && at(row, Self::TURNS) == "0";
        let all = self.count(|row| stopped(&row)) == self.0.len();
        self.0.first().filter(|_| all).and_then(why).map(State::Upstream)
    }
}

/// Whether the first position of every play was the same as in Java, with every choice that the
/// records are of.
pub(super) fn first_position(records: &Source) -> States {
    states(records, |rows| {
        let plays = Plays(rows);
        let at_the_start = |row: &[&str]| at(row, Plays::TURNS) == "0";
        plays
            .problem(at_the_start)
            .or_else(|| plays.upstream())
            .unwrap_or_else(|| State::Yes(format!("{} choices", rows.len())))
    })
}

/// Whether every turn of every play was the same as in Java.
pub(super) fn turns(records: &Source) -> States {
    states(records, |rows| {
        let plays = Plays(rows);
        plays.problem(|_| true).or_else(|| plays.upstream()).unwrap_or_else(|| {
            let turns: usize = rows.iter().filter_map(|row| at(row, 3).parse::<usize>().ok()).sum();
            State::Yes(format!("{turns} turns of {} plays", rows.len()))
        })
    })
}

/// The same for the long plays, with how many of them reached the most turns.
pub(super) fn long_plays(plays: &Source) -> States {
    states(plays, |rows| {
        let plays = Plays(rows);
        plays.problem(|_| true).or_else(|| plays.upstream()).unwrap_or_else(|| {
            let capped = plays.count(|row| at(row, Plays::STOP) == "capped");
            let late = plays.count(|row| at(row, Plays::STOP).contains("timeout"));
            if late == rows.len() {
                return State::Timeout;
            }
            State::Yes(format!("{} plays, {capped} capped, {late} too slow in Java", rows.len()))
        })
    })
}

/// The endings that recordings miss, from `fixtures/endings.tsv`: played by Java and by us, or why
/// not.
pub(super) fn endings(endings: &Source) -> States {
    states(endings, |rows| {
        let open = rows.iter().find(|row| at(row, 1) != "played" && at(row, 1) != "cannot happen");
        match open {
            Some(_) => State::Unknown,
            None => {
                let states: Vec<_> =
                    rows.iter().map(|row| format!("{} {}", at(row, 0), at(row, 1))).collect();
                State::Yes(states.join(", "))
            }
        }
    })
}

/// The games whose recordings miss an ending.
pub(super) fn missing_endings(list: &Source) -> States {
    states(list, |_| State::Unknown)
}

/// What the check of the computer says.
pub(super) fn computer(computer: &Source) -> States {
    states(computer, |rows| {
        let result = at(&rows[0], 0);
        match result.strip_prefix("people only: ") {
            Some(reason) => State::Unsupported(reason.to_owned()),
            None if result == "passes" => State::Yes(format!("chose in {} ms", at(&rows[0], 5))),
            None => State::No(result.to_owned()),
        }
    })
}

/// How the all-games test went in an app: every recording has to pass all three tests.
pub(super) fn app(report: &Source) -> States {
    let outcomes = outcomes(report);
    let judge = |(game, outcomes): (&String, &Vec<Value>)| {
        let passes = |outcome: &&Value| {
            ["match", "display", "touch"].iter().all(|test| outcome[test] == Value::Bool(true))
        };
        let state = match outcomes.iter().find(|outcome| !passes(outcome)) {
            Some(failed) => State::No(failed["problem"].as_str().unwrap_or_default().to_owned()),
            None => State::Yes(format!("{} recordings", outcomes.len())),
        };
        (game.clone(), state)
    };
    outcomes.iter().map(judge).collect()
}

/// The games that opened in an app at all: a scene was shown.
pub(super) fn opened(report: &Source) -> States {
    let shown = |outcome: &Value| {
        ["match", "display"].iter().any(|test| outcome[test] == Value::Bool(true))
    };
    let judge = |(game, outcomes): (&String, &Vec<Value>)| {
        let problem = || outcomes[0]["problem"].as_str().unwrap_or_default().to_owned();
        let opens = outcomes.iter().any(shown);
        (game.clone(), if opens { State::yes() } else { State::No(problem()) })
    };
    outcomes(report).iter().map(judge).collect()
}

/// The outcomes of a report of the all-games test, by game.
fn outcomes(report: &Source) -> BTreeMap<String, Vec<Value>> {
    let mut games = BTreeMap::<String, Vec<Value>>::new();
    let read = report.lines.iter().filter_map(|line| serde_json::from_str::<Value>(line).ok());
    for outcome in read.filter(|line| line.get("match").is_some()) {
        let game = outcome["game"].as_str().unwrap_or_default().to_owned();
        games.entry(game).or_default().push(outcome);
    }
    games
}
