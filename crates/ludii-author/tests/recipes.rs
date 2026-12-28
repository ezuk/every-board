//! The recipes, pitfalls and examples of the guide play as they say.

mod common;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::thread;

use common::{library, root, run};

/// The games of a folder of the guide: file name, text and scenarios.
fn games(folder: &str) -> Vec<(String, String, String)> {
    let folder = root().join("docs/language").join(folder);
    let read = |name: &str| {
        let path = folder.join(name);
        fs::read_to_string(&path).unwrap_or_else(|_| panic!("{} is missing", path.display()))
    };
    let names = fs::read_dir(&folder).expect("the folder can be read");
    let names = names.map(|entry| entry.expect("it can be read").file_name());
    let names: BTreeSet<String> = names.map(|name| name.to_string_lossy().into_owned()).collect();
    let is_known = |name: &&String| name.ends_with(".lud") || name.ends_with(".scenario");
    let stems = names.iter().filter(is_known).filter_map(|name| name.rsplit_once('.'));
    let stems: BTreeSet<&str> = stems.map(|(stem, _)| stem).collect();
    let files = |stem: &str| [format!("{stem}.lud"), format!("{stem}.scenario")];
    let game = |stem: &str| {
        let [lud, scenario] = files(stem);
        let (text, scenarios) = (read(&lud), read(&scenario));
        (lud, text, scenarios)
    };
    stems.into_iter().map(game).collect()
}

/// Reads, tests and plays every game of a folder, and lists what went wrong.
fn faults(folder: &str) -> Vec<String> {
    let (library, games) = (library(), games(folder));
    let check = |(name, text, scenarios): &(String, String, String)| {
        let files = [(name.as_str(), text.as_str()), ("scenarios", scenarios.as_str())];
        let commands: [&[&str]; 3] = [
            &["read", name],
            &["test", name, "scenarios"],
            &["try", name, "--games", "10", "--computer", "0", "--work", "50"],
        ];
        let answers = commands.map(|command| run(&library, command, &files));
        let failed = answers.iter().filter(|answer| answer.code != 0);
        failed.map(|answer| format!("{name}:\n{}", answer.text)).collect::<Vec<_>>()
    };
    let part = games.len().div_ceil(4).max(1);
    thread::scope(|scope| {
        let parts: Vec<_> = games
            .chunks(part)
            .map(|part| scope.spawn(|| part.iter().flat_map(check).collect::<Vec<_>>()))
            .collect();
        parts.into_iter().flat_map(|part| part.join().expect("no check panics")).collect()
    })
}

/// The numbers in a text such as `1, 2 and 4 A step`.
fn numbers(title: &str) -> Vec<u32> {
    let words = title.split([' ', ',']).filter(|word| !word.is_empty() && *word != "and");
    words.map_while(|word| word.parse().ok()).collect()
}

#[test]
fn recipes_play_by_their_rules() {
    let faults = faults("recipes");
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

#[test]
fn the_example_of_the_guide_goes_as_told() {
    let faults = faults("examples");
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

#[test]
fn pitfalls_go_wrong_as_described() {
    let faults = faults("pitfalls");
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

#[test]
fn every_rule_of_a_recipe_has_a_scenario() {
    let mut missing = BTreeMap::new();
    for (name, text, scenarios) in games("recipes") {
        let header = text.lines().map_while(|line| line.strip_prefix("//"));
        let rules = header.filter_map(|line| line.trim().split_once(". "));
        let rules: BTreeSet<u32> = rules.filter_map(|(number, _)| number.parse().ok()).collect();
        assert!(!rules.is_empty(), "{name} lists no rules");
        let titles = scenarios.lines().filter_map(|line| line.strip_prefix("scenario "));
        let proven: BTreeSet<u32> = titles.flat_map(numbers).collect();
        let open: Vec<u32> = rules.difference(&proven).copied().collect();
        if !open.is_empty() {
            missing.insert(name, open);
        }
    }
    assert!(missing.is_empty(), "rules without a scenario: {missing:?}");
}

#[test]
fn every_pitfall_shows_both_texts() {
    for (name, _, scenarios) in games("pitfalls") {
        for kind in ["Right", "Wrong"] {
            assert!(scenarios.contains(&format!("option Text/{kind}")), "{name}: {kind}");
        }
    }
}
