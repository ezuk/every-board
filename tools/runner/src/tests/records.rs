//! A test pack from the records of live Java: a small one from what is kept with this project, the
//! recordings in `fixtures/recordings` and the records in `fixtures/traces`, or one from a folder of
//! records. The small one compares a build of the engine with Java where there is no Ludii checkout.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use ludii_app::pack::Pack;
use ludii_core::budget::Budget;
use ludii_core::play::notation;
use ludii_core::text::{self, Library};

use super::Case;
use super::write::{Player, case, store};
use crate::trace::{Chosen, Line, Trace};
use crate::{check_traces, pack, recording, reference, replay, score, suite, touch};

const RECORDINGS: &str = "fixtures/recordings";
const RECORDS: &str = "fixtures/traces";

/// A recording or a record, and the game it is of.
struct Source {
    game: String,
    path: PathBuf,
}

/// All records in a folder.
fn in_folder(folder: &Path) -> Result<Vec<Source>, String> {
    let records = reference::files(folder, "jsonl")?.into_iter();
    records.map(|path| Ok(Source { game: Trace::open(&path)?.header.game, path })).collect()
}

/// All recordings and records that are kept with this project.
fn kept() -> Result<Vec<Source>, String> {
    let folder = reference::root().join(RECORDINGS);
    let recordings = reference::files(&folder, "txt")?.into_iter().map(|path| {
        let game = path.parent().and_then(|game| game.strip_prefix(&folder).ok());
        let game = game.ok_or("a recording has no folder")?.to_string_lossy().into_owned();
        Ok(Source { game, path })
    });
    let records = in_folder(&reference::root().join(RECORDS))?;
    recordings.chain(records.into_iter().map(Ok)).collect()
}

/// The test from a recording or a record, which first has to agree with Java in every detail.
fn test(
    pack: &Pack,
    libraries: &(Library, Library),
    Source { game, path }: &Source,
) -> Result<Case, String> {
    let (reference, product) = libraries;
    if !recording::is_random(path) {
        check_traces::check(Trace::open(path)?, reference)?;
        return from_record(pack, product, game, path);
    }
    let recording = recording::load(path)?;
    replay::replay(&score::built(game, &recording.options, reference)?, &recording)?;
    case(pack, product, game, &name(path), &recording)
}

fn name(path: &Path) -> String {
    path.file_stem().unwrap_or_default().to_string_lossy().into_owned()
}

/// Plays a record of Java by touch and notes what was done. Every move has to lead to the changes
/// that Java wrote down.
fn from_record(pack: &Pack, library: &Library, game: &str, path: &Path) -> Result<Case, String> {
    let trace = Trace::open(path)?;
    let source = pack.game(game).ok_or("the game is not in the pack")?;
    let menu = text::menu(source, &Budget::unlimited()).map_err(|e| e.to_string())?;
    let selection = pack::selection(&menu, &trace.header.choice)?;
    let chance = trace.header.chance;
    let mut player = Player::start(pack, library, game, &name(path), selection, chance)?;
    for (number, line) in trace.enumerate() {
        let Line::Turn(turn) = line? else { break };
        let at = |problem: String| format!("turn {}: {problem}", number + 1);
        let choices = match turn.chosen {
            Chosen::One(choice) => vec![choice],
            Chosen::Together(choices) => choices,
        };
        let steps = touch::choose(&mut player.session, choices).map_err(at)?;
        if player.session.last_decision().map(notation::write_move) != Some(turn.result) {
            return Err(at("Java made another move".into()));
        }
        player.note(steps);
    }
    Ok(player.finish())
}

/// Writes a test pack to a folder, from the records in another folder or from what is kept with this
/// project. The `pack.json` beside it also holds the games written for this project. Leaves out
/// what does not agree with Java, and then does not succeed.
pub(crate) fn records(folder: &str, from: Option<&str>) -> Result<bool, String> {
    let sources = from.map_or_else(kept, |from| in_folder(Path::new(from)))?;
    let (reference, mut product) = (pack::library()?, pack::product()?);
    let games: BTreeSet<&str> = sources.iter().map(|source| source.game.as_str()).collect();
    for own in games.iter().filter(|game| !game.contains('/')) {
        product.games.push(pack::entry(own, &reference)?);
    }
    let library = product.library().map_err(|e| e.to_string())?;
    let libraries = (reference, library);
    let cases = suite::map(&sources, |source| test(&product, &libraries, source))?;
    let mut lines = vec![];
    for (source, case) in sources.iter().zip(&cases) {
        match case {
            Ok(case) => lines.push(serde_json::to_string(case).map_err(|e| e.to_string())?),
            Err(problem) => println!("{} ({}): {problem}", source.game, name(&source.path)),
        }
    }
    let folder = Path::new(folder);
    let bytes = product.write().map_err(|e| e.to_string())?;
    store(folder, &bytes, games.len(), &lines)?;
    pack::save(&folder.join("pack.json"), &bytes)?;
    println!("{} games: {} of {} recordings and records", games.len(), lines.len(), cases.len());
    Ok(lines.len() == cases.len())
}
