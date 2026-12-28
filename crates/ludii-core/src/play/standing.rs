//! Who is still in the game, and how those who are not have done.

use std::sync::Arc;

/// How a finished game ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Outcome {
    /// The winner. 0 when nobody won, one more than the number of players for a tie, and -1 when
    /// the game was abandoned.
    pub winner: i32,
    /// What brought it to an end.
    pub ending: Ending,
}

/// What brought a game to an end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ending {
    /// The rules of the game.
    Natural,
    /// Too many moves.
    MoveLimit,
    /// Too many turns.
    TurnLimit,
}

/// A result that the rules can give.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Ahead of everyone still playing.
    Win,
    /// Behind everyone still playing.
    Loss,
    /// Level with everyone still playing.
    Draw,
    /// Everyone wins.
    Tie,
    /// The game stops without a result.
    Abandon,
}

/// Results so far. Players are counted from 1. Entry 0 of the ranks is for nobody, who can win in
/// Java. Copies share the ranks and scores until they are written to.
#[derive(Clone, Debug, PartialEq)]
pub struct Standing {
    /// How the game ended, if it has.
    pub outcome: Option<Outcome>,
    /// Players who have won, in order.
    pub winners: Vec<i32>,
    /// Players who have lost, in order.
    pub losers: Vec<i32>,
    /// The rank of each player: 1 is best, 0 is not known yet, and halves are shared places.
    pub ranks: Arc<[f64]>,
    /// The score of each player.
    pub scores: Arc<[i32]>,
    /// What each player is paid. There is nothing here until the rules pay someone.
    pub payoffs: Vec<f64>,
    /// A bit for each player still in the game.
    pub(super) active: u32,
    /// How many losses the end rules have given since the last move.
    recent_losses: i32,
}

impl Standing {
    /// The start of a game: everyone is playing.
    pub fn new(players: usize) -> Self {
        Self {
            outcome: None,
            winners: vec![],
            losers: vec![],
            ranks: vec![0.0; players + 1].into(),
            scores: vec![0; players + 1].into(),
            payoffs: vec![],
            active: (1 << players) - 1,
            recent_losses: 0,
        }
    }

    /// How many players the game has.
    pub fn players(&self) -> i32 {
        self.ranks.len() as i32 - 1
    }

    /// Whether the player is still in the game.
    pub fn is_active(&self, player: i32) -> bool {
        (1..=self.players()).contains(&player) && self.active & (1 << (player - 1)) != 0
    }

    /// Whether anyone is still in the game.
    pub fn any_active(&self) -> bool {
        self.active != 0
    }

    /// How many players are still in the game.
    pub fn active_count(&self) -> i32 {
        self.active.count_ones() as i32
    }

    /// Players still in the game, in order.
    pub fn active_players(&self) -> impl Iterator<Item = i32> + use<> {
        let active = self.active;
        (1..=self.players()).filter(move |player| active & (1 << (player - 1)) != 0)
    }

    /// The next player after `player` who is still in the game, or `player` if there is none.
    pub fn next_active(&self, player: i32) -> i32 {
        self.around(player, 1)
    }

    /// The player before `player` who is still in the game, or `player` if there is none.
    pub fn previous_active(&self, player: i32) -> i32 {
        self.around(player, -1)
    }

    fn around(&self, player: i32, step: i32) -> i32 {
        let players = self.players().max(1);
        let others = (1..=players).map(|n| (player - 1 + n * step).rem_euclid(players) + 1);
        others.into_iter().find(|&other| self.is_active(other)).unwrap_or(player)
    }

    /// Takes everyone out of the game.
    pub fn retire_all(&mut self) {
        self.active = 0;
    }

    fn retire(&mut self, player: i32) {
        if player > 0 {
            self.active &= !(1 << (player - 1));
        }
    }

    /// Ends the game if somebody has the first place.
    fn crown_first(&mut self) {
        self.outcome = self.first().map(natural).or(self.outcome);
    }

    fn end(&mut self, winner: i32) {
        self.outcome = Some(Outcome { winner, ending: Ending::Natural });
    }

    /// The first player ranked 1, if any.
    fn first(&self) -> Option<i32> {
        self.ranked().find(|&(_, rank)| rank == 1.0).map(|(player, _)| player)
    }

    fn ranked(&self) -> impl DoubleEndedIterator<Item = (i32, f64)> + use<> {
        (1..).zip(self.ranks.iter().copied().skip(1)).collect::<Vec<_>>().into_iter()
    }

    /// The rank of anyone who draws now.
    pub fn draw_rank(&self) -> f64 {
        f64::from(self.active_count() + 1) / 2.0 + self.winners.len() as f64
    }

    /// Gives every player without a rank the same one.
    fn rank_rest(&mut self, rank: f64) {
        Arc::make_mut(&mut self.ranks)
            .iter_mut()
            .skip(1)
            .filter(|r| **r == 0.0)
            .for_each(|r| *r = rank);
    }

    /// Starts a new round of end rules, after a move.
    pub fn begin_verdicts(&mut self) {
        self.recent_losses = 0;
    }

    /// Gives everyone the same result.
    pub fn decide_all(&mut self, verdict: Verdict) {
        let alone = self.players() == 1;
        match verdict {
            Verdict::Win if !alone => {
                let unranked = self.ranked().filter(|&(_, rank)| rank == 0.0);
                self.winners.extend(unranked.map(|(player, _)| player));
                self.rank_rest(1.0);
                self.retire_all();
                self.end(0);
            }
            Verdict::Loss if !alone => {
                self.rank_rest(f64::from(self.players()));
                self.retire_all();
                self.end(0);
            }
            Verdict::Win | Verdict::Loss => {
                Arc::make_mut(&mut self.ranks).iter_mut().for_each(|rank| *rank = 0.0);
                self.retire_all();
                self.end(0);
            }
            Verdict::Draw => self.draw(),
            Verdict::Tie => self.stop(self.players() + 1),
            Verdict::Abandon => self.stop(-1),
        }
    }

    /// Gives one player a result. `next` is the player whose turn comes next, and passes on when
    /// that player loses.
    pub fn decide(&mut self, player: i32, verdict: Verdict, next: &mut i32) {
        match verdict {
            Verdict::Win => self.win(player),
            Verdict::Loss => {
                if self.is_active(player) {
                    self.lose(player, next);
                }
                // Java counts losses of players who were already out, too.
                self.recent_losses += 1;
            }
            Verdict::Draw => self.draw(),
            Verdict::Tie => self.stop(self.players() + 1),
            Verdict::Abandon => self.stop(-1),
        }
    }

    fn stop(&mut self, winner: i32) {
        self.retire_all();
        self.end(winner);
    }

    /// The first place that no player has.
    pub fn free_place(&self) -> i32 {
        let taken = |place: &i32| self.ranked().any(|(_, rank)| rank == f64::from(*place));
        (1..).find(|place| !taken(place)).unwrap_or(1)
    }

    /// Makes a player a winner, who then plays no more. There is no place behind the last.
    pub fn win_place(&mut self, player: i32, place: i32) {
        if !(1..=self.players()).contains(&player) {
            return;
        }
        self.retire(player);
        self.winners.push(player);
        if place <= self.players() {
            Arc::make_mut(&mut self.ranks)[player as usize] = place.into();
        }
    }

    /// Gives the next place from the top. When nobody wins, that takes a place too.
    fn win(&mut self, player: i32) {
        if !(0..=self.players()).contains(&player) {
            return;
        }
        self.retire(player);
        let rank = self.winners.len() as f64 + 1.0;
        self.winners.push(player);
        Arc::make_mut(&mut self.ranks)[player as usize] = rank;
        if let (1, Some(last)) = (self.active_count(), self.active_players().next()) {
            Arc::make_mut(&mut self.ranks)[last as usize] = rank + 1.0;
            self.losers.push(last);
            self.retire(last);
        }
        if !self.any_active() {
            self.crown_first();
        }
    }

    fn lose(&mut self, player: i32, next: &mut i32) {
        self.retire(player);
        if *next == player && self.players() != 1 {
            *next = self.next_active(player);
        }
        if self.players() == 1 {
            return self.stop(0);
        }
        // Players who lose at the same moment share the mean of their places.
        let rank = f64::from(self.players() - self.losers.len() as i32);
        let earlier = rank + 1.0 + 0.5 * f64::from(self.recent_losses - 1);
        let shared = earlier - 0.5;
        Arc::make_mut(&mut self.ranks)[player as usize] = shared;
        self.losers.push(player);
        Arc::make_mut(&mut self.ranks)
            .iter_mut()
            .skip(1)
            .filter(|r| **r == earlier)
            .for_each(|r| *r = shared);
        if !self.any_active() {
            self.crown_first();
        } else if let (1, Some(last)) = (self.active_count(), self.active_players().next()) {
            Arc::make_mut(&mut self.ranks)[last as usize] = self.winners.len() as f64 + 1.0;
            let best = self.ranks.iter().skip(1).copied().fold(10_000.0, f64::min);
            let winner = self.ranked().find(|&(_, rank)| rank == best);
            if let Some((winner, _)) = winner {
                self.end(winner);
                self.winners.push(winner);
            }
            self.retire(last);
        }
    }

    fn draw(&mut self) {
        self.share_places();
        self.retire_all();
    }

    /// Ends the game with a draw for those who have no place yet.
    fn share_places(&mut self) {
        if self.players() == 1 {
            Arc::make_mut(&mut self.ranks)[1] = 0.0;
        } else {
            self.rank_rest(self.draw_rank());
        }
        self.end(self.last_first().unwrap_or(0));
    }

    /// The last player ranked 1, if any.
    fn last_first(&self) -> Option<i32> {
        self.ranked().rev().find(|&(_, rank)| rank == 1.0).map(|(player, _)| player)
    }

    /// Ends a game that has gone on too long.
    pub fn time_out(&mut self, ending: Ending) {
        self.draw();
        self.outcome = self.outcome.map(|outcome| Outcome { ending, ..outcome });
    }

    /// Gives the first place that is still free to a whole team. `team_of` finds a player's team.
    ///
    /// The last team left is ranked, but Java leaves its players in the game.
    pub fn win_as_team(&mut self, team: i32, team_of: impl Fn(i32) -> Option<i32>) {
        let players = self.players();
        let members = |team| -> Vec<i32> {
            (1..=players).filter(|&player| team_of(player) == Some(team)).collect()
        };
        let winners = members(team);
        let place = self.free_place();
        winners.iter().for_each(|&player| self.win_place(player, place));
        let below = place + winners.len() as i32;
        let mut teams: Vec<_> = self.active_players().map(&team_of).collect();
        teams.sort_unstable();
        teams.dedup();
        match teams[..] {
            [] => self.crown_first(),
            // Java takes a team with number 0 for no team at all.
            [Some(last)] if last != 0 => {
                for player in members(last) {
                    Arc::make_mut(&mut self.ranks)[player as usize] = f64::from(below);
                    self.crown_first();
                }
            }
            _ => {}
        }
    }

    /// Ends a match that was won with `place`. The others share the last place.
    pub fn close_match(&mut self, place: i32) {
        let last = f64::from(place + self.active_count());
        for player in self.active_players() {
            Arc::make_mut(&mut self.ranks)[player as usize] = last;
        }
        self.retire_all();
        self.crown_first();
    }

    /// Gives a match any other result than a win. Everyone plays on, so that a later rule can still
    /// decide otherwise, and Java does nothing about a loss.
    pub fn stop_match(&mut self, verdict: Verdict) {
        match verdict {
            Verdict::Draw => self.share_places(),
            Verdict::Tie => self.end(self.players() + 1),
            Verdict::Abandon => self.end(-1),
            Verdict::Win | Verdict::Loss => {}
        }
    }

    /// Ranks everyone by score and ends the game.
    pub fn rank_by_score(&mut self, lowest_first: bool) {
        let sign = if lowest_first { -1.0 } else { 1.0 };
        let worth: Vec<f64> = self.scores.iter().map(|&score| sign * f64::from(score)).collect();
        self.rank_by(&worth);
        self.crown_best();
    }

    /// Pays a player. Payments to anyone else are lost.
    pub fn pay(&mut self, player: i32, payoff: f64) {
        self.payoffs.resize(self.ranks.len(), 0.0);
        let known = usize::try_from(player).ok();
        if let Some(paid) = known.and_then(|player| self.payoffs.get_mut(player)) {
            *paid = payoff;
        }
    }

    /// Ranks everyone by what they are paid and ends the game. A player who plays alone wins with
    /// anything above 0.
    pub fn rank_by_payoff(&mut self) {
        let mut payoffs = std::mem::take(&mut self.payoffs);
        payoffs.resize(self.ranks.len(), 0.0);
        self.rank_by(&payoffs);
        if self.players() == 1 && payoffs[1] <= 0.0 {
            Arc::make_mut(&mut self.ranks)[1] = 0.0;
        }
        self.payoffs = payoffs;
        self.crown_best();
    }

    /// Ranks everyone, from the highest number down. Equal ones share the mean of their places.
    fn rank_by(&mut self, worth: &[f64]) {
        self.retire_all();
        let ranks = Arc::make_mut(&mut self.ranks);
        for (rank, own) in ranks.iter_mut().zip(worth).skip(1) {
            let above = worth[1..].iter().filter(|&other| other > own).count();
            let level = worth[1..].iter().filter(|&other| other == own).count();
            // What is not a number is not even level with itself.
            if level > 0 {
                *rank = above as f64 + (level + 1) as f64 / 2.0;
            }
        }
    }

    /// Ends the game. Nobody wins when several share the first place.
    fn crown_best(&mut self) {
        let winner = self.last_first();
        self.winners.extend(winner);
        self.end(winner.unwrap_or(0));
    }
}

fn natural(winner: i32) -> Outcome {
    Outcome { winner, ending: Ending::Natural }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn decided(players: usize, verdicts: &[(i32, Verdict)]) -> Standing {
        let mut standing = Standing::new(players);
        let mut next = 2;
        for &(player, verdict) in verdicts {
            standing.begin_verdicts();
            standing.decide(player, verdict, &mut next);
        }
        standing
    }

    #[test]
    fn a_win_ends_a_game_for_two() {
        let standing = decided(2, &[(2, Verdict::Win)]);
        assert_eq!(standing.ranks[..], [0.0, 2.0, 1.0]);
        assert_eq!(standing.outcome, Some(natural(2)));
        assert_eq!((standing.winners, standing.losers), (vec![2], vec![1]));
    }

    #[test]
    fn a_loss_makes_the_other_player_win() {
        let standing = decided(2, &[(1, Verdict::Loss)]);
        assert_eq!(standing.ranks[..], [0.0, 2.0, 1.0]);
        assert_eq!(standing.outcome, Some(natural(2)));
    }

    #[test]
    fn others_play_on_after_the_first_result() {
        let standing = decided(4, &[(3, Verdict::Win), (1, Verdict::Loss)]);
        assert_eq!(standing.ranks[..], [0.0, 4.0, 0.0, 1.0, 0.0]);
        assert_eq!(standing.outcome, None);
        assert_eq!(standing.active_players().collect::<Vec<_>>(), [2, 4]);
        let standing = decided(4, &[(3, Verdict::Win), (1, Verdict::Loss), (4, Verdict::Draw)]);
        assert_eq!(standing.ranks[..], [0.0, 4.0, 2.5, 1.0, 2.5]);
        assert_eq!(standing.outcome, Some(natural(3)));
    }

    #[test]
    fn players_who_lose_together_share_a_place() {
        let mut standing = Standing::new(4);
        let mut next = 1;
        standing.decide(1, Verdict::Loss, &mut next);
        standing.decide(2, Verdict::Loss, &mut next);
        assert_eq!(standing.ranks[..], [0.0, 3.5, 3.5, 0.0, 0.0]);
        assert_eq!(next, 3);
    }

    #[test]
    fn scores_rank_everyone() {
        let mut standing = Standing::new(4);
        standing.scores = [0, 5, 9, 5, 1].into();
        standing.rank_by_score(false);
        assert_eq!(standing.ranks[..], [0.0, 2.5, 1.0, 2.5, 4.0]);
        assert_eq!(standing.outcome, Some(natural(2)));
        standing.scores = [0, 1, 9, 1, 4].into();
        standing.rank_by_score(true);
        assert_eq!(standing.ranks[..], [0.0, 1.5, 4.0, 1.5, 3.0]);
        assert_eq!(standing.outcome, Some(natural(0)));
    }

    #[test]
    fn a_game_that_takes_too_long_is_a_draw() {
        let mut standing = Standing::new(2);
        standing.time_out(Ending::TurnLimit);
        assert_eq!(standing.ranks[..], [0.0, 1.5, 1.5]);
        assert_eq!(standing.outcome, Some(Outcome { winner: 0, ending: Ending::TurnLimit }));
    }

    #[test]
    fn a_team_wins_together() {
        let mut standing = Standing::new(4);
        standing.win_as_team(2, |player| Some(1 + player % 2));
        assert_eq!(standing.ranks[..], [0.0, 1.0, 3.0, 1.0, 3.0]);
        assert_eq!(standing.outcome, Some(natural(1)));
        assert_eq!(standing.winners, [1, 3]);
        // Java leaves the losing team in the game.
        assert_eq!(standing.active_players().collect::<Vec<_>>(), [2, 4]);
    }
}
