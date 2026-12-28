//! Compares the limits that our compiler gives each game and choice with Java's list in
//! `target/oracle/features.tsv`, or with one that the Java tool `Features` wrote beside the games.

use std::path::Path;

use ludii_core::budget::{Budget, CancelFlag};
use ludii_core::game::{Flags, Game, Match};
use ludii_core::rules::Mode;
use ludii_core::text::Source;

use crate::chance::JavaChance;

use crate::{pack, reference, suite};

/// Far more work than setting up any game needs.
const WORK: u64 = 1 << 32;

/// How many fields Java's list has for each game and choice.
const FIELDS: usize = 14;

pub(crate) fn run() -> Result<bool, String> {
    let library = pack::library()?;
    let rows = reference::rows(&reference::oracle("features.tsv"))?;
    suite::run_some(
        "storage",
        &rows,
        |row| title(row),
        |row| {
            let [game, choice, fields @ ..] = &row[..] else {
                return Err("a row without a choice".into());
            };
            let loaded = pack::load(game, |menu| pack::selection(menu, choice), &library)?;
            match pack::build_supported(&loaded, &library)? {
                Some(built) => compare(&built, fields).map(|()| true),
                None => Ok(false),
            }
        },
    )
}

/// The same for the games in a folder, with their flags too. The folder holds `features.tsv`. Games that Java
/// refuses are not looked at, and those that this version leaves out are counted apart.
pub(crate) fn run_in(folder: &str) -> Result<bool, String> {
    let (folder, library) = (Path::new(folder), pack::library()?);
    let mut rows = reference::rows(&folder.join("features.tsv"))?;
    rows.retain(|row| row.get(2).is_some_and(|field| field != "FAIL"));
    suite::run_some(
        "storage",
        &rows,
        |row| title(row),
        |row| {
            let [game, _, fields @ ..] = &row[..] else {
                return Err("a row without a choice".into());
            };
            let text = reference::read(&folder.join(format!("{game}.lud")))?;
            let loaded = pack::load_text(
                Source { name: game, text: &text },
                |_| Ok(Default::default()),
                &library,
            )?;
            let Some(built) = pack::build_supported(&loaded, &library)? else { return Ok(false) };
            compare(&built, fields).map(|()| true)
        },
    )
}

fn title(row: &[String]) -> String {
    let named: Vec<&str> = row.iter().take(2).map(String::as_str).collect();
    named.join(" (") + ")"
}

/// How the flags of a game differ from Java's list of their names.
fn compare_flags(flags: Flags, java: &str) -> Option<String> {
    let ours: Vec<&str> = flags.names().collect();
    let java: Vec<&str> = java.split(',').filter(|name| !name.is_empty()).collect();
    let missing = java.iter().filter(|name| !ours.contains(name)).map(|name| format!("-{name}"));
    let extra = ours.iter().filter(|name| !java.contains(name)).map(|name| format!("+{name}"));
    let all: Vec<String> = missing.chain(extra).collect();
    (!all.is_empty()).then(|| format!("flags {}", all.join(" ")))
}

/// Compares what Java says about one game with ours. A match stands for its first game, as in Java's list.
fn compare(built: &Match, fields: &[String]) -> Result<(), String> {
    if fields.len() != FIELDS {
        return Err(format!("a row with {} fields instead of {FIELDS}", fields.len()));
    }
    let budget = Budget::new(WORK, CancelFlag::new());
    let trial = built.start(&mut JavaChance::restore([0; 8]), &budget);
    let trial = trial.map_err(|e| e.to_string())?;
    let rules = built.game(&trial);
    let starts: Vec<String> = (0..=trial.standing().players() as usize)
        .map(|player| trial.play().state.players.phase(player).to_string())
        .collect();
    let mut differences = vec![];
    for field in fields {
        let (name, java) = field.split_once('=').ok_or("a field without a value")?;
        let ours = match name {
            "flags" => {
                differences.extend(compare_flags(rules.flags, java));
                continue;
            }
            "starts" => starts.join(","),
            _ => ours(rules, name).ok_or_else(|| format!("unknown field `{name}`"))?,
        };
        if ours != java {
            differences.push(format!("{name}: ours {ours}, Java {java}"));
        }
    }
    if differences.is_empty() { Ok(()) } else { Err(differences.join("; ")) }
}

/// What we have for a field of Java's list.
fn ours(game: &Game, name: &str) -> Option<String> {
    let (layout, features) = (&game.layout, game.layout.features());
    let bit = |yes: bool| u8::from(yes).to_string();
    Some(match name {
        "mode" => mode(game.mode).to_owned(),
        "players" => features.players.to_string(),
        "stacking" => bit(layout.is_stacking()),
        "count" => bit(layout.requires_count()),
        "items" => bit(layout.requires_item_indices()),
        "maxCount" => features.max_count.to_string(),
        "maxState" => features.max_local_states.to_string(),
        "maxRotation" => features.max_rotations.to_string(),
        "maxValue" => features.max_value.to_string(),
        "turns" => game.turn_limit.to_string(),
        "moves" => game.move_limit.to_string(),
        "phases" => phases(game),
        _ => return None,
    })
}

fn mode(mode: Mode) -> &'static str {
    match mode {
        Mode::Alternating => "Alternating",
        Mode::Simultaneous => "Simultaneous",
        Mode::Simulation => "Simulation",
    }
}

/// The name, owner and mode of each phase, as Java's list writes them.
fn phases(game: &Game) -> String {
    let phase = |phase: &ludii_core::rules::Phase| {
        format!("{}|{}|{}", phase.name, phase.owner, phase.mode.map_or("-", mode))
    };
    game.phases.iter().map(phase).collect::<Vec<_>>().join(",")
}
