//! The traces of whole games that the Java tool `Traces` writes, one JSON value to a line: a
//! header, a line for every turn with the position and every legal move, and a line for the end.

use std::fs::File;
use std::io::{BufRead, BufReader, Lines, Read};
use std::path::{Path, PathBuf};

use crate::digest;
use crate::json::Json;

/// Keys of a turn or end line that are not part of the position.
const NOT_STATE: [&str; 12] = [
    "kind", "n", "rng", "legal", "index", "applied", "result", "added", "recorded", "turns",
    "capped", "stuck",
];

/// The first line of a trace.
pub(crate) struct Header {
    /// The game, such as `puzzle/deduction/Sudoku`.
    pub(crate) game: String,
    /// The chosen option or ruleset, or `default`.
    pub(crate) choice: String,
    /// The number that the chance and the choices of the play came from, and the most turns it
    /// could have. A replay of a recording has neither.
    pub(crate) seed: Option<i64>,
    pub(crate) cap: Option<i64>,
    /// The state of Java's random numbers before the game started.
    pub(crate) chance: [u8; 8],
    /// Whether Java picked parts of the board by chance when it compiled the game.
    pub(crate) random_map: bool,
    /// The moves of the setup, as text.
    pub(crate) setup: Vec<String>,
}

/// One line after the header.
pub(crate) enum Line {
    Turn(Turn),
    /// The position after the last move.
    End(Position),
    /// Java could not go on. The text says why.
    Stopped(String),
}

/// A position, and what can be done in it.
pub(crate) struct Position(Json);

/// Which of the legal moves were made.
pub(crate) enum Chosen {
    One(usize),
    /// One for each player, in a game where all move at the same time.
    Together(Vec<usize>),
}

/// A turn: the position, then the move that was made.
pub(crate) struct Turn {
    pub(crate) position: Position,
    pub(crate) chosen: Chosen,
    /// Every change that the move led to, as text.
    pub(crate) result: String,
}

impl Position {
    /// The fields of the position, by name.
    pub(crate) fn fields(&self) -> impl Iterator<Item = (&str, &Json)> {
        let entries = match &self.0 {
            Json::Object(entries) => entries.as_slice(),
            _ => &[],
        };
        let state = entries.iter().filter(|(key, _)| !NOT_STATE.contains(&key.as_str()));
        state.map(|(key, value)| (key.as_str(), value))
    }

    /// The state of Java's random numbers.
    pub(crate) fn chance(&self) -> Option<[u8; 8]> {
        bytes(self.0.get("rng")?)
    }

    /// What stands for the legal moves in the short form of a trace.
    pub(crate) fn legal_digest(&self) -> Option<&Json> {
        self.0.get("legal").filter(|legal| digest::is_digest(legal))
    }

    /// The number of moves so far, with those of the setup.
    pub(crate) fn moves(&self) -> Option<i64> {
        self.0.get("n")?.number()
    }

    /// The players without moves.
    pub(crate) fn unable(&self) -> &[Json] {
        self.0.get("stalemated").map_or(&[], Json::list)
    }

    /// Whether the trace stops here although the game goes on.
    pub(crate) fn is_cut_short(&self) -> bool {
        let is_last = self.0.get("legal").is_none() && !self.is_stuck();
        is_last && self.0.get("over") == Some(&Json::from(false))
    }

    /// Whether the game goes on here but nobody can move.
    pub(crate) fn is_stuck(&self) -> bool {
        self.0.get("stuck").is_some()
    }

    /// The number of turns that an end line says the trace has. Replays of recordings do not say.
    pub(crate) fn turns(&self) -> Option<i64> {
        self.0.get("turns")?.number()
    }

    /// The legal moves, each an object with its text and the places it names. None at the end.
    pub(crate) fn legal(&self) -> &[Json] {
        self.0.get("legal").map_or(&[], Json::list)
    }
}

/// Eight bytes written as signed numbers.
fn bytes(value: &Json) -> Option<[u8; 8]> {
    let bytes = value.list().iter().map(|b| b.number().map(|b| b as u8));
    bytes.collect::<Option<Vec<_>>>()?.try_into().ok()
}

/// A trace being read. It is read a line at a time, because some are very large.
pub(crate) struct Trace {
    pub(crate) header: Header,
    /// The folder it lies in.
    pub(crate) folder: PathBuf,
    lines: Lines<BufReader<Box<dyn Read>>>,
}

impl Trace {
    /// Opens a trace and reads its header.
    pub(crate) fn open(path: &Path) -> Result<Self, String> {
        let explain = |problem: String| format!("{}: {problem}", path.display());
        let file = File::open(path).map_err(|e| explain(e.to_string()))?;
        let trace = Self::read(Box::new(file)).map_err(explain)?;
        Ok(Self { folder: path.parent().unwrap_or(Path::new("")).to_owned(), ..trace })
    }

    /// Reads the header of a trace.
    pub(crate) fn read(from: Box<dyn Read>) -> Result<Self, String> {
        let mut lines = BufReader::new(from).lines();
        let first = lines.next().ok_or("it is empty")?.map_err(|e| e.to_string())?;
        let first = Json::read(&first)?;
        let header =
            header(&first).ok_or_else(|| match first.get("error").and_then(Json::text) {
                Some(why) => format!("it has no header, because Java stopped at {why}"),
                None => "it has no header".to_owned(),
            })?;
        Ok(Self { header, folder: PathBuf::new(), lines })
    }
}

fn header(line: &Json) -> Option<Header> {
    let text = |key| Some(line.get(key)?.text()?.to_owned());
    let number = |key| line.get(key)?.number();
    let setup = line.get("setup")?.list().iter().map(|m| Some(m.text()?.to_owned()));
    Some(Header {
        game: text("game")?,
        choice: text("choice")?,
        seed: number("seed"),
        cap: number("cap"),
        chance: bytes(line.get("rng")?)?,
        random_map: line.get("randomMap").is_some(),
        setup: setup.collect::<Option<_>>()?,
    })
}

impl Iterator for Trace {
    type Item = Result<Line, String>;

    fn next(&mut self) -> Option<Self::Item> {
        let line = self.lines.next()?;
        let line = line.map_err(|e| e.to_string()).and_then(|line| Json::read(&line));
        Some(line.and_then(read_line))
    }
}

fn chosen(index: &Json) -> Option<Chosen> {
    let place = |at: &Json| usize::try_from(at.number()?).ok();
    match index {
        Json::List(items) => items.iter().map(place).collect::<Option<_>>().map(Chosen::Together),
        one => place(one).map(Chosen::One),
    }
}

fn read_line(line: Json) -> Result<Line, String> {
    let why = |line: &Json| {
        let why = line.get("why").or_else(|| line.get("error")).and_then(Json::text);
        why.unwrap_or("no reason given").to_owned()
    };
    match line.get("kind").and_then(Json::text) {
        Some("end") => Ok(Line::End(Position(line))),
        Some("turn") => {
            let chosen = line.get("index").and_then(chosen).ok_or("a turn without its move")?;
            let result =
                line.get("result").and_then(Json::text).ok_or("a turn without a result")?;
            let result = result.to_owned();
            Ok(Line::Turn(Turn { position: Position(line), chosen, result }))
        }
        Some("diverge" | "error") => Ok(Line::Stopped(why(&line))),
        _ => Err("an unknown kind of line".into()),
    }
}
