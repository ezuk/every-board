//! Takes moves of random games back, and stops others half way, to see that nothing is left of them.
//! Also makes every move twice, to see that it leads to the same.
//!
//! In a build with debug assertions, every look ahead of the rules themselves is checked as well.

use ludii_app::chance::Dice;
use ludii_core::budget::{Budget, CancelFlag};
use ludii_core::chance::Chance;
use ludii_core::game::{Game, Match, MatchTrial};
use ludii_core::play::{Move, Play};
use ludii_core::rules::{Context, Vars};
use ludii_core::text::Selection;

use crate::{pack, reference, speed, suite};

/// How many turns of each game are played.
const TURNS: usize = 60;

/// How many moves are taken back in each position, and how many after each of those.
const MOVES: usize = 24;
const REPLIES: usize = 4;

/// The work that one try to make a move, all the turns of a game and all the moves tried in one
/// position may take, as powers of two. A game ends when its share is used up.
const WORK: u32 = 24;
const PLAYING: u32 = 22;
const TRYING: u32 = 20;

/// Checks all games, or those with one of these in their name.
pub(crate) fn run(wanted: &[&str]) -> Result<bool, String> {
    let library = pack::library()?;
    let mut games = reference::games()?;
    games.retain(|game| wanted.is_empty() || wanted.iter().any(|part| game.contains(part)));
    suite::run("back", &games, Clone::clone, |name| {
        let loaded = pack::load(name, |_| Ok(Selection::default()), &library)?;
        check(&pack::build_match(&loaded, &library)?)
    })
}

fn check(game: &Match) -> Result<(), String> {
    let mut dice = Dice::new([7; 32]);
    let start = game.start(&mut dice, &Budget::unlimited());
    let mut trial = start.map_err(|error| error.to_string())?;
    let playing = Budget::new(1 << PLAYING, CancelFlag::new());
    for turn in 0..TURNS {
        if trial.is_over() || trial.legal().is_empty() {
            break;
        }
        let choice = dice.below(trial.legal().len() as u32) as usize;
        stop_half_way(game, &trial, choice, &dice)
            .map_err(|work| format!("turn {turn} left something behind after {work} units"))?;
        let (mut next, mut again, mut same) = (trial.clone(), trial.clone(), dice.clone());
        if speed::make(game, &mut next, choice, &mut dice, &playing).is_err() {
            break;
        }
        let _ = speed::make(game, &mut again, choice, &mut same, &Budget::unlimited());
        if (next.play(), next.legal()) != (again.play(), again.legal()) {
            return Err(format!("turn {turn} went another way the second time"));
        }
        let trying = Budget::new(1 << TRYING, CancelFlag::new());
        try_all(game.game(&trial), &trial, next.legal(), &dice, &trying)
            .map_err(|m| format!("in turn {turn}, {m:?} was not taken back"))?;
        trial = next;
    }
    Ok(())
}

/// Makes a move with too little work, and then with more and more. Gives the work after which it
/// neither was made nor left the game as it was.
fn stop_half_way(game: &Match, trial: &MatchTrial, choice: usize, dice: &Dice) -> Result<(), u64> {
    for work in (0..WORK).step_by(2).map(|power| (1 << power) - 1) {
        let mut stopped = trial.clone();
        let budget = Budget::new(work, CancelFlag::new());
        if speed::make(game, &mut stopped, choice, &mut dice.clone(), &budget).is_ok() {
            break;
        }
        if (stopped.play(), stopped.legal()) != (trial.play(), trial.legal()) {
            return Err(work);
        }
    }
    Ok(())
}

/// Makes and takes back some of the moves of a position, and replies to each of them. Gives the
/// first one that leaves something behind, or the last one if the legal moves are others afterwards.
fn try_all(
    game: &Game,
    trial: &MatchTrial,
    replies: &[Move],
    dice: &Dice,
    budget: &Budget,
) -> Result<(), Move> {
    let mut play = trial.play().clone();
    let mut chance = dice.clone();
    let vars = Vars::default();
    let ctx = &mut Context { game, play: &mut play, chance: &mut chance, budget, vars };
    for m in some(trial.legal(), MOVES) {
        ctx.ahead(|ahead| {
            ahead.make(m, true);
            let after = ahead.play.clone();
            some(replies, REPLIES).try_for_each(|reply| goes_back(reply, &after, ahead))
        })?;
        if ctx.play != trial.play() {
            return Err(m.clone());
        }
    }
    let legal =
        |play| game.resume(play, &mut dice.clone(), &Budget::new(1 << WORK, CancelFlag::new()));
    match (legal(play), legal(trial.play().clone())) {
        (Ok(tried), Ok(fresh)) if tried.legal() != fresh.legal() => {
            Err(trial.legal().last().cloned().unwrap_or_default())
        }
        _ => Ok(()),
    }
}

/// Makes a move and takes it back.
fn goes_back(m: &Move, before: &Play, ctx: &mut Context<'_>) -> Result<(), Move> {
    ctx.ahead(|ahead| ahead.make(m, true));
    if ctx.play == before { Ok(()) } else { Err(m.clone()) }
}

/// At most this many moves, from all over the list.
fn some(moves: &[Move], most: usize) -> impl Iterator<Item = &Move> {
    moves.iter().step_by(moves.len().div_ceil(most).max(1))
}
