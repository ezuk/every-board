//! Checks the computer in every game: that its moves are legal and the same again, that it keeps to
//! its time and can be stopped, that it does not know what is hidden, and that it wins at once.

use std::slice::from_ref;
use std::thread;
use std::time::{Duration, Instant};

use ludii_ai::{Search, can_play, look_alike};
use ludii_core::budget::{Budget, CancelFlag};
use ludii_core::game::{Flags, Match, MatchTrial};
use ludii_core::play::Place;
use ludii_core::site::SiteType;
use ludii_core::text::Library;

use super::sharp::{Sharp, sharp};
use super::{Board, Effort, build, dice, players};
use crate::{pack, reference, suite};

/// How many decisions of each game are checked, with how much work each.
const TRIED: usize = 6;
const TRIAL_WORK: u64 = 400_000;
/// How many turns are played where pieces are hidden, and how much work each choice gets.
const HIDDEN_TURNS: u64 = 60;
const HIDDEN_WORK: u64 = 100_000;
/// How many positions are made up to find one that looks the same as another.
const TWINS: usize = 20;
/// How many random games are played to find a position where something is decided at once.
const ENDINGS: u64 = 3;
/// How long the apps let the computer think, and how long each step should take.
const THINKING: Duration = Duration::from_secs(1);
const STEP_TIME: Duration = Duration::from_millis(50);
/// When it has to have chosen, if it may think that long.
const LATEST: Duration = Duration::from_secs(2);
/// How long it may take to stop.
const STOPPING: Duration = Duration::from_millis(250);

/// What the check found in one game that the computer plays.
#[derive(Clone, Copy, Debug, Default)]
struct Found {
    /// Decisions that it made.
    moves: usize,
    /// Moves of a puzzle for which it knows no help.
    unsolved: usize,
    /// Turns at which it was checked that it does not know what is hidden.
    secret: usize,
    /// Positions in which something was decided at once.
    sharp: Sharp,
    /// The longest step.
    step: Duration,
    /// When it had chosen, if it could think as long as in the apps.
    answer: Duration,
    /// How long it took to stop.
    stop: Duration,
}

impl Found {
    /// What took too long, if anything did.
    fn late(&self) -> Option<String> {
        if self.answer > LATEST {
            Some(format!("it took {:.1?} to choose", self.answer))
        } else if self.stop > STOPPING {
            Some(format!("it took {:.1?} to stop", self.stop))
        } else {
            None
        }
    }

    fn add(&mut self, other: Self) {
        self.moves += other.moves;
        self.unsolved += other.unsolved;
        self.secret += other.secret;
        self.sharp.add(other.sharp);
    }
}

/// A game that has passed, or that is for people only for this reason.
type Verdict = Result<Found, String>;

/// Checks the computer in one game.
fn examine(name: &str, library: &Library) -> Result<Verdict, String> {
    let game = build(name, library)?;
    if let Err(reason) = can_play(&game) {
        return Ok(Err(reason.to_string()));
    }
    let mut board = Board::start(&game, 7)?;
    let mut found = Found::default();
    if let Some(&mover) = board.movers().first() {
        found.stop = stops(&game, &board.trial, mover)?;
        found.answer = keeps_time(&board, mover)?;
    }
    let mut any = dice(8);
    for turn in 0..TRIED {
        if board.trial.is_over() {
            break;
        }
        let mut choices = vec![];
        for mover in board.movers() {
            let choice = decide(&board, mover, turn as u64, &mut found);
            let choice = choice.map_err(|problem| format!("turn {turn}: {problem}"))?;
            choices.push(choice.or_else(|| board.any(mover, &mut any)).ok_or("there is no move")?);
        }
        board.make(&choices, &Budget::unlimited())?;
    }
    if game.games().any(|game| game.flags.has(Flags::HIDDEN)) {
        found.secret = secrets(&game)?;
    }
    for seed in 0..ENDINGS {
        found.sharp.add(sharp(&game, seed)?);
    }
    Ok(Ok(found))
}

/// Lets the computer choose twice with the same chance and work. Both have to give the same legal
/// move. None if it knows no way to solve a puzzle.
fn decide(
    board: &Board,
    mover: i32,
    seed: u64,
    found: &mut Found,
) -> Result<Option<usize>, String> {
    let mut run = || {
        let (mut effort, mut search) = (Effort::default(), Search::new(mover));
        let chance = &mut dice(seed);
        let best = effort.think(board.game, &board.trial, &mut search, chance, TRIAL_WORK);
        found.step = found.step.max(effort.longest);
        (best, search.playouts())
    };
    let (first, again) = (run(), run());
    if first != again {
        return Err(format!("{first:?} the first time, then {again:?}"));
    }
    match first.0 {
        Some(choice) if !board.is_open_to(mover, choice) => {
            Err(format!("move {choice} is not legal"))
        }
        None if players(board.game) > 1 => Err("it chose nothing".into()),
        None => {
            found.unsolved += 1;
            Ok(None)
        }
        choice => {
            found.moves += 1;
            Ok(choice)
        }
    }
}

/// Lets the computer think as the apps do, in small steps until its time is up and then one more,
/// and says when it had chosen.
fn keeps_time(board: &Board, mover: i32) -> Result<Duration, String> {
    let (mut search, mut chance) = (Search::new(mover), dice(3));
    let (start, mut work) = (Instant::now(), 20_000.0);
    let mut is_last = false;
    while !is_last {
        is_last = start.elapsed() >= THINKING;
        let began = Instant::now();
        search.think(board.game, &board.trial, &mut chance, work as u64, &CancelFlag::new());
        let took = began.elapsed().max(Duration::from_micros(100));
        work = (work * STEP_TIME.div_duration_f64(took).min(4.0)).clamp(1e3, 1e9);
    }
    let choice = search.best(board.game, &board.trial);
    let took = start.elapsed();
    if choice.is_some_and(|choice| !board.is_open_to(mover, choice)) {
        return Err(format!("after {took:.1?} it chose a move that is not legal"));
    }
    Ok(took)
}

/// Plays on at random and checks that the computer never chooses by what its player cannot see: in
/// two positions that look the same it has to make the same choice. Gives the number of turns at
/// which that was compared.
fn secrets(game: &Match) -> Result<usize, String> {
    let mut board = Board::start(game, 9)?;
    let (mut any, mut compared) = (dice(10), 0);
    for turn in 0..HIDDEN_TURNS {
        let Some(&mover) = board.movers().first().filter(|_| !board.trial.is_over()) else { break };
        let mut other = || look_alike(game, &board.trial, mover, &mut any);
        let twins = other().and_then(|one| {
            let two = (0..TWINS).filter_map(|_| other()).find(|two| picks(two) == picks(&one))?;
            Some([one, two])
        });
        if let Some(twins) = twins {
            let choices = twins.each_ref().map(|trial| {
                let mut search = Search::new(mover);
                search.think(game, trial, &mut dice(turn), HIDDEN_WORK, &CancelFlag::new());
                (search.best(game, trial), search.playouts())
            });
            if choices[0] != choices[1] {
                return Err(format!("turn {turn}: it knows what is hidden, {choices:?}"));
            }
            compared += 1;
        }
        let choice = board.any(mover, &mut any).ok_or("a player has no move")?;
        board.make(&[choice], &Budget::unlimited())?;
    }
    Ok(compared)
}

/// What a player sees of the legal moves: the sites to pick, but not whether something is there.
fn picks(trial: &MatchTrial) -> Vec<Option<[(SiteType, i32); 2]>> {
    let sites = |(from, to): (Place, Place)| [(from.kind, from.site), (to.kind, to.site)];
    trial.legal().iter().map(|m| m.chosen_places().map(sites)).collect()
}

/// Stops a search before it starts and while it runs, and says how long the second took.
fn stops(game: &Match, trial: &MatchTrial, mover: i32) -> Result<Duration, String> {
    let cancelled = CancelFlag::new();
    cancelled.cancel();
    let mut search = Search::new(mover);
    search.think(game, trial, &mut dice(1), u64::MAX, &cancelled);
    if search.playouts() != 0 {
        return Err("it went on although it was stopped".into());
    }
    let later = CancelFlag::new();
    let asked = thread::scope(|scope| {
        let stopper = scope.spawn(|| {
            thread::sleep(Duration::from_millis(20));
            later.cancel();
            Instant::now()
        });
        search.think(game, trial, &mut dice(1), u64::MAX, &later);
        stopper.join()
    });
    Ok(asked.map_err(|_| "the stopping thread failed")?.elapsed())
}

/// One line for a game in `target/checks/computer.tsv`.
fn line(game: &str, result: &Result<Verdict, String>) -> String {
    let result = match result {
        Ok(Ok(found)) => format!(
            "passes\t{}\t{}\t{}\t{}\t{:.0}\t{:.0}",
            found.moves,
            found.sharp.won,
            found.sharp.stopped,
            found.secret,
            found.answer.as_secs_f64() * 1000.0,
            found.step.as_secs_f64() * 1000.0
        ),
        Ok(Err(reason)) => format!("people only: {reason}"),
        Err(problem) => problem.replace(['\n', '\t'], " "),
    };
    format!("{game}\t{result}\n")
}

const COLUMNS: &str = "game, result, moves made, times it won at once, times it stopped the next \
    player, turns with secrets, milliseconds until it chose, milliseconds of the longest step";

fn lateness(result: &Result<Verdict, String>) -> Option<String> {
    result.as_ref().ok()?.as_ref().ok()?.late()
}

/// Checks the computer in all these games. The clock goes on while the Mac does other things, so a
/// game in which it was late gets a second look by itself. Nothing else is forgiven.
fn examine_all(
    games: &[String],
    library: &Library,
) -> Result<Vec<Result<Verdict, String>>, String> {
    let look = |games| suite::map(games, |game: &String| examine(game, library));
    let mut results = look(games)?;
    for (game, result) in games.iter().zip(&mut results) {
        if let Some(problem) = lateness(result) {
            println!("{game}: {problem}. Once more by itself.");
            *result = look(from_ref(game))?.pop().ok_or("the second look gave nothing")?;
        }
        if let Some(problem) = lateness(result) {
            *result = Err(problem);
        }
    }
    Ok(results)
}

/// Runs the check on those games whose name contains one of the words, or on every game. Then it
/// writes the results to `target/checks/computer.tsv`.
pub(crate) fn check(wanted: &[&str]) -> Result<bool, String> {
    let (mut games, library) = (reference::games()?, pack::library()?);
    games.retain(|game| wanted.is_empty() || wanted.iter().any(|part| game.contains(part)));
    let results = examine_all(&games, &library)?;
    let (mut all, mut passed, mut refused, mut failed) = (Found::default(), 0, 0, 0);
    let (mut step, mut answer) = ((Duration::ZERO, ""), (Duration::ZERO, ""));
    let mut lines = String::new();
    for (game, result) in games.iter().zip(results) {
        lines += &line(game, &result);
        match result {
            Ok(Ok(found)) => {
                passed += 1;
                all.add(found);
                step = step.max((found.step, game));
                answer = answer.max((found.answer, game));
            }
            Ok(Err(reason)) => {
                refused += 1;
                println!("{game} is for people only: {reason}");
            }
            Err(problem) => {
                failed += 1;
                println!("{game}: {problem}");
            }
        }
    }
    println!(
        "computer: {passed} games pass with {} moves, {failed} fail, {refused} refused, \
         {} puzzle moves without help, {} turns with secrets compared, \
         {} wins at once taken, {} stopped",
        all.moves, all.unsolved, all.secret, all.sharp.won, all.sharp.stopped
    );
    let slowest = |what: &str, (time, game): (Duration, &str)| {
        println!("{what}: {:.0} ms in {game}", time.as_secs_f64() * 1000.0);
    };
    slowest("longest step", step);
    slowest("latest choice", answer);
    if wanted.is_empty() {
        suite::table("computer", COLUMNS, &lines)?;
    }
    Ok(failed == 0 && passed > 0)
}
