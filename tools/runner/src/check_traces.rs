//! Plays the traces of whole games from live Java and compares everything they give: every
//! position, every legal move with all its changes, the random numbers and the ending.
//!
//! The traces that are committed for games without recordings are in the short form of [`digest`].

use std::fs;
use std::path::{Path, PathBuf};

use ludii_core::budget::{Budget, CancelFlag};
use ludii_core::game::{Match, MatchTrial};
use ludii_core::play::{Move, notation};
use ludii_core::site::SiteType;
use ludii_core::text::{Library, Source};

use crate::chance::JavaChance;
use crate::json::Json;
use crate::pack::Loaded;
use crate::trace::{Chosen, Line, Position, Trace, Turn};
use crate::{digest, pack, position, reference, suite};

/// Where the traces of the games without recordings are, one folder for each game.
const COMMITTED: &str = "fixtures/traces/puzzles";

/// The fewest traces that a game without recordings needs: five random plays and a full solution.
const FEWEST: usize = 6;

/// Far more work than any single move needs.
const WORK: u64 = 1 << 32;
/// Enough work to say whether a game starts that Java could not start.
const OPENING_WORK: u64 = 1 << 27;

/// What the columns of a list of results are.
const COLUMNS: &str =
    "game, choice, seed, most turns, turns compared, how the play stopped, result";

/// How a trace stops that agrees with us as far as it goes.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Stop {
    /// The game is over. Says whether player 1 is the only winner.
    Over { solved: bool },
    /// As many turns were played as were asked for.
    Capped,
    /// The game goes on, but nobody can move.
    Stuck,
    /// Java could not go on, for this reason. Nothing after that can be compared.
    Java(String),
}

impl Stop {
    /// The word for it in a list of results.
    fn name(&self) -> String {
        match self {
            Self::Over { .. } => "over".into(),
            Self::Capped => "capped".into(),
            Self::Stuck => "stuck".into(),
            Self::Java(why) => format!("Java: {why}"),
        }
    }
}

/// What the header of a trace says about how it was made. A replay has no seed and no limit.
fn made(path: &Path) -> [String; 4] {
    match Trace::open(path) {
        Ok(Trace { header, .. }) => {
            let number = |number: Option<i64>| number.map_or("-".into(), |n| n.to_string());
            [header.game, header.choice, number(header.seed), number(header.cap)]
        }
        Err(_) => [path.display().to_string(), "-".into(), "-".into(), "-".into()],
    }
}

/// Checks a trace, or every trace in a folder and the folders inside it. Without either, checks
/// `$ORACLE/traces` and writes a line for each trace to `target/checks/records.tsv`. `results`
/// names another file for that.
///
/// A trace that Java could not finish is compared as far as it goes, and counted apart.
pub(crate) fn run(wanted: Option<&str>, results: Option<&str>) -> Result<bool, String> {
    let root = wanted.map_or_else(|| reference::oracle("traces"), PathBuf::from);
    let paths = reference::files(&root, "jsonl")?;
    let library = pack::library()?;
    let title = |path: &PathBuf| {
        let inside = path.strip_prefix(&root).unwrap_or(path);
        inside.with_extension("").display().to_string()
    };
    let followed = suite::map(&paths, |path| {
        Ok(match Trace::open(path) {
            Ok(trace) => follow(trace, &library),
            Err(problem) => (0, Err(format!("{problem}{}", opens(path, &library)))),
        })
    })?;
    let followed: Vec<_> =
        followed.into_iter().map(|r| r.unwrap_or_else(|e| (0, Err(e)))).collect();
    let mut lines = String::new();
    for (path, (turns, stop)) in paths.iter().zip(&followed) {
        let line = result_line(path, *turns, stop);
        if let Ok(Stop::Java(_)) = stop {
            println!("Java could not finish: {}", line.replace('\t', "  "));
        }
        lines += &format!("{line}\n");
    }
    match results {
        Some(file) => {
            fs::write(file, suite::headed(COLUMNS, &lines)).map_err(|e| format!("{file}: {e}"))?
        }
        None if wanted.is_none() => suite::table("records", COLUMNS, &lines)?,
        None => {}
    }
    let agrees = |stop: Result<Stop, String>| stop.map(|stop| !matches!(stop, Stop::Java(_)));
    let results = followed.into_iter().map(|(_, stop)| agrees(stop)).collect();
    suite::judge("traces", paths.iter().map(title).collect(), results)
}

/// The line about a trace in a list of results.
fn result_line(path: &Path, turns: usize, stop: &Result<Stop, String>) -> String {
    let (stop, result) = match stop {
        Ok(stop) => (stop.name(), "agrees".to_owned()),
        Err(problem) => ("-".to_owned(), problem.replace(['\n', '\t'], " ")),
    };
    format!("{}\t{turns}\t{stop}\t{result}", made(path).join("\t"))
}

/// What becomes of a game with us that Java could not start: the end of a sentence. The game lies next to its
/// trace, whose name has the number of the play at its end.
fn opens(trace: &Path, library: &Library) -> String {
    let name = trace.file_stem().unwrap_or_default().to_string_lossy();
    let game = name.rsplit_once(' ').map_or(&*name, |(game, _)| game);
    let Ok(text) = reference::read(&trace.with_file_name(format!("{game}.lud"))) else {
        return String::new();
    };
    match start(
        Source { name: game, text: &text },
        "default",
        &mut JavaChance::restore([0; 8]),
        library,
        OPENING_WORK,
    ) {
        Ok(_) => ", but we start it".into(),
        Err(problem) => format!(", and we refuse it: {problem}"),
    }
}

/// Loads a game from its text and starts it, with a limit to the work.
fn start(
    source: Source,
    choice: &str,
    chance: &mut JavaChance,
    library: &Library,
    work: u64,
) -> Result<(Match, MatchTrial), String> {
    let loaded = pack::load_text(source, |menu| pack::selection(menu, choice), library)?;
    start_loaded(&loaded, chance, library, work)
}

fn start_loaded(
    loaded: &Loaded,
    chance: &mut JavaChance,
    library: &Library,
    work: u64,
) -> Result<(Match, MatchTrial), String> {
    let game = pack::build_match(loaded, library)?;
    let trial =
        game.start(chance, &Budget::new(work, CancelFlag::new())).map_err(|e| e.to_string())?;
    Ok((game, trial))
}

/// Replays every committed trace of a game without recordings of random play. One of them has to end with the
/// puzzle solved.
pub(crate) fn committed(game: &str, library: &Library) -> Result<(), String> {
    let name = game.rsplit('/').next().unwrap_or(game);
    let folder = reference::root().join(COMMITTED).join(name);
    let paths = reference::files(&folder, "jsonl")?;
    match paths.len() {
        0 => {
            return Err(format!(
                "There are no random plays of this game, nor traces in {COMMITTED}"
            ));
        }
        few if few < FEWEST => return Err(format!("Only {few} traces of the {FEWEST} it needs")),
        _ => {}
    }
    let mut solved = false;
    for path in paths {
        let file = path.file_stem().unwrap_or_default().to_string_lossy();
        let explain = |problem: String| format!("{problem} (in {file})");
        let trace = Trace::open(&path).map_err(explain)?;
        if trace.header.game != game {
            return Err(explain(format!("it is a trace of {}", trace.header.game)));
        }
        solved |= check(trace, library).map_err(explain)?;
    }
    match solved {
        true => Ok(()),
        false => Err("No trace of this game ends with the puzzle solved".into()),
    }
}

fn budget() -> Budget {
    Budget::new(WORK, CancelFlag::new())
}

/// A game in progress, followed move by move beside Java.
struct Follower {
    game: Match,
    trial: MatchTrial,
    chance: JavaChance,
    /// The players without moves when the last turn began.
    unable: Vec<Json>,
}

/// Plays one trace that has to come to an end. Says whether player 1 is the only winner.
pub(crate) fn check(trace: Trace, library: &Library) -> Result<bool, String> {
    let (turns, stop) = follow(trace, library);
    match stop? {
        Stop::Java(why) => Err(format!("turn {}: Java stopped: {why}", turns + 1)),
        stop => Ok(stop == Stop::Over { solved: true }),
    }
}

/// Plays one trace. Gives the number of turns that agree, and how it stops or what differs.
fn follow(mut trace: Trace, library: &Library) -> (usize, Result<Stop, String>) {
    if trace.header.random_map {
        return (0, Ok(Stop::Java("it drew the map by chance when it compiled the game".into())));
    }
    let mut turns = 0;
    let stop = match Follower::start(&trace, library) {
        Ok(mut follower) => follower.follow_all(trace, &mut turns),
        Err(problem) => beside_java(problem, trace.next()),
    };
    (turns, stop)
}

/// What a problem means that keeps us from going on. It is no difference if Java stopped at the same place.
fn beside_java(problem: String, next: Option<Result<Line, String>>) -> Result<Stop, String> {
    match next {
        Some(Ok(Line::Stopped(why))) => Ok(Stop::Java(format!("{why}, and so do we: {problem}"))),
        _ => Err(problem),
    }
}

impl Follower {
    /// Sets the game of a trace up. A game that lies next to its trace comes before
    /// one of the same name elsewhere.
    fn start(trace: &Trace, library: &Library) -> Result<Self, String> {
        let header = &trace.header;
        let beside = trace.folder.join(format!("{}.lud", header.game));
        let mut chance = JavaChance::restore(header.chance);
        let (game, trial) = if beside.is_file() {
            let source = Source { name: &header.game, text: &reference::read(&beside)? };
            start(source, &header.choice, &mut chance, library, WORK)?
        } else {
            let choose = |menu: &_| pack::selection(menu, &header.choice);
            start_loaded(&pack::load(&header.game, choose, library)?, &mut chance, library, WORK)?
        };
        Ok(Self { game, trial, chance, unable: vec![] })
    }

    /// Compares the setup, plays all turns of a trace, counting them, and compares its end.
    fn follow_all(&mut self, mut trace: Trace, turns: &mut usize) -> Result<Stop, String> {
        self.compare_setup(&trace.header.setup)?;
        while let Some(line) = trace.next() {
            let at = |problem: String| format!("turn {}: {problem}", *turns + 1);
            match line.map_err(at)? {
                Line::Turn(turn) => {
                    self.compare_turn(&turn).map_err(at)?;
                    let made = match self.make_move(&turn) {
                        Ok(made) => notation::write_move(&made),
                        Err(problem) => return beside_java(problem, trace.next()).map_err(at),
                    };
                    same("result", &made, &turn.result).map_err(at)?;
                }
                Line::End(position) => {
                    let stop = self.compare_end(&position, *turns as i64);
                    let stop = stop.map_err(|problem| format!("at the end: {problem}"))?;
                    return match trace.next() {
                        Some(_) => Err("the trace goes on after its end".into()),
                        None => Ok(stop),
                    };
                }
                Line::Stopped(why) => return Ok(Stop::Java(why)),
            }
            *turns += 1;
        }
        Err(format!("the trace stops after {turns} turns without an end"))
    }

    /// Compares a position and what can be done in it.
    fn compare_turn(&self, turn: &Turn) -> Result<(), String> {
        self.compare_position(&turn.position)?;
        self.compare_legal(&turn.position)
    }

    /// Makes the move that Java made, and returns it with every change it led to.
    fn make_move(&mut self, turn: &Turn) -> Result<Move, String> {
        self.unable = turn.position.unable().to_vec();
        if let [only] = self.trial.legal()
            && *only == Move::forced_pass(only.mover)
        {
            // Java looks again before a player passes.
            self.unable.push(only.mover.into());
        }
        let (game, trial, chance) = (&self.game, &mut self.trial, &mut self.chance);
        let done = match &turn.chosen {
            Chosen::One(choice) => game.apply(trial, *choice, chance, &budget()),
            Chosen::Together(choices) => game.apply_together(trial, choices, chance, &budget()),
        };
        done.map_err(|e| e.to_string())
    }

    fn compare_setup(&self, java: &[String]) -> Result<(), String> {
        let ours = &self.trial.play().moves;
        if ours.len() != java.len() {
            return Err(format!("setup: {} moves, but Java has {}", ours.len(), java.len()));
        }
        // Java lists the setup moves of a match backwards.
        let mut java: Vec<&String> = java.iter().collect();
        if self.game.has_rounds() {
            java.reverse();
        }
        let mut both = ours.iter().zip(java);
        both.try_for_each(|(ours, java)| same("setup", &notation::write_move(ours), java))
    }

    /// Compares every field that either side has, and the state of the random numbers.
    fn compare_position(&self, java: &Position) -> Result<(), String> {
        // The moves of a match also count those of the rounds before, which `match` tells about.
        let moves = self.trial.play().moves.len() as i64;
        if !self.game.has_rounds() && java.moves() != Some(moves) {
            return Err(format!("{moves} moves so far, but Java has {:?}", java.moves()));
        }
        let ours = position::fields(&self.game, &self.trial);
        for (name, theirs) in java.fields() {
            let ours = ours.iter().find(|(ours, _)| *ours == name);
            let (_, ours) = ours.ok_or_else(|| format!("{name} is missing, Java has {theirs}"))?;
            if digest::is_digest(theirs) {
                digest::same(name, ours, theirs)?;
                continue;
            }
            let agrees = match name {
                "stalemated" if java.is_cut_short() => {
                    ours == theirs || *theirs == self.unable_before_looking(ours)
                }
                "notes" => only_adds_considered(ours, theirs),
                _ => ours == theirs,
            };
            if !agrees {
                return same(name, &ours.to_string(), &theirs.to_string());
            }
        }
        for (name, value) in &ours {
            if java.fields().all(|(theirs, _)| theirs != *name) {
                return Err(format!("{name} is {value}, but Java has none"));
            }
        }
        if java.chance() != Some(self.chance.state()) {
            return Err("another number of random draws than Java".into());
        }
        Ok(())
    }

    /// Compares the position after the last turn, and why the game stops there.
    fn compare_end(&self, java: &Position, turns: i64) -> Result<Stop, String> {
        self.compare_position(java)?;
        if let Some(java) = java.turns().filter(|&java| java != turns) {
            return Err(format!("{turns} turns, but Java has {java}"));
        }
        match self.trial.legal().len() {
            legal if java.is_stuck() && legal > 0 => {
                Err(format!("{legal} legal moves, but Java has none"))
            }
            _ if java.is_stuck() => Ok(Stop::Stuck),
            _ if java.is_cut_short() => Ok(Stop::Capped),
            _ => Ok(Stop::Over { solved: self.trial.standing().winners == [1] }),
        }
    }

    /// The players without moves, but the one to move as the last turn left them. That is what a
    /// trace that is cut short has, because Java has not looked for their next moves yet.
    fn unable_before_looking(&self, ours: &Json) -> Json {
        let mover = Json::from(self.trial.play().state.turn.mover);
        let (before, now) = (&self.unable, ours.list());
        let players = 1..=self.trial.standing().players();
        let players = players.filter(|&player| {
            let player = Json::from(player);
            if player == mover { before.contains(&player) } else { now.contains(&player) }
        });
        players.collect()
    }

    /// Compares the legal moves: their number, order, changes and the places they name.
    fn compare_legal(&self, java: &Position) -> Result<(), String> {
        let ours = self.trial.legal().iter().map(|m| {
            let done = self.game.preview(&self.trial, m, &self.chance, &budget());
            done.map(|done| legal_move(m, &done)).map_err(|e| e.to_string())
        });
        let ours = ours.collect::<Result<Vec<_>, _>>()?;
        if let Some(java) = java.legal_digest() {
            return digest::same("the list of legal moves", &Json::List(ours), java);
        }
        let theirs = java.legal();
        let Some(at) = (0..ours.len().max(theirs.len())).find(|&at| ours.get(at) != theirs.get(at))
        else {
            return Ok(());
        };
        if ours.len() != theirs.len() {
            let counts = format!("{} legal moves, but Java has {}", ours.len(), theirs.len());
            return Err(counts
                + &only_in(&ours, theirs, "our")
                + &only_in(theirs, &ours, "Java's"));
        }
        let text = |moves: &[Json]| moves.get(at).map_or(String::new(), Json::to_string);
        same(&format!("legal move {}", at + 1), &text(&ours), &text(theirs))
    }
}

/// The moves of one side that the other one lacks, as the end of a sentence.
fn only_in(moves: &[Json], others: &[Json], who: &str) -> String {
    let mut only = moves.iter().filter(|m| !others.contains(m));
    let Some(first) = only.next() else { return String::new() };
    let result = first.get("move").map_or(String::new(), Json::to_string);
    format!("\n      {} only in {who} list, such as {result}", 1 + only.count())
}

/// Whether Java only has more notes for moves that have some already.
///
/// Its copies of a position share the notes of a move, so those of moves that it only considers get
/// in there too. Players do not see them, and the notes that a move does send are part of its result.
fn only_adds_considered(ours: &Json, theirs: &Json) -> bool {
    let (ours, theirs) = (ours.list(), theirs.list());
    let known = |note: &Json| ours.iter().any(|ours| ours.get("move") == note.get("move"));
    ours.iter().all(|note| theirs.contains(note)) && theirs.iter().all(known)
}

fn same(what: &str, ours: &str, java: &str) -> Result<(), String> {
    match ours == java {
        true => Ok(()),
        false => Err(format!("{what} {}", suite::difference(ours, java))),
    }
}

/// A move as the trace writes it. `done` is the same move with everything that follows from it.
///
/// Java names the places of the chosen change. A move without one has no sites, and the kinds of
/// its first change.
fn legal_move(m: &Move, done: &Move) -> Json {
    let named = match m.decision() {
        Some(_) => m.chosen_places(),
        None => m.actions.first().and_then(|action| action.effect.places()),
    };
    let kinds = named.map(|(from, to)| (from.kind, to.kind));
    let (from, to) = kinds.unwrap_or((SiteType::Cell, SiteType::Cell));
    let (level_from, level_to) = m.chosen_levels();
    Json::object([
        ("move", Json::Text(notation::write_move(done))),
        ("from", m.chosen_from().into()),
        ("to", m.chosen_to().into()),
        ("levelFrom", level_from.into()),
        ("levelTo", level_to.into()),
        ("fromType", Json::Text(format!("{from:?}"))),
        ("toType", Json::Text(format!("{to:?}"))),
        ("mover", m.mover.into()),
    ])
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::*;

    fn traces() -> PathBuf {
        reference::root().join("fixtures/traces")
    }

    /// Checks a trace after changing one line of it.
    fn check_changed(name: &str, line: usize, from: &str, to: &str) -> Result<(), String> {
        let text = reference::read(&traces().join(name)).unwrap();
        let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
        assert!(lines[line].contains(from), "line {line} of {name} has no {from}");
        lines[line] = lines[line].replacen(from, to, 1);
        let trace = Trace::read(Box::new(Cursor::new(lines.join("\n"))))?;
        check(trace, &pack::library()?).map(drop)
    }

    #[test]
    fn the_traces_from_java_are_followed_to_their_ends() {
        let paths = reference::files(&traces(), "jsonl").unwrap();
        assert!(paths.len() > 20, "only {} traces", paths.len());
        let library = pack::library().unwrap();
        let follow = |path: &PathBuf| check(Trace::open(path)?, &library);
        for (path, followed) in paths.iter().zip(suite::map(&paths, follow).unwrap()) {
            followed.unwrap_or_else(|problem| panic!("{}: {problem}", path.display()));
        }
    }

    #[test]
    fn every_kind_of_difference_is_noticed() {
        let game = "own/Ferry 1.jsonl";
        let text = reference::read(&traces().join(game)).unwrap();
        let first = text.lines().nth(1).unwrap();
        let legal = first.find("\"legal\":[").unwrap() + "\"legal\":[".len();
        let legal = &first[legal..=legal + first[legal..].find("},{").unwrap() + 1];
        let last = text.lines().count() - 1;
        let winner = |line: &str| line.split("\"winner\":").nth(1).unwrap()[..1].to_owned();
        let winner = winner(text.lines().last().unwrap());
        let other = if winner == "1" { "2" } else { "1" };
        for (line, from, to, problem) in [
            (0, "[Move:mover=0,from=1,", "[Move:mover=0,from=2,", "setup"),
            (1, legal, "", "legal moves, but Java has"),
            (1, "\"who\":1", "\"who\":2", "containers"),
            (1, "\"next\":2", "\"next\":1", "next"),
            (1, "\"rng\":[1,", "\"rng\":[2,", "random draws"),
            (1, "\"rng\":[1,", "\"rng\":[1,1,", "random draws"),
            (2, "\"n\":", "\"n\":1", "moves so far"),
            (1, "\"counter\":-1,", "", "counter is -1, but Java has none"),
            (1, "\"counter\":-1", "\"counter\":-1,\"pot\":0", "pot is missing"),
            (1, "\"result\":\"[Move:mover=1", "\"result\":\"[Move:mover=2", "result"),
            (1, "\"result\":", "\"results\":", "without a result"),
            (1, "\"index\":", "\"index\":-", "without its move"),
            (last, &format!("\"winner\":{winner}"), &format!("\"winner\":{other}"), "at the end"),
            (last, "\"turns\":", "\"turns\":1", "turns, but Java has"),
            (0, "\"rng\":", "\"randomMap\":true,\"rng\":", "by chance when it compiled"),
            (last, "\"kind\":\"end\"", "\"kind\":\"diverge\",\"why\":\"unsure\"", "unsure"),
        ] {
            let found = check_changed(game, line, from, to).unwrap_err();
            assert!(found.contains(problem), "{from} became {to}: {found}");
        }
    }

    #[test]
    fn a_trace_that_java_could_not_finish_is_compared_as_far_as_it_goes() {
        let text = reference::read(&traces().join("own/Ferry 1.jsonl")).unwrap();
        let start = text.lines().take(4).collect::<Vec<_>>().join("\n");
        let cut_off = start + "\n{\"kind\":\"error\",\"error\":\"timeout\"}\n";
        let library = pack::library().unwrap();
        let play =
            |text: String| follow(Trace::read(Box::new(Cursor::new(text))).unwrap(), &library);
        assert_eq!(play(cut_off.clone()), (3, Ok(Stop::Java("timeout".into()))));
        let (turns, result) = play(cut_off.replacen("\"next\":2", "\"next\":1", 1));
        assert_eq!(turns, 0);
        assert!(result.unwrap_err().contains("next"));
    }

    #[test]
    fn a_result_says_how_the_play_was_made_and_how_it_went() {
        let path = traces().join("own/Ferry 1.jsonl");
        let (turns, stop) = follow(Trace::open(&path).unwrap(), &pack::library().unwrap());
        let line = result_line(&path, turns, &stop);
        assert_eq!(line, format!("Ferry\tdefault\t1\t200\t{turns}\tover\tagrees"));
        let line = result_line(&path, 2, &Err("a\tb".into()));
        assert_eq!(line, "Ferry\tdefault\t1\t200\t2\t-\ta b");
    }

    #[test]
    fn a_place_where_both_stop_is_no_difference() {
        let stops = |next| beside_java("no seeds".into(), next);
        let both = Stop::Java("a crash, and so do we: no seeds".into());
        assert_eq!(stops(Some(Ok(Line::Stopped("a crash".into())))), Ok(both));
        assert_eq!(stops(Some(Err("a broken line".into()))), Err("no seeds".into()));
        assert_eq!(stops(None), Err("no seeds".into()));
    }

    #[test]
    fn a_shortened_trace_passes_and_still_notices_differences() {
        let folder = reference::root().join("target/test-traces");
        std::fs::create_dir_all(&folder).unwrap();
        let (whole, short) = (traces().join("own/Ferry 1.jsonl"), folder.join("short.jsonl"));
        digest::shorten(whole.to_str().unwrap(), short.to_str().unwrap()).unwrap();
        let text = reference::read(&short).unwrap();
        let library = pack::library().unwrap();
        check(Trace::read(Box::new(Cursor::new(text.clone()))).unwrap(), &library).unwrap();

        for (value, problem) in [
            ("\"legal\":", "the list of legal moves"),
            ("\"owned\":", "owned"),
            ("\"containers\":", "containers"),
        ] {
            let at = text.find(value).unwrap();
            let at = at + text[at..].find("\"digest\":\"").unwrap() + "\"digest\":\"".len();
            let mut changed = text.clone();
            let other = if &text[at..=at] == "0" { "1" } else { "0" };
            changed.replace_range(at..=at, other);
            let trace = Trace::read(Box::new(Cursor::new(changed))).unwrap();
            let found = check(trace, &library).unwrap_err();
            assert!(found.contains(problem), "{found}");
        }
    }

    #[test]
    fn a_game_with_neither_recordings_nor_traces_fails() {
        let problem = committed("puzzle/deduction/Nothing", &pack::library().unwrap()).unwrap_err();
        assert!(problem.contains("nor traces"), "{problem}");
    }

    #[test]
    fn java_may_only_add_notes_to_moves_that_have_some() {
        let notes = |notes: &[(i32, i32)]| {
            let note = |&(at, player): &(i32, i32)| {
                Json::object([("move", at.into()), ("player", player.into())])
            };
            notes.iter().map(note).collect::<Json>()
        };
        let ours = notes(&[(18, 3)]);
        assert!(only_adds_considered(&ours, &ours));
        assert!(only_adds_considered(&ours, &notes(&[(18, 1), (18, 3)])));
        for theirs in [&[][..], &[(18, 1)], &[(18, 3), (19, 1)]] {
            assert!(!only_adds_considered(&ours, &notes(theirs)), "{theirs:?}");
        }
    }

    #[test]
    fn a_trace_may_stop_early_but_only_where_the_game_goes_on() {
        let text = reference::read(&traces().join("own/Ferry 1.jsonl")).unwrap();
        let ended = |why: &str, unable: &str| {
            let mut lines: Vec<String> = text.lines().take(4).map(str::to_owned).collect();
            let end = format!("\"kind\":\"end\",\"turns\":2,\"{why}\":true");
            let unable = format!("\"stalemated\":[{unable}]");
            lines[3] = lines[3].replacen("\"kind\":\"turn\"", &end, 1);
            lines[3] = lines[3].replacen("\"stalemated\":[]", &unable, 1);
            let trace = Trace::read(Box::new(Cursor::new(lines.join("\n")))).unwrap();
            check(trace, &pack::library().unwrap())
        };
        ended("capped", "").unwrap();
        ended("stuck", "").unwrap_err();
        ended("capped", "1").unwrap_err();
        ended("capped", "2").unwrap_err();
    }

    #[test]
    fn a_cut_off_end_has_the_mover_as_the_turn_before_left_them() {
        let trace = Trace::open(&traces().join("own/Ferry 1.jsonl")).unwrap();
        let mut follower = Follower::start(&trace, &pack::library().unwrap()).unwrap();
        let players = |players: &[i32]| players.iter().copied().collect::<Json>();
        for (before, now, expected) in [
            (vec![1], vec![], vec![1]),
            (vec![], vec![1], vec![]),
            (vec![2], vec![], vec![]),
            (vec![1], vec![2], vec![1, 2]),
        ] {
            follower.unable = players(&before).list().to_vec();
            assert_eq!(follower.unable_before_looking(&players(&now)), players(&expected));
        }
    }

    #[test]
    fn a_choice_of_another_player_is_noticed() {
        let game = "own/Three Runners 1.jsonl";
        let text = reference::read(&traces().join(game)).unwrap();
        let chosen = text.lines().nth(1).unwrap().split("\"index\":[").nth(1).unwrap();
        let chosen = &chosen[..=chosen.find(']').unwrap()];
        let first = &chosen[..chosen.find(',').unwrap()];
        for to in [format!("[{first}]"), format!("[{first},{chosen}"), first.to_owned()] {
            check_changed(game, 1, &format!("[{chosen}"), &to).unwrap_err();
        }
    }

    #[test]
    fn a_legal_move_names_the_places_that_java_names() {
        let pass = Move::forced_pass(2);
        let written = legal_move(&pass, &pass).to_string();
        let java =
            r#""from":-1,"to":-1,"levelFrom":0,"levelTo":0,"fromType":"Cell","toType":"Cell""#;
        assert!(written.contains(java), "{written}");
        // The sites that the rules see are not the ones the player picked.
        let mut moved = Move { from: 5, to: 6, ..pass };
        moved.actions[0].decision = false;
        let written = legal_move(&moved, &moved).to_string();
        assert!(written.contains(java), "{written}");
    }

    #[test]
    fn a_trace_that_breaks_off_or_goes_on_does_not_pass() {
        let text = reference::read(&traces().join("own/Ferry 1.jsonl")).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        let last = lines[lines.len() - 1];
        let part = lines[..lines.len() - 1].join("\n");
        for (text, problem) in [
            (lines[..3].join("\n"), "without an end"),
            (format!("{part}\n{}", &last[..last.len() / 2]), "turn"),
            (format!("{text}{last}\n"), "goes on after its end"),
        ] {
            let trace = Trace::read(Box::new(Cursor::new(text))).unwrap();
            let found = check(trace, &pack::library().unwrap()).unwrap_err();
            assert!(found.contains(problem), "{found}");
        }
    }
}
