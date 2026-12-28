//! Tiny games, from their text to their end.

mod captures;
mod carried;
mod choices;
mod deduction;
mod from_to;
mod groups;
mod lines;
mod matches;
mod moving;
mod mutants;
mod placing;
mod tracks;
mod tried;
mod turns;

use super::{Game, Trial};
use crate::budget::Budget;
use crate::chance::Chance;
use crate::equipment::Equipment;
use crate::language::match_game;
use crate::play::Effect;
use crate::site::SiteType;

mod near;
mod occupied;
mod slides;
mod speed;
mod stacks;

/// Chance that always takes the first possibility.
struct First;

impl Chance for First {
    fn below(&mut self, _: u32) -> u32 {
        0
    }

    fn unit(&mut self) -> f64 {
        0.0
    }

    fn fork(&self) -> Box<dyn Chance> {
        Box::new(Self)
    }
}

/// Compiles the whole text of a game.
fn compile(text: &str) -> Game {
    let budget = Budget::unlimited();
    let call = match_game(text, &budget).unwrap_or_else(|problem| panic!("{problem:?}"));
    let equipment = Equipment::build(&call, &budget).expect("equipment").into();
    let game = Game::compile(&call, equipment, &|_| None, &mut First, &budget);
    game.expect("a game that compiles")
}

struct Session {
    game: Game,
    trial: Trial,
    budget: Budget,
}

impl Session {
    /// Starts a game for two on a row of cells.
    fn new(cells: usize, rules: &str) -> Self {
        Self::of(&format!(
            "(game \"Test\" (players 2) (equipment {{(board (rectangle 1 {cells}))
             (hand Each) (piece \"Ball\" Each) (piece \"Disc\" Each)}}) (rules {rules}))"
        ))
    }

    /// Starts a game from its whole text.
    fn of(text: &str) -> Self {
        let (game, budget) = (compile(text), Budget::unlimited());
        let trial = game.start(&mut First, &budget).expect("a game that starts");
        Self { game, trial, budget }
    }

    /// The places that pieces can go to now.
    fn targets(&self) -> Vec<i32> {
        self.trial.legal().iter().map(|m| m.to).collect()
    }

    /// Makes the move with this number.
    fn play(&mut self, choice: usize) -> &mut Self {
        let made = self.game.apply(&mut self.trial, choice, &mut First, &self.budget);
        made.expect("a legal move");
        self
    }

    /// The components on the cells of the board.
    fn board(&self) -> Vec<i32> {
        let cells = 0..self.game.equipment.board.topology.cells.len() as i32;
        cells.map(|site| self.trial.play().state.what(SiteType::Cell, site)).collect()
    }

    fn mover(&self) -> usize {
        self.trial.play().state.turn.mover
    }
}

/// Plays the choices and gives the two final scores.
fn scores(game: &str, choices: &[usize]) -> Vec<i32> {
    let mut session = Session::of(game);
    choices.iter().for_each(|&choice| {
        session.play(choice);
    });
    assert!(session.trial.is_over());
    session.trial.play().standing.scores[1..].to_vec()
}

#[test]
fn whoever_cannot_move_loses() {
    let mut game = Session::new(
        3,
        "(play (move Add (to (sites Empty)))) (end (if (no Moves Next) (result Mover Win)))",
    );
    assert_eq!((game.mover(), game.targets()), (1, vec![0, 1, 2]));
    game.play(1);
    assert_eq!((game.mover(), game.targets()), (2, vec![0, 2]));
    game.play(0).play(0);
    assert_eq!(game.board(), [2, 1, 1]);
    assert!(game.trial.is_over() && game.trial.legal().is_empty());
    assert_eq!(game.trial.play().standing.outcome.map(|outcome| outcome.winner), Some(1));
}

#[test]
fn a_turn_can_go_on() {
    let again =
        "(play (move Add (to (sites Empty)) (then (if (is Even (count Moves)) (moveAgain)))))
                 (end (if (no Moves Next) (result Mover Win)))";
    let mut game = Session::new(5, again);
    let mut movers = vec![];
    while !game.trial.is_over() {
        movers.push(game.mover());
        game.play(0);
    }
    assert_eq!(movers, [1, 2, 2, 1, 1]);
}

#[test]
fn pieces_start_in_their_places() {
    let game = Session::new(
        4,
        "(start {(place \"Ball1\" 0) (place \"Disc2\" {2 3}) (place \"Ball\" \"Hand\" count:3)})
         (play (move Remove (sites Occupied by:Mover))) (end (if (no Pieces Next) (result Mover Win)))",
    );
    assert_eq!(game.board(), [1, 0, 4, 4]);
    let state = &game.trial.play().state;
    assert_eq!([4, 5].map(|hand| state.count(SiteType::Cell, hand)), [3, 3]);
}

#[test]
fn everyone_passing_is_a_draw() {
    let rules = "(play (move Pass)) (end (if (is Even 1) (result Mover Win)))";
    let mut game = Session::new(2, &format!("(start (place \"Ball1\" 0)) {rules}"));
    game.play(0);
    assert!(!game.trial.is_over());
    game.play(0);
    let standing = &game.trial.play().standing;
    assert_eq!(standing.outcome.map(|outcome| outcome.winner), Some(0));
    assert_eq!(standing.ranks[..], [0.0, 1.5, 1.5]);

    // Without a setup, Java draws the game as soon as the first player passes.
    assert!(Session::new(2, rules).play(0).trial.is_over());
}

#[test]
fn players_vote_and_bet() {
    let rules = "(play (or {(move Propose \"Stop\") (move Bet Mover (range 1 3)) (move Pass)}))
                 (end (if (is Decided \"Stop\") (result Mover Win)))";
    let game = Session::new(2, rules);
    let effects: Vec<_> = game.trial.legal().iter().map(|m| m.actions[0].effect.clone()).collect();
    let bet = |amount| Effect::Bet { player: 1, amount };
    assert_eq!(effects[0], Effect::Propose { text: "Stop".into(), number: 0 });
    assert_eq!(effects[1..], [bet(1), bet(2), bet(3), Effect::Pass { forced: false }]);
}

#[test]
fn a_decision_lasts_for_one_turn() {
    let mut game = Session::new(
        3,
        "(play (if (is Decided \"Stop\") (move Add (to (sites Empty))) (move Vote \"Stop\")))
         (end (if (is Full) (result Mover Win)))",
    );
    let mut choices = || {
        game.play(0);
        game.trial.legal().len()
    };
    assert_eq!([choices(), choices(), choices()], [1, 3, 1]);
}

#[test]
fn selected_sites_and_swapped_pieces() {
    let mut game = Session::new(
        3,
        "(start {(place \"Ball1\" 0) (place \"Disc2\" 2)})
         (play (move Select (from (sites Occupied by:All)) (to (sites Occupied by:All) if:(!= (from) (to)))
               (then (swap Pieces (last From) (last To)))))
         (end (if (is Even 1) (result Mover Win)))",
    );
    let picks: Vec<_> = game.trial.legal().iter().map(|m| (m.from, m.to)).collect();
    assert_eq!(picks, [(0, 2), (2, 0)]);
    game.play(0);
    assert_eq!(game.board(), [4, 0, 1]);
}

#[test]
fn rules_go_on_from_the_site_that_was_looked_at_last() {
    let mut game = Session::new(
        4,
        "(play (or
            (move Add (piece \"Ball1\") (to (sites Empty)) (then (set Var \"at\" (to))))
            (move Add (piece \"Ball1\") (to 3 if:(is Occupied (to))))))
         (end (if (>= (count Turns) 5) (result Mover Loss)))",
    );
    // Java forgets to put `to` back in the second rule, and remembers it when a move is made.
    game.play(0);
    assert_eq!(game.trial.play().state.memory.named_value("at"), 3);
}
