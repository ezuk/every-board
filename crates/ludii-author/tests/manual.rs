//! Runs every example of `docs/AUTHOR-TOOL.md`. ACCEPT=1 writes the answers into it.

mod common;

use std::fs;
use std::path::{Path, PathBuf};

/// The file with this name among the examples or the games.
fn find(name: &str) -> Option<PathBuf> {
    fn look(folder: &Path, name: &str) -> Option<PathBuf> {
        let mut entries: Vec<PathBuf> =
            fs::read_dir(folder).ok()?.filter_map(|entry| Some(entry.ok()?.path())).collect();
        entries.sort();
        entries.iter().find_map(|path| {
            if path.is_dir() {
                return look(path, name);
            }
            (path.file_name()?.to_str()? == name).then(|| path.clone())
        })
    }
    let root = common::root();
    let examples = root.join("crates/ludii-author/tests/docs");
    look(&examples, name).or_else(|| look(&root.join("games/lud"), name))
}

/// The words of a command line, where quotes keep some together.
fn split(line: &str) -> Vec<String> {
    let (mut words, mut quoted) = (vec![String::new()], false);
    for c in line.chars() {
        match c {
            '"' => quoted = !quoted,
            ' ' if !quoted => words.push(String::new()),
            c => words.last_mut().expect("there is one").push(c),
        }
    }
    words.retain(|word| !word.is_empty());
    words
}

/// What a command prints. `| head -5` at its end keeps the first lines.
fn answer(library: &ludii_core::text::Library, line: &str) -> String {
    let (command, most) = match line.split_once(" | head -") {
        Some((command, most)) => (command, most.parse().expect("a number")),
        None => (line, usize::MAX),
    };
    let args = split(command);
    let args: Vec<&str> = args.iter().skip(1).map(String::as_str).collect();
    let owned: Vec<String> = args.iter().map(ToString::to_string).collect();
    let texts: Vec<(String, String)> = ludii_author::command::needs(&owned)
        .into_iter()
        .map(|name| {
            let path = find(&name).unwrap_or_else(|| panic!("no file is called {name}"));
            (name, fs::read_to_string(path).expect("it can be read"))
        })
        .collect();
    let files: Vec<(&str, &str)> = texts.iter().map(|(name, text)| (&**name, &**text)).collect();
    let text = common::run(library, &args, &files).text;
    let lines: Vec<&str> = text.trim_end().lines().take(most).map(str::trim_end).collect();
    lines.join("\n")
}

#[test]
fn every_example_of_the_manual_is_real() {
    let library = common::library();
    let path = common::root().join("docs/AUTHOR-TOOL.md");
    let manual = fs::read_to_string(&path).expect("the manual is there");
    let mut written = String::new();
    let mut lines = manual.lines();
    while let Some(line) = lines.next() {
        written += line;
        written.push('\n');
        if line != "```console" {
            continue;
        }
        let command = lines.next().expect("a command");
        let answer = answer(&library, command.strip_prefix("$ ").expect("a command"));
        written += &format!("{command}\n{answer}\n```\n");
        lines.by_ref().take_while(|line| *line != "```").for_each(drop);
    }
    common::expect_file(&path, &written);
}

#[test]
fn the_manual_shows_its_example_files() {
    let manual = fs::read_to_string(common::root().join("docs/AUTHOR-TOOL.md")).expect("a manual");
    for name in ["broken.lud", "crossing.lud", "crossing.scenario"] {
        let text = fs::read_to_string(find(name).expect(name)).expect("it can be read");
        assert!(manual.contains(text.trim_end()), "{name} is different in the manual");
    }
}
