//! Damages real games in many ways. The checker must never panic or hang, and it has to say where
//! the damage is.

mod common;

use std::fs;
use std::time::Instant;

use ludii_app::chance::Dice;
use ludii_author::playing::dice;
use ludii_core::chance::Chance;
use serde_json::Value;

/// Games of different kinds, among them some with dice, cards, hands, stacks and options.
const GAMES: &[&str] = &[
    "board/war/replacement/checkmate/chess/Chess",
    "board/space/connection/Hex",
    "board/space/line/Nine Men's Morris",
    "board/race/escape/Backgammon",
    "board/sow/two_rows/Oware",
    "board/war/leaping/diagonal/English Draughts",
    "board/space/territory/Reversi",
    "board/hunt/Fox and Geese",
    "puzzle/deduction/Sudoku",
    "board/war/replacement/stalemate/Clobber",
];

fn pick(luck: &mut Dice, below: usize) -> usize {
    luck.below(u32::try_from(below.max(1)).expect("it is small")) as usize
}

/// The places of the words and brackets of the rules, outside of comments and before the metadata.
fn tokens(text: &str) -> Vec<(usize, usize)> {
    let end = text.find("(metadata").unwrap_or(text.len());
    let (bytes, mut found, mut at) = (text.as_bytes(), vec![], 0);
    while at < end {
        let word = bytes[at..end].iter().take_while(|b| b.is_ascii_alphanumeric()).count();
        match bytes[at] {
            b'/' if bytes.get(at + 1) == Some(&b'/') => {
                at += bytes[at..].iter().position(|&b| b == b'\n').unwrap_or(end - at);
            }
            b'(' | b')' | b'{' | b'}' | b'"' => {
                found.push((at, at + 1));
                at += 1;
            }
            _ if word > 0 => {
                found.push((at, at + word));
                at += word;
            }
            _ => at += 1,
        }
    }
    found
}

#[test]
fn damaged_games_are_explained_near_the_damage() {
    let library = common::library();
    let mut luck = dice(3);
    let (mut damaged, mut found, mut near, mut slowest) = (0, 0, 0, 0);
    let mut far = vec![];
    for name in GAMES {
        let path = common::root().join(format!("games/lud/{name}.lud"));
        let text = fs::read_to_string(path).expect("the game is there");
        let tokens = tokens(&text);
        for number in 0..14 {
            let (from, to) = tokens[pick(&mut luck, tokens.len())];
            let token = &text[from..to];
            let (what, new) = match number % 7 {
                0 | 1 => ("left out", String::new()),
                2 => ("twice", format!("{token} {token}")),
                3 => ("with a letter more", format!("{token}q")),
                4 => ("in the place of another", {
                    let (from, to) = tokens[pick(&mut luck, tokens.len())];
                    text[from..to].to_owned()
                }),
                5 => ("as an invented rule", "(frobnicate Mover 3)".to_owned()),
                _ => ("the end", String::new()),
            };
            let rest = if what == "the end" { "" } else { &text[to..] };
            let broken = format!("{}{new}{rest}", &text[..from]);
            let line = u64::try_from(text[..from].lines().count()).expect("it is small");
            let start = Instant::now();
            let args = ["try", "a.lud", "--json", "--games", "2", "--computer", "0", "--work", "5"];
            let answer = common::run(&library, &args, &[("a.lud", &broken)]);
            slowest = slowest.max(start.elapsed().as_millis());
            let value: Value = serde_json::from_str(&answer.text).expect("the answer is JSON");
            damaged += 1;
            if answer.code == 0 {
                continue;
            }
            assert_eq!(answer.code, 1, "{name}: {token:?} {what}: {}", answer.text);
            let findings = value["findings"].as_array().expect("there are findings");
            assert!(!findings.is_empty(), "{name}: {token:?} {what}");
            found += 1;
            let lines = findings
                .iter()
                .flat_map(|finding| [finding["line"].as_u64(), finding["usedInLine"].as_u64()]);
            let distance = lines.flatten().map(|other| other.abs_diff(line)).min();
            if distance.is_some_and(|distance| distance <= 3) {
                near += 1;
            } else {
                let first = &findings[0]["message"];
                far.push(format!("{name} line {line}: {token:?} {what}: {distance:?} {first}"));
            }
        }
    }
    println!("{damaged} damaged, {found} with errors, {near} of them near, slowest {slowest} ms");
    far.iter().for_each(|far| println!("  {far}"));
    assert!(damaged >= 100);
    assert!(near * 10 >= found * 7, "only {near} of {found} are found near the damage");
}

#[test]
fn hostile_files_end_with_an_answer() {
    let library = common::library();
    let game = |play: &str| {
        format!(
            r#"(game "H" (players 2) (equipment {{ (board (square 5)) (piece "A" Each) }})
               (rules (play {play}) (end (if (no Moves Mover) (result Mover Loss)))))"#
        )
    };
    let files = [
        String::new(),
        " \n\n".to_owned(),
        "(".repeat(200_000),
        "(or ".repeat(20_000),
        format!("{}{}", "(not ".repeat(3_000), ")".repeat(3_000)),
        game(&format!("{}(move Pass){}", "(or {".repeat(400), "})".repeat(400))),
        "\"".repeat(1_001),
        "\u{0}\u{1}\u{fffd}🎲".repeat(1_000),
        "(define \"A\" (\"A\" \"A\")) (game \"A\" (\"A\"))".to_owned(),
        r#"(define "A" ("B") ) (define "B" ("A")) (game "x" ("A"))"#.to_owned(),
        r#"(define "A" (or #1 #1)) (game "x" ("A" ("A" ("A" ("A" ("A" ("A" ("A" 1))))))))"#.to_owned(),
        r#"(game "x" (players 2) (equipment { (board (square 100000)) }) (rules (play (move Pass)) (end (if True (result Mover Win)))))"#.to_owned(),
        r#"(game "x" (players 99999) (equipment { (board (square 3)) }) (rules (play (move Pass)) (end (if True (result Mover Win)))))"#.to_owned(),
        "(game \"x\" 1..999999999)".to_owned(),
        // Endless turns, and a turn that never ends.
        game("(move Pass)"),
        game("(move Add (to (sites Board)) (then (moveAgain)))"),
        game("(while (= 1 1) (move Pass))"),
        "a".repeat(2_000_000),
        ")".repeat(5_000),
    ];
    for (number, text) in files.iter().enumerate() {
        for command in ["read", "try", "describe", "expand", "moves"] {
            let mut args = vec![command, "a.lud"];
            if command == "try" {
                args.extend(["--games", "3", "--computer", "1", "--work", "20"]);
            }
            let start = Instant::now();
            let answer = common::run(&library, &args, &[("a.lud", text)]);
            assert!(!answer.text.is_empty(), "file {number}: {command}");
            let time = start.elapsed().as_secs();
            assert!(time < 60, "file {number}: {command} took {time} seconds");
        }
    }
}
