//! The list of all games with everything that can be chosen in them.
//!
//! `fixtures/inventory.tsv` has one row for each game and one for each choice, so that counts of games
//! and choices always have a named list behind them.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::fs;

use ludii_core::text::{self, Library, Selection};

use crate::pack::{listing, load};
use crate::{reference, suite};

const FILE: &str = "fixtures/inventory.tsv";
const HEAD: &str = "# Every game, then its options and rulesets. Written by: ludii inventory accept\n\
    # game: path, `game`, name, players, SHA-256 of the file\n\
    # choice: path, `option` or `ruleset`, label, `default` for what applies without a choice and\n\
    # `empty` for a ruleset that the author has not filled in\n";

/// Compares the list with the games and, where Java's survey is at hand, with its choices.
pub(crate) fn run(accept: bool) -> Result<bool, String> {
    let library = crate::pack::library()?;
    let digests: BTreeMap<String, String> =
        reference::rows(&reference::root().join("games/manifest.tsv"))?
            .into_iter()
            .filter_map(|row| Some((row.first()?.clone(), row.get(1)?.clone())))
            .collect();
    let games = reference::games()?;
    let rows = suite::map(&games, |game| rows(game, &digests, &library))?;
    let rows: Vec<String> = rows.into_iter().collect::<Result<Vec<_>, _>>()?.concat();
    let names: BTreeSet<&str> = rows
        .iter()
        .filter_map(|row| row.split('\t').nth(2).filter(|_| row.contains("\tgame\t")))
        .collect();
    println!("{} games, {} names, {} choices", games.len(), names.len(), rows.len() - games.len());
    let java = compare_with_java(&rows)?;
    let mut text = HEAD.to_owned();
    rows.iter().for_each(|row| {
        let _ = writeln!(text, "{row}");
    });
    let path = reference::root().join(FILE);
    if accept {
        fs::write(&path, text).map_err(|e| format!("{FILE}: {e}"))?;
        return Ok(java);
    }
    let same = reference::read(&path)? == text;
    if !same {
        println!("{FILE} is not up to date. Write it again with: ludii inventory accept");
    }
    Ok(same && java)
}

/// The rows of one game.
fn rows(
    game: &str,
    digests: &BTreeMap<String, String>,
    library: &Library,
) -> Result<Vec<String>, String> {
    let menu = load(game, |_| Ok(Selection::default()), library)?.menu;
    let about = listing(game, library)?;
    let digest = digests.get(&format!("lud/{game}.lud")).ok_or("it is not in the manifest")?;
    let mut rows = vec![format!("{game}\tgame\t{}\t{}\t{digest}", about.name, about.players)];
    rows.extend(choices(&menu).into_iter().map(|choice| format!("{game}\t{choice}")));
    Ok(rows)
}

/// Everything that can be chosen, each with its kind, label and remark.
fn choices(menu: &text::Menu) -> Vec<String> {
    let options = menu.options.iter().flat_map(|group| {
        group.items.iter().enumerate().map(|(index, item)| {
            let remark = if index == group.default { "default" } else { "" };
            format!("option\t{}\t{remark}", item.id)
        })
    });
    let rulesets = menu.rulesets.iter().enumerate().map(|(index, ruleset)| {
        let remark = match ruleset.options[..] {
            [] => "empty",
            _ if menu.default_ruleset == Some(index) => "default",
            _ => "",
        };
        format!("ruleset\t{}\t{remark}", ruleset.name)
    });
    options.chain(rulesets).collect()
}

/// Whether Java's survey found the same choices. Without the survey there is nothing to compare.
fn compare_with_java(rows: &[String]) -> Result<bool, String> {
    let mut java = BTreeSet::new();
    for number in 0.. {
        let path = reference::oracle(&format!("opt{number}.tsv"));
        if !path.exists() {
            break;
        }
        for row in reference::rows(&path)? {
            let [game, choice, ..] = &row[..] else {
                return Err("a short row in the survey".into());
            };
            java.insert(format!("{game}\t{}", choice.replacen(' ', "\t", 1)));
        }
    }
    if java.is_empty() {
        println!("Java's survey is not here, so the choices were not compared");
        return Ok(true);
    }
    let choices = rows.iter().filter(|row| !row.contains("\tgame\t"));
    let without_remark = |row: &String| row.rsplit_once('\t').map(|(row, _)| row.to_owned());
    let ours: BTreeSet<String> = choices.filter_map(without_remark).collect();
    let (more, fewer): (Vec<_>, Vec<_>) =
        (ours.difference(&java).collect(), java.difference(&ours).collect());
    for (what, rows) in [("only here", &more), ("only in Java", &fewer)] {
        rows.iter().take(10).for_each(|row| println!("{what}: {row}"));
    }
    println!(
        "choices: {} in both, {} only here, {} only in Java",
        ours.len() - more.len(),
        more.len(),
        fewer.len()
    );
    Ok(more.is_empty() && fewer.is_empty())
}
