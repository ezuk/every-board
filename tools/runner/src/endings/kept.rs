//! The plays that are kept in `fixtures/endings`, in a folder for each game. Java has made every one
//! of them.

use std::fs;
use std::path::{Path, PathBuf};

use ludii_core::text::Library;

use super::play::Play;
use super::{KEPT, Need};
use crate::trace::Trace;
use crate::{check_traces, pack, reference, suite};

fn folder() -> PathBuf {
    reference::root().join(KEPT)
}

/// The files with this extension in a folder and the folders inside it, in order.
fn files(folder: &Path, extension: &str) -> Vec<PathBuf> {
    let entries = fs::read_dir(folder).into_iter().flatten().flatten();
    let mut paths: Vec<_> = entries.map(|entry| entry.path()).collect();
    paths.sort();
    let inside = |path: PathBuf| match path.is_dir() {
        true => files(&path, extension),
        false => vec![path],
    };
    let mut found: Vec<_> = paths.into_iter().flat_map(inside).collect();
    found.retain(|path| path.extension().is_some_and(|this| this == extension));
    found
}

/// Whether there is a play of this game in a folder of plays.
pub(super) fn has_play(folder: &Path, game: &str) -> bool {
    !files(&folder.join(game), "txt").is_empty()
}

pub(super) fn is_kept(game: &str) -> bool {
    has_play(&folder(), game)
}

/// Plays every kept play of a game again. Each has to come out as Java's did.
pub(super) fn replayed(game: &str, library: &Library) -> Result<Vec<Play>, String> {
    let paths = files(&folder().join(game), "txt");
    paths.iter().map(|path| replayed_one(path, game, library)).collect()
}

fn replayed_one(path: &Path, game: &str, library: &Library) -> Result<Play, String> {
    let play = Play::load(path)?;
    let name = path.file_stem().unwrap_or_default().to_string_lossy();
    if play.game != game {
        return Err(format!("it is a play of {} (in the kept play {name})", play.game));
    }
    let result = play.replay(&play.build(library)?);
    result.map_err(|problem| format!("{problem} (in the kept play {name})"))?;
    Ok(play)
}

/// Writes the jobs that let Java make every play in a folder. The traces and `jobs.tsv` go to `out`.
pub(super) fn write_jobs(plays: &Path, out: &Path) -> Result<(), String> {
    let job = |path: PathBuf| {
        let trace = out.join(path.strip_prefix(plays).unwrap_or(&path)).with_extension("jsonl");
        Ok(Play::load(&path)?.job(&trace))
    };
    let jobs = files(plays, "txt").into_iter().map(job).collect::<Result<String, String>>()?;
    write(&out.join("jobs.tsv"), &jobs)
}

/// Writes a file, and the folders it lies in.
pub(super) fn write(path: &Path, text: &str) -> Result<(), String> {
    let folder = path.parent().ok_or("no folder")?;
    let written = fs::create_dir_all(folder).and_then(|()| fs::write(path, text));
    written.map_err(|e| format!("{}: {e}", path.display()))
}

/// Writes a play into a folder, unless a shorter one has its place.
pub(super) fn offer(path: &Path, play: &Play) -> Result<(), String> {
    match Play::load(path) {
        Ok(old) if old.turns.len() < play.turns.len() => Ok(()),
        _ => write(path, &play.text()),
    }
}

/// Writes the jobs that let Java make every kept play once more.
pub(crate) fn again(out: &str) -> Result<bool, String> {
    let out = std::path::absolute(out).map_err(|e| e.to_string())?;
    write_jobs(&folder(), &out).map(|()| true)
}

/// Takes the traces that Java wrote for the plays in a folder into the kept plays. Each has to match
/// our engine in every position, and to have an ending that its game needs.
pub(crate) fn keep(from: &str) -> Result<bool, String> {
    let from = Path::new(from);
    let traces = files(from, "jsonl");
    let library = pack::library()?;
    let title = |path: &PathBuf| path.with_extension("").display().to_string();
    suite::run("kept", &traces, title, |path| {
        let place = path.strip_prefix(from).map_err(|e| e.to_string())?.with_extension("txt");
        check_traces::check(Trace::open(path)?, &library)?;
        let play = Play::of(Trace::open(path)?)?;
        if place.parent() != Some(Path::new(&play.game)) {
            return Err(format!("it is a trace of {}", play.game));
        }
        let need = Need::of(&play.game)?.ok_or("its recordings miss no ending")?;
        if !need.is_met(&play.end) {
            return Err(format!("Java ends it with winner {}, {}", play.end.winner, play.end.how));
        }
        play.replay(&play.build(&library)?)?;
        offer(&folder().join(place), &play)
    })
}
