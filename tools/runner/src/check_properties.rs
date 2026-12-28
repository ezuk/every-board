//! Checks what has to hold in every game, whatever its rules: a game built twice has the same
//! board, decisions can be taken back and made again, a save brings the game back, the same dice
//! and choices give the same game, what is refused changes nothing, and the computer leaves the
//! game as it was while it thinks.

use std::fmt::{self, Write};
use std::sync::Arc;
use std::time::Instant;

use ludii_ai::{Search, can_play};
use ludii_app::Session;
use ludii_app::chance::Dice;
use ludii_app::load::{self, Loaded, Origin};
use ludii_app::session::Save;
use ludii_app::testing::boards;
use ludii_core::budget::{Budget, CancelFlag};
use ludii_core::chance::Chance;
use ludii_core::play::Move;
use ludii_core::text::{Library, Selection, Source};

use crate::{pack, reference, suite};

/// How many decisions of each game are made at random.
const DECISIONS: usize = 30;
/// Far more work than loading a game or making a move needs.
const WORK: u64 = 1 << 36;
/// So little work that some moves cannot be finished.
const LITTLE: u64 = 8;
/// How much the computer thinks.
const THINKING: u64 = 50_000;

fn budget() -> Budget {
    Budget::new(WORK, CancelFlag::new())
}

/// Stands for everything that a position and its dice hold.
type Mark = u64;

/// A hash of what is written into it, so that a position is never kept as text.
struct Hash(u64);

impl Write for Hash {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        for &byte in text.as_bytes() {
            self.0 = (self.0 ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
        }
        Ok(())
    }
}

fn mark(session: &Session) -> Mark {
    let trial = session.trial();
    // What follows a move is a rule. Rules do not change, and written out they can be endless.
    let own = |m: &Move| Move { then: vec![], ..m.clone() };
    let legal: Vec<Move> = trial.legal().iter().map(own).collect();
    let mut hash = Hash(0xcbf2_9ce4_8422_2325);
    // Writing into a hash cannot fail.
    let standing = (trial.standing(), trial.is_over(), trial.earlier().len());
    let _ = write!(hash, "{:?}", (trial.round(), trial.play(), standing, legal, session.dice()));
    hash.0
}

/// Fails if a position is not the one that a mark stands for.
fn expect(session: &Session, wanted: Mark, what: &str) -> Result<(), String> {
    if mark(session) == wanted { Ok(()) } else { Err(format!("{what} gives another position")) }
}

fn open(game: &str, text: &str, library: &Library) -> Result<Arc<Loaded>, String> {
    let (origin, source) = (Origin::Pack(game.into()), Source { name: game, text });
    let map = Dice::new([3; 32]);
    let loaded = load::load(origin, source, Selection::default(), library, map, &budget());
    loaded.map(Arc::new).map_err(|e| e.to_string())
}

/// What every board of a game looks like to the rules.
fn numbering(loaded: &Loaded) -> Vec<String> {
    let games = loaded.game.games();
    games.map(|game| boards::combined(&boards::digests(&game.equipment))).collect()
}

/// Makes one decision at random, of every player who decides now.
fn decide(session: &mut Session, any: &mut Dice) -> Result<(), String> {
    let deciding = session.trial().play().standing.active_count();
    for _ in 0..session.chooser().map_or(1, |_| deciding) {
        let chooser = session.chooser();
        let legal = session.trial().legal().iter().enumerate();
        let theirs = legal.filter(|(_, m)| chooser.is_none_or(|player| m.mover == player));
        let theirs: Vec<usize> = theirs.map(|(at, _)| at).collect();
        let count = u32::try_from(theirs.len()).ok().filter(|&count| count > 0);
        let choice = theirs[any.below(count.ok_or("a player has no move")?) as usize];
        session.play(choice, &budget()).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Asks for what is not possible, and for a move with too little work. Neither may change anything.
fn refuse(session: &mut Session, now: Mark, is_first: bool) -> Result<(), String> {
    let beyond = session.trial().legal().len();
    if session.play(beyond, &budget()).is_ok() {
        return Err("a move that does not exist was made".into());
    }
    expect(session, now, "a move that does not exist")?;
    if session.redo(&budget()).is_ok() || is_first && session.undo(&budget()).is_ok() {
        return Err("a decision that nobody made was changed".into());
    }
    expect(session, now, "a refused undo or redo")?;
    // The move is made in the copy if it is cheap enough.
    let mut stopped = session.clone();
    match stopped.play(0, &Budget::new(LITTLE, CancelFlag::new())) {
        Ok(()) => Ok(()),
        Err(_) => expect(&stopped, now, "a move that was stopped"),
    }
}

/// Lets the computer think, once to the end and once until it is stopped.
fn think(session: &Session, now: Mark) -> Result<(), String> {
    let game = &session.loaded().game;
    let Some(mover) = session.mover().filter(|_| can_play(game).is_ok()) else { return Ok(()) };
    let stopped = CancelFlag::new();
    stopped.cancel();
    for cancel in [CancelFlag::new(), stopped] {
        let mut search = Search::new(mover);
        search.think(game, session.trial(), &mut Dice::new([4; 32]), THINKING, &cancel);
        search.best(game, session.trial());
        expect(session, now, "a search")?;
    }
    Ok(())
}

/// Takes every decision back, and gives an error if a position is not as it was before.
fn take_back(session: &mut Session, marks: &[Mark]) -> Result<(), String> {
    for (number, &before) in marks.iter().enumerate().rev().skip(1) {
        session.undo(&budget()).map_err(|e| e.to_string())?;
        expect(session, before, &format!("taking back decision {}", number + 1))?;
    }
    if session.undo(&budget()).is_ok() { Err("the start was taken back".into()) } else { Ok(()) }
}

/// Makes every decision again after they were taken back.
fn make_again(session: &mut Session, marks: &[Mark]) -> Result<(), String> {
    for (number, &after) in marks.iter().enumerate().skip(1) {
        session.redo(&budget()).map_err(|e| e.to_string())?;
        expect(session, after, &format!("making decision {number} again"))?;
    }
    Ok(())
}

/// Writes a save, reads it, and restores it into another copy of the game.
fn save_and_restore(session: &Session, into: Arc<Loaded>) -> Result<Session, String> {
    let save = session.save();
    let text = serde_json::to_string(&save).map_err(|e| e.to_string())?;
    let read: Save = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    let restored = Session::restore(into, &read, &budget()).map_err(|e| e.to_string())?;
    if restored.save() == save { Ok(restored) } else { Err("the save has changed".into()) }
}

/// Plays a game at random and checks everything. Gives the number of decisions.
fn examine(game: &str, text: &str, library: &Library) -> Result<usize, String> {
    let (loaded, again) = (open(game, text, library)?, open(game, text, library)?);
    if numbering(&loaded) != numbering(&again) {
        return Err("built again, it has another board".into());
    }
    let (dice, mut any) = (Dice::new([1; 32]), Dice::new([2; 32]));
    let mut session = Session::new(loaded, vec![], dice, &budget()).map_err(|e| e.to_string())?;
    let mut marks = vec![mark(&session)];
    for number in 1..=DECISIONS {
        let (now, at) = (marks[number - 1], |problem| format!("decision {number}: {problem}"));
        if number % 10 == 1 {
            think(&session, now).map_err(at)?;
        }
        if session.mover().is_none() {
            break;
        }
        refuse(&mut session, now, number == 1).map_err(at)?;
        decide(&mut session, &mut any).map_err(at)?;
        marks.push(mark(&session));
    }
    let last = marks[marks.len() - 1];
    let mut restored = save_and_restore(&session, again)?;
    expect(&restored, last, "restoring a save")?;
    // The restored game was played again from its start, so it also shows that play is repeatable.
    for session in [&mut restored, &mut session] {
        take_back(session, &marks)?;
        make_again(session, &marks)?;
    }
    Ok(marks.len() - 1)
}

/// Checks every game, or those whose name contains one of the words.
pub(crate) fn run(wanted: &[&str]) -> Result<bool, String> {
    let (all, mut library) = (reference::games()?, pack::library()?);
    let texts: Vec<String> =
        all.iter().map(|game| pack::file_text(game)).collect::<Result<_, _>>()?;
    for (game, text) in all.iter().zip(&texts) {
        library.add_game(game, text);
    }
    let games = all.iter().zip(&texts);
    let games: Vec<_> = games
        .filter(|(game, _)| wanted.is_empty() || wanted.iter().any(|part| game.contains(part)))
        .collect();
    let decisions = suite::map(&games, |(game, text)| {
        let start = Instant::now();
        Ok((examine(game, text, &library)?, start.elapsed()))
    })?;
    let made: usize = decisions.iter().flatten().map(|(made, _)| made).sum();
    println!("{made} decisions were made, taken back, made again, saved and restored");
    let times = decisions.iter().zip(&games);
    let times = times.filter_map(|(made, (game, _))| Some((made.as_ref().ok()?.1, game)));
    if let Some((time, game)) = times.max() {
        println!("longest: {} ms in {game}", time.as_millis());
    }
    let results = decisions.into_iter().map(|made| made.map(|_| true)).collect();
    suite::judge("properties", games.iter().map(|(game, _)| (*game).clone()).collect(), results)
}

#[cfg(test)]
mod tests {
    use super::*;

    const GAME: &str = "board/race/escape/Backgammon";

    fn played() -> (Session, Vec<Mark>) {
        let library = pack::library().unwrap();
        let loaded = open(GAME, &pack::file_text(GAME).unwrap(), &library).unwrap();
        let mut session = Session::new(loaded, vec![], Dice::new([1; 32]), &budget()).unwrap();
        let (mut any, mut marks) = (Dice::new([2; 32]), vec![mark(&session)]);
        for _ in 0..5 {
            decide(&mut session, &mut any).unwrap();
            marks.push(mark(&session));
        }
        (session, marks)
    }

    #[test]
    fn games_with_chance_secrets_rounds_and_turns_together_pass() {
        let parts = ["escape/Tavli", "Kriegspiel (Chess)", "/Oware", "Prisoners", "N Queens"];
        assert!(run(&parts).unwrap());
    }

    #[test]
    fn a_position_that_differs_is_noticed() {
        let (mut session, mut marks) = played();
        take_back(&mut session.clone(), &marks).unwrap();
        marks[2] += 1;
        let problem = take_back(&mut session.clone(), &marks).unwrap_err();
        assert_eq!(problem, "taking back decision 3 gives another position");
        session.undo(&budget()).unwrap();
        assert!(expect(&session, marks[5], "undo").is_err());
        assert!(think(&session, marks[5]).is_err());
    }

    /// Two starts of a game that throws no dice differ in nothing else.
    #[test]
    fn a_mark_covers_the_dice() {
        let (library, game) = (pack::library().unwrap(), "board/space/line/Tic-Tac-Toe");
        let loaded = open(game, &pack::file_text(game).unwrap(), &library).unwrap();
        let with = |dice| {
            let session = Session::new(loaded.clone(), vec![], Dice::new([dice; 32]), &budget());
            mark(&session.unwrap())
        };
        assert_eq!(with(1), with(1));
        assert_ne!(with(1), with(2));
    }
}
