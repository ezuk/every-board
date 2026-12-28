//! What the checker advises: the examples in its messages have to work, and warnings have to be true.

mod common;

use ludii_core::language::{INSTEAD, Place, table};

/// A game in which `example` is written where it belongs.
fn game(place: Place, example: &str) -> String {
    let (mut board, mut more, mut piece, mut play, mut end, mut meta) = (
        "(square 6)",
        "",
        r#"(move Step (to if:(is Empty (to))))"#.to_owned(),
        "(forEach Piece)".to_owned(),
        "(if (no Moves Next) (result Mover Win))".to_owned(),
        "",
    );
    match place {
        Place::Play => play = example.to_owned(),
        Place::Piece => piece = example.to_owned(),
        Place::Effect => piece = format!("(move Step (to if:True (apply {example})))"),
        Place::Condition => piece = format!("(move Step (to if:{example}))"),
        Place::Result => end = format!("(if (no Moves Next) {example})"),
        Place::Ending => end = example.to_owned(),
        Place::Sites => play = format!("(move Add (to {example}))"),
        Place::Number => piece = format!("(move Step (to if:(= 0 {example})))"),
        Place::Equipment => more = example,
        Place::Board => board = example,
        Place::Meta => meta = example,
    }
    format!(
        r#"(game "Example" (players 2)
            (equipment {{ (board {board}) (piece "King" Each {piece}) {more} }})
            (rules {meta}
                (start {{ (place "King1" (sites {{0 1}})) (place "King2" (sites {{9 10}})) }})
                (play {play}) (end {end})))"#
    )
}

#[test]
fn every_example_can_be_played() {
    let library = common::library();
    for instead in INSTEAD {
        let text = game(instead.place, instead.example);
        let args = ["try", "a.lud", "--games", "3", "--computer", "0"];
        let answer = common::run(&library, &args, &[("a.lud", &text)]);
        assert_eq!(answer.code, 0, "{}: {}", instead.example, answer.text);
    }
}

#[test]
fn advice_is_only_about_names_that_the_language_lacks() {
    let is_known = |name: &&&str| {
        let mut letters = name.chars();
        let first = letters.next().map(|letter| letter.to_ascii_uppercase());
        let name: String = first.into_iter().chain(letters).collect();
        table().constructs(&name).next().is_some()
    };
    let names = INSTEAD.iter().flat_map(|instead| instead.names);
    let known: Vec<&&str> = names.filter(is_known).collect();
    assert!(known.is_empty(), "{known:?}");
}

#[test]
fn describe_tells_which_pieces_borrow_a_picture() {
    let pieces = r#"(piece "Card" Each) (piece "Pawn" Each) (piece "Hunter" P1)"#;
    let game = format!(
        "(game \"A\" (players 2) (equipment {{ (board (square 3)) {pieces} }})
            (rules (play (move Pass)) (end (if (no Moves Next) (result Mover Draw)))))"
    );
    let answer = common::run(&common::library(), &["describe", "a.lud"], &[("a.lud", &*game)]);
    let drawn = answer.text.lines().find(|line| line.starts_with("drawn"));
    let expected = "drawn     Card1 as \"car\", Card2 as \"car\", Hunter1 with its name on it";
    assert_eq!(drawn, Some(expected), "{}", answer.text);
}
