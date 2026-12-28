//! Runs a test pack through the [`Engine`], the way an app does.

use std::cell::RefCell;
use std::collections::HashSet;
use std::fs;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;

use ludii_app::engine::{Engine, PROTOCOL};
use serde_json::{Value, json};

use super::play::{Outcome, play};
use super::report::{Earlier, Key, Report, count, key};
use super::{Case, FORMAT, Index};
use crate::touch::Step;
use crate::{pack, reference, suite};

/// A fault put into one recording on purpose, to show that the test notices it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Break {
    /// A digest is changed. One game fewer matches.
    Digest,
    /// A touch goes to the wrong place. One game fewer passes by touch, and one fewer matches, as
    /// its moves are not made.
    Touch,
    /// The first drawings that are sent get lost. One game fewer is displayed.
    Drawing,
}

impl Break {
    pub(crate) fn named(name: &str) -> Option<Self> {
        [Self::Digest, Self::Touch, Self::Drawing].into_iter().find(|fault| fault.name() == name)
    }

    fn name(self) -> &'static str {
        match self {
            Self::Digest => "digest",
            Self::Touch => "touch",
            Self::Drawing => "drawing",
        }
    }

    /// Puts the fault into a case, if it has something to break. Drawings are lost while playing.
    pub(super) fn put_into(self, case: &mut Case) -> bool {
        match self {
            Self::Digest => {
                // The second half stands for the position.
                let turn = case.turns.iter_mut().find(|turn| turn.digest.len() == 16);
                turn.map(|turn| turn.digest.replace_range(8.., "00000000")).is_some()
            }
            Self::Touch => {
                let steps = case.turns.iter_mut().flat_map(|turn| &mut turn.steps);
                let touch = steps.filter_map(|step| match step {
                    Step::Touch(_, x, y) => Some((x, y)),
                    Step::Choose(_) => None,
                });
                touch.take(1).map(|(x, y)| (*x, *y) = (-1000.0, -1000.0)).count() == 1
            }
            Self::Drawing => !case.turns.is_empty(),
        }
    }
}

/// Reads the index and every test of a folder. Also returns the digest of the index.
///
/// Whatever is missing, changed or there twice is an error, so that no recording is left out
/// without a word.
pub(super) fn read(folder: &Path) -> Result<(Index, String, Vec<Case>), String> {
    let text = reference::read(&folder.join("index.json"))?;
    let index: Index = serde_json::from_str(&text).map_err(|e| format!("index.json: {e}"))?;
    if index.format != FORMAT || index.protocol != PROTOCOL {
        return Err("The test pack has another format. Write it again".into());
    }
    let mut cases = vec![];
    for file in &index.files {
        let lines = reference::read(&folder.join(&file.name))?;
        if reference::digest(lines.as_bytes()) != file.digest {
            return Err(format!("{} has been changed", file.name));
        }
        let before = cases.len();
        for line in lines.lines() {
            let case = serde_json::from_str::<Case>(line);
            cases.push(case.map_err(|e| format!("{}: {e}", file.name))?);
        }
        if cases.len() - before != file.recordings {
            return Err(format!("{} does not hold {} recordings", file.name, file.recordings));
        }
    }
    if cases.is_empty() || cases.len() != index.recordings {
        return Err(format!(
            "The test pack holds {} recordings, not {}",
            cases.len(),
            index.recordings
        ));
    }
    let mut known = HashSet::new();
    match cases.iter().find(|case| !known.insert((&case.game, &case.recording))) {
        Some(case) => Err(format!("{} {} is there twice", case.game, case.recording)),
        None => Ok((index, reference::digest(text.as_bytes()), cases)),
    }
}

/// The `pack.json` that lies beside the tests of a folder, or that of the apps.
fn pack_of(folder: &Path) -> Result<Vec<u8>, String> {
    let own = folder.join("pack.json");
    if own.is_file() {
        return fs::read(&own).map_err(|e| format!("{}: {e}", own.display()));
    }
    pack::product()?.write().map_err(|e| e.to_string())
}

/// Runs every test of a folder that the report does not hold yet, and adds it to the report. Then
/// prints how many games pass, and succeeds if every recording in the test pack does.
pub(crate) fn check(folder: &str, report: &str, fault: Option<Break>) -> Result<bool, String> {
    let (index, tests, mut cases) = read(Path::new(folder))?;
    let bytes = pack_of(Path::new(folder))?;
    if reference::digest(&bytes) != index.pack {
        return Err("The test pack was written for another game pack. Write it again".into());
    }
    let broken = match fault {
        Some(fault) => {
            let at = cases.iter_mut().position(|case| fault.put_into(case));
            Some(at.ok_or("no recording can be broken in this way")?)
        }
        None => None,
    };
    let program = std::env::current_exe().and_then(fs::read).map_err(|e| e.to_string())?;
    let build = reference::digest(&program);
    let mut header = json!({"format": FORMAT, "tests": tests, "build": build});
    if let Some(fault) = fault {
        header["fault"] = fault.name().into();
    }
    let (report, earlier) = Report::open(report, &header.to_string())?;
    let has_run: HashSet<Key> = earlier.done.iter().map(|o| key(&o.game, &o.recording)).collect();
    let left: Vec<(usize, &Case)> = cases
        .iter()
        .enumerate()
        .filter(|(_, case)| !has_run.contains(&key(&case.game, &case.recording)))
        .collect();
    let new = suite::map(&left, |&(number, case)| {
        let lose_drawings = fault == Some(Break::Drawing) && broken == Some(number);
        let outcome = if earlier.has_crashed(case) {
            Outcome::crashed(case, "the test ended the program")
        } else {
            report.start(case)?;
            run(&bytes, case, lose_drawings)?
        };
        report.append(&outcome)?;
        Ok(outcome)
    })?;
    let new: Vec<Outcome> = new.into_iter().collect::<Result<_, _>>()?;
    let outcomes: Vec<Outcome> = earlier.done.into_iter().chain(new).collect();
    Ok(summary(&outcomes, &cases, index.games))
}

/// Prints the numbers of a report that an app has written, and succeeds if every recording in the
/// test pack passed. Nothing is run.
pub(crate) fn tally(folder: &str, report: &str) -> Result<bool, String> {
    let (index, tests, cases) = read(Path::new(folder))?;
    let text = reference::read(Path::new(report))?;
    let header: Value = serde_json::from_str(text.lines().next().unwrap_or_default())
        .map_err(|e| format!("{report}: {e}"))?;
    if header["format"] != FORMAT || header["tests"] != tests.as_str() {
        return Err(format!("{report} is not a report of this test pack"));
    }
    if let Some(fault) = header["fault"].as_str() {
        println!("With a fault put in on purpose: {fault}");
    }
    let done = Earlier::read(&text).done;
    let passed = summary(&done, &cases, index.games);
    let ran: HashSet<Key> = done.iter().map(|o| key(&o.game, &o.recording)).collect();
    let left = cases.iter().filter(|c| !ran.contains(&key(&c.game, &c.recording))).count();
    if left > 0 {
        println!("{left} recordings have no outcome");
    }
    Ok(passed)
}

/// Plays one recording in the engine of this thread. One that has panicked is replaced.
fn run(pack: &[u8], case: &Case, lose_drawings: bool) -> Result<Outcome, String> {
    thread_local!(static ENGINE: RefCell<Option<Engine>> = const { RefCell::new(None) });
    ENGINE.with_borrow_mut(|slot| {
        let mut engine = match slot.take() {
            Some(engine) => engine,
            None => Engine::new(pack).map_err(|e| e.to_string())?,
        };
        let played = catch_unwind(AssertUnwindSafe(|| play(&mut engine, case, lose_drawings)));
        Ok(match played {
            Ok(outcome) => {
                *slot = Some(engine);
                outcome
            }
            Err(_) => Outcome::crashed(case, "the engine panicked"),
        })
    })
}

/// Prints how many games and recordings pass each of the three tests, and the first failures.
fn summary(outcomes: &[Outcome], cases: &[Case], games: usize) -> bool {
    let counts = count(outcomes, cases);
    for passed in &counts {
        let (test, recordings) = (passed.test, passed.recordings);
        println!(
            "{test:<8}{:>5} of {games} games, {recordings} of {} recordings",
            passed.games,
            cases.len()
        );
    }
    for outcome in outcomes.iter().filter(|outcome| !outcome.has_passed()).take(10) {
        println!("{} {}: {}", outcome.game, outcome.recording, outcome.problem);
    }
    counts.iter().all(|passed| passed.recordings == cases.len())
}
