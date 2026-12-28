//! Runs the scenarios in `tests/scenarios` with games of Ludii. What the checker says about them lies
//! beside them.

mod common;

use std::fs;

const SCENARIOS: &[(&str, &str, u8)] = &[
    ("board/war/replacement/checkmate/chess/Chess", "chess", 1),
    ("board/space/line/Nine Men's Morris", "morris", 0),
    ("board/sow/two_rows/Oware", "oware", 0),
    ("board/race/escape/Backgammon", "backgammon", 0),
    ("board/space/connection/Hex", "hex", 0),
    ("math/hand/Rock-Paper-Scissors", "rock", 0),
];

#[test]
fn scenarios_go_as_their_games_do() {
    let library = common::library();
    let root = common::root();
    for (game, name, code) in SCENARIOS {
        let game = fs::read_to_string(root.join(format!("games/lud/{game}.lud"))).expect("a game");
        let file = root.join(format!("crates/ludii-author/tests/scenarios/{name}.scenario"));
        let scenarios = fs::read_to_string(&file).expect("scenarios");
        let files = [("a.lud", &*game), ("b.txt", &*scenarios)];
        let answer = common::run(&library, &["test", "a.lud", "b.txt"], &files);
        common::expect_file(&file.with_extension("txt"), &answer.text);
        assert_eq!(answer.code, *code, "{name}: {}", answer.text);
    }
}

#[test]
fn mistakes_in_scenarios_are_explained() {
    let library = common::library();
    let game = fs::read_to_string(
        common::root().join("games/lud/board/war/replacement/checkmate/chess/Chess.lud"),
    );
    let game = game.expect("a game");
    for (line, expected) in [
        ("put Rook1 on Z9", "Z9"),
        ("put Rook1 on A2", "A2 already has a piece"),
        ("put Castle1 on D4", "Castle1"),
        ("play E2-E5", "E2-E5"),
        ("jump", "'jump' is not an instruction"),
        ("expect sunshine", "this is not something that can be expected"),
        ("expect moves E2 to E4", "Write 'expect moves: A1-A2 B1-B2' for all moves"),
        ("turn P3", "there is no player P3"),
        ("phase P1 Endgame", "no phase is called Endgame"),
        ("throw 3", "0 dice"),
        ("option Nonsense/Nonsense", "this game has no options"),
        ("ruleset Nonsense", "this game has no rulesets"),
    ] {
        let scenario = format!("scenario A mistake\n  {line}\n");
        let files = [("a.lud", &*game), ("b.txt", &*scenario)];
        let answer = common::run(&library, &["test", "a.lud", "b.txt"], &files);
        assert_ne!(answer.code, 0, "{line}: {}", answer.text);
        assert!(answer.text.contains(expected), "{line}: {}", answer.text);
        assert!(answer.text.contains("line "), "{}", answer.text);
    }
}

#[test]
fn a_position_can_be_written_down_and_set_again() {
    let library = common::library();
    let game = fs::read_to_string(
        common::root().join("games/lud/board/war/replacement/checkmate/chess/Chess.lud"),
    );
    let files = [("a.lud", &*game.expect("a game"))];
    let ask = |steps: &str| {
        let args = ["moves", "a.lud", "--json", "--steps", steps];
        let answer = common::run(&library, &args, &files);
        serde_json::from_str::<serde_json::Value>(&answer.text).expect("the answer is JSON")
    };
    let played = ask("play E2-E4, E7-E5, G1-F3, B8-C6");
    let steps: Vec<&str> =
        played["setup"].as_array().expect("a list").iter().filter_map(|s| s.as_str()).collect();
    assert_eq!(steps.len(), 34);
    let sorted = |value: &serde_json::Value| {
        let mut moves: Vec<String> =
            value["moves"].as_array().expect("a list").iter().map(ToString::to_string).collect();
        moves.sort();
        moves
    };
    assert_eq!(sorted(&ask(&steps.join("; "))), sorted(&played));
}

#[test]
fn answers_can_be_given_to_a_puzzle() {
    let library = common::library();
    let sudoku = common::root().join("games/lud/puzzle/deduction/Sudoku.lud");
    let files = [("a.lud", &*fs::read_to_string(sudoku).expect("a game"))];
    let ask = |steps: &str| {
        let args = ["moves", "a.lud", "--json", "--steps", steps];
        common::run(&library, &args, &files)
    };
    let answer = ask("answer A1=2 B2=3");
    let value: serde_json::Value = serde_json::from_str(&answer.text).expect("JSON");
    assert_eq!(value["setup"][0], "answer A1=2 B2=3");
    // Another 2 in the same column, and a value that the puzzle does not have.
    assert!(ask("answer A1=2 A5=2").text.contains("the rules do not allow A5=2 here"));
    assert!(ask("answer A1=two").text.contains("written as A1=2"));
}

#[test]
fn puzzles_are_solved() {
    let library = common::library();
    let puzzle = |given: &str| {
        format!(
            r#"(game "Square" (players 1)
                (equipment {{ (board (square 2) (values Cell (range 1 2))) (regions {{Columns Rows}}) }})
                (rules (start (set {{{given}}})) (play (satisfy (all Different)))
                    (end (if (is Solved) (result P1 Win)))))"#
        )
    };
    for (given, found, expected) in [
        ("{0 1}", 1, "exactly one solution: A1=1 B1=2 A2=2 B2=1"),
        ("{0 1} {3 2}", 0, "has no solution"),
        ("", 2, "more than one solution"),
    ] {
        let files = [("a.lud", &*puzzle(given))];
        let answer = common::run(&library, &["try", "a.lud"], &files);
        assert!(answer.text.contains(expected), "{given}: {}", answer.text);
        let answer = common::run(&library, &["try", "a.lud", "--json"], &files);
        let value: serde_json::Value = serde_json::from_str(&answer.text).expect("JSON");
        assert_eq!(value["solutions"]["found"], found);
        assert_eq!(value["solutions"]["isComplete"], found < 2);
    }
}
