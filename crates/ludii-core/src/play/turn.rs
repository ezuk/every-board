//! How one turn leads to the next.

use super::{DiceSet, Move, Play};
use crate::game::History;

impl Play {
    /// A key that is equal for equal positions.
    pub fn positional_key(&self) -> u64 {
        self.state.positional_key()
    }

    /// A key that also depends on whose turn it is, and on everything else that matters.
    pub fn situational_key(&self) -> u64 {
        self.state.situational_key(self.standing.active, &self.standing.scores)
    }

    /// Whether every player has just passed. Only looks at the first move of each turn but the
    /// latest, as Java does.
    pub fn all_passed(&self) -> bool {
        let mut earlier = self.moves.iter().rev();
        if self.standing.players() == 1 {
            return earlier.next().is_some_and(|m| m.is_pass());
        }
        let mut turn_of = self.state.turn.mover as i32;
        let (mut passed, mut in_turn) = (false, 0);
        for _ in 0..self.standing.players() {
            loop {
                let Some(m) = earlier.next() else { return passed };
                if in_turn > 1 {
                    return false;
                }
                let same_turn = m.mover == turn_of;
                if !same_turn && !passed {
                    return false;
                }
                passed = m.is_pass();
                if !same_turn {
                    (turn_of, in_turn) = (m.mover, 0);
                    break;
                }
                in_turn += 1;
            }
        }
        true
    }

    /// Keeps the keys that the rules need of the position after a move, before the turn passes on.
    pub(crate) fn record_position(&mut self, keep: History) {
        let again = self.state.turn.mover == self.state.turn.prev;
        let positional = (keep.positional && !again) || keep.cycles || keep.positional_in_turn;
        let positional = positional.then(|| self.positional_key());
        let situational = (keep.situational && !again) || keep.situational_in_turn;
        let situational = situational.then(|| self.situational_key());
        if keep.positional && !again || keep.cycles {
            positional.into_iter().for_each(|key| self.positions.push(key));
        }
        if keep.situational && !again {
            situational.into_iter().for_each(|key| self.positions.push(key));
        }
        let in_turn =
            [(keep.positional_in_turn, positional), (keep.situational_in_turn, situational)];
        for key in in_turn.into_iter().filter_map(|(kept, key)| key.filter(|_| kept)) {
            if !again {
                self.turn_positions.clear();
            }
            self.turn_positions.push(key);
        }
    }

    /// Makes it the next player's turn, after `mover` has made a move.
    pub(crate) fn pass_turn(&mut self, mover: i32, done: &Move) {
        let turn = &mut self.state.turn;
        if turn.mover == turn.next {
            self.state.memory.set_visited(done.from, true);
            self.state.memory.set_visited(done.to, true);
        } else {
            self.state.memory.clear_visited();
        }
        turn.prev = mover as usize;
        turn.mover = turn.next;
        if turn.prev == turn.mover && !done.is_swap() {
            turn.same_player_turns += 1;
        } else {
            turn.same_player_turns = 0;
            turn.number += 1;
        }
        turn.next = self.standing.next_active(turn.mover as i32) as usize;
        turn.passes = if done.is_pass() { turn.passes + 1 } else { 0 };
    }

    /// Adds up the faces that each hand of dice shows.
    pub(crate) fn add_up_dice(&mut self, dice: &DiceSet) {
        for (hand, &container) in dice.containers.iter().enumerate() {
            let shape = self.state.layout().features().containers.get(container);
            let sites =
                shape.map_or(0..0, |shape| shape.first_site..shape.first_site + shape.sites);
            let sum = sites.map(|site| self.face(site as i32, dice).unwrap_or(0)).sum();
            if let Some(total) = self.state.dice.sum.get_mut(hand) {
                *total = sum;
            }
        }
    }

    /// The number shown by the die on a site.
    pub(crate) fn face(&self, site: i32, dice: &DiceSet) -> Option<i32> {
        let cell = crate::site::SiteType::Cell;
        let what = usize::try_from(self.state.what(cell, site)).ok()?;
        let side = usize::try_from(self.state.state(cell, site)).ok()?;
        dice.faces.get(what)?.get(side).copied()
    }
}

#[cfg(test)]
mod tests {
    use crate::play::{Effect, Move, Play};
    use crate::site::OFF;
    use crate::state::{Features, Layout, State};

    /// A game just after its last move, while it is still the turn of whoever made it.
    fn after(players: usize, moves: &[(i32, bool)]) -> Play {
        let features = Features { players, ..Features::default() };
        let layout = Layout::new(features).expect("a game without a board");
        let mut play = Play::new(State::new(layout.into()));
        for &(mover, pass) in moves {
            if let Some(m) = play.moves.last().cloned() {
                play.pass_turn(m.mover, &m);
            }
            let effect = if pass { Effect::Pass { forced: false } } else { Effect::SetCounter(0) };
            let m = Move { mover, from: OFF, to: OFF, ..Move::new(effect.chosen()) };
            play.moves.push(m.into());
        }
        play
    }

    #[test]
    fn everyone_has_passed_after_a_pass_each() {
        assert!(after(2, &[(1, false), (2, false), (1, true), (2, true)]).all_passed());
        assert!(!after(2, &[(1, true), (2, false), (1, true)]).all_passed());
        assert!(!after(3, &[(1, false), (2, false), (3, true), (1, true)]).all_passed());
        assert!(after(1, &[(1, true)]).all_passed());
    }

    #[test]
    fn the_turn_goes_round() {
        let play = after(3, &[(1, false), (2, false), (3, true), (1, false)]);
        let turn = &play.state.turn;
        assert_eq!((turn.prev, turn.mover, turn.next), (3, 1, 2));
        assert_eq!((turn.number, turn.passes, turn.same_player_turns), (4, 1, 0));
    }

    #[test]
    fn a_player_can_move_again() {
        let mut play = after(2, &[(1, false), (2, false)]);
        play.state.turn.next = 2;
        play.pass_turn(2, &Move::default());
        let turn = &play.state.turn;
        assert_eq!((turn.prev, turn.mover, turn.next), (2, 2, 1));
        assert_eq!((turn.number, turn.same_player_turns), (2, 1));
    }
}
