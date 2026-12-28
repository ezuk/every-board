use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::*;
use crate::pack::{Entry, File, Listing};

const PLACING: &str = r#"(game "Placing" (players 2)
    (equipment {(board (square 3)) (piece "Disc" P1) (piece "Cross" P2)})
    (rules (play (move Add (to (sites Empty)))) (end ("Filled" (result Mover Win)))))
    (metadata (info {(description "Fill the board.") (credit "Nobody")}))"#;
const FILLED: &str = r#"(define "Filled" (if (is Full) #1))"#;
const SEED: &str = "0101010101010101010101010101010101010101010101010101010101010101";

fn pack() -> Pack {
    let file = |name: &str, text: &str| File { name: name.into(), text: text.into() };
    let listing = Listing {
        id: "space/Placing".into(),
        name: "Placing".into(),
        summary: "Fill the board.".into(),
        players: 2,
        ..Listing::default()
    };
    let games = vec![Entry { listing, text: PLACING.into() }];
    let mut pack = Pack::new("1.3.14".into(), vec![file("def/Filled.def", FILLED)], games);
    pack.first = Some("space/Placing".into());
    pack
}

/// An engine and the number of the last command.
struct App(Engine, u32);

impl App {
    fn new() -> Self {
        Self(Engine::new(&pack().write().unwrap()).unwrap(), 0)
    }

    /// Sends a command and returns the whole answer.
    fn send(&mut self, op: &str, mut command: Value) -> Value {
        self.1 += 1;
        command["v"] = 1.into();
        command["request"] = self.1.into();
        command["op"] = op.into();
        let answer: Value = serde_json::from_str(&self.0.answer(&command.to_string())).unwrap();
        assert_eq!((&answer["v"], &answer["request"]), (&json!(1), &json!(self.1)));
        answer
    }

    /// Sends a command that has to succeed.
    fn ask(&mut self, op: &str, command: Value) -> Value {
        let answer = self.send(op, command);
        assert_eq!(answer["ok"], true, "{answer}");
        answer["result"].clone()
    }

    /// Sends a command that has to fail, and returns what kind of problem it was.
    fn fail(&mut self, op: &str, command: Value) -> String {
        let answer = self.send(op, command);
        assert_eq!(answer["ok"], false, "{answer}");
        answer["error"]["kind"].as_str().unwrap().to_owned()
    }

    fn open(&mut self, seats: Value) -> Value {
        let game = json!({"pack": "space/Placing"});
        self.ask("open", json!({"game": game, "seats": seats, "seed": SEED}))
    }
}

#[test]
fn plays_saves_and_goes_on() {
    let mut app = App::new();
    let opened = app.open(json!([]));
    assert_eq!((&opened["session"], &opened["name"]), (&json!(1), &json!("Placing")));
    let spot = &opened["view"]["scene"]["panels"][0]["spots"][4];
    let at = json!({"session": 1, "revision": 0, "panel": 0, "x": spot["at"]["x"], "y": spot["at"]["y"]});
    let touched = app.ask("touch", at.clone());
    assert_eq!(touched["view"]["decisions"], 1);
    assert_eq!(app.fail("touch", at), "stale");
    let save = app.ask("save", json!({"session": 1}))["save"].clone();
    app.ask("close", json!({"session": 1}));
    assert_eq!(app.fail("undo", json!({"session": 1})), "missing");
    let restored = app.ask("restore", json!({"save": save}));
    assert_eq!(restored["view"]["decisions"], 1);
    let turns = app.ask("history", json!({"session": 2}));
    assert_eq!(turns["turns"], json!([{"player": 1, "label": "Place disc on B2"}]));
    let before = app.ask("recall", json!({"session": 2, "decisions": 0}));
    assert_eq!(before["scene"]["panels"][0]["pieces"], json!([]));
    assert_eq!(app.fail("recall", json!({"session": 2, "decisions": 2})), "refused");
}

#[test]
fn a_report_holds_what_is_needed_to_see_the_problem() {
    let mut app = App::new();
    app.open(json!(["human", "computer"]));
    app.ask("play", json!({"session": 1, "choice": 4}));
    let told = json!({"session": 1, "app": "Website 1.0", "words": "It is\n{odd}"});
    let report = app.ask("report", told);
    assert_eq!(report["name"], "Report of a problem in Placing");
    let text = report["text"].as_str().unwrap();
    for part in
        ["It is\n{odd}", "Website 1.0", "space/Placing", "Player 2: computer", "1. Player 1:"]
    {
        assert!(text.contains(part), "{part} is not in {text}");
    }
    // The game goes on from the last line.
    let save: Value = serde_json::from_str(text.lines().last().unwrap()).unwrap();
    let restored = app.ask("restore", json!({"save": save}));
    assert_eq!(restored["view"]["decisions"], 1);
    // A save that this version cannot read is reported as it is.
    let mut other = save;
    other["version"] = 99.into();
    let trouble = "This save has format 99";
    let told = json!({"save": other, "trouble": trouble, "app": "Website 1.0"});
    let text = app.ask("report", told)["text"].as_str().unwrap().to_owned();
    assert!(text.contains(trouble) && text.ends_with("}\n"), "{text}");
    let told = json!({"save": {"name": "Damaged"}, "app": "Website 1.0"});
    let text = app.ask("report", told)["text"].as_str().unwrap().to_owned();
    assert!(text.ends_with("{\"name\":\"Damaged\"}\n"), "{text}");
    // A file that cannot be opened goes with its text.
    let file = json!({"name": "Mine.lud", "text": "(game \"Mine\""});
    let game = json!({"own": {"file": file, "definitions": []}});
    let report =
        app.ask("report", json!({"game": game, "trouble": "Broken", "app": "Website 1.0"}));
    assert_eq!(report["name"], "Report of a problem in Mine");
    assert!(report["text"].as_str().unwrap().contains("(game \"Mine\""));
    assert_eq!(app.ask("report", json!({"app": "Website 1.0"}))["name"], "Report of a problem");
    assert_eq!(app.fail("report", json!({"app": "Website 1.0", "session": 9})), "missing");
}

#[test]
fn sends_the_backdrop_and_drawings_once() {
    let mut app = App::new();
    let opened = app.open(json!([]));
    let scene = &opened["view"]["scene"];
    assert!(scene["complete"] == true && scene["panels"][0]["backdrop"].is_array());
    let first = app.ask("play", json!({"session": 1, "choice": 0}));
    let scene = &first["view"]["scene"];
    assert!(scene["complete"] == false && scene["panels"][0].get("backdrop").is_none());
    assert_eq!(scene["drawings"].as_array().unwrap().len(), 1);
    app.ask("play", json!({"session": 1, "choice": 0}));
    let third = app.ask("play", json!({"session": 1, "choice": 0}));
    assert_eq!(third["view"]["scene"]["drawings"], json!([]));
    let again = app.ask("view", json!({"session": 1}));
    assert_eq!(again["view"]["scene"]["drawings"].as_array().unwrap().len(), 2);
}

#[test]
fn the_computer_thinks_and_moves() {
    let mut app = App::new();
    let opened = app.open(json!(["computer", "human"]));
    assert_eq!(opened["view"]["computer"], true);
    let think = json!({"session": 1, "revision": 0, "seed": SEED, "work": 200_000});
    let thought = app.ask("think", think.clone());
    assert!(thought["playouts"].as_u64().unwrap() > 0);
    let mut finish = think;
    finish["finish"] = true.into();
    let moved = app.ask("think", finish.clone());
    assert_eq!(
        (&moved["view"]["decisions"], &moved["view"]["computer"]),
        (&json!(1), &json!(false))
    );
    assert_eq!(app.fail("think", finish), "stale");
}

#[test]
fn the_computer_says_when_there_is_nothing_left_to_find_out() {
    let mut app = App::new();
    app.open(json!(["computer", "human"]));
    let think = json!({"session": 1, "seed": SEED, "work": 1000});
    assert_eq!(app.ask("think", think.clone())["done"], false);
    for _ in 0..4 {
        let mut finish = think.clone();
        finish["finish"] = true.into();
        app.ask("think", finish);
        app.ask("play", json!({"session": 1, "choice": 0}));
    }
    // One place is left, so there is no choice.
    let last = app.ask("think", think);
    assert_eq!((&last["done"], &last["playouts"]), (&json!(true), &json!(0)));
}

#[test]
fn opens_a_file_of_the_player() {
    let mut app = App::new();
    let file = json!({"name": "Mine.lud", "text": PLACING.replace("Filled", "Mine")});
    let own = |definitions: Value| json!({"own": {"file": file, "definitions": definitions}});
    let missing = json!({"game": own(json!([])), "seed": SEED});
    let error = app.send("open", missing)["error"].clone();
    assert_eq!((&error["kind"], &error["definition"]), (&json!("unsupported"), &json!("Mine")));
    let mine = json!([{"name": "Mine.def", "text": FILLED.replace("Filled", "Mine")}]);
    app.ask("open", json!({"game": own(mine), "seed": SEED}));
    let save = app.ask("save", json!({"session": 1}))["save"].clone();
    app.ask("restore", json!({"save": save}));
}

#[test]
fn says_where_a_text_is_wrong() {
    let mut app = App::new();
    let text = "(game \"Bad\" (players 2)\n  (equipment {(bored (square 3))})\n  (rules (play (move Add (to)))))";
    let game = json!({"own": {"file": {"name": "Bad.lud", "text": text}, "definitions": []}});
    let answer = app.send("open", json!({"game": game, "seed": SEED}));
    let error = &answer["error"];
    assert_eq!((&error["kind"], &error["file"]), (&json!("text"), &json!("Bad.lud")), "{error}");
    assert_eq!(error["line"], 2, "{error}");
    assert_eq!(error["stage"], "While reading the rules", "{error}");
}

#[test]
fn a_bad_file_leaves_the_open_game_as_it_was() {
    let mut app = App::new();
    app.open(json!([]));
    app.ask("play", json!({"session": 1, "choice": 4}));
    let before = app.ask("save", json!({"session": 1}))["save"].clone();
    for text in ["(game \"Bad\" (players 2) (nonsense))", "(game \"Cut\" (players 2", ""] {
        let game = json!({"own": {"file": {"name": "Bad.lud", "text": text}, "definitions": []}});
        assert_eq!(app.fail("open", json!({"game": game, "seed": SEED})), "text", "{text}");
    }
    assert_eq!(app.ask("save", json!({"session": 1}))["save"], before);
    let moved = app.ask("play", json!({"session": 1, "choice": 0}));
    assert_eq!(moved["view"]["decisions"], 2);
}

#[test]
fn a_message_beyond_the_limit_is_refused() {
    let mut app = App::new();
    let hello = r#"{"v":1,"request":1,"op":"hello"}"#;
    let padded = |length: usize| hello.to_owned() + &" ".repeat(length - hello.len());
    assert!(app.0.answer(&padded(LARGEST)).contains(r#""ok":true"#));
    let refused = app.0.answer(&padded(LARGEST + 1));
    assert!(refused.contains("The command is too long"), "{refused}");
}

#[test]
fn refuses_commands_that_make_no_sense() {
    let mut app = App::new();
    assert_eq!(app.fail("dance", json!({})), "request");
    assert_eq!(app.fail("open", json!({"game": {"pack": "none"}, "seed": SEED})), "missing");
    assert_eq!(app.fail("open", json!({"game": {"pack": "none"}, "seed": "é"})), "request");
    app.open(json!([]));
    assert_eq!(app.fail("undo", json!({"session": 1})), "refused");
    assert_eq!(app.fail("play", json!({"session": 1, "choice": 99})), "refused");
    assert_eq!(app.fail("think", json!({"session": 1, "seed": SEED, "work": 9})), "refused");
    let answer = |app: &mut App, text: &str| app.0.answer(text).contains(r#""ok":false"#);
    assert!(answer(&mut app, "") && answer(&mut app, "[]"));
    assert!(answer(&mut app, r#"{"v":2,"request":1,"op":"hello"}"#));
}

#[test]
fn a_page_names_the_game_and_its_players() {
    let mut app = App::new();
    let page = app.ask("page", json!({"game": {"pack": "space/Placing"}}));
    assert_eq!((&page["name"], &page["players"]), (&json!("Placing"), &json!(2)));
    let broken = json!({"own": {"file": {"name": "Odd.lud", "text": "(game (nonsense))"}, "definitions": []}});
    let page = app.ask("page", json!({"game": broken}));
    assert_eq!((&page["name"], &page["players"]), (&json!("Odd"), &json!(0)));
    assert_eq!(
        (&page["problem"]["file"], &page["problem"]["line"]),
        (&json!("Odd.lud"), &json!(1))
    );
}

#[test]
fn chosen_options_can_amount_to_a_ruleset() {
    let mut app = App::new();
    let text = r#"(game "Sizes" (players 2)
        (equipment {(board (square <Size>)) (piece "Disc" Each)})
        (rules (play (move Add (to (sites Empty)))) (end (if (is Full) (result Mover Win)))))
        (option "Board" <Size> args:{ <size> } {
            (item "Small" <3> "A small board")* (item "Large" <5> "A large board") })
        (rulesets { (ruleset "Ruleset/Quick" {"Board/Small"}) (ruleset "Ruleset/Long" {"Board/Large"}) })"#;
    let game = json!({"own": {"file": {"name": "Sizes.lud", "text": text}, "definitions": []}});
    let page = app.ask("page", json!({"game": game, "options": ["Board/Large"]}));
    assert_eq!((&page["ruleset"], &page["options"][0]["chosen"]), (&json!(1), &json!(1)));
}

#[test]
fn a_finger_reaches_places_nearby() {
    let mut app = App::new();
    let opened = app.open(json!([]));
    let spot = &opened["view"]["scene"]["panels"][0]["spots"][4];
    let (x, y) = (spot["at"]["x"].as_f64().unwrap(), spot["at"]["y"].as_f64().unwrap());
    let beside = x + spot["reach"].as_f64().unwrap() + 3.0;
    let missed = app.ask("touch", json!({"session": 1, "panel": 0, "x": x, "y": -20.0}));
    assert_eq!(missed["view"]["decisions"], 0);
    let far = app.ask("touch", json!({"session": 1, "panel": 0, "x": x, "y": -6.0, "reach": 4}));
    assert_eq!(far["view"]["decisions"], 0);
    let near = json!({"session": 1, "panel": 0, "x": beside, "y": y, "reach": 10});
    assert_eq!(app.ask("touch", near)["view"]["decisions"], 1);
}

#[test]
fn a_person_cannot_move_for_the_computer() {
    let mut app = App::new();
    app.open(json!(["computer", "human"]));
    assert_eq!(app.fail("play", json!({"session": 1, "choice": 0})), "refused");
    assert_eq!(app.fail("pick", json!({"session": 1, "panel": 0, "spot": 4})), "refused");
    assert_eq!(app.fail("touch", json!({"session": 1, "panel": 0, "x": 50, "y": 50})), "refused");
}

/// A game that uses the parts of the answers that few games need.
const SCORING: &str = r#"(game "Scoring" (players 2)
    (equipment {(board (square <Size>)) (piece "Disc" Each)})
    (rules (start (set Score Each 3)) (play (move Add (to (sites Empty)) (then (addScore Mover 2))))
        (end (if (is Full) (byScore)))))
    (option "Board" <Size> args:{ <size> } {
        (item "Small" <3> "A small board")* (item "Large" <5> "A large board") })
    (rulesets { (ruleset "Ruleset/Quick" {"Board/Small"}) (ruleset "Ruleset/Long" {"Board/Large"}) })
    (metadata (graphics (show Score Always scoreSuffix:"Gold")))"#;

/// The examples that the tests of both apps read. Set `UPDATE_EXAMPLES=1` to write them anew.
#[test]
fn examples_are_up_to_date() {
    let mut app = App::new();
    let mut examples = vec![
        ("hello", app.send("hello", json!({}))),
        ("library", app.send("library", json!({}))),
        ("page", app.send("page", json!({"game": {"pack": "space/Placing"}}))),
    ];
    app.open(json!(["human", "computer"]));
    examples.push(("moved", app.send("play", json!({"session": 1, "choice": 4}))));
    let think = json!({"session": 1, "seed": SEED, "work": 100_000});
    examples.push(("thinking", app.send("think", think)));
    examples.push(("stale", app.send("undo", json!({"session": 1, "revision": 99}))));
    examples.push(("save", app.send("save", json!({"session": 1}))));
    examples.push(("history", app.send("history", json!({"session": 1}))));
    examples.push(("recall", app.send("recall", json!({"session": 1, "decisions": 0}))));
    examples.push(("view", app.send("view", json!({"session": 1}))));
    examples.push(("closed", app.send("close", json!({"session": 1}))));
    let own =
        |text: &str| json!({"own": {"file": {"name": "Own.lud", "text": text}, "definitions": []}});
    let ruled = json!({"game": own(SCORING), "options": ["Board/Large"]});
    examples.push(("options", app.send("page", ruled)));
    examples.push(("mistake", app.send("page", json!({"game": own("(game (nonsense))")}))));
    let lacking = json!({"game": own(&SCORING.replace("(byScore)", "\"Mine\"")), "seed": SEED});
    examples.push(("lacking", app.send("open", lacking)));
    app.ask("open", json!({"game": own(SCORING), "seed": SEED}));
    examples.push(("coordinates", app.send("view", json!({"session": 2, "coordinates": true}))));
    let told = json!({"session": 2, "app": "Test 1.0", "words": "The score is wrong"});
    examples.push(("report", app.send("report", told)));
    let taught = json!({"game": {"pack": "space/Placing"}, "seed": SEED});
    examples.push(("lesson", app.send("learn", taught)));
    examples.push(("coached", app.send("coach", json!({"session": 3, "act": "next"}))));
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/protocol");
    for (name, example) in examples {
        let path = folder.join(format!("{name}.json"));
        let text = serde_json::to_string_pretty(&example).unwrap() + "\n";
        if std::env::var_os("UPDATE_EXAMPLES").is_some() {
            fs::create_dir_all(&folder).unwrap();
            fs::write(&path, text).unwrap();
        } else {
            let known = fs::read_to_string(&path).unwrap_or_default();
            assert!(known == text, "{name}.json is out of date");
        }
    }
}

#[cfg(not(feature = "testing"))]
#[test]
fn a_build_for_players_has_no_test_commands() {
    let mut app = App::new();
    let game = json!({"pack": "space/Placing"});
    let chance = json!({"game": game, "chance": "0000000000000001"});
    assert_eq!(app.fail("open", chance), "request");
    let opened = app.ask("open", json!({"game": game, "seed": SEED}));
    assert_eq!(app.fail("digest", json!({"session": opened["session"]})), "request");
    assert_eq!(app.fail("panic", json!({})), "request");
}

#[cfg(feature = "testing")]
#[test]
fn a_test_build_takes_listed_chance_and_answers_with_a_digest() {
    let mut app = App::new();
    let open = json!({"game": {"pack": "space/Placing"}, "chance": "0000000000000001"});
    let session = app.ask("open", open.clone())["session"].clone();
    let digest = |app: &mut App| app.ask("digest", json!({"session": session}))["digest"].clone();
    let start = digest(&mut app);
    // The first half stands for the last move, and there was none.
    assert_eq!(start.as_str().map(|start| (&start[..8], start.len())), Some(("4fd0bfc1", 16)));
    let after = [0, 1].map(|choice| {
        app.ask("play", json!({"session": session, "choice": choice}));
        let after = digest(&mut app).as_str().unwrap().to_owned();
        app.ask("undo", json!({"session": session}));
        assert_eq!(digest(&mut app), start);
        after
    });
    assert_ne!(after[0][..8], after[1][..8]);
    assert_ne!(after[0][8..], after[1][8..]);
    assert_eq!(app.fail("save", json!({"session": session})), "refused");
}

#[cfg(feature = "testing")]
#[test]
fn a_test_build_answers_with_the_digest_of_a_board() {
    let mut app = App::new();
    let board = |choice: &str| json!({"game": {"pack": "space/Placing"}, "choice": choice});
    let digest = app.ask("board", board("default"))["digest"].clone();
    assert_eq!(digest.as_str().map(str::len), Some(16));
    assert_eq!(app.ask("board", board("default (round 1)"))["digest"], digest);
    assert_eq!(app.fail("board", board("option Board/None")), "text");
    assert_eq!(app.fail("board", board("default (round 2)")), "text");
    assert_eq!(app.fail("board", board("nonsense")), "text");
}

/// Opens a file while another thread asks to stop after a while, and goes on asking until the
/// answer is there. Returns the answer and how long it took to come after the first request.
fn stopped(text: &str, after: Duration) -> (Value, Duration) {
    let mut app = App::new();
    let file = json!({"own": {"file": {"name": "Big.lud", "text": text}, "definitions": []}});
    let stopper = app.0.stopper();
    let answered = AtomicBool::new(false);
    std::thread::scope(|scope| {
        let asking = scope.spawn(|| {
            std::thread::sleep(after);
            let first = Instant::now();
            while !answered.load(Ordering::Relaxed) {
                stopper.stop();
                std::thread::sleep(Duration::from_millis(1));
            }
            first
        });
        let answer = app.send("open", json!({"game": file, "seed": SEED}));
        let at = Instant::now();
        answered.store(true, Ordering::Relaxed);
        (answer, at.saturating_duration_since(asking.join().unwrap()))
    })
}

#[test]
fn another_thread_stops_the_loading_of_a_game_wherever_it_is() {
    let game = |board: &str, play: &str| {
        format!(
            r#"(game "Big" (players 2) (equipment {{(board {board}) (piece "Disc" Each)}})
            (rules (play {play}) (end (if (is Full) (result Mover Win)))))"#
        )
    };
    let add = "(move Add (to (sites Empty)))";
    let many = format!("(or {{{}}})", add.repeat(20_000));
    let endless = "(forEach Value min:0 max:100000 (forEach Value min:0 max:100000
        (move Add (to (sites Empty) if:False))))";
    // A large board, a long list of rules, and a first turn that would take hours.
    for (name, text) in [
        ("board", game("(square 40)", add)),
        ("rules", game("(square 3)", &many)),
        ("turn", game("(square 3)", endless)),
    ] {
        for milliseconds in [5, 50, 200] {
            let (answer, late) = stopped(&text, Duration::from_millis(milliseconds));
            assert!(late < Duration::from_secs(2), "{name}: {late:?}");
            // A fast machine may be done before the later requests, unless there is no end.
            let done = answer["ok"] == true && milliseconds > 5 && name != "turn";
            assert!(done || answer["error"]["kind"] == "cancelled", "{name}: {answer}");
        }
    }
}
