//! Tests with small texts, broken ones, and damaged copies of real games.

use std::fmt::Write;
use std::path::{Path, PathBuf};
use std::time::Instant;

use super::*;
use crate::budget::CancelFlag;

fn library(definitions: &[(&str, &str)]) -> Library {
    let mut library = Library::new();
    for (name, text) in definitions {
        library.add_definition(name, text).unwrap();
    }
    library
}

fn run(text: &str, selection: &Selection, library: &Library) -> Result<Expanded, Error> {
    expand(Source { name: "test.lud", text }, selection, library, &Budget::unlimited())
}

/// The expanded game on one line.
fn game(text: &str) -> String {
    flat(&run(text, &Selection::default(), &Library::new()).unwrap())
}

fn flat(expanded: &Expanded) -> String {
    let words: Vec<_> = expanded.game.as_str().split_whitespace().collect();
    words.join(" ").replace(" )", ")")
}

fn span_of(text: &ExpandedText, part: &str) -> Span {
    let start = u32::try_from(text.as_str().find(part).unwrap()).unwrap();
    Span::new(start, start + u32::try_from(part.len()).unwrap())
}

fn option(id: &str) -> Selection {
    Selection { options: vec![id.to_owned()], ruleset: None }
}

const CHOICES: &str = r#"(game "G" (board <Size:side>) (end <End>) (note <Size:name>))
(option "Board Size" <Size> args:{ <side> <name> } {
    (item "3x3" <3> <"small"> "Small.")
    (item "4x4" <(square 4)> <"big"> "Big.")*
})
(option "End" <End> args:{ <rule> } {
    (item "Win" <(if (< 1 2) Win)> "Win.")
    (item "Lose" <Lose> "Lose.")
})
(rulesets {
    (ruleset "Ruleset/Old" { "Board Size/3x3" "End/Lose" } variations:{ "Board Size/4x4" })*
    (ruleset "Ruleset/New" { "Board Size/4x4" })
    (ruleset "Ruleset/Blank" { })
})
(metadata (info {
    (useFor "Ruleset/Old" (description "old"))
    (useFor { "Board Size/4x4" "End/Win" } (description "new"))
    (version "1.3.14")
}))
"#;

#[test]
fn options_and_rulesets_fill_the_markers() {
    let library = Library::new();
    let default = run(CHOICES, &Selection::default(), &library).unwrap();
    assert_eq!(
        flat(&default),
        r#"(game "G" (board (square 4)) (end (if (< 1 2) Win)) (note "big"))"#
    );
    let metadata = default.metadata.unwrap();
    assert!(metadata.as_str().contains("\"new\"") && !metadata.as_str().contains("old"));

    let small = run(CHOICES, &option("Board Size/3x3"), &library).unwrap();
    assert!(flat(&small).contains("(board 3)"));

    let old = Selection { options: vec![], ruleset: Some(0) };
    let old = run(CHOICES, &old, &library).unwrap();
    assert!(flat(&old).contains("(end Lose)"));
    assert!(old.metadata.unwrap().as_str().contains("old"));

    let mixed = Selection { options: vec!["End/Win".into()], ruleset: Some(0) };
    assert!(flat(&run(CHOICES, &mixed, &library).unwrap()).contains("(board 3) (end (if"));
}

#[test]
fn the_menu_needs_no_selection() {
    let menu = menu(Source { name: "g", text: CHOICES }, &Budget::unlimited()).unwrap();
    assert_eq!(menu.options.len(), 2);
    assert_eq!(menu.options[0].heading, "Board Size");
    assert_eq!(menu.options[0].default, 1);
    let item = &menu.options[0].items[1];
    assert_eq!((item.id.as_str(), item.description.as_str()), ("Board Size/4x4", "Big."));
    assert_eq!(item.recommendation, 1);
    let names: Vec<_> = menu.rulesets.iter().map(|r| r.name.as_str()).collect();
    assert_eq!(names, ["Ruleset/Old", "Ruleset/New", "Ruleset/Blank"]);
    assert_eq!(menu.rulesets[0].options, ["Board Size/3x3", "End/Lose"]);
    assert_eq!(menu.default_ruleset, Some(1));
}

#[test]
fn choices_that_do_not_exist_are_refused() {
    let library = Library::new();
    for selection in [
        option("Board Size/9x9"),
        Selection { options: vec!["End/Win".into(), "End/Lose".into()], ruleset: None },
        Selection { options: vec![], ruleset: Some(7) },
    ] {
        assert!(run(CHOICES, &selection, &library).is_err(), "{selection:?}");
    }
}

#[test]
fn a_ruleset_must_fit_the_options() {
    let first = Selection { options: vec![], ruleset: Some(0) };
    let offers = "(option \"H\" <T> args:{ <a> } { (item \"x\" <1> \"\") (item \"y\" <2> \"\") })";
    for (options, ruleset, problem) in [
        ("", "\"H/x\"", "no option \"H/x\""),
        (offers, "\"H/z\"", "no option \"H/z\""),
        (offers, "\"H/x\" \"H/y\"", "two choices for \"H\""),
        (&offers.repeat(2), "\"H/x\"", "offered twice"),
    ] {
        let text =
            format!("(game \"g\") {options} (rulesets {{ (ruleset \"R/1\" {{ {ruleset} }}) }})");
        let error = run(&text, &first, &Library::new()).unwrap_err();
        assert!(error.message().contains(problem), "{error}");
        // The author's defaults still work.
        assert!(run(&text, &Selection::default(), &Library::new()).is_ok());
    }
}

#[test]
fn definitions_nest_and_take_arguments() {
    let text = r##"(define "Twice" (seq #1 #1))
(define "Wrap" ("Twice" (go #1 to:#2)))
(game "Wrap" ("Wrap" "a b" (site 3)) ("Wrap" ~ 1) ("Twice" ("Twice" x)))"##;
    assert_eq!(
        game(text),
        r#"(game "Wrap" (seq (go "a b" to:(site 3)) (go "a b" to:(site 3))) (seq (go to:1) (go to:1)) (seq (seq x x) (seq x x)))"#
    );
}

#[test]
fn a_games_own_definitions_come_before_shared_ones() {
    let library = library(&[
        ("def/a.def", "// Comment.\n(define \"Shared\" (shared #1 \"Own\"))"),
        ("def/b.def", "(define \"Own\" wrong)"),
    ]);
    let text = "(define \"Own\" right)\n(game \"g\" (\"Shared\" 1) \"Own\")";
    let expanded = run(text, &Selection::default(), &library).unwrap();
    // A shared definition that calls another gets the shared one, as in Java.
    assert_eq!(flat(&expanded), "(game \"g\" (shared 1 wrong) right)");
}

#[test]
fn a_shared_name_given_twice_takes_the_last_definition() {
    // Both orders of adding give the same result.
    let mut files = [("def/a.def", "(define \"X\" first)"), ("def/b.def", "(define \"X\" second)")];
    for _ in 0..2 {
        let expanded =
            run("(game \"g\" (\"X\"))", &Selection::default(), &library(&files)).unwrap();
        assert_eq!(flat(&expanded), "(game \"g\" second)");
        files.reverse();
    }
}

#[test]
fn computer_player_settings_may_be_absent() {
    let text = "(game \"g\" (x)) (metadata (ai \"g_ai\"))";
    let without = run(text, &Selection::default(), &Library::new()).unwrap();
    assert_eq!(without.metadata.unwrap().as_str(), "(metadata (ai ))");
    let with = library(&[("def_ai/g_ai.def", "(define \"g_ai\" (best))")]);
    let with = run(text, &Selection::default(), &with).unwrap();
    assert_eq!(with.metadata.unwrap().as_str(), "(metadata (ai (best)))");
}

#[test]
fn ranges_are_written_out() {
    assert_eq!(
        game(r#"(game "g" { 2..5 } { 3..3 } { 2..0 } { "B1".."C2" })"#),
        // Java tightens only the first list on a line.
        r#"(game "g" {2 3 4 5} { 3 3 } { 2 1 0 } { "B1" "B2" "C1" "C2" })"#
    );
}

#[test]
fn comments_line_endings_and_unicode() {
    let text = "// (game \"no\"\r\n(game \"Ñandú 🎲\" // )\r\n\r\n  (play \"http://x\") //\r)//";
    let expanded = run(text, &Selection::default(), &Library::new()).unwrap();
    assert_eq!(flat(&expanded), "(game \"Ñandú 🎲\" (play \"http://x\"))");
    let location = expanded.game.location(span_of(&expanded.game, "(play")).unwrap();
    assert_eq!((location.line, location.column), (4, 3));
    assert_eq!(&text[location.bytes], "(play");
}

#[test]
fn spans_lead_back_to_the_files() {
    let shared = "(define \"Step\" (step #1))";
    let library = library(&[("def/step.def", shared)]);
    let text = "(game \"é\"\n    (\"Step\" Forward))";
    let expanded = run(text, &Selection::default(), &library).unwrap();
    let step = span_of(&expanded.game, "step");
    let written = expanded.game.location(step).unwrap();
    assert_eq!(written.file, "def/step.def");
    assert_eq!(&shared[written.bytes], "step");
    let used = expanded.game.used_at(step).unwrap();
    assert_eq!((used.file.as_str(), used.line, used.column), ("test.lud", 2, 5));
    let argument = expanded.game.location(span_of(&expanded.game, "Forward")).unwrap();
    assert_eq!(&text[argument.bytes], "Forward");
}

#[test]
fn quotes_inside_strings_become_apostrophes() {
    assert_eq!(game(r#"(game "the \"best\" one")"#), r#"(game "the 'best' one")"#);
}

#[test]
fn long_clauses_are_laid_out_as_java_does() {
    let words = "alpha beta gamma delta epsilon zeta eta theta iota kappa lambda mu nu";
    let text = format!("(game \"g\" (players 2) (equipment {{ (a {{ {words} {words} }}) }}))");
    let expanded = run(&text, &Selection::default(), &Library::new()).unwrap();
    let lines: Vec<_> = expanded.game.as_str().lines().collect();
    assert_eq!(lines[0], "(game \"g\"");
    assert_eq!(lines[2], "    (equipment");
    assert!(lines.iter().all(|line| line.len() <= 78), "{lines:#?}");
}

/// Forms that no finished game uses. Live Java gave these results.
#[test]
fn odd_forms_come_out_as_in_java() {
    for (text, expected) in [
        // A range right after another is not always seen, and one that runs down covers nothing.
        (r#"(game "g" "A1".."A3" "B1".."B3")"#, r#"(game "g" "A1" "A2" "A3" "B1" .."B3")"#),
        (r#"(game "g" "A1".."A3"  "B1".."B3")"#, r#"(game "g" "A1" "A2" "A3" "B1" "B2" "B3")"#),
        (r#"(game "g" "A3".."A1"   "a9".."B10")"#, r#"(game "g" "A9" "A10" "B9" "B10")"#),
        (r#"(game "g" "A-1".."A+1")"#, r#"(game "g" "A-1" "A0" "A1")"#),
        (r#"(game "g" 1..2.."A1".."A2")"#, r#"(game "g" 1 2.."A1" "A2")"#),
        (r#"(game "g" 00..003 007..5 1..-3)"#, r#"(game "g" 00 1 2 003 007 6 5 1..-3)"#),
        (r#"(game "g" 1.5..3 1..3.5 a1..3b)"#, r#"(game "g" 1.5 4 3 1 2 3.5 a1 2 3b)"#),
        (r#"(game "g" "x 1..4 y")"#, r#"(game "g" "x 1 2 3 4 y")"#),
        // Brackets and argument names.
        (r#"(game "g" ((a) (b)) (((c))) ( ( d ) ))"#, r#"(game "g" (a) (b) (c) (d))"#),
        (r#"(game "g" a(b)c{d}e (  ) ())"#, r#"(game "g" a (b) c { d } e)"#),
        (r#"(game "g" x: y x : y x:(y) (x y:) z:)"#, r#"(game "g" x:y x :y x:(y) (x))"#),
        (r#"(game "g" x:y:z :(z))"#, r#"(game "g" x:y :z :(z))"#),
        (r#"(game "g") words (x y) (define "A" 1)"#, r#"(game "g") (x y)"#),
        (r#"(metadata ( x: y z:1) "a \"b\"")"#, r#"(metadata ( y z:1) "a 'b'")"#),
        // Definitions and their arguments.
        (r#"(game "g" ("A" #2 7)) (define "A" (z #1 #1 #2))"#, r#"(game "g" (z 7 #1 7))"#),
        (r#"(game "g" ("A" x#2 7)) (define "A" (z #1 #1 #2))"#, r#"(game "g" (z x7 x7 7))"#),
        (r#"(game "g" ("A" 7)) (define "A" (z #2))"#, r#"(game "g" (z #2))"#),
        (r#"(game "g" ("A"(1 2) 3)) (define "A" (z #1 #2))"#, r#"(game "g" (z 2) 3)"#),
        (
            r#"(game "g" ("A" n:~ x:(a b) ~)) (define "A" (z #1 #2 y:#3))"#,
            r#"(game "g" (z n:~ x:(a b)))"#,
        ),
        (
            r#"(game "g" (match "A") (agame "A")) (define "A" z)"#,
            r#"(game "g" (match "A") (agame z))"#,
        ),
        (r#"(game "g" "<DELETE_ME>" "A") (define "A" z)"#, r#"(game "g" "" z)"#),
        (r#"(game "g" ("A" 7) "A") (define "A" 1 2) (define "A" 3)"#, r#"(game "g" 1 2 1 2)"#),
        (r#"(game "g" ("A" 7) ("B")) (define "A" (define "B" (y #1)))"#, r#"(game "g" (y 7))"#),
        (r#""A" (game "g" "A") (define "A" z)"#, r#"(game "g" z)"#),
    ] {
        assert_eq!(game(text), expected, "{text}");
    }
}

/// Java reads and writes out what follows the game, but never uses it.
#[test]
fn what_follows_the_game_may_hold_unknown_names() {
    assert_eq!(game("(game \"g\") (x (\"No\")) (y <No>)"), "(game \"g\") (x (\"No\")) (y <No>)");
}

#[test]
fn a_requirement_with_nothing_to_apply_to_is_removed() {
    let expand = |requirement: &str| {
        let text = CHOICES.replace("(version", &format!("{requirement} (version"));
        let metadata = run(&text, &Selection::default(), &Library::new()).unwrap().metadata;
        let words: Vec<_> = metadata.as_ref().unwrap().as_str().split_whitespace().collect();
        words.join(" ")
    };
    let plain = expand("");
    for requirement in ["(useFor \"End/Win\")", "(useFor {\"End/Win\"})", "(useFor \"End/Lose\")"] {
        assert_eq!(expand(requirement), plain, "{requirement}");
    }
}

/// Java accepts 999 calls of one definition in a game and refuses 1,000.
#[test]
fn a_definition_may_be_used_as_often_as_in_java() {
    let calls = |count: usize| format!("(game \"g\" {})(define \"A\" x)", "\"A\" ".repeat(count));
    assert_eq!(game(&calls(999)).matches('x').count(), 999);
    let error = run(&calls(1001), &Selection::default(), &Library::new()).unwrap_err();
    assert_eq!(error.kind(), &ErrorKind::TooLarge);
}

/// Each broken text, and the line its error points at.
#[test]
fn broken_texts_give_an_error_with_its_line() {
    let endless = "(game \"g\"\n(\"A\"))\n(define \"A\" (x \"A\"))";
    let cases: &[(&str, u32)] = &[
        ("(game \"g\"\n  (x\n)", 2),
        ("(game \"g\")\n)", 2),
        ("(game \"g\"\n {a)", 2),
        ("(game \"g\"\n \"x)", 2),
        ("(game \"g\"\n\n (\"Nothing\" 1))", 3),
        ("(game \"g\")\n(option \"H\" <T> args:{ <a> }\n {})", 2),
        ("(game \"g\")\n(option \"H\" args:{ <a> } {})", 2),
        ("(game \"g\")\n(option \"H\" <T> { })", 2),
        ("(game \"g\")\n(option \"H\" <T> args:{ <a> } {\n (item \"x\" <1>)\n })", 3),
        ("(game \"g\")\n(option \"H\" <T> args:{ <a> } {\n (item \"a/b\" <1> \"d\") })", 3),
        (
            "(game \"g\" <T:a>)\n(option \"H\" <T> args:{ <a> } {\n (item \"x\" <\"<T:a>\"> \"d\") })",
            3,
        ),
        (endless, 3),
        ("(game \"g\" (\"A\"))\n(define \"A\"\n \"A\")", 3),
        ("(game \"g\")\n(define name body)", 2),
        ("(game \"g\"\n 1..5000)", 2),
        ("(game \"g\"\n \"A1\"..\"Z999999\")", 2),
        ("(game \"g\"\n \"11\"..\"A2\")", 2),
        ("(game \"g\"\n ((a) b))", 2),
        ("(game \"g\"\n a, b)", 2),
        ("(game \"g\"\n x: )y)", 2),
        ("(game \"g\")\n(metadata (useFor \"No/Such\" (x)))", 2),
        ("(game \"g\"\n (board [ ]))", 2),
        ("(game \"g\"\n (pla🎲y))", 2),
        ("(game \"g\"\n (board <Size:side>))", 2),
        ("(game \"g\")\n(rulesets { (ruleset \"a/b\" { })", 2),
        ("x\ny", 1),
    ];
    for &(text, line) in cases {
        let error = run(text, &Selection::default(), &Library::new()).expect_err(text);
        let found = error.location().map(|location| location.line);
        assert_eq!(found, Some(line), "{text:?}: {error}");
    }
}

#[test]
fn limits_give_errors() {
    let deep = format!("(game {}{})", "(a ".repeat(5000), ")".repeat(5000));
    let large = " ".repeat(MAX_TEXT + 1);
    let bomb = format!(
        "(game \"g\" (\"A\"))(define \"A\" {})(define \"B\" {})",
        "(\"B\") ".repeat(900),
        "x".repeat(2000)
    );
    for text in [deep, large, bomb] {
        let error = run(&text, &Selection::default(), &Library::new()).unwrap_err();
        assert_eq!(error.kind(), &ErrorKind::TooLarge, "{error}");
    }
}

/// Java expands these for ever.
#[test]
fn definitions_that_go_in_circles_give_errors() {
    let shared = library(&[
        ("def/calls_own.def", "(define \"Shared\" (x (\"Own\")))"),
        ("def/c.def", "(define \"C\" (\"D\"))"),
        ("def/d.def", "(define \"D\" (\"C\"))"),
    ]);
    for text in [
        "(game \"g\" (\"A\")) (define \"A\" (\"B\")) (define \"B\" (\"A\"))",
        "(game \"g\" (\"A\")) (define \"A\" {(\"B\") (\"B\")}) (define \"B\" {(\"A\") 1})",
        "(game \"g\" (\"Own\")) (define \"Own\" (\"Shared\"))",
        "(game \"g\" (\"C\"))",
        "(game \"g\" (\"A\")) (define \"A\" (define \"A\" (\"A\")))",
        "(game \"g\" (\"A\" #1)) (define \"A\" (\"A\" #1 #1))",
    ] {
        let start = Instant::now();
        let result = run(text, &Selection::default(), &shared);
        assert!(start.elapsed().as_secs() < 30, "{text}");
        let error = result.expect_err(text);
        assert_eq!(error.kind(), &ErrorKind::TooLarge, "{text}: {error}");
        assert!(error.location().is_some(), "{text}: {error}");
    }
}

#[test]
fn work_can_be_limited_and_stopped() {
    let source = Source { name: "g", text: CHOICES };
    let library = Library::new();
    let small = Budget::new(3, CancelFlag::new());
    let error = expand(source, &Selection::default(), &library, &small).unwrap_err();
    assert_eq!(error.kind(), &ErrorKind::TooMuchWork);
    let flag = CancelFlag::new();
    flag.cancel();
    let stopped = Budget::new(u64::MAX, flag);
    let error = expand(source, &Selection::default(), &library, &stopped).unwrap_err();
    assert_eq!(error.kind(), &ErrorKind::Cancelled);
}

#[test]
fn another_thread_can_stop_the_work() {
    let flag = CancelFlag::new();
    let budget = Budget::new(u64::MAX, flag.clone());
    // Each level doubles the text and the calls in it, which takes far longer than the wait.
    let mut text = String::from("(game \"g\" (\"D0\"))");
    for level in 0..400 {
        let next = level + 1;
        let _ = write!(text, "(define \"D{level}\" {{ (\"D{next}\") {} }})", "x ".repeat(1000));
    }
    let source = Source { name: "g", text: &text };
    let stopper = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(5));
        flag.cancel();
    });
    let result = expand(source, &Selection::default(), &Library::new(), &budget);
    stopper.join().unwrap();
    assert_eq!(result.unwrap_err().kind(), &ErrorKind::Cancelled);
}

#[test]
fn matches_find_their_games() {
    let mut library = Library::new();
    library.add_game("board/war/Go Variant/Go", "long");
    library.add_game("board/Go", "short");
    library.add_game("board/Atari Go", "other");
    assert_eq!(library.game("Go").unwrap().text, "short");
    assert_eq!(library.game("atari go").unwrap().text, "other");
    assert!(library.game("Chess").is_none());
}

fn files(folder: &Path, extension: &str, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files(&path, extension, found);
        } else if path.extension().is_some_and(|e| e == extension) {
            found.push(path);
        }
    }
}

/// Damages real games at random places. Every result must be a text or an error, in good time.
#[test]
fn damaged_games_do_not_panic_or_run_away() {
    let pack = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../games"));
    let mut definitions = vec![];
    files(&pack.join("def"), "def", &mut definitions);
    let mut library = Library::new();
    for path in definitions {
        let text = std::fs::read_to_string(&path).unwrap();
        library.add_definition(&path.to_string_lossy(), &text).unwrap();
    }
    let mut games = vec![];
    files(&pack.join("lud"), "lud", &mut games);
    games.sort();

    let pieces = [
        "(",
        ")",
        "{",
        "}",
        "<",
        ">",
        "\"",
        "\\",
        "//",
        "..",
        ":",
        "~",
        "#1",
        " ",
        "\n",
        "é",
        "🎲",
        "(define \"X\" ",
        "(option \"",
        "(item ",
        "(rulesets ",
        "(ruleset ",
        "(metadata",
        "(useFor ",
        "\"A1\"",
        "variations:{",
        "((",
        "999999999999",
        "[",
        "]",
        "(ai \"_ai\")",
        "(game ",
        "args:",
    ];
    let mut state = 0x2545_f491_4f6c_dd1d_u64;
    let mut random = move |below: usize| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state % below.max(1) as u64) as usize
    };
    let rounds = std::env::var("MUTATIONS").ok().and_then(|n| n.parse().ok()).unwrap_or(400);
    let mut slowest = 0;
    for round in 0..rounds {
        let path = &games[random(games.len())];
        let mut text = std::fs::read_to_string(path).unwrap();
        if text.len() > 20_000 {
            continue;
        }
        let mut changes = String::new();
        for _ in 0..1 + random(6) {
            let mut at = random(text.len());
            while !text.is_char_boundary(at) {
                at -= 1;
            }
            let mut end = (at + random(40)).min(text.len());
            while !text.is_char_boundary(end) {
                end += 1;
            }
            let piece = match random(4) {
                0 => String::new(),
                1 => text[at..end].repeat(1 + random(3)),
                _ => pieces[random(pieces.len())].to_owned(),
            };
            let replaced = if random(2) == 0 { at..at } else { at..end };
            let _ = write!(changes, "{replaced:?}={piece:?} ");
            text.replace_range(replaced, &piece);
        }
        let selection = Selection { options: vec![], ruleset: (random(4) == 0).then_some(0) };
        let source = Source { name: "damaged.lud", text: &text };
        let budget = Budget::new(2_000_000, CancelFlag::new());
        let start = Instant::now();
        let _ = menu(source, &budget);
        match expand(source, &selection, &library, &budget) {
            Ok(expanded) => {
                let end = u32::try_from(expanded.game.as_str().len()).unwrap();
                let span = Span::new(end / 2, end);
                let _ = (expanded.game.location(span), expanded.game.used_at(span));
            }
            Err(error) => assert!(!error.message().is_empty()),
        }
        let taken = start.elapsed().as_secs();
        assert!(taken < 60, "round {round}: {} {changes}", path.display());
        slowest = slowest.max(taken);
    }
    assert!(slowest < 60);
}

/// As Java's parser decides. Near misses pass there, such as the name of a piece without its player.
#[test]
fn every_text_names_something() {
    let with = |name: &str| {
        let text = format!(
            "(game \"G\" (equipment {{(piece \"Rook\" Each)}}) (rules (phase \"End\" (play \"{name}\"))))"
        );
        let expanded = run(&text, &Selection::default(), &Library::new()).unwrap();
        expanded.game.check_names(&Budget::unlimited())
    };
    for name in ["Rook", "Rook1", "Rook12", "ook", "End", "Hand", "A1", "ab12", "AAB3", "17"] {
        with(name).unwrap_or_else(|error| panic!("{name}: {error}"));
    }
    for name in ["Rok", "Rook123", "Knight", "ABC1", "A", ""] {
        assert!(with(name).is_err(), "{name}");
    }
    let error = with("Bishop").unwrap_err();
    assert_eq!(
        error.message(),
        "Nothing in this game is called \"Bishop\". It has \"End\", \"G\", \"Rook\""
    );
    assert_eq!(error.location().map(|place| place.column), Some(71));
}
