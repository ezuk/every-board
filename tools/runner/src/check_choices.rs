//! Compiles and starts every game with each of its options and rulesets, one at a time.

use std::collections::BTreeMap;

use ludii_core::budget::{Budget, CancelFlag};

use crate::chance::JavaChance;
use crate::{pack, reference, suite};

/// Far more work than setting up any game needs.
const WORK: u64 = 1 << 32;

pub(crate) fn run(wanted: &[&str]) -> Result<bool, String> {
    let library = pack::library()?;
    let mut choices = choices()?;
    let named = |game: &str| wanted.iter().any(|text| game.contains(text));
    choices.retain(|(game, _)| wanted.is_empty() || named(game));
    if choices.is_empty() {
        return Err("No game with choices has this in its name".into());
    }
    // The report on every game stays as it is when only some are wanted.
    let report = if wanted.is_empty() { "choices" } else { "choices-some" };
    suite::run(
        report,
        &choices,
        |(game, choice)| format!("{game} ({choice})"),
        |(game, choice)| {
            let loaded = pack::load(game, |menu| pack::selection(menu, choice), &library)?;
            let game = pack::build_match(&loaded, &library)?;
            let budget = Budget::new(WORK, CancelFlag::new());
            let started = game.start(&mut JavaChance::restore([0; 8]), &budget);
            started.map(drop).map_err(|problem| problem.to_string())
        },
    )?;
    summary(report, &choices)
}

/// Every choice in the inventory, as a game and a label such as `option Board/3x3`.
fn choices() -> Result<Vec<(String, String)>, String> {
    let rows = reference::rows(&reference::root().join("fixtures/inventory.tsv"))?;
    let choice = |row: &Vec<String>| match &row[..] {
        [game, kind, label, _] if kind != "game" => Some((game.clone(), format!("{kind} {label}"))),
        _ => None,
    };
    Ok(rows.iter().filter_map(choice).collect())
}

/// Prints the problems that stop the most choices.
fn summary(report: &str, choices: &[(String, String)]) -> Result<bool, String> {
    let file = format!("target/checks/{report}.tsv");
    let report = reference::rows(&reference::root().join(file))?;
    let mut problems: BTreeMap<&str, usize> = BTreeMap::new();
    for row in &report {
        let problem = row.get(1).map_or("", String::as_str);
        // The place differs from game to game.
        let problem = problem.rsplit_once(": ").map_or(problem, |(_, what)| what);
        *problems.entry(problem).or_default() += 1;
    }
    let mut problems: Vec<_> = problems.into_iter().collect();
    problems.sort_by_key(|&(_, count)| std::cmp::Reverse(count));
    for (problem, count) in problems.iter().take(12) {
        println!("{count:6}  {problem}");
    }
    Ok(report.is_empty() && !choices.is_empty())
}
