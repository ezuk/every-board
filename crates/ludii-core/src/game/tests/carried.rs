//! What the rules do with the state and the value of a piece.

use std::collections::{BTreeMap, BTreeSet};

use super::Session;
use crate::game::{Carried, Meaning};

/// A game in which something follows every move of a ball. The first one starts with a state and a
/// value.
fn after(then: &str) -> Session {
    let rules = format!(
        r#"(start {{(place "Ball1" 0 state:1 value:5) (place "Ball2" 5)}})
        (play (move (from (sites Occupied by:Mover)) (to (sites Empty)) (then {then})))
        (end (if (all Passed) (result Mover Win)))"#
    );
    Session::new(6, &rules)
}

fn state(then: &str) -> Carried {
    after(then).game.states.clone()
}

fn value(then: &str) -> Carried {
    after(then).game.values.clone()
}

#[test]
fn a_state_counts_only_if_a_rule_asks_for_it() {
    assert!(!state("(set State at:(last To) 1)").is_read);
    assert!(state("(if (= 1 (state at:(last To))) (set State at:(last To) 0))").is_read);
    assert!(state("(set State at:(where \"Ball\" Mover state:1) 0)").is_read);
}

#[test]
fn numbers_that_moves_can_give_are_known_if_they_are_written_down() {
    let read =
        "(if (= 1 (state at:(last To))) (set State at:(last To) (if (is Even (count Moves)) 2 3)))";
    assert_eq!(state(read).given, Some(BTreeSet::from([2, 3])));
    let worked_out = "(set State at:(last To) (+ 1 (state at:(last To))))";
    assert_eq!(state(worked_out).given, None);
}

#[test]
fn a_number_can_stand_for_a_player_or_a_site() {
    let test = |number: &str| {
        state(&format!("(if (= 0 (state at:(last To))) (set State at:(last To) {number}))")).meaning
    };
    assert_eq!(test("(mover)"), Meaning::Player);
    assert_eq!(test("(last From)"), Meaning::Site);
    assert_eq!(test("3"), Meaning::Number);
    assert_eq!(test("(if (is Even (count Moves)) (mover) 3)"), Meaning::Number);
}

#[test]
fn a_note_that_is_used_up_within_a_move_says_nothing_about_a_piece() {
    let note = "(and (set Value at:(last To) (count Moves))
        (if (= 1 (value Piece at:(last To))) (moveAgain)))";
    assert!(!value(note).is_read);
    let growing = "(set Value at:(last To) (+ 1 (value Piece at:(last To))))";
    assert!(value(growing).is_read);
}

#[test]
fn a_kind_that_moves_make_has_the_value_that_they_give_it() {
    let made = "(if (= 5 (value Piece at:(last To)))
        (promote (last To) (piece \"Disc\") Mover (then (set Value at:(last To) 9))))";
    let discs: BTreeMap<usize, i32> = [(3, 9), (4, 9)].into();
    assert_eq!(value(made).born, discs);
}

#[test]
fn what_pieces_start_with_is_kept() {
    let session = after("(moveAgain)");
    let play = session.trial.play();
    let numbers = |what: usize| &play.start_numbers[what];
    assert_eq!(numbers(1).states, BTreeSet::from([1]));
    assert_eq!(numbers(1).values, BTreeSet::from([5]));
    assert_eq!(numbers(2).states, BTreeSet::from([0]));
    assert!(numbers(3).states.is_empty());
}
