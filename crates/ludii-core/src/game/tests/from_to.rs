//! Moves from anywhere to anywhere, compared with what Java does for the same games.
//!
//! Each `.moves` file lists Java's setup and then, turn by turn, its legal moves with everything
//! they lead to, headed by the number of the move that was made. They were written with the trace
//! tool from random games.

use super::{First, Session};
use crate::play::{Move, notation::write_move};

/// Plays the moves that Java played and expects the same legal moves at every turn.
fn plays_like_java(text: &str, java: &str) {
    let mut game = Session::of(text);
    let mut turns: Vec<(&str, Vec<&str>)> = vec![];
    for line in java.lines() {
        match turns.last_mut() {
            Some((_, moves)) if line.starts_with('[') => moves.push(line),
            _ => turns.push((line, vec![])),
        }
    }
    let setup: Vec<String> = game.trial.play().moves.iter().map(|m| write_move(m)).collect();
    assert_eq!(setup, turns[0].1);
    for (number, (head, java)) in turns.iter().skip(1).enumerate() {
        let done = |m: &Move| game.game.preview(&game.trial, m, &First, &game.budget).unwrap();
        let ours: Vec<String> = game.trial.legal().iter().map(|m| write_move(&done(m))).collect();
        assert_eq!(ours, *java, "turn {number}");
        let Some(Ok(choice)) = head.strip_prefix("turn ").map(str::parse) else { break };
        game.play(choice);
    }
}

#[test]
fn a_piece_of_several_cells_is_added_and_moved() {
    plays_like_java(
        include_str!("from_to/large_piece.lud"),
        include_str!("from_to/large_piece.moves"),
    );
}

#[test]
fn pieces_can_go_in_numbers_or_leave_copies() {
    plays_like_java(
        include_str!("from_to/counts_and_copies.lud"),
        include_str!("from_to/counts_and_copies.moves"),
    );
}

#[test]
fn stacks_move_by_the_piece_by_the_level_or_whole() {
    plays_like_java(include_str!("from_to/stacks.lud"), include_str!("from_to/stacks.moves"));
}

#[test]
fn tiles_turn_and_their_paths_are_measured() {
    plays_like_java(include_str!("from_to/tiles.lud"), include_str!("from_to/tiles.moves"));
}
