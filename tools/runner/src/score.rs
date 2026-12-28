//! The scoreboard: how far each of the games gets.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::time::Instant;

use ludii_core::budget::{Budget, CancelFlag};
use ludii_core::game::Match;
use ludii_core::play::{Move, notation};
use ludii_core::text::{Library, Selection};

use crate::chance::JavaChance;
use crate::reference::{self, root};
use crate::replay::{follow, replay};
use crate::{check_traces, display, endings, pack, recording, suite, touch};

/// Far more work than setting up any game needs.
const WORK: u64 = 1 << 32;

/// What a game has to do before it is finished.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    /// Its text turns into a game.
    Compile,
    /// The first position can be set up.
    Start,
    /// Every recording replays exactly as in Java. A game without recordings of random play, such as
    /// a deduction puzzle, also replays every committed trace of it. A game whose recordings miss
    /// an ending also has a kept play that has it, or a written reason why it cannot happen.
    Match,
    /// Its positions pass the display checks.
    Display,
    /// The iPhone app has played it to the end by touch.
    Touch,
}

const STEPS: [Step; 5] = [Step::Compile, Step::Start, Step::Match, Step::Display, Step::Touch];

/// Why a game has not passed each step, or nothing where it has.
type Climb = [Result<(), String>; STEPS.len()];

impl Step {
    fn name(self) -> &'static str {
        match self {
            Self::Compile => "compile",
            Self::Start => "start",
            Self::Match => "match",
            Self::Display => "display",
            Self::Touch => "touch",
        }
    }

    /// The step that has to pass first.
    fn needs(self) -> Option<Self> {
        match self {
            Self::Compile => None,
            Self::Start => Some(Self::Compile),
            Self::Match | Self::Display => Some(Self::Start),
            Self::Touch => Some(Self::Match),
        }
    }

    fn attempt(self, game: &str, library: &Library) -> Result<(), String> {
        match self {
            Self::Compile => built(game, &[], library).map(drop),
            Self::Start => {
                let game = built(game, &[], library)?;
                let mut chance = JavaChance::restore([0; 8]);
                let started = game.start(&mut chance, &Budget::new(WORK, CancelFlag::new()));
                started.map(drop).map_err(|e| e.to_string())
            }
            Self::Match => replays(game, library).and_then(|()| endings::required(game, library)),
            Self::Display => display::check(game, library),
            Self::Touch => touched(game, library),
        }
    }
}

/// Builds a game with these options.
pub(crate) fn built(game: &str, options: &[String], library: &Library) -> Result<Match, String> {
    let options = Selection { options: options.to_vec(), ruleset: None };
    pack::build_match(&pack::load(game, |_| Ok(options), library)?, library)
}

/// Replays every recording of a game, and its committed traces if none is of random play.
pub(crate) fn replays(name: &str, library: &Library) -> Result<(), String> {
    let paths = recording::paths(name);
    if !paths.iter().any(|path| recording::is_random(path)) {
        check_traces::committed(name, library)?;
    }
    replay_all(name, paths, library)
}

fn replay_all(name: &str, paths: Vec<PathBuf>, library: &Library) -> Result<(), String> {
    let mut last: Option<(Vec<String>, Match)> = None;
    for path in paths {
        let recording = recording::load(&path)?;
        let game = match last.take() {
            Some((options, game)) if options == recording.options => game,
            _ => built(name, &recording.options, library)?,
        };
        let file = path.file_stem().unwrap_or_default().to_string_lossy();
        replay(&game, &recording).map_err(|problem| format!("{problem} (in {file})"))?;
        last = Some((recording.options, game));
    }
    Ok(())
}

/// Plays the first recording of a game by touch.
fn touched(name: &str, library: &Library) -> Result<(), String> {
    let paths = recording::paths(name);
    let recording = recording::load(paths.first().ok_or("There are no recordings of this game")?)?;
    let mut session = touch::session(name, &recording, library)?;
    touch::play(&mut session, &recording, usize::MAX)
}

/// Tries every step whose earlier step has passed.
fn climb(attempt: impl Fn(Step) -> Result<(), String>) -> Climb {
    let mut results: Climb = STEPS.map(|_| Ok(()));
    for step in STEPS {
        let blocked = step.needs().filter(|&needed| results[needed as usize].is_err());
        results[step as usize] = match blocked {
            Some(needed) => Err(format!("needs {}", needed.name())),
            None => attempt(step),
        };
    }
    results
}

/// The steps a game has passed, such as `compile,start`.
fn passed(climb: &Climb) -> String {
    let names = STEPS.iter().zip(climb).filter(|(_, result)| result.is_ok());
    names.map(|(step, _)| step.name()).collect::<Vec<_>>().join(",")
}

/// Steps that were passed before and are not now.
fn lost<'a>(before: &'a str, now: &str) -> Vec<&'a str> {
    let still = |step: &&str| now.split(',').any(|other| other == *step);
    before.split(',').filter(|step| !step.is_empty() && !still(step)).collect()
}

/// The steps each game had passed when the results were last accepted.
fn baseline() -> PathBuf {
    root().join("fixtures/scoreboard.tsv")
}

/// Puts the games that took longest the last time in front, so that no slow one is left at the end.
fn slowest_first(games: &mut [String]) {
    let known = fs::read_to_string(root().join("target/checks/times.tsv")).unwrap_or_default();
    let place: BTreeMap<&str, usize> =
        known.lines().filter_map(|line| line.split('\t').nth(1)).zip(0..).collect();
    games.sort_by_key(|game| place.get(game.as_str()).copied().unwrap_or(usize::MAX));
}

/// Writes how many seconds each game took, the slowest first, and prints the slowest.
fn write_times(games: &[String], times: &[f64]) -> Result<(), String> {
    let mut rows: Vec<(f64, &String)> = times.iter().copied().zip(games).collect();
    rows.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (seconds, game) in rows.iter().take(3).filter(|(seconds, _)| *seconds > 20.0) {
        println!("slow: {game} took {seconds:.0} seconds");
    }
    let line = |(seconds, game): &(f64, &String)| format!("{seconds:.2}\t{game}\n");
    suite::report("times", &rows.iter().map(line).collect::<String>())
}

/// Prints how far each game goes that has one of these texts in its name, and succeeds if all of
/// them pass every step.
pub(crate) fn some(wanted: &[&str]) -> Result<bool, String> {
    let (mut games, library) = (reference::games()?, pack::library()?);
    games.retain(|game| wanted.iter().any(|text| game.contains(text)));
    if games.is_empty() {
        return Err("No game has this in its name".into());
    }
    let climbs = suite::map(&games, |game| Ok(climb(|step| step.attempt(game, &library))))?;
    let mut passed = true;
    for (game, climb) in games.iter().zip(climbs) {
        let climb = climb?;
        passed &= climb.iter().all(Result::is_ok);
        let problem =
            climb[..=Step::Match as usize].iter().find_map(|result| result.as_ref().err());
        println!("{game}: {}", problem.map_or("matches", String::as_str));
        for step in [Step::Display, Step::Touch] {
            if let (None, Err(problem)) = (problem, &climb[step as usize]) {
                println!("  {}: {problem}", step.name());
            }
        }
    }
    Ok(passed)
}

/// Prints the recorded move of one turn and every move that we find legal then.
pub(crate) fn show(game: &str, number: usize, turn: usize) -> Result<bool, String> {
    let paths = recording::paths(game);
    let path = number.checked_sub(1).and_then(|at| paths.get(at));
    let recording = recording::load(path.ok_or("There is no such recording")?)?;
    let game = built(game, &recording.options, &pack::library()?)?;
    let (trial, chance) = follow(&game, &recording, turn.saturating_sub(1))?;
    let java = match recording.by_hand {
        true => recording.moves.get(trial.play().moves.len()),
        false => {
            let first = recording.moves.len() - recording.legal.len();
            recording.moves.get(first + turn.saturating_sub(1))
        }
    };
    println!("Java, one of {:?}:", recording.legal.get(turn.saturating_sub(1)));
    println!("  {}", java.map_or(String::new(), notation::write_move));
    let same_places = |m: &&Move| {
        java.is_some_and(|j| (j.chosen_from(), j.chosen_to()) == (m.chosen_from(), m.chosen_to()))
    };
    let legal = trial.legal();
    println!(
        "Ours, {} of {} with the same places:",
        legal.iter().filter(same_places).count(),
        legal.len()
    );
    for m in legal.iter().filter(same_places) {
        let done =
            game.preview(&trial, m, &chance, &Budget::unlimited()).map_err(|e| e.to_string())?;
        println!("  {}", notation::write_move(&done));
    }
    println!("All of ours, without what follows from them:");
    legal.iter().for_each(|m| println!("  {}", notation::write_move(m)));
    Ok(true)
}

/// Prints how many games pass each step. Fails if a game does worse than the accepted results.
/// With `accept`, the new results become the accepted ones.
pub(crate) fn run(accept: bool) -> Result<bool, String> {
    let (mut games, library) = (reference::games()?, pack::library()?);
    slowest_first(&mut games);
    let timed = suite::map(&games, |game| {
        let start = Instant::now();
        let climb = climb(|step| step.attempt(game, &library));
        let seconds = start.elapsed().as_secs_f64();
        eprintln!("{seconds:.1}\t{game}");
        Ok((climb, seconds))
    })?;
    let stopped = |problem: String| (STEPS.map(|_| Err(problem.clone())), 0.0);
    let (climbs, times): (Vec<Climb>, Vec<f64>) =
        timed.into_iter().map(|result| result.unwrap_or_else(stopped)).unzip();
    write_times(&games, &times)?;

    for step in STEPS {
        let count = climbs.iter().filter(|climb| climb[step as usize].is_ok()).count();
        println!("{:<9}{count:>5} of {}", step.name(), games.len());
    }
    let finished = climbs.iter().filter(|climb| climb.iter().all(Result::is_ok)).count();
    println!("{:<9}{finished:>5} of {}", "finished", games.len());
    print_reasons(&climbs);
    write_report(&games, &climbs)?;

    let now: BTreeMap<&str, String> =
        games.iter().map(String::as_str).zip(climbs.iter().map(passed)).collect();
    if accept {
        let line = |(game, steps): (&&str, &String)| format!("{game}\t{steps}\n");
        let rows: String = now.iter().filter(|(_, steps)| !steps.is_empty()).map(line).collect();
        let text = format!("# Steps each game passes. Written by: ludii score accept\n{rows}");
        fs::write(baseline(), text).map_err(|e| e.to_string())?;
        return Ok(true);
    }
    let mut kept = true;
    for row in reference::rows(&baseline())? {
        let [game, before] = &row[..] else {
            return Err(format!("Cannot read this row of the accepted results: {row:?}"));
        };
        let lost = lost(before, now.get(game.as_str()).map_or("", String::as_str));
        if !lost.is_empty() {
            println!("Worse than before: {game} no longer passes {}", lost.join(", "));
            kept = false;
        }
    }
    Ok(kept)
}

/// Prints the most common reasons that hold games back.
fn print_reasons(climbs: &[Climb]) {
    let mut reasons = BTreeMap::<&str, usize>::new();
    for problem in climbs.iter().filter_map(|climb| climb.iter().find_map(|r| r.as_ref().err())) {
        *reasons.entry(problem.lines().next().unwrap_or_default()).or_default() += 1;
    }
    let mut reasons: Vec<_> = reasons.into_iter().collect();
    reasons.sort_by_key(|&(_, count)| std::cmp::Reverse(count));
    for (reason, count) in reasons.iter().take(15) {
        println!("{count:>6}  {reason}");
    }
}

/// Writes every result to `target/checks/score.tsv`.
fn write_report(games: &[String], climbs: &[Climb]) -> Result<(), String> {
    let cell = |result: &Result<(), String>| match result {
        Ok(()) => "yes".to_owned(),
        Err(problem) => problem.replace(['\n', '\t'], " "),
    };
    let line = |(game, climb): (&String, &Climb)| {
        format!("{game}\t{}\n", climb.iter().map(cell).collect::<Vec<_>>().join("\t"))
    };
    let mut lines: Vec<String> = games.iter().zip(climbs).map(line).collect();
    lines.sort_unstable();
    let columns = STEPS.map(Step::name).join(", ");
    suite::table("score", &format!("game, {columns}"), &lines.concat())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bundled_recordings_replay_exactly() {
        let library = pack::library().expect("the game pack");
        let folder = root().join("fixtures/recordings");
        let register = root().join("fixtures/register.tsv");
        let rows = reference::rows(&register).expect("the register of fixtures");
        let recording = |row: &Vec<String>| {
            Some(row.first()?.strip_prefix("recordings/")?.rsplit_once('/')?.0.to_owned())
        };
        let games: Vec<String> = rows.iter().filter_map(recording).collect();
        assert!(!games.is_empty());
        for game in games {
            let paths = recording::in_folder(&folder.join(&game));
            assert_eq!(replay_all(&game, paths, &library), Ok(()), "{game}");
        }
    }

    #[test]
    fn a_failed_step_blocks_only_the_steps_that_need_it() {
        let results = climb(|step| match step {
            Step::Match => Err("differs".into()),
            _ => Ok(()),
        });
        assert_eq!(passed(&results), "compile,start,display");
        let results = climb(|step| match step {
            Step::Start => Err("no board".into()),
            _ => Ok(()),
        });
        assert_eq!(passed(&results), "compile");
        assert_eq!(results[Step::Touch as usize], Err("needs match".into()));
    }

    #[test]
    fn notices_steps_that_were_lost() {
        assert_eq!(lost("compile,start,match", "compile,start"), ["match"]);
        assert!(lost("compile", "compile,start").is_empty());
        assert!(lost("", "").is_empty());
        assert_eq!(lost("compile", ""), ["compile"]);
    }
}
