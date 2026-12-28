//! Writes the test pack from the recordings of the games that match Java.

use std::fs;
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};

use ludii_app::Session;
use ludii_app::engine::PROTOCOL;
use ludii_app::load::{self, Origin};
use ludii_app::pack::Pack;
use ludii_app::testing::{self, Listed};
use ludii_core::budget::{Budget, CancelFlag};
use ludii_core::chance::Chance;
use ludii_core::text::{Library, Selection};

use super::{Case, End, FORMAT, Index, TestFile, Turn};
use crate::chance::JavaChance;
use crate::recording::{self, Recording};
use crate::touch::{self, Step};
use crate::{pack, reference, score, suite};

/// How many bytes a file has at least, except for the last.
const FILE: usize = 4 << 20;
/// Far more work than loading a game or making a move needs.
const WORK: u64 = 1 << 36;

/// Java's numbers, noted down as they are drawn. Copies that look ahead share the notes.
#[derive(Clone, Debug)]
pub(super) struct Taped {
    tape: Arc<Mutex<(JavaChance, Vec<u64>)>>,
    at: usize,
}

impl Taped {
    fn new(state: [u8; 8]) -> Self {
        Self { tape: Arc::new(Mutex::new((JavaChance::restore(state), vec![]))), at: 0 }
    }

    fn next(&mut self) -> u64 {
        let mut tape = self.tape.lock().unwrap_or_else(PoisonError::into_inner);
        let (source, numbers) = &mut *tape;
        if self.at == numbers.len() {
            numbers.push(source.next());
        }
        self.at += 1;
        numbers[self.at - 1]
    }

    fn written(&self) -> String {
        Listed::write(&self.tape.lock().unwrap_or_else(PoisonError::into_inner).1)
    }
}

impl Chance for Taped {
    fn below(&mut self, bound: u32) -> u32 {
        testing::below(bound, || self.next())
    }

    fn unit(&mut self) -> f64 {
        testing::unit(self.next())
    }

    fn fork(&self) -> Box<dyn Chance> {
        Box::new(self.clone())
    }
}

fn budget() -> Budget {
    Budget::new(WORK, CancelFlag::new())
}

/// A game that is played by touch, with notes of what was done. It is loaded as the engine loads
/// it.
pub(super) struct Player {
    pub(super) session: Session<Taped>,
    dice: Taped,
    case: Case,
}

impl Player {
    /// Starts a game with these choices and Java's random numbers. `name` is what the test is
    /// called.
    pub(super) fn start(
        pack: &Pack,
        library: &Library,
        game: &str,
        name: &str,
        selection: Selection,
        chance: [u8; 8],
    ) -> Result<Self, String> {
        let case = Case { ruleset: selection.ruleset, ..empty(game, name, &selection.options) };
        let source = pack.game(game).ok_or("the game is not in the pack")?;
        let origin = Origin::Pack(game.into());
        let loaded = load::load(origin, source, selection, library, testing::map(), &budget())
            .map_err(|e| e.to_string())?;
        let dice = Taped::new(chance);
        let session = Session::new(Arc::new(loaded), vec![], dice.clone(), &budget())
            .map_err(|e| e.to_string())?;
        let start = testing::digest(&session);
        Ok(Self { session, dice, case: Case { start, ..case } })
    }

    /// Notes what was done for the turn that has just been played.
    pub(super) fn note(&mut self, steps: Vec<Step>) {
        self.case.turns.push(Turn { steps, digest: testing::digest(&self.session) });
    }

    /// The test, up to where the game stands.
    pub(super) fn finish(mut self) -> Case {
        let view = self.session.view();
        let end = End { over: view.over, status: view.status };
        Case { chance: self.dice.written(), end, ..self.case }
    }
}

/// Plays one recording by touch and notes what was done.
pub(super) fn case(
    pack: &Pack,
    library: &Library,
    game: &str,
    name: &str,
    recording: &Recording,
) -> Result<Case, String> {
    let selection = Selection { options: recording.options.clone(), ruleset: None };
    let mut player = Player::start(pack, library, game, name, selection, recording.chance)?;
    for (number, java) in touch::turns(&player.session, recording).iter().enumerate() {
        match touch::turn(&mut player.session, java) {
            Ok(steps) => player.note(steps),
            Err(why) => {
                player.case.problem = Some(format!("move {}: {why}", number + 1));
                break;
            }
        }
    }
    Ok(player.finish())
}

/// A test in which nothing happens yet.
fn empty(game: &str, name: &str, options: &[String]) -> Case {
    Case {
        game: game.into(),
        recording: name.into(),
        options: options.to_vec(),
        ruleset: None,
        chance: String::new(),
        start: String::new(),
        turns: vec![],
        end: End::default(),
        problem: None,
    }
}

/// A case that could not even be started, so that it counts as failed.
fn failed(game: &str, name: &str, recording: &Recording, problem: String) -> Case {
    Case { problem: Some(problem), ..empty(game, name, &recording.options) }
}

/// Every recording of a game, if the game matches Java and has some.
fn cases(
    pack: &Pack,
    libraries: &(Library, Library),
    game: &str,
) -> Result<Option<Vec<String>>, String> {
    let (reference, product) = libraries;
    let paths = recording::paths(game);
    if paths.is_empty() || score::replays(game, reference).is_err() {
        return Ok(None);
    }
    let line = |path: &std::path::PathBuf| {
        let recording = recording::load(path)?;
        let name = path.file_stem().unwrap_or_default().to_string_lossy();
        let case = case(pack, product, game, &name, &recording)
            .unwrap_or_else(|problem| failed(game, &name, &recording, problem));
        serde_json::to_string(&case).map_err(|e| e.to_string())
    };
    paths.iter().map(line).collect::<Result<_, String>>().map(Some)
}

/// The tests of all games that match, or of those whose names hold one of some texts, a line for
/// each recording. Also returns how many games they are of.
fn lines(product: &Pack, wanted: &[&str]) -> Result<(Vec<String>, usize), String> {
    let libraries = (pack::library()?, product.library().map_err(|e| e.to_string())?);
    let mut games = reference::games()?;
    games.retain(|game| wanted.is_empty() || wanted.iter().any(|text| game.contains(text)));
    let results = suite::map(&games, |game| cases(product, &libraries, game))?;
    let (mut lines, mut tested) = (vec![], 0);
    for (game, result) in games.iter().zip(results) {
        if let Some(cases) = result.map_err(|problem| format!("{game}: {problem}"))? {
            tested += 1;
            lines.extend(cases);
        }
    }
    if lines.is_empty() {
        return Err("None of these games matches Java, so there is nothing to test".into());
    }
    Ok((lines, tested))
}

/// Writes lines to files of a few megabytes each.
pub(super) fn save(folder: &Path, lines: &[String]) -> Result<Vec<TestFile>, String> {
    let mut files: Vec<TestFile> = vec![];
    let mut left = lines;
    while !left.is_empty() {
        let mut size = 0;
        let full = left.iter().position(|line| {
            size += line.len() + 1;
            size >= FILE
        });
        let (now, later) = left.split_at(full.map_or(left.len(), |last| last + 1));
        let text = now.iter().map(|line| format!("{line}\n")).collect::<String>();
        let name = format!("tests-{:03}.jsonl", files.len());
        fs::write(folder.join(&name), &text).map_err(|e| format!("{name}: {e}"))?;
        let digest = reference::digest(text.as_bytes());
        files.push(TestFile { name, digest, recordings: now.len() });
        left = later;
    }
    Ok(files)
}

/// Removes the test pack that an earlier run left in a folder.
pub(super) fn clear(folder: &Path) -> Result<(), String> {
    let failed = |e: std::io::Error| format!("{}: {e}", folder.display());
    for file in fs::read_dir(folder).map_err(failed)? {
        let path = file.map_err(failed)?.path();
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        if name == "index.json" || name.starts_with("tests-") && name.ends_with(".jsonl") {
            fs::remove_file(&path).map_err(failed)?;
        }
    }
    Ok(())
}

/// Writes `index.json` and the files of tests to a folder. `pack` is the `pack.json` that they
/// are played with, and `games` how many games there are to pass.
pub(super) fn store(
    folder: &Path,
    pack: &[u8],
    games: usize,
    lines: &[String],
) -> Result<(), String> {
    fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    clear(folder)?;
    let index = Index {
        format: FORMAT,
        protocol: PROTOCOL,
        pack: reference::digest(pack),
        games,
        recordings: lines.len(),
        files: save(folder, lines)?,
    };
    let text = serde_json::to_string_pretty(&index).map_err(|e| e.to_string())?;
    pack::save(&folder.join("index.json"), text.as_bytes())
}

/// Writes the tests of all games that match Java, or of those whose names hold one of some texts.
pub(crate) fn write(folder: &str, wanted: &[&str]) -> Result<bool, String> {
    let product = pack::product()?;
    let bytes = product.write().map_err(|e| e.to_string())?;
    let (lines, tested) = lines(&product, wanted)?;
    let games = reference::games()?.len();
    store(Path::new(folder), &bytes, games, &lines)?;
    let size: usize = lines.iter().map(|line| line.len() + 1).sum();
    println!("{tested} of {games} games: {} recordings, {size} bytes", lines.len());
    Ok(true)
}
