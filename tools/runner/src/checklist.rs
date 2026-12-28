//! The checklist of the language: every construct, argument and word, and how many games use it.
//!
//! What no game uses, with any option or ruleset, is what this version may leave out.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::fs;

use ludii_app::load::metadata;
use ludii_core::budget::Budget;
use ludii_core::language::{Arg, Call, Kind, Parameter, table};

use crate::{pack, reference, suite};

const FILE: &str = "fixtures/checklist.tsv";
const HEAD: &str = "# Every part of the language. Written by: ludii checklist accept\n\
    # kind, name, games that use it by default, games that use it only with an option or ruleset\n";

/// Settings of Java's own computer players and of its reconstruction of lost games.
const OTHER_PURPOSES: [&str; 2] = ["metadata.ai.", "metadata.recon."];

/// The parts of the language that a text uses.
type Parts = BTreeSet<String>;

/// Compares the checklist with the games, or writes it.
pub(crate) fn run(accept: bool) -> Result<bool, String> {
    let library = pack::library()?;
    let mut choices: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for row in reference::rows(&reference::root().join("fixtures/inventory.tsv"))? {
        let [game, kind, label, ..] = &row[..] else { return Err("a short row".into()) };
        let choices = choices.entry(game.clone()).or_insert_with(|| vec!["default".into()]);
        if kind != "game" {
            choices.push(format!("{kind} {label}"));
        }
    }
    let games: Vec<_> = choices.into_iter().collect();
    let used = suite::map(&games, |(game, choices)| {
        let parts = |choice: &String| {
            let loaded = pack::load(game, |menu| pack::selection(menu, choice), &library)?;
            let mut parts = Parts::new();
            collect(&loaded.reading.call, &mut parts);
            if let Some(metadata) = metadata(&loaded.reading.text, &Budget::unlimited()) {
                collect(&metadata, &mut parts);
            }
            Ok::<_, String>(parts)
        };
        let default = parts(&choices[0])?;
        let mut chosen = Parts::new();
        for choice in &choices[1..] {
            chosen.append(&mut parts(choice)?);
        }
        Ok((default, chosen))
    })?;
    let mut counts: BTreeMap<String, (usize, usize)> =
        whole_language().into_iter().map(|part| (part, (0, 0))).collect();
    for game in used {
        let (default, chosen) = game?;
        for part in chosen.difference(&default) {
            counts.entry(part.clone()).or_default().1 += 1;
        }
        for part in default {
            counts.entry(part).or_default().0 += 1;
        }
    }
    let mut text = HEAD.to_owned();
    for (part, (default, chosen)) in &counts {
        let _ = writeln!(text, "{part}\t{default}\t{chosen}");
    }
    for kind in ["construct", "argument", "word"] {
        let of_kind = || counts.iter().filter(|(part, _)| part.starts_with(kind));
        let count = |keep: fn(usize, usize) -> bool| {
            of_kind().filter(|(_, count)| keep(count.0, count.1)).count()
        };
        println!(
            "{kind}s: {}, used by default {}, only with a choice {}, never {}",
            of_kind().count(),
            count(|default, _| default > 0),
            count(|default, chosen| default == 0 && chosen > 0),
            count(|default, chosen| default + chosen == 0),
        );
    }
    let path = reference::root().join(FILE);
    if accept {
        fs::write(&path, text).map_err(|e| format!("{FILE}: {e}"))?;
        return Ok(true);
    }
    let same = reference::read(&path)? == text;
    if !same {
        println!("{FILE} is not up to date. Write it again with: ludii checklist accept");
    }
    Ok(same)
}

/// Adds everything that a construct and those inside it use.
fn collect(call: &Call, parts: &mut Parts) {
    call.visit(&mut |call| {
        let name = call.class.name;
        parts.insert(construct(name, call.word()));
        for (parameter, arg) in call.given() {
            parts.insert(argument(name, parameter));
            words(arg, parts);
        }
    });
}

fn words(arg: &Arg, parts: &mut Parts) {
    match arg {
        Arg::Word(word) => _ = parts.insert(format!("word\t{} {}", word.class, word.name)),
        Arg::List(items) => items.iter().for_each(|item| words(item, parts)),
        _ => {}
    }
}

fn construct(class: &str, word: &str) -> String {
    format!("construct\t{class} {word}").trim_end().to_owned()
}

fn argument(class: &str, parameter: &Parameter) -> String {
    let brackets = "[]".repeat(parameter.depth);
    format!("argument\t{class} {}: {}{brackets}", parameter.name, parameter.class)
}

/// Every part that an author could write.
fn whole_language() -> Parts {
    let mut parts = Parts::new();
    let named: BTreeSet<&str> =
        table().names().flat_map(|name| table().constructs(name)).map(|class| class.name).collect();
    let classes = table().classes().iter().filter(|class| {
        !class.hidden && !OTHER_PURPOSES.iter().any(|other| class.name.starts_with(other))
    });
    for class in classes {
        if class.kind == Kind::Words {
            let words = table().words_of(class.name);
            parts.extend(words.iter().map(|word| format!("word\t{} {word}", class.name)));
        }
        if class.kind != Kind::Concrete || !named.contains(class.name) {
            continue;
        }
        for constructor in class.constructors.iter().filter(|constructor| !constructor.hidden) {
            parts.extend(constructor.parameters.iter().map(|p| argument(class.name, p)));
            // The word that says which rule of a group is meant comes first and is always given.
            let word = constructor.parameters.first().filter(|first| {
                !first.optional
                    && !first.class.starts_with("game.types.")
                    && !first.class.starts_with("game.util.")
            });
            let words = word.map(|first| table().words_of(first.class)).unwrap_or_default();
            if words.is_empty() {
                parts.insert(construct(class.name, ""));
            }
            parts.extend(words.iter().map(|word| construct(class.name, word)));
        }
    }
    parts
}
