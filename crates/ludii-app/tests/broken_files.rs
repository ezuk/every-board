//! The mistakes that authors make, put into two famous games. Each has to be answered with the
//! file, the line and the column of the mistake, and with words that help to repair it.

#![allow(clippy::unwrap_used, reason = "a test may stop at the first problem")]

use std::fs;
use std::path::{Path, PathBuf};

use ludii_app::chance::Dice;
use ludii_app::load::{Origin, load};
use ludii_core::budget::Budget;
use ludii_core::error::Error;
use ludii_core::text::{Library, Selection, Source};

const TIC_TAC_TOE: &str = "lud/board/space/line/Tic-Tac-Toe.lud";
const BREAKTHROUGH: &str = "lud/board/race/reach/Breakthrough.lud";

/// What a game says, what it says instead, where the answer has to point and what it has to say.
struct Mistake {
    game: &'static str,
    right: &'static str,
    wrong: &'static str,
    /// The start of what is wrong, in the text with the mistake.
    place: &'static str,
    answer: &'static str,
}

const fn mistake(
    game: &'static str,
    right: &'static str,
    wrong: &'static str,
    place: &'static str,
    answer: &'static str,
) -> Mistake {
    Mistake { game, right, wrong, place, answer }
}

#[rustfmt::skip]
const MISTAKES: [Mistake; 13] = [
    // Slips of the pen.
    mistake(TIC_TAC_TOE, "(sites Empty)", "(sites Emtpy)", "Emtpy", "Did you mean 'Empty'?"),
    mistake(TIC_TAC_TOE, "(board (", "(baord (", "(baord", "Did you mean '(board ...)'?"),
    mistake(TIC_TAC_TOE, "\"Line3Win\"", "\"Line3Wins\"", "\"Line3Wins\"", "no definition called \"Line3Wins\""),
    mistake(BREAKTHROUGH, "(to if:(or", "(to iff:(or", "iff:", "Did you mean 'if:'?"),
    mistake(BREAKTHROUGH, "<Board:size>", "<Board:sizes>", "<Board:sizes>", "No option fills in <Board:sizes>"),
    mistake(BREAKTHROUGH, "\"Pawn2\"", "\"Prawn2\"", "\"Prawn2\"", "Nothing in this game is called \"Prawn2\""),
    // Something is missing or too much.
    mistake(TIC_TAC_TOE, "(square 3)", "(square)", "(square)", "needs a size"),
    mistake(TIC_TAC_TOE, "(players 2)", "(players two)", "two)", "found 'two'"),
    mistake(TIC_TAC_TOE, "(sites Empty)", "(sites Empty) 5 6", "6)", "found '6'"),
    mistake(TIC_TAC_TOE, "(\"Line3Win\")", "(if (is Line 3) (result Mover))", "(result Mover)", "Draw, Loss, Tie, Win"),
    // It reads well but cannot be built.
    mistake(TIC_TAC_TOE, "(square 3)", "(square 100000)", "(square 100000)", "cannot have a size of 100000"),
    mistake(TIC_TAC_TOE, "(square 3)", "(square (/ 3 0))", "(square (/ 3 0))", "Division by zero"),
    mistake(TIC_TAC_TOE, "(play ", "(start (place \"Disc1\" coord:\"Z9\")) (play ", "(place \"Disc1\"", "no site \"Z9\" on this board"),
];

fn games() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../games")
}

fn definitions(folder: &Path, library: &mut Library) {
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            definitions(&path, library);
        } else {
            let name = path.strip_prefix(games()).unwrap().to_string_lossy().into_owned();
            library.add_definition(&name, &fs::read_to_string(&path).unwrap()).unwrap();
        }
    }
}

fn library() -> Library {
    let mut library = Library::new();
    definitions(&games().join("def"), &mut library);
    library
}

/// What an author is told about a file.
fn answer(text: &str, library: &Library) -> Error {
    let origin = Origin::Pack("Mine".into());
    let source = Source { name: "Mine.lud", text };
    let (map, budget) = (Dice::new([0; 32]), Budget::unlimited());
    let loaded = load(origin, source, Selection::default(), library, map, &budget);
    loaded.expect_err("a broken file does not open")
}

/// A shipped game with one part of it replaced.
fn broken(game: &str, right: &str, wrong: &str) -> String {
    let text = fs::read_to_string(games().join(game)).unwrap();
    assert!(text.contains(right), "{game} does not say {right}");
    text.replacen(right, wrong, 1)
}

/// The line and column where `part` starts, counted from 1.
fn place_of(part: &str, text: &str) -> (u32, u32) {
    let before = &text[..text.find(part).unwrap()];
    let line = before.lines().count().max(1);
    let column = before.lines().last().unwrap_or_default().chars().count() + 1;
    (line as u32, column as u32)
}

#[test]
fn a_mistake_is_found_where_it_is_and_named() {
    let library = library();
    for Mistake { game, right, wrong, place, answer: words } in MISTAKES {
        let text = broken(game, right, wrong);
        let error = answer(&text, &library);
        assert!(error.message().contains(words), "{wrong}: {error}");
        let found = error.location().unwrap_or_else(|| panic!("{wrong}: no place for {error}"));
        assert_eq!(found.file, "Mine.lud", "{wrong}: {error}");
        assert_eq!((found.line, found.column), place_of(place, &text), "{wrong}: {error}");
    }
}

/// Which bracket or quote is the wrong one is a guess, but the author learns what to look for.
#[test]
fn brackets_and_quotes_that_do_not_pair_up_are_said_to_be_so() {
    let library = library();
    let cases = [
        ("(square 3)", "(square 3", "never closed"),
        ("(square 3)", "(square 3))", "this one is too many"),
        ("\"Disc\" P1", "\"Disc P1", "never closed"),
    ];
    for (right, wrong, words) in cases {
        let error = answer(&broken(TIC_TAC_TOE, right, wrong), &library);
        assert!(error.message().contains(words), "{wrong}: {error}");
        assert_eq!(error.location().map(|at| at.file.as_str()), Some("Mine.lud"), "{wrong}");
    }
}

/// A definition that is given too little fails inside its own file, which the answer names.
#[test]
fn a_mistake_in_the_use_of_a_definition_names_the_definition() {
    let error =
        answer(&broken(BREAKTHROUGH, "(\"IsEnemyAt\" (to))", "(\"IsEnemyAt\")"), &library());
    assert_eq!(error.message(), "(who ...) is missing 'at:': a number");
    let file = error.location().map(|at| at.file.as_str());
    assert_eq!(file, Some("def/conditions/player/IsEnemyAt.def"));
}

#[test]
fn a_text_that_is_no_game_and_a_rule_that_is_left_out_get_clear_answers() {
    let library = library();
    let letter = answer("Dear friend, here is my game.", &library);
    assert_eq!(letter.message(), "There is no game here");
    let rule = "(then (set TrumpSuit 1))";
    let text = broken(TIC_TAC_TOE, "(sites Empty))", &format!("(sites Empty)) {rule}"));
    let left_out = answer(&text, &library);
    assert_eq!(left_out.message(), "This version does not support (set TrumpSuit)");
}
