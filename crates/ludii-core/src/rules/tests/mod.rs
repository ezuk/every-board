//! Tiny games that follow what Java does, turn by turn.

mod lines;
mod targets;

use crate::budget::Budget;
use crate::chance::Chance;
use crate::equipment::Equipment;
use crate::game::Game;
use crate::language::match_game;
use crate::play::{Move, notation};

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

/// A move as its first change and its sites, such as `A4`, `M0>3` or `P`.
fn short(m: &Move) -> String {
    let text = notation::write_move(m);
    let change = text.split("actions=[").nth(1).and_then(|rest| rest.chars().next());
    match change {
        Some('P') => "P".into(),
        Some(change) if m.from == m.to => format!("{change}{}", m.to),
        Some(change) => format!("{change}{}>{}", m.from, m.to),
        None => String::new(),
    }
}

/// Plays a game, expecting these legal moves and making the one with this number at every turn,
/// and at the end this winner, if the game is over.
fn follow(text: &str, turns: &[(&str, usize)], winner: Option<usize>) {
    let budget = Budget::unlimited();
    let call = match_game(text, &budget).unwrap_or_else(|problem| panic!("{problem:?}"));
    let equipment = Equipment::build(&call, &budget).expect("equipment").into();
    let game = Game::compile(&call, equipment, &|_| None, &mut First, &budget);
    let game = game.expect("a game that compiles");
    let mut trial = game.start(&mut First, &budget).expect("a game that starts");
    for (turn, (moves, choice)) in turns.iter().enumerate() {
        let ours: Vec<String> = trial.legal().iter().map(short).collect();
        assert_eq!(ours.join(" "), *moves, "legal moves at turn {}", turn + 1);
        game.apply(&mut trial, *choice, &mut First, &budget).expect("a legal move");
    }
    let outcome = trial.play().standing.outcome;
    assert_eq!(outcome.map(|outcome| outcome.winner as usize), winner);
}
