//! What several tests need.

#![allow(dead_code, reason = "not every test uses all of it")]

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use ludii_author::command::{self, Answer};
use ludii_core::text::Library;

pub(crate) fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Ludii's ready-made definitions.
pub(crate) fn library() -> Library {
    let (mut library, games) = (Library::new(), root().join("games"));
    let mut folders = vec![games.join("def")];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder).expect("the definitions are there") {
            let path = entry.expect("the folder can be read").path();
            if path.is_dir() {
                folders.push(path);
            } else {
                let name = path.strip_prefix(&games).expect("it is in there").to_string_lossy();
                let text = fs::read_to_string(&path).expect("the definition can be read");
                library.add_definition(&name, &text).expect("the definition is right");
            }
        }
    }
    library
}

/// Runs a command with files that are only in memory.
pub(crate) fn run(library: &Library, args: &[&str], files: &[(&str, &str)]) -> Answer {
    let args: Vec<String> = args.iter().map(ToString::to_string).collect();
    let files = files.iter().map(|(name, text)| (name.to_string(), text.to_string()));
    command::run(&args, &files.collect::<BTreeMap<_, _>>(), library)
}

/// Compares a text with the one in a file. With ACCEPT=1 the file is written instead.
pub(crate) fn expect_file(path: &Path, text: &str) {
    if std::env::var_os("ACCEPT").is_some() {
        fs::write(path, text).expect("the file can be written");
        return;
    }
    let expected = fs::read_to_string(path).unwrap_or_default();
    assert_eq!(text, expected, "{} (ACCEPT=1 writes it anew)", path.display());
}
