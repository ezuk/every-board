//! The test of the test: small games whose tests pass, and faults that it has to notice.

use std::fs;
use std::path::PathBuf;

use ludii_app::engine::{Engine, PROTOCOL};
use ludii_app::load::Origin;
use ludii_app::pack::{Entry, Listing, Pack};
use ludii_core::budget::Budget;
use ludii_core::play::notation;
use ludii_core::text::Selection;

use super::play::{Outcome, play};
use super::report::{Count, count};
use super::run::{Break, read};
use super::write::{case, clear, save};
use super::{Case, FORMAT, Index};
use crate::chance::JavaChance;
use crate::recording::Recording;
use crate::reference;
use crate::touch::Step;

const PLACING: &str = r#"(game "Placing" (players 2)
    (equipment {(board (square 3)) (piece "Disc" P1) (piece "Cross" P2)})
    (rules (play (move Add (to (sites Empty)))) (end (if (is Full) (result Mover Win)))))"#;

/// A die says how far along the board the next disc may go.
const THROWING: &str = r#"(game "Throwing" (players 2)
    (equipment {(board (square 6)) (piece "Disc" Each) (dice d:6 num:1)})
    (rules (play (do (roll) next:(or
            (move Add (to (intersection (sites Empty) (sites Row (- (pips) 1)))))
            (move Pass))))
        (end (if (= (count Moves) 12) (result Mover Win)))))"#;

fn pack() -> Pack {
    let entry = |(id, text): (&str, &str)| {
        let listing = Listing { id: id.into(), name: id.into(), ..Listing::default() };
        Entry { listing, text: text.into() }
    };
    let games = [("Placing", PLACING), ("Throwing", THROWING)];
    Pack::new("1.3.14".into(), vec![], games.into_iter().map(entry).collect())
}

/// A recording of a game in which the first legal move is always made.
fn recording(pack: &Pack, game: &str) -> Recording {
    let library = pack.library().unwrap();
    let source = pack.game(game).unwrap();
    let budget = Budget::unlimited();
    let origin = Origin::Pack(game.into());
    let map = ludii_app::testing::map();
    let selection = Selection::default();
    let loaded = ludii_app::load(origin, source, selection, &library, map, &budget).unwrap();
    let mut chance = JavaChance::restore([0; 8]);
    let mut trial = loaded.game.start(&mut chance, &budget).unwrap();
    let mut recording = Recording { setup: Some(0), ..Recording::default() };
    while !trial.is_over() {
        let done = loaded.game.apply(&mut trial, 0, &mut chance, &budget).unwrap();
        let written = notation::write_move(&done);
        recording.moves.push(notation::read_move(&written).unwrap());
    }
    recording
}

/// The test of the recording of a game.
fn test_of(game: &str) -> Case {
    let pack = pack();
    let recording = recording(&pack, game);
    case(&pack, &pack.library().unwrap(), game, "one", &recording).unwrap()
}

/// How a test goes: whether it passes match, display and touch.
fn verdict(case: &Case, lose_drawings: bool) -> (bool, bool, bool) {
    let mut engine = Engine::new(&pack().write().unwrap()).unwrap();
    let outcome = play(&mut engine, case, lose_drawings);
    assert_eq!(outcome.problem.is_empty(), outcome.has_passed());
    (outcome.matches, outcome.display, outcome.touch)
}

/// How a test goes that has been changed.
fn damaged(game: &str, damage: impl FnOnce(&mut Case)) -> (bool, bool, bool) {
    let mut case = test_of(game);
    damage(&mut case);
    verdict(&case, false)
}

#[test]
fn a_right_test_passes() {
    let case = test_of("Placing");
    assert_eq!((case.problem.as_deref(), case.turns.len()), (None, 9));
    assert_eq!(verdict(&case, false), (true, true, true));
    let case = test_of("Throwing");
    assert_eq!((case.problem.as_deref(), case.turns.len()), (None, 12));
    assert_eq!(verdict(&case, false), (true, true, true));
}

#[test]
fn every_deliberate_fault_lowers_its_own_count() {
    let broken = |fault: Break| damaged("Placing", |case| assert!(fault.put_into(case)));
    assert_eq!(broken(Break::Digest), (false, true, true));
    assert_eq!(broken(Break::Touch), (false, true, false));
    assert_eq!(verdict(&test_of("Placing"), true), (true, false, true));
    // A recording without turns has nothing to break.
    let mut empty = Case { turns: vec![], ..test_of("Placing") };
    let faults = [Break::Digest, Break::Touch, Break::Drawing];
    assert!(faults.into_iter().all(|fault| !fault.put_into(&mut empty)));
}

/// A place where a step touches.
fn touch(case: &mut Case, turn: usize) -> &mut Step {
    let steps = case.turns[turn].steps.iter_mut();
    steps.filter(|step| matches!(step, Step::Touch(..))).last().unwrap()
}

#[test]
fn a_touch_that_makes_another_move_fails_touch() {
    let other = damaged("Placing", |case| {
        let elsewhere = *touch(case, 5);
        *touch(case, 0) = elsewhere;
    });
    assert_eq!(other, (false, true, false));
    // Close to the middle of a place it still means the place.
    let near = damaged("Placing", |case| {
        let Step::Touch(_, x, _) = touch(case, 0) else { unreachable!() };
        *x += 1.0;
    });
    assert_eq!(near, (true, true, true));
    let other_panel = damaged("Placing", |case| {
        let Step::Touch(panel, ..) = touch(case, 0) else { unreachable!() };
        *panel += 1;
    });
    assert_eq!(other_panel, (false, true, false));
}

#[test]
fn every_part_of_a_test_is_compared() {
    let wrong = (false, true, true);
    assert_eq!(damaged("Placing", |case| case.start.replace_range(8.., "00000000")), wrong);
    let last = damaged("Placing", |case| {
        case.turns.last_mut().unwrap().digest.replace_range(15.., "x");
    });
    assert_eq!(last, wrong);
    assert_eq!(damaged("Placing", |case| case.end.over = false), wrong);
    assert_eq!(damaged("Placing", |case| case.end.status = "Draw".into()), wrong);
    // A test that was cut short ends while the game goes on.
    assert_eq!(damaged("Placing", |case| case.turns.truncate(4)), wrong);
    let failed = damaged("Placing", |case| case.problem = Some("move 10: no".into()));
    assert_eq!(failed, (false, true, false));
    // Nothing could be shown of a game that does not open.
    let unknown = (false, false, false);
    assert_eq!(damaged("Placing", |case| case.game = "Chess".into()), unknown);
    assert_eq!(damaged("Placing", |case| case.options = vec!["Board/9x9".into()]), unknown);
    assert_eq!(damaged("Placing", |case| case.ruleset = Some(1)), unknown);
}

#[test]
fn a_wrong_chance_result_is_noticed() {
    let case = test_of("Throwing");
    let numbers = case.chance.len() / 16;
    assert!(numbers >= case.turns.len(), "{numbers}");
    let with = |chance: String| verdict(&Case { chance, ..case.clone() }, false);
    let face = |digits: &str| {
        let number = u64::from_str_radix(digits, 16).unwrap();
        ludii_app::testing::below(6, || number)
    };
    // Each throw decides on a move, so another face at any of them leads to another game.
    let mut noticed = vec![];
    for at in 0..numbers {
        let place = 16 * at..16 * (at + 1);
        let other = (0..6).map(|number| format!("{:016x}", number << 1));
        let other =
            other.into_iter().find(|digits| face(digits) != face(&case.chance[place.clone()]));
        let mut chance = case.chance.clone();
        chance.replace_range(place, &other.unwrap());
        let (matches, display, _) = with(chance);
        assert!(display);
        if !matches {
            noticed.push(at);
        }
    }
    assert_eq!(noticed.len(), case.turns.len(), "{noticed:?} of {numbers}");
    let (matches, display, _) = with(case.chance[..16 * (numbers / 2)].to_owned());
    assert_eq!((matches, display), (false, true));
    assert_eq!(with(case.chance[..20].to_owned()), (false, false, false));
}

/// A folder for one test, empty at first.
fn folder(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("ludii-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    folder
}

/// Writes a test pack with these recordings.
fn write(folder: &std::path::Path, names: &[&str]) {
    let line = |name: &&str| {
        let case = Case { recording: (*name).into(), ..test_of("Placing") };
        serde_json::to_string(&case).unwrap()
    };
    let lines: Vec<String> = names.iter().map(line).collect();
    clear(folder).unwrap();
    let files = save(folder, &lines).unwrap();
    let pack = String::new();
    let index = Index {
        format: FORMAT,
        protocol: PROTOCOL,
        pack,
        games: 2,
        recordings: lines.len(),
        files,
    };
    fs::write(folder.join("index.json"), serde_json::to_string(&index).unwrap()).unwrap();
}

#[test]
fn recordings_that_are_missing_or_there_twice_are_noticed() {
    let folder = folder("tests");
    let problem = || read(&folder).err().unwrap_or_default();
    let change = |name: &str, change: &dyn Fn(String) -> String| {
        let path = folder.join(name);
        fs::write(&path, change(fs::read_to_string(&path).unwrap())).unwrap();
    };
    write(&folder, &["one", "two", "three"]);
    assert_eq!(problem(), "");
    // A file that was cut short or changed has another digest.
    change("tests-000.jsonl", &|text| text[..text.len() - 1].to_owned());
    assert_eq!(problem(), "tests-000.jsonl has been changed");
    // A recording that was left out does not go unnoticed even if the digest is right.
    write(&folder, &["one", "two", "three"]);
    change("tests-000.jsonl", &|text| text.lines().skip(1).map(|l| format!("{l}\n")).collect());
    let digest = reference::digest(&fs::read(folder.join("tests-000.jsonl")).unwrap());
    change("index.json", &|text| {
        let mut index: serde_json::Value = serde_json::from_str(&text).unwrap();
        index["files"][0]["digest"] = digest.clone().into();
        index.to_string()
    });
    assert_eq!(problem(), "tests-000.jsonl does not hold 3 recordings");
    write(&folder, &["one", "two", "one"]);
    assert_eq!(problem(), "Placing one is there twice");
    write(&folder, &[]);
    assert_eq!(problem(), "The test pack holds 0 recordings, not 0");
    fs::remove_file(folder.join("index.json")).unwrap();
    assert!(!problem().is_empty());
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn a_game_counts_only_if_all_of_its_recordings_have_passed() {
    let case = |recording: &str| Case { recording: recording.into(), ..test_of("Placing") };
    let cases = [case("one"), case("two")];
    let outcome = |recording: &str, display| Outcome {
        game: "Placing".into(),
        recording: recording.into(),
        matches: true,
        touch: true,
        display,
        problem: String::new(),
        views: String::new(),
    };
    let count = |outcomes: &[Outcome]| {
        let numbers = |c: Count| (c.games, c.recordings);
        count(outcomes, &cases).into_iter().map(numbers).collect::<Vec<_>>()
    };
    assert_eq!(count(&[outcome("one", true), outcome("two", true)]), [(1, 2), (1, 2), (1, 2)]);
    assert_eq!(count(&[outcome("one", true), outcome("two", false)]), [(1, 2), (0, 1), (1, 2)]);
    // One that was skipped has not passed, and one that is not in the test pack counts for nothing.
    assert_eq!(count(&[outcome("one", true), outcome("three", true)]), [(0, 1), (0, 1), (0, 1)]);
}
