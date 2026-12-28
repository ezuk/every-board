//! Compares the expanded text of every game and choice with Java's.
//!
//! `calls.tsv` holds the digests of what Java expanded. `expanded/<game>.txt` holds the text
//! itself for the default choice, which is used to show where a difference starts.

use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use ludii_core::budget::Budget;
use ludii_core::text::{self, Expanded, Library, Source};

use crate::pack::{library_as_java, selection};
use crate::{reference, suite};

/// One row of `calls.tsv`.
struct Choice {
    label: String,
    /// The digests of the text and the metadata, or nothing where Java failed.
    digests: Option<(String, String)>,
}

/// Counted over all games.
#[derive(Default)]
struct Totals {
    /// Choices that match.
    passed: usize,
    /// How long each choice took, and which it was.
    times: Vec<(Duration, String)>,
}

pub(crate) fn run() -> Result<bool, String> {
    let library = library_as_java()?;
    let mut games = choices()?;
    if let Ok(only) = std::env::var("ONLY") {
        games.retain(|g| g.0.contains(&only));
    }
    let listed = reference::games()?;
    let missing = listed.iter().filter(|name| !games.iter().any(|(game, _)| game == *name)).count();
    let rows: usize = games.iter().map(|(_, choices)| choices.len()).sum();
    println!("{rows} choices of {} games, {missing} games without results from Java", games.len());

    let totals = Mutex::new(Totals::default());
    let title = |(name, _): &(String, Vec<Choice>)| name.clone();
    let all = suite::run("text", &games, title, |(name, choices)| {
        check_game(name, choices, &library, &totals)
    })?;
    let totals = totals.into_inner().map_err(|e| e.to_string())?;
    println!("text: {} of {rows} choices pass", totals.passed);
    report_times(totals.times);
    Ok(all && missing == 0)
}

/// Compares every choice of one game.
fn check_game(
    name: &str,
    choices: &[Choice],
    library: &Library,
    totals: &Mutex<Totals>,
) -> Result<(), String> {
    let content = reference::read(&reference::root().join(format!("games/lud/{name}.lud")))?;
    let source = Source { name, text: &content };
    let menu = text::menu(source, &Budget::unlimited()).map_err(|e| e.to_string());
    let mut failures = vec![];
    if let Ok(menu) = &menu
        && choices.first().is_some_and(|c| c.digests.is_some())
    {
        failures.extend(compare_menu(menu, choices).err());
    }
    let (mut passed, mut times) = (0, vec![]);
    for choice in choices {
        let start = Instant::now();
        let result = menu.clone().and_then(|menu| {
            let selection = selection(&menu, &choice.label)?;
            text::expand(source, &selection, library, &Budget::unlimited())
                .map_err(|e| e.to_string())
        });
        times.push((start.elapsed(), format!("{name}: {}", choice.label)));
        match compare(name, choice, result) {
            Ok(()) => passed += 1,
            Err(problem) => failures.push(format!("[{}] {problem}", choice.label)),
        }
    }
    let mut totals = totals.lock().map_err(|e| e.to_string())?;
    totals.passed += passed;
    totals.times.extend(times);
    match failures.first() {
        None => Ok(()),
        Some(first) => Err(format!("{} of {} fail: {first}", failures.len(), choices.len())),
    }
}

/// Checks that the menu offers exactly the choices Java does, in the same order.
fn compare_menu(menu: &text::Menu, choices: &[Choice]) -> Result<(), String> {
    let items = menu.options.iter().flat_map(|group| &group.items);
    let options = items.map(|item| format!("option {}", item.id));
    let rulesets = menu.rulesets.iter().map(|r| format!("ruleset {}", r.name));
    let ours: Vec<String> = ["default".into()].into_iter().chain(options).chain(rulesets).collect();
    let java: Vec<&str> = choices.iter().map(|c| c.label.as_str()).collect();
    if ours == java { Ok(()) } else { Err(format!("the menu offers {ours:?}, Java {java:?}")) }
}

fn report_times(mut times: Vec<(Duration, String)>) {
    times.sort_unstable();
    let Some(median) = times.get(times.len() / 2) else { return };
    println!("time: median {:?}, 99% under {:?}", median.0, times[times.len() * 99 / 100].0);
    for (time, choice) in times.iter().rev().take(5) {
        println!("  {time:?} {choice}");
    }
}

fn compare(name: &str, choice: &Choice, result: Result<Expanded, String>) -> Result<(), String> {
    let (expanded, (game, metadata)) = match (result, &choice.digests) {
        (Err(_), None) => return Ok(()),
        (Ok(_), None) => return Err("Java fails but this expands".into()),
        (Err(problem), Some(_)) => return Err(problem),
        (Ok(expanded), Some(digests)) => (expanded, digests),
    };
    let ours = expanded.game.as_str();
    let ours_metadata = expanded.metadata.as_ref().map_or("-", |m| m.as_str());
    let digest = |s: &str| reference::digest(s.as_bytes());
    let same_game = digest(ours) == *game;
    if same_game && digest(ours_metadata) == *metadata {
        return Ok(());
    }
    let what = if same_game { "metadata" } else { "text" };
    if choice.label != "default" {
        return Err(format!("the {what} differs"));
    }
    let java = reference::read(&reference::oracle(&format!("expanded/{name}.txt")))?;
    let java = java.strip_suffix('\n').unwrap_or(&java);
    let (java_game, java_metadata) = java.split_once("\n=====\n").unwrap_or((java, "-"));
    let (ours, java) = if same_game { (ours_metadata, java_metadata) } else { (ours, java_game) };
    Err(format!("the {what} {}", suite::difference(ours, java)))
}

/// The rows of `calls.tsv`, or of its parts while the whole is not there, grouped by game.
fn choices() -> Result<Vec<(String, Vec<Choice>)>, String> {
    let whole = reference::oracle("calls.tsv");
    let parts = (0..3).map(|i| reference::oracle(&format!("calls-{i}.tsv")));
    let files: Vec<PathBuf> =
        if whole.exists() { vec![whole] } else { parts.filter(|p| p.exists()).collect() };
    if files.is_empty() {
        return Err("No calls.tsv in the oracle folder. Set ORACLE.".into());
    }
    let mut games = std::collections::BTreeMap::<String, Vec<Choice>>::new();
    for file in files {
        for row in reference::rows(&file)? {
            let [name, label, third, ..] = &row[..] else {
                return Err(format!("short row in {}", file.display()));
            };
            let digests = match (third.as_str(), row.get(6), row.get(7)) {
                ("FAIL", ..) => None,
                (_, Some(game), Some(metadata)) => Some((game.clone(), metadata.clone())),
                _ => return Err(format!("short row in {}", file.display())),
            };
            games.entry(name.clone()).or_default().push(Choice { label: label.clone(), digests });
        }
    }
    Ok(games.into_iter().collect())
}
