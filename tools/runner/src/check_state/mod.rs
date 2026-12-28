//! `ludii check state`: compares how we store positions with Java, from what `tools/oracle/StateProbe.java`
//! wrote.
//!
//! [`probe`] replays the operations that the tool applied to Java's state. [`layouts`] compares the
//! storage that every game gets.

mod layouts;
mod probe;
mod words;

use std::path::{Path, PathBuf};

use crate::{reference, suite};

/// One thing to check: a file of operations, or all the files that say how games are stored.
enum Item {
    Operations(PathBuf),
    Layouts(Vec<PathBuf>),
}

fn stem(path: &Path) -> String {
    path.file_stem().map_or_else(String::new, |stem| stem.to_string_lossy().into())
}

/// Checks every file in the `state` folder of the Java results.
pub(crate) fn run() -> Result<bool, String> {
    let folder = reference::oracle("state");
    let entries = std::fs::read_dir(&folder).and_then(|entries| {
        entries.map(|entry| Ok(entry?.path())).collect::<std::io::Result<Vec<_>>>()
    });
    let mut files = entries.map_err(|e| format!("{}: {e}", folder.display()))?;
    files.retain(|path| path.extension().is_some_and(|e| e == "txt"));
    files.sort();
    let (surveys, probes): (Vec<_>, Vec<_>) =
        files.into_iter().partition(|path| stem(path).starts_with("layouts"));
    let mut items: Vec<Item> = probes.into_iter().map(Item::Operations).collect();
    items.push(Item::Layouts(surveys));
    let title = |item: &Item| match item {
        Item::Operations(path) => stem(path),
        Item::Layouts(_) => "layouts".into(),
    };
    suite::run("state", &items, title, |item| {
        match item {
            Item::Operations(path) => {
                println!("{}: {}", stem(path), probe::replay(&reference::read(path)?)?);
            }
            Item::Layouts(paths) => {
                let texts: Result<Vec<String>, String> =
                    paths.iter().map(|path| reference::read(path)).collect();
                println!("layouts: {}", layouts::check(&texts?, &reference::games()?)?);
            }
        }
        Ok(())
    })
}
