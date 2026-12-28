//! Bad files must end in an answer or an error, never in a panic, however far they get: reading,
//! building, setting up, drawing and playing.
//!
//! A text that makes the engine panic is made as short as possible and written to `target/damaged`.
//! Copy it to `fixtures/damaged`, which is played again on every run.

#![allow(clippy::unwrap_used, reason = "a test may stop at the first problem")]

use std::fmt::Write;
use std::fs;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ludii_app::Session;
use ludii_app::chance::Dice;
use ludii_app::load::{Origin, load};
use ludii_app::session::Save;
use ludii_core::budget::{Budget, CancelFlag};
use ludii_core::error::Error;
use ludii_core::text::{Library, Selection, Source};

/// Work allowed for loading one damaged game, and for each of its moves.
const WORK: u64 = 2_000_000;
/// How many moves of a game that still loads are played.
const TURNS: usize = 6;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn files(folder: &Path, extension: &str) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(folder) else { return vec![] };
    let mut found: Vec<PathBuf> = entries
        .map(|entry| entry.unwrap().path())
        .flat_map(|path| if path.is_dir() { files(&path, extension) } else { vec![path] })
        .filter(|path| path.extension().is_some_and(|e| e == extension))
        .collect();
    found.sort();
    found
}

fn library() -> Library {
    let mut library = Library::new();
    for path in files(&root().join("games/def"), "def") {
        let text = fs::read_to_string(&path).unwrap();
        library.add_definition(&path.to_string_lossy(), &text).unwrap();
    }
    library
}

fn budget() -> Budget {
    Budget::new(WORK, CancelFlag::new())
}

/// Takes a text as far as it goes. Whatever is wrong with it is an error.
fn play(text: &str, library: &Library) -> Result<Session, Error> {
    let source = Source { name: "damaged.lud", text };
    let origin = Origin::Pack("damaged".into());
    let mut dice = Dice::new([5; 32]);
    let map = dice.split();
    let loaded = load(origin, source, Selection::default(), library, map, &budget())?;
    let mut session = Session::new(Arc::new(loaded), vec![], dice, &budget())?;
    session.view();
    for turn in 0..TURNS {
        let (legal, chooser) = (session.trial().legal().iter().enumerate(), session.chooser());
        let theirs = legal.filter(|(_, m)| chooser.is_none_or(|player| m.mover == player));
        let theirs: Vec<usize> = theirs.map(|(at, _)| at).collect();
        if session.trial().is_over() || theirs.is_empty() {
            break;
        }
        session.play(theirs[turn * 7 % theirs.len()], &budget())?;
        session.view();
    }
    session.undo(&budget())?;
    session.redo(&budget())?;
    Ok(session)
}

/// Whether something panics, on a thread with no more stack than a phone gives.
fn breaks(run: impl FnOnce() + Send) -> bool {
    std::thread::scope(|scope| {
        let thread = std::thread::Builder::new().stack_size(64 << 20);
        let run = || catch_unwind(AssertUnwindSafe(run)).is_err();
        thread.spawn_scoped(scope, run).unwrap().join().unwrap()
    })
}

/// Whether a text makes the engine panic.
fn panics(text: &str, library: &Library) -> bool {
    breaks(|| drop(play(text, library)))
}

/// Takes out ever smaller parts of a text for as long as it still fails.
fn reduce(mut text: String, fails: impl Fn(&str) -> bool) -> String {
    let mut size = text.len() / 2;
    while size > 0 {
        let mut from = 0;
        while from < text.len() {
            let from_here = text.floor_char_boundary(from);
            let to = text.ceil_char_boundary((from_here + size).min(text.len()));
            let shorter = format!("{}{}", &text[..from_here], &text[to..]);
            if fails(&shorter) {
                text = shorter;
            } else {
                from += size;
            }
        }
        size /= 2;
    }
    text
}

const PIECES: [&str; 24] = [
    "(",
    ")",
    "{",
    "}",
    "\"",
    " ",
    "0",
    "-1",
    "999999999",
    "1000000",
    "Off",
    "(sites Empty)",
    "(mover)",
    "(next)",
    "(to)",
    "(from)",
    "(move Pass)",
    "(then (moveAgain))",
    "Each",
    "P1",
    "Cell",
    "Vertex",
    "#1",
    "\"Disc\"",
];

/// A source of numbers that is the same on every run.
struct Random(u64);

impl Random {
    fn below(&mut self, bound: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % bound.max(1) as u64) as usize
    }
}

/// What ends a word in a game or a save.
const BETWEEN_WORDS: [char; 11] = [' ', '(', ')', '{', '}', '\n', ',', ':', '[', ']', '"'];

/// Changes a text in a few places. Most changes swap whole words and numbers, so that many damaged
/// games still build.
fn damage(mut text: String, random: &mut Random) -> String {
    for _ in 0..1 + random.below(3) {
        let start = text.floor_char_boundary(random.below(text.len()));
        let word = text[start..].find(BETWEEN_WORDS).unwrap_or(0);
        let end = text.ceil_char_boundary((start + word).min(text.len()));
        let piece = match random.below(3) {
            0 => String::new(),
            1 => text[start..end].repeat(2),
            _ => PIECES[random.below(PIECES.len())].to_owned(),
        };
        text.replace_range(start..end, &piece);
    }
    text
}

/// A number that the caller can set.
fn setting(name: &str, usual: u64) -> u64 {
    std::env::var(name).ok().and_then(|n| n.parse().ok()).unwrap_or(usual)
}

/// `MUTATIONS` sets how many damaged games are tried, and `SEED` which ones.
#[test]
fn damaged_games_do_not_panic_at_any_stage() {
    let library = library();
    let games = files(&root().join("games/lud"), "lud");
    let (rounds, seed) = (setting("MUTATIONS", 600), setting("SEED", 0));
    let mut random = Random(0x2545_f491_4f6c_dd1d ^ seed.wrapping_mul(0x9e37_79b9_7f4a_7c15));
    let (mut failed, mut built) = (String::new(), 0);
    for round in 0..rounds {
        let path = &games[random.below(games.len())];
        let text = fs::read_to_string(path).unwrap();
        if text.len() > 8_000 {
            continue;
        }
        let text = damage(text, &mut random);
        if panics(&text, &library) {
            let folder = root().join("target/damaged");
            fs::create_dir_all(&folder).unwrap();
            let kept = folder.join(format!("{seed}-{round}.lud"));
            fs::write(&kept, reduce(text, |text| panics(text, &library))).unwrap();
            let _ = writeln!(failed, "{} from {}", kept.display(), path.display());
        } else {
            built += usize::from(play(&text, &library).is_ok());
        }
    }
    assert!(failed.is_empty(), "the engine panicked:\n{failed}");
    assert!(built * 20 > rounds as usize, "only {built} damaged games got as far as being played");
}

/// A save is a file from outside as well.
#[test]
fn damaged_saves_do_not_panic() {
    let library = library();
    let mut random = Random(0x9e37_79b9_7f4a_7c15);
    // Moves, dice, moves made at the same time, and a puzzle.
    for game in [
        "board/war/replacement/checkmate/chess/Chess",
        "board/race/escape/Backgammon",
        "math/hand/Rock-Paper-Scissors",
        "puzzle/deduction/Latin Square",
    ] {
        let path = root().join(format!("games/lud/{game}.lud"));
        let session = play(&fs::read_to_string(path).unwrap(), &library).unwrap();
        let save = serde_json::to_string(&session.save()).unwrap();
        let mut restored = 0;
        for _ in 0..400 {
            let damaged = damage(save.clone(), &mut random);
            let Ok(read) = serde_json::from_str::<Save>(&damaged) else { continue };
            let loaded = session.loaded().clone();
            let open =
                || drop(Session::<Dice>::restore(loaded, &read, &budget()).map(|mut s| s.view()));
            assert!(!breaks(open), "{game}: {damaged}");
            restored += 1;
        }
        assert!(restored > 20, "{game}: only {restored} damaged saves could be read");
    }
}

/// Files that were made to be hard, and those that once made the engine panic.
#[test]
fn kept_bad_files_do_not_panic() {
    let library = library();
    let mut kept = files(&root().join("fixtures/nasty"), "lud");
    assert!(kept.len() > 5, "the nasty files are missing");
    kept.extend(files(&root().join("fixtures/damaged"), "lud"));
    for path in kept {
        let text = fs::read_to_string(&path).unwrap();
        assert!(!panics(&text, &library), "{}", path.display());
    }
}

#[test]
fn a_failing_text_is_made_short() {
    let long = "(a (b c) (boom) (d))".repeat(20);
    assert_eq!(reduce(long, |text| text.contains("boom")), "boom");
}
