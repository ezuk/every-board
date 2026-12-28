//! How fast a few different games are played, so that a slowdown shows.

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use ludii_ai::Search;
use ludii_app::chance::Dice;
use ludii_core::budget::{Budget, CancelFlag};
use ludii_core::chance::Chance;
use ludii_core::error::Error;
use ludii_core::game::{Game, Match, MatchTrial};
use ludii_core::play::{Move, Play};
use ludii_core::rules::Mode;
use ludii_core::text::{Library, Selection, Source};

use crate::{pack, reference};

/// Games with different kinds of rules.
const GAMES: [&str; 12] = [
    "Tic-Tac-Toe",
    "Chess",
    "Xiangqi",
    "English Draughts",
    "Amazons",
    "Reversi",
    "Yavalath",
    "Oware",
    "Backgammon",
    "Chinese Checkers",
    "Konane",
    "Surakarta",
];

/// How long playouts are started for, and how long the computer thinks, in each game.
const PLAYING: Duration = Duration::from_secs(2);
const THINKING: Duration = Duration::from_secs(1);
/// The work of one step of thinking.
const STEP: u64 = 100_000;

/// A playout stops here if the game has not ended.
const MOST_TURNS: usize = 1000;

/// How many positions legal moves are generated in.
const POSITIONS: usize = 40;

/// Each measurement is made several times and the fastest counts, which keeps out most of what
/// else the computer is doing.
const REPEATS: u32 = 10;
const REPLAYS: u32 = 3;
/// How many copies of a position are timed together, because one takes too little time.
const COPIES: u32 = 100;

/// The speed of one game.
#[derive(Default)]
struct Speed<'a> {
    playouts: u32,
    turns: usize,
    applying: Duration,
    /// The time that the slowest turn took.
    longest: Duration,
    /// Positions of the first playout, each with the rules of its round.
    seen: Vec<(&'a Game, Play)>,
}

/// Prints a line for each of these games, or for those of the list above. The columns are: reading
/// the text, building the game from it, working out the legal moves of a position, making a move
/// with the legal moves after it, copying a position, playing a whole random game again, random
/// games a second, the same for the computer while it thinks, turns in a game, and the slowest turn.
pub(crate) fn run(wanted: &[&str]) -> Result<bool, String> {
    let wanted = if wanted.is_empty() { &GAMES[..] } else { wanted };
    let (games, library) = (reference::games()?, pack::library()?);
    let titles = "read ms, build ms, legal us, apply us, copy us, replay ms, playouts/s, search/s, turns, longest ms";
    let titles: String = titles.split(", ").map(|title| format!("{title:>11}")).collect();
    println!("{:<24}{titles}", "game");
    for &name in wanted {
        let ends = |path: &&String| path.rsplit('/').next() == Some(name);
        let path = games.iter().find(ends).ok_or_else(|| format!("There is no game {name}"))?;
        let numbers: String = line(path, &library)?.map(|n| format!("{n:>11.1}")).concat();
        println!("{name:<24}{numbers}");
    }
    Ok(true)
}

/// The numbers for one game, in the order of the columns.
fn line(path: &str, library: &Library) -> Result<[f64; 10], String> {
    let text = pack::file_text(path)?;
    let source = Source { name: path, text: &text };
    let (reading, loaded) =
        fastest(REPEATS, || pack::load_text(source, |_| Ok(Selection::default()), library))?;
    let (building, game) = fastest(REPEATS, || pack::build_match(&loaded, library))?;
    let words = |error: Error| error.to_string();
    let speed = measure(&game).map_err(words)?;
    let (replaying, _) =
        fastest(REPLAYS, || play_out(&game, Dice::new(seed(1)), None)).map_err(words)?;
    let ms = |time: Duration| time.as_secs_f64() * 1e3;
    Ok([
        ms(reading),
        ms(building),
        generate(&speed.seen).map_err(words)?,
        ms(speed.applying) * 1e3 / speed.turns.max(1) as f64,
        copy(&speed.seen),
        ms(replaying),
        f64::from(speed.playouts) / speed.applying.as_secs_f64(),
        search(&game).map_err(words)?,
        speed.turns as f64 / f64::from(speed.playouts),
        ms(speed.longest),
    ])
}

/// Does something a few times. Gives the shortest time and the last result.
fn fastest<T, E>(times: u32, mut work: impl FnMut() -> Result<T, E>) -> Result<(Duration, T), E> {
    let mut timed = || {
        let start = Instant::now();
        work().map(|result| (start.elapsed(), result))
    };
    let mut best = timed()?;
    for _ in 1..times {
        let (time, result) = timed()?;
        best = (best.0.min(time), result);
    }
    Ok(best)
}

/// The seed of a playout.
fn seed(playout: u32) -> [u8; 32] {
    let mut seed = [1; 32];
    seed[..4].copy_from_slice(&playout.to_le_bytes());
    seed
}

/// The microseconds that copying a position takes, on average.
fn copy(seen: &[(&Game, Play)]) -> f64 {
    let start = Instant::now();
    for (_, play) in seen {
        for _ in 0..COPIES {
            std::hint::black_box(play.clone());
        }
    }
    start.elapsed().as_secs_f64() * 1e6 / (seen.len().max(1) as f64 * f64::from(COPIES))
}

/// How many games the computer plays in a second while it thinks about its first move.
fn search(game: &Match) -> Result<f64, Error> {
    let mut dice = Dice::new([3; 32]);
    let trial = game.start(&mut dice, &Budget::unlimited())?;
    let mut search = Search::new(i32::try_from(trial.play().state.turn.mover).unwrap_or(1));
    let start = Instant::now();
    while start.elapsed() < THINKING {
        search.think(game, &trial, &mut dice, STEP, &CancelFlag::new());
    }
    Ok(f64::from(search.playouts()) / start.elapsed().as_secs_f64())
}

/// Plays random games for a while. The same moves come out every time.
fn measure(game: &Match) -> Result<Speed<'_>, Error> {
    let mut speed = Speed::default();
    let start = Instant::now();
    while speed.playouts == 0 || start.elapsed() < PLAYING {
        speed.playouts += 1;
        // The moves of every replay are the same, so each has a fastest time.
        let mut fastest: Vec<Duration> = vec![];
        for replay in 0..REPLAYS {
            let seen = (speed.playouts == 1 && replay == 0).then_some(&mut speed.seen);
            let times = play_out(game, Dice::new(seed(speed.playouts)), seen)?;
            fastest.resize(times.len(), Duration::MAX);
            fastest.iter_mut().zip(times).for_each(|(best, time)| *best = time.min(*best));
        }
        speed.turns += fastest.len();
        speed.applying += fastest.iter().sum::<Duration>();
        speed.longest = fastest.into_iter().fold(speed.longest, Duration::max);
    }
    Ok(speed)
}

/// Plays one game to its end and gives the time that each turn took.
fn play_out<'a>(
    game: &'a Match,
    mut dice: Dice,
    mut seen: Option<&mut Vec<(&'a Game, Play)>>,
) -> Result<Vec<Duration>, Error> {
    let mut trial = game.start(&mut dice, &Budget::unlimited())?;
    let mut times = vec![];
    while times.len() < MOST_TURNS && !trial.is_over() && !trial.legal().is_empty() {
        let rules = game.game(&trial);
        if let Some(seen) = &mut seen {
            seen.push((rules, trial.play().clone()));
        }
        let choice = dice.below(trial.legal().len() as u32) as usize;
        let start = Instant::now();
        make(game, &mut trial, choice, &mut dice, &Budget::unlimited())?;
        times.push(start.elapsed());
    }
    Ok(times)
}

/// Makes a choice. If all players move at once, it goes with the first move of each of the others.
pub(crate) fn make(
    game: &Match,
    trial: &mut MatchTrial,
    choice: usize,
    dice: &mut Dice,
    budget: &Budget,
) -> Result<(), Error> {
    if game.game(trial).mode == Mode::Simultaneous {
        let choices = with_others(choice, trial.legal());
        game.apply_together(trial, &choices, dice, budget)?;
    } else {
        game.apply(trial, choice, dice, budget)?;
    }
    Ok(())
}

/// A choice together with the first move of every other player who has one, in the order of the
/// players.
fn with_others(choice: usize, legal: &[Move]) -> Vec<usize> {
    let first = legal.iter().enumerate().map(|(at, m)| (m.mover, at));
    let mut choices: BTreeMap<_, _> = first.rev().collect();
    choices.insert(legal[choice].mover, choice);
    choices.into_values().collect()
}

/// The microseconds that working out the legal moves of a position takes, on average.
fn generate(seen: &[(&Game, Play)]) -> Result<f64, Error> {
    let step = seen.len().div_ceil(POSITIONS).max(1);
    let mut total = Duration::ZERO;
    let mut dice = Dice::new([2; 32]);
    for (rules, play) in seen.iter().step_by(step) {
        let mut fastest = Duration::MAX;
        for _ in 0..REPEATS {
            let play = play.clone();
            let start = Instant::now();
            let trial = rules.resume(play, &mut dice, &Budget::unlimited());
            fastest = fastest.min(start.elapsed());
            std::hint::black_box(trial?);
        }
        total += fastest;
    }
    Ok(total.as_secs_f64() * 1e6 / seen.len().div_ceil(step).max(1) as f64)
}
