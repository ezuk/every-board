//! Compares the storage of every game with the one that Java chooses.

use std::collections::BTreeSet;

use ludii_core::state::{Features, Layout, Ownership, Storage};
use ludii_core::text::Library;

use super::words::{Words, read_layout};
use crate::{pack, suite};

/// Checks that every game, with each choice of options, gets the storage that Java gives it: both
/// when the storage is made from what Java says a game needs, and when it is made by our compiler.
pub(super) fn check(texts: &[String], games: &[String]) -> Result<String, String> {
    let mut entries = vec![];
    let mut missing: BTreeSet<&str> = games.iter().map(String::as_str).collect();
    for text in texts {
        let (body, end) = text.trim_end().rsplit_once('\n').ok_or("an empty survey")?;
        let surveyed: Vec<&str> =
            body.strip_prefix("game ").unwrap_or(body).split("\ngame ").collect();
        if end != format!("end {}", surveyed.len()) {
            return Err(format!("a survey of {} choices ends with `{end}`", surveyed.len()));
        }
        for entry in surveyed {
            let (game, rest) = entry.split_once("\nchoice ").ok_or("a game without a choice")?;
            let (choice, java) = rest.split_once('\n').ok_or("a choice without a result")?;
            if choice == "default" {
                missing.remove(game);
            }
            entries.push((game, choice, java));
        }
    }
    if let Some(first) = missing.first() {
        return Err(format!("{} games were not surveyed, first {first}", missing.len()));
    }
    let surveyed = entries.len();
    entries.retain(|&(.., java)| java != "match");
    let matches = surveyed - entries.len();
    let library = pack::library()?;
    let outcomes = suite::map(&entries, |&(game, choice, java)| {
        layout_differs(java)?;
        compiled_differs(game, choice, java, &library)
    })?;
    let (mut unbuilt, mut wrong) = (0, vec![]);
    for (&(game, choice, _), outcome) in entries.iter().zip(outcomes) {
        match outcome {
            Ok(true) => {}
            Ok(false) => unbuilt += 1,
            Err(problem) => wrong.push(format!("{game}\t{choice}\t{problem}\n")),
        }
    }
    suite::report("layouts", &wrong.concat())?;
    let agreed = entries.len() - wrong.len();
    if let Some(first) = wrong.first() {
        return Err(format!("{} of {} differ, first {first}", wrong.len(), entries.len()));
    }
    Ok(format!(
        "{agreed} games and choices agree, {unbuilt} of them not built by us, \
         {matches} matches of several games left out"
    ))
}

/// Reads the features that Java's survey lists, and returns them with the lines that follow.
fn surveyed(java: &str) -> Result<(Features, Vec<&str>), String> {
    let mut features = Features::default();
    let mut lines = java.lines().peekable();
    while let Some(line) = lines.next_if(|line| line.starts_with("layout ")) {
        read_layout(&mut features, &Words::of(line))?;
    }
    Ok((features, lines.collect()))
}

/// What a layout decides, as the survey writes it.
fn decisions(layout: &Layout) -> [String; 3] {
    let containers = 0..layout.features().containers.len();
    let classes: Vec<&str> = containers.map(|container| class(layout, container)).collect();
    let owned = match layout.ownership() {
        Ownership::CellStacking => "CellOnlyOwned",
        Ownership::CellFlat => "FlatCellOnlyOwned",
        Ownership::VertexSingle => "FlatVertexOnlyOwnedSingleComp",
        Ownership::VertexFlat => "FlatVertexOnlyOwned",
        Ownership::Full => "FullOwned",
    };
    [
        format!("storage {}", classes.join(" ")),
        format!("owned {owned}"),
        format!(
            "predicates {} {} {}",
            layout.is_stacking(),
            layout.requires_count(),
            layout.requires_item_indices()
        ),
    ]
}

/// Compares what a layout decides with what Java decided from the same features.
fn layout_differs(java: &str) -> Result<(), String> {
    let (features, lines) = surveyed(java)?;
    let layout = Layout::new(features).map_err(|e| e.to_string())?;
    let ours = decisions(&layout);
    if ours[..] == lines[..] { Ok(()) } else { Err(format!("ours {ours:?}, Java {lines:?}")) }
}

/// Compares the storage that our compiler chooses for a game with Java's. `false` if the
/// game needs something left out of this version.
fn compiled_differs(
    game: &str,
    choice: &str,
    java: &str,
    library: &Library,
) -> Result<bool, String> {
    let loaded = pack::load(game, |menu| pack::selection(menu, choice), library)?;
    let Some(built) = pack::build_supported(&loaded, library)? else { return Ok(false) };
    let layout = &built.games().next().ok_or("a match without rounds")?.layout;
    let (wanted, lines) = surveyed(java)?;
    let ours = decisions(layout);
    let mut differences = feature_differences(layout.features(), &wanted);
    let decided = ours.iter().zip(&lines).filter(|(ours, java)| ours != java);
    differences.extend(decided.map(|(ours, java)| format!("{ours}, Java {java}")));
    if differences.is_empty() { Ok(true) } else { Err(differences.join("; ")) }
}

/// The features that differ from those of Java's survey, with both values of each.
fn feature_differences(ours: &Features, java: &Features) -> Vec<String> {
    let mut differences = vec![];
    macro_rules! compare {
        ($($($field:ident).+),*) => {$(
            if ours.$($field).+ != java.$($field).+ {
                let name = stringify!($($field).+);
                let values = (format!("{:?}", ours.$($field).+), format!("{:?}", java.$($field).+));
                differences.push(format!("{name}: ours {:.60}, Java {:.60}", values.0, values.1));
            }
        )*};
    }
    compare!(players, containers, cells, vertices, edges, total_default_sites, owners);
    compare!(max_count, max_local_states, max_rotations, max_value);
    compare!(adjacent, centre, tracks, dice_hands, phases, ranges);
    compare!(flags.cell, flags.vertex, flags.edge, flags.graph, flags.stacking, flags.card);
    compare!(flags.large_stack, flags.count, flags.local_state, flags.rotation);
    compare!(flags.piece_value, flags.hidden, flags.boardless, flags.puzzle, flags.pending);
    compare!(flags.bet, flags.visited, flags.sequence_capture, flags.vote, flags.value_map);
    // The survey leaves out large pieces and whether a game is a simulation. `check storage`
    // compares the mode.
    compare!(flags.team, flags.remembering, flags.scores);
    differences
}

/// The name of the Java class that a container's storage follows.
fn class(layout: &Layout, container: usize) -> &'static str {
    let layers = layout.layers(container).unwrap_or_default();
    match (layout.storage(container), layers) {
        (Some(Storage::Flat), [true, false, false]) => "ContainerFlatState",
        (Some(Storage::Flat), [false, true, false]) => "ContainerFlatVertexState",
        (Some(Storage::Flat), [false, false, true]) => "ContainerFlatEdgeState",
        (Some(Storage::Flat), _) => "ContainerGraphState",
        (Some(Storage::Stacks { .. }), [_, false, _]) => "ContainerStateStacks",
        (Some(Storage::Stacks { .. }), _) => "ContainerGraphStateStacks",
        (Some(Storage::LargeStacks), [_, false, _]) => "ContainerStateStacksLarge",
        (Some(Storage::LargeStacks), _) => "ContainerGraphStateStacksLarge",
        (Some(Storage::Puzzle { large: false }), _) => "ContainerDeductionPuzzleState",
        (Some(Storage::Puzzle { large: true }), _) => "ContainerDeductionPuzzleStateLarge",
        (None, _) => "none",
    }
}
