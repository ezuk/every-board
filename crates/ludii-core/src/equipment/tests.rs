use super::Equipment;
use crate::budget::Budget;
use crate::error::{Error, Location};
use crate::language::match_game;
use crate::text::Span;

/// The equipment of a game for two with these items.
pub(crate) fn equipment(items: &str) -> Result<Equipment, Error> {
    let budget = Budget::unlimited();
    let game = format!(
        "(game \"Test\" (players 2) (equipment {{{items}}})
         (rules (play (move Pass)) (end (if (no Moves Next) (result Next Loss)))))"
    );
    let call = match_game(&game, &budget).unwrap_or_else(|problem| panic!("{problem:?}"));
    Equipment::build(&call, &budget)
}

#[test]
fn only_hands_go_to_each_player() -> Result<(), Error> {
    let containers = |items: &str| -> Result<usize, Error> {
        Ok(equipment(&format!("(board (square 3)) {items}"))?.containers.len())
    };
    assert_eq!(containers("(hand Each)")?, 3);
    assert_eq!(containers("(dice num:2) (deck)")?, 3);
    assert!(containers("(dice Each num:2)").is_err());
    assert!(containers("(deck Each)").is_err());
    Ok(())
}

#[test]
fn a_problem_with_an_item_tells_where_it_is() {
    let text = r#"(game "X" (players 2) (equipment {(board (square 3)) (dice d:6 facesByDie:{{1}} num:2) (hand Each size:-1)}) (rules (play (move Pass)) (end (if (no Moves Next) (result Next Loss)))))"#;
    let budget = Budget::unlimited();
    let call = match_game(text, &budget).expect("matches");
    let place = |span: Span| {
        let (start, end) = (span.start as usize, span.end as usize);
        Some(Location { file: text[start..end].into(), bytes: start..end, line: 1, column: 1 })
    };
    let error = Equipment::build(&call, &budget).unwrap_err().locate(place);
    assert_eq!(error.location().expect("a place").file, "(hand Each size:-1)");
}
