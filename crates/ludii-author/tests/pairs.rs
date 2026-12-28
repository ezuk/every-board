//! Compares games of Ludii with files that were written by other hands. Those in `tests/pairs` play
//! the same game in other words, or a game that differs in one rule.

mod common;

use std::fs;

use serde_json::Value;

struct Pair {
    game: &'static str,
    other: &'static str,
    flags: &'static [&'static str],
    /// The kind of the difference, if there has to be one.
    differs: Option<&'static str>,
}

const TIC_TAC_TOE: &str = "board/space/line/Tic-Tac-Toe";
const BREAKTHROUGH: &str = "board/race/reach/Breakthrough";
const CLOBBER: &str = "board/war/replacement/stalemate/Clobber";
const HEX: &str = "board/space/connection/Hex";
const SMALL_CLOBBER: &[&str] = &["--option", "Rows/5", "--option", "Columns/6"];
const SMALL_HEX: &[&str] = &["--option", "Board Size/5x5", "--option", "Swap Rules/Off"];

const fn pair(
    game: &'static str,
    other: &'static str,
    flags: &'static [&'static str],
    differs: Option<&'static str>,
) -> Pair {
    Pair { game, other, flags, differs }
}

const PAIRS: &[Pair] = &[
    // On the points of a board instead of its cells, with other names.
    pair(TIC_TAC_TOE, "noughts-on-points", &[], None),
    pair(TIC_TAC_TOE, "noughts-to-lose", &[], Some("moves")),
    pair(TIC_TAC_TOE, "noughts-without-diagonals", &[], Some("moves")),
    // With the board turned round and the moves spelled out.
    pair(BREAKTHROUGH, "soldiers", &[], None),
    pair(BREAKTHROUGH, "soldiers-take-ahead", &[], Some("moves")),
    // On its side.
    pair(CLOBBER, "shove", SMALL_CLOBBER, None),
    pair(CLOBBER, "shove", &[], Some("board")),
    // Mirrored.
    pair(HEX, "connect", SMALL_HEX, None),
    pair(HEX, "connect-with-any-colour", SMALL_HEX, Some("moves")),
];

#[test]
fn only_real_differences_are_found() {
    let library = common::library();
    for Pair { game, other, flags, differs } in PAIRS {
        let text =
            |path: String| fs::read_to_string(common::root().join(path)).expect("it is there");
        let first = text(format!("games/lud/{game}.lud"));
        let second = text(format!("crates/ludii-author/tests/pairs/{other}.lud"));
        for (ours, theirs, options) in
            [(&first, &second, "--option"), (&second, &first, "--option2")]
        {
            let flags = flags.iter().map(|flag| if *flag == "--option" { options } else { flag });
            let args: Vec<&str> =
                ["compare", "a.lud", "b.lud", "--json"].into_iter().chain(flags).collect();
            let answer = common::run(&library, &args, &[("a.lud", ours), ("b.lud", theirs)]);
            let value: Value = serde_json::from_str(&answer.text).expect("the answer is JSON");
            assert_eq!(value["same"], differs.is_none(), "{game} and {other}: {}", answer.text);
            assert_eq!(answer.code, u8::from(differs.is_some()));
            assert_eq!(value["difference"]["kind"].as_str(), *differs, "{game} and {other}");
        }
    }
}

#[test]
fn a_game_is_the_same_as_its_own_text_written_out() {
    let library = common::library();
    // A pyramid, a puzzle, secret choices at the same time, dice with stacks, and dominoes.
    for game in [
        "board/race/reach/Pylos",
        "puzzle/deduction/Sudoku",
        "math/hand/Rock-Paper-Scissors",
        "board/race/escape/Backgammon",
        "dominoes/Block",
    ] {
        let path = common::root().join(format!("games/lud/{game}.lud"));
        let text = fs::read_to_string(path).expect("it is there");
        let written = common::run(&library, &["expand", "a.lud"], &[("a.lud", &text)]).text;
        let files = [("a.lud", &*text), ("b.lud", &*written)];
        let args = ["compare", "a.lud", "b.lud", "--games", "2", "--work", "60"];
        let answer = common::run(&library, &args, &files);
        assert_eq!(answer.code, 0, "{game}: {}", answer.text);
    }
}

#[test]
fn a_mapping_can_be_given() {
    let library = common::library();
    let piece = |name: &str| {
        format!(
            r#"(game "A" (players 2) (equipment {{ (board (square 3)) (piece "{name}" Each) }})
               (rules (play (move Add (to (sites Empty)))) (end (if (is Line 3) (result Mover Win)))))"#
        )
    };
    let files = [("a.lud", &*piece("Cross")), ("b.lud", &*piece("Nought"))];
    let flags = ["--pieces", "Cross1=Nought1", "--places", "A1=C1", "--places", "C1=A1"];
    let args: Vec<&str> = ["compare", "a.lud", "b.lud"].into_iter().chain(flags).collect();
    let answer = common::run(&library, &args, &files);
    assert_eq!(answer.code, 0, "{}", answer.text);
    // Whoever moves first cannot be the one who moves second.
    let answer = common::run(&library, &["compare", "a.lud", "b.lud", "--players", "2,1"], &files);
    assert_eq!(answer.code, 1, "{}", answer.text);
}
