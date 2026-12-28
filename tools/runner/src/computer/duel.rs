//! Matches of the computer against random play.

use std::cmp::Ordering;

use ludii_ai::{Search, can_play};
use ludii_core::budget::Budget;
use ludii_core::game::{Match, MatchTrial};

use super::sharp::first;
use super::{Board, CORE, Effort, LONGEST, build, dice, named, players};
use crate::{pack, suite};

/// How many games are played, unless another number is given: a hundred with each seat of a game for
/// two.
const GAMES: u64 = 200;
/// The work for one move, unless another amount is given. An app gives it more: a Mac does about
/// eight times as much in the second that the computer may think.
const WORK: u64 = 500_000;
/// The part of all points that the computer needs to clearly beat random play. A win is a point and
/// a draw half of one, so equal play would give half of them.
const NEEDED: f64 = 0.75;

/// How the computer has done in some games.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Score {
    wins: u32,
    draws: u32,
    losses: u32,
}

impl Score {
    fn one(result: Ordering) -> Self {
        let count = |wanted| u32::from(result == wanted);
        Self {
            wins: count(Ordering::Greater),
            draws: count(Ordering::Equal),
            losses: count(Ordering::Less),
        }
    }

    fn add(&mut self, other: Self) {
        self.wins += other.wins;
        self.draws += other.draws;
        self.losses += other.losses;
    }

    fn points(self) -> f64 {
        f64::from(self.wins) + f64::from(self.draws) / 2.0
    }

    /// Whether this is clearly better than random play.
    fn is_clear(self) -> bool {
        let games = f64::from(self.wins + self.draws + self.losses);
        games > 0.0 && self.points() >= NEEDED * games
    }

    fn text(self) -> String {
        format!("{}-{}-{}", self.wins, self.draws, self.losses)
    }
}

/// One game: its result for the computer, what thinking cost, and for how many moves of a puzzle
/// there was no help.
struct Played {
    score: Score,
    effort: Effort,
    unsolved: u32,
}

/// One game of the computer in one seat against random moves in the others.
fn play(game: &Match, seat: i32, seed: u64, work: u64) -> Result<Played, String> {
    let mut board = Board::start(game, seed)?;
    let (mut own, mut other) = (dice(seed ^ 0x1111), dice(seed ^ 0x2222));
    let (mut effort, mut unsolved) = (Effort::default(), 0);
    let mut kept: Option<Search> = None;
    for _ in 0..LONGEST {
        if board.trial.is_over() {
            break;
        }
        let mut choices = vec![];
        for mover in board.movers() {
            let choice = if board.trial.seat_of(mover) == seat {
                let mut search = kept.take().unwrap_or_else(|| Search::new(mover));
                let best = effort.think(game, &board.trial, &mut search, &mut own, work);
                if best.is_some() && search.go_on() {
                    kept = Some(search);
                }
                unsolved += u32::from(best.is_none());
                best.or_else(|| board.any(mover, &mut other))
            } else {
                board.any(mover, &mut other)
            };
            choices.push(choice.ok_or("a player has no move")?);
        }
        board.make(&choices, &Budget::unlimited())?;
    }
    Ok(Played { score: Score::one(result(&board.trial, seat)), effort, unsolved })
}

/// Whether a seat won or lost. Coming neither first nor last counts as a draw, and so does a first
/// place that everyone shares.
fn result(trial: &MatchTrial, seat: i32) -> Ordering {
    let ranks = &trial.standing().ranks;
    if ranks.len() == 2 {
        let solved = ranks[1] == 1.0 || !trial.standing().winners.is_empty();
        return if solved { Ordering::Greater } else { Ordering::Less };
    }
    let player = trial.player_at(seat);
    let rank = usize::try_from(player).ok().and_then(|at| ranks.get(at).copied()).unwrap_or(0.0);
    let others = || ranks.iter().copied().skip(1);
    let is_last = rank > 0.0
        && others().all(|other| other <= rank)
        && others().any(|other| other > 0.0 && other < rank);
    match first(trial, seat) {
        (true, _) if others().any(|other| other != 1.0) => Ordering::Greater,
        // A whole team loses to another.
        (false, true) if is_last || trial.play().state.players.team(1).is_some() => Ordering::Less,
        (false, false) if is_last => Ordering::Less,
        _ => Ordering::Equal,
    }
}

/// Plays the computer against random moves in a game, or in each of the six core games for `core`.
/// Fails if it does not clearly beat them. Writes the results to `target/checks/duels.tsv`.
pub(crate) fn duel(game: &str, games: &str, work: &str) -> Result<bool, String> {
    let number = |text: &str, usual: u64| match text {
        "" => Ok(usual),
        text => text.parse().map_err(|_| format!("{text} is not a number")),
    };
    let (games, work) = (number(games, GAMES)?, number(work, WORK)?);
    let names = match game {
        "core" => CORE.map(str::to_owned).to_vec(),
        game => vec![named(game)?],
    };
    let mut lines = String::new();
    let mut clear = true;
    for name in names {
        let seats = compete(&name, games, work)?;
        let mut all = Score::default();
        seats.iter().for_each(|&seat| all.add(seat));
        let by_seat = seats.iter().map(|seat| seat.text()).collect::<Vec<_>>().join(", ");
        let played = all.wins + all.draws + all.losses;
        let Score { wins, draws, losses } = all;
        lines += &format!("{name}\t{played}\t{wins}\t{draws}\t{losses}\t{by_seat}\n");
        if !all.is_clear() {
            println!("{name}: that is less than {NEEDED} of all points");
            clear = false;
        }
    }
    let columns = format!("game, games, wins, draws, losses, the same by seat; {work} work a move");
    suite::table("duels", &columns, &lines)?;
    Ok(clear)
}

/// Plays one game many times, several at once, with the same dice for every seat that the computer
/// takes in turn. Prints how it went, and gives the results for each seat.
fn compete(name: &str, games: u64, work: u64) -> Result<Vec<Score>, String> {
    let built = build(name, &pack::library()?)?;
    can_play(&built).map_err(|why| why.to_string())?;
    let players = players(&built).max(1) as u64;
    let numbers: Vec<u64> = (0..games.next_multiple_of(players)).collect();
    let results = suite::map(&numbers, |&number| {
        let seat = i32::try_from(number % players + 1).map_err(|e| e.to_string())?;
        play(&built, seat, number / players, work)
    })?;
    // Some games are far easier to win from one seat than from another.
    let mut seats = vec![Score::default(); players as usize];
    let (mut all, mut effort, mut unsolved) = (Score::default(), Effort::default(), 0);
    for (played, number) in results.into_iter().zip(numbers) {
        let played = played?;
        seats[(number % players) as usize].add(played.score);
        all.add(played.score);
        effort.add(played.effort);
        unsolved += played.unsolved;
    }
    let help = if unsolved > 0 { format!("; no help for {unsolved} moves") } else { String::new() };
    println!(
        "{name}: {} wins, {} draws, {} losses; {} playouts, {:.0} a second; longest step {:.1} ms{help}",
        all.wins,
        all.draws,
        all.losses,
        effort.playouts,
        effort.playouts as f64 / effort.time.as_secs_f64().max(1e-9),
        effort.longest.as_secs_f64() * 1000.0,
    );
    Ok(seats)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_clear_lead_passes() {
        let score = |wins, draws, losses| Score { wins, draws, losses };
        assert!(score(150, 0, 50).is_clear());
        assert!(score(100, 100, 0).is_clear());
        assert!(!score(149, 0, 51).is_clear());
        assert!(!score(100, 0, 100).is_clear());
        assert!(!score(0, 200, 0).is_clear());
        assert!(!Score::default().is_clear());
    }

    #[test]
    fn a_computer_without_time_to_think_does_not_pass() {
        // It then takes any move, as random play does.
        let seats = compete(CORE[0], 100, 0).unwrap();
        let mut all = Score::default();
        seats.iter().for_each(|&seat| all.add(seat));
        assert!(!all.is_clear(), "{}", all.text());
    }

    #[test]
    fn a_computer_that_thinks_passes() {
        let seats = compete(CORE[0], 40, 400_000).unwrap();
        let mut all = Score::default();
        seats.iter().for_each(|&seat| all.add(seat));
        assert!(all.is_clear(), "{}", all.text());
    }
}
