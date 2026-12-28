//! Positions in which something is decided at once. The computer has to win if a move does so, and
//! otherwise must not let the next player win if it can help it.

use ludii_ai::Search;
use ludii_core::budget::{Budget, CancelFlag};
use ludii_core::game::{Flags, Match, MatchTrial};

use super::{Board, LONGEST, dice, players, turn};

/// How much work each random game may take, and how much it may take to look one move ahead at its
/// end.
const GAME_WORK: u64 = 1 << 25;
const LOOK_WORK: u64 = 1 << 22;
/// How much more work the computer gets than looking ahead takes, for its games in between.
const EXTRA_WORK: u64 = 400_000;
/// With how many different throws a move has to win in a game of chance.
const THROWS: u64 = 4;

/// What a move leads to at once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Outcome {
    Wins,
    /// Another player wins, or can with the next move.
    Loses,
    Open,
}

/// How many positions the computer has passed that called for something.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Sharp {
    /// It had to win at once.
    pub(super) won: usize,
    /// It had to stop the next player from winning.
    pub(super) stopped: usize,
}

impl Sharp {
    pub(super) fn add(&mut self, other: Self) {
        self.won += other.won;
        self.stopped += other.stopped;
    }
}

/// Whether the side of a seat has come first, and whether another has instead.
pub(super) fn first(trial: &MatchTrial, seat: i32) -> (bool, bool) {
    let players = &trial.play().state.players;
    let side = |player: i32| players.team(player as usize).ok_or(player);
    let own = side(trial.player_at(seat));
    let ranks = (0..).zip(trial.standing().ranks.iter());
    let mut first = ranks.filter(|&(_, &rank)| rank == 1.0).map(|(player, _)| side(player));
    let won = first.clone().any(|side| side == own);
    (won, !won && first.next().is_some())
}

/// The position after a move, with dice that depend on a number. None if that is too much work, or
/// the move cannot be made.
fn after(
    game: &Match,
    trial: &MatchTrial,
    choice: usize,
    throw: u64,
    budget: &Budget,
) -> Option<MatchTrial> {
    let mut next = trial.clone();
    game.apply(&mut next, choice, &mut dice(throw), budget).ok()?;
    budget.spend(u32::try_from(1 + next.legal().len()).ok()?).then_some(next)
}

/// What each legal move leads to, by trying every move and every reply. None if that is too much
/// work, or a move cannot be made.
fn foresee(game: &Match, trial: &MatchTrial, budget: &Budget) -> Option<Vec<Outcome>> {
    let mover = trial.seat_of(turn(trial));
    let look = |choice| {
        let next = after(game, trial, choice, 0, budget)?;
        match first(&next, mover) {
            (true, _) => return Some(Outcome::Wins),
            (_, true) => return Some(Outcome::Loses),
            _ => {}
        }
        let other = next.seat_of(turn(&next));
        for reply in (0..next.legal().len()).filter(|_| other != mover) {
            let answered = after(game, &next, reply, 0, budget)?;
            if first(&answered, other).0 && first(&answered, mover).1 {
                return Some(Outcome::Loses);
            }
        }
        Some(Outcome::Open)
    };
    (0..trial.legal().len()).map(look).collect()
}

/// Which legal moves win in a game of chance, whatever is thrown afterwards.
fn foresee_wins(game: &Match, trial: &MatchTrial, budget: &Budget) -> Option<Vec<Outcome>> {
    let mover = trial.seat_of(turn(trial));
    let look = |choice| {
        for throw in 0..THROWS {
            if !first(&after(game, trial, choice, throw, budget)?, mover).0 {
                return Some(Outcome::Open);
            }
        }
        Some(Outcome::Wins)
    };
    (0..trial.legal().len()).map(look).collect()
}

/// The last two positions of a random game, the last one first.
fn endings(game: &Match, seed: u64) -> Result<Vec<MatchTrial>, String> {
    let mut board = Board::start(game, seed)?;
    let (mut any, mut last) = (dice(seed + 20), [None, None]);
    let budget = Budget::new(GAME_WORK, CancelFlag::new());
    for _ in 0..LONGEST {
        let Some(&mover) = board.movers().first().filter(|_| !board.trial.is_over()) else {
            break;
        };
        let choice = board.any(mover, &mut any).ok_or("a player has no move")?;
        last = [Some(board.trial.clone()), last[0].take()];
        if board.make(&[choice], &budget).is_err() {
            break;
        }
    }
    Ok(last.into_iter().flatten().collect())
}

/// Plays a random game to its end and checks what the computer would have done in the last two
/// positions. A game with secrets, or one where all move at the same time, tells nothing.
pub(super) fn sharp(game: &Match, seed: u64) -> Result<Sharp, String> {
    let any = |flag| game.games().any(|game| game.flags.has(flag));
    let mut found = Sharp::default();
    if players(game) < 2 || any(Flags::HIDDEN) || any(Flags::SIMULTANEOUS) {
        return Ok(found);
    }
    let of_chance = game.games().any(|game| game.random);
    for trial in endings(game, seed)? {
        let budget = Budget::new(LOOK_WORK, CancelFlag::new());
        let outcomes = match of_chance {
            true => foresee_wins(game, &trial, &budget),
            false => foresee(game, &trial, &budget),
        };
        let Some(outcomes) = outcomes else { continue };
        let wanted = [Outcome::Wins, Outcome::Open].into_iter().find(|o| outcomes.contains(o));
        let Some(wanted) = wanted.filter(|&o| outcomes.iter().any(|&other| other != o)) else {
            continue;
        };
        let mut search = Search::new(turn(&trial));
        // It looks at every reply too, and goes on with its games in between.
        let work = 4 * (LOOK_WORK - budget.left()) + EXTRA_WORK;
        search.think(game, &trial, &mut dice(seed), work, &CancelFlag::new());
        let choice = search.best(game, &trial).ok_or("it chose nothing")?;
        if outcomes.get(choice) != Some(&wanted) {
            let better: Vec<usize> =
                (0..outcomes.len()).filter(|&at| outcomes[at] == wanted).collect();
            let result = outcomes.get(choice);
            return Err(format!(
                "game {seed}: move {choice} {result:?}, but these are {wanted:?}: {better:?}"
            ));
        }
        match wanted {
            Outcome::Wins => found.won += 1,
            _ => found.stopped += 1,
        }
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use ludii_core::text::{Library, Selection};

    use super::super::CORE;
    use super::*;
    use crate::{pack, suite};

    /// How many random games are tried to find one that can be won at once.
    const TRIES: u64 = 100;
    /// By its usual rules a game of Oware ends when a player cannot move, so there is never a
    /// choice between winning at once and something else. By these there is.
    const OWARE: &str = "End Rules/25 Counters";

    fn build(name: &str, library: &Library) -> Result<Match, String> {
        let options = if name.ends_with("/Oware") { vec![OWARE.to_owned()] } else { vec![] };
        let choose = |_: &_| Ok(Selection { options, ruleset: None });
        pack::build_match(&pack::load(name, choose, library)?, library)
    }

    #[test]
    fn it_wins_at_once_in_each_of_the_core_games() {
        let library = pack::library().unwrap();
        let won = suite::map(&CORE, |name| {
            let game = build(name, &library)?;
            for seed in 0..TRIES {
                if sharp(&game, seed)?.won > 0 {
                    return Ok(seed);
                }
            }
            Err(format!("no game of {TRIES} could be won at once"))
        });
        for (name, won) in CORE.iter().zip(won.unwrap()) {
            println!("{name}: {won:?}");
            assert!(won.is_ok(), "{name}: {won:?}");
        }
    }
}
