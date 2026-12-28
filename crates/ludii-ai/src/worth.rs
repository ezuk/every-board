//! What a position is worth to each seat, from 0 for last to 1 for first.
//!
//! A seat stands for whoever plays. It is the number of their player until players swap sides.

use ludii_core::game::{Flags, Match, MatchTrial};

/// How far scores can move the value of an unfinished game away from the middle.
const LEAD: f64 = 0.6;

/// The worth for every seat. Nobody comes first and is worth nothing.
///
/// Players with a place get what it says. Where an unfinished game keeps scores, the others are
/// compared by them, and otherwise they are all in the middle. A team wins with any of its players,
/// and shares what they have until then.
pub(crate) fn of(game: &Match, trial: &MatchTrial) -> Vec<f64> {
    let standing = trial.standing();
    let players = standing.players();
    if players == 1 {
        return vec![0.0, f64::from(u8::from(is_won(trial, 1)))];
    }
    let scored = game.has_rounds() || game.game(trial).flags.has(Flags::SCORE);
    let ranks = &standing.ranks;
    let open: Vec<usize> = (1..ranks.len()).filter(|&player| ranks[player] == 0.0).collect();
    let value = |player: usize| {
        if ranks[player] > 0.0 {
            return place(ranks[player], players);
        }
        if !scored || trial.is_over() || open.len() < 2 {
            return 0.5;
        }
        let score = |player: usize| standing.scores.get(player).copied().unwrap_or(0);
        let beaten: f64 = open
            .iter()
            .filter(|&&other| other != player)
            .map(|&other| match score(player).cmp(&score(other)) {
                std::cmp::Ordering::Greater => 1.0,
                std::cmp::Ordering::Equal => 0.5,
                std::cmp::Ordering::Less => 0.0,
            })
            .sum();
        0.5 + LEAD * (beaten / (open.len() - 1) as f64 - 0.5)
    };
    let shared = |seat| {
        if is_won(trial, seat) {
            return 1.0;
        }
        let values: Vec<f64> = side(trial, seat).map(value).collect();
        values.iter().sum::<f64>() / values.len().max(1) as f64
    };
    [0.0].into_iter().chain((1..=players).map(shared)).collect()
}

/// Ranks go from 1 for the first to the number of players for the last.
fn place(rank: f64, players: i32) -> f64 {
    (f64::from(players) - rank) / f64::from((players - 1).max(1))
}

/// The players who win and lose with a seat: its own one, and the others of their team.
fn side(trial: &MatchTrial, seat: i32) -> impl Iterator<Item = usize> {
    let players = &trial.play().state.players;
    let own = usize::try_from(trial.player_at(seat)).unwrap_or(0);
    let team = players.team(own);
    let all = 1..trial.standing().ranks.len();
    all.filter(move |&player| player == own || team.is_some() && players.team(player) == team)
}

/// How many pieces a seat and its team have, and how many the others have.
pub(crate) fn pieces(trial: &MatchTrial, seat: i32) -> [i32; 2] {
    let owned = &trial.play().state.owned;
    let count = |player: usize| {
        let kinds = owned.components(player).iter();
        kinds.map(|&kind| owned.locations(player, kind as i32).len() as i32).sum::<i32>()
    };
    let ours = side(trial, seat).map(count).sum();
    let all: i32 = (1..trial.standing().ranks.len()).map(count).sum();
    [ours, all - ours]
}

/// Whether a seat has come first, or someone of its team.
pub(crate) fn is_won(trial: &MatchTrial, seat: i32) -> bool {
    let standing = trial.standing();
    side(trial, seat).any(|player| standing.ranks[player] == 1.0)
        || standing.players() == 1 && !standing.winners.is_empty()
}

/// The seat whose turn it is.
pub(crate) fn mover(trial: &MatchTrial) -> i32 {
    trial.seat_of(i32::try_from(trial.play().state.turn.mover).unwrap_or(0))
}

/// Whether two seats are not on the same side.
pub(crate) fn are_opponents(trial: &MatchTrial, seat: i32, other: i32) -> bool {
    let other = usize::try_from(trial.player_at(other)).unwrap_or(0);
    side(trial, seat).all(|player| player != other)
}

/// Whether a seat can no longer do well: an opponent has come first, or it has a place in the worse
/// half.
pub(crate) fn is_beaten(trial: &MatchTrial, seat: i32) -> bool {
    if is_won(trial, seat) {
        return false;
    }
    let (standing, player) = (trial.standing(), trial.player_at(seat));
    let rank = usize::try_from(player).ok().and_then(|at| standing.ranks.get(at));
    let low = rank.is_some_and(|&rank| rank > 0.0 && place(rank, standing.players()) < 0.5);
    let mut others = 1..=standing.players();
    low || others.any(|other| are_opponents(trial, seat, other) && is_won(trial, other))
}
