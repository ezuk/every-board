//! The commands for authors of game files, which work on files anywhere.

use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Write};
use std::process::ExitCode;

use ludii_author::command;

use crate::pack;

/// The commands that belong to authors. All others check the engine.
const COMMANDS: &[&str] =
    &["try", "read", "describe", "expand", "moves", "test", "compare", "picture", "rule", "help"];

/// Whether a command line is one of those for authors.
pub(crate) fn is_one(args: &[&str]) -> bool {
    args.first().is_some_and(|name| COMMANDS.contains(name))
}

/// Reads the files, runs the command and prints what it says.
pub(crate) fn run(args: &[&str]) -> Result<ExitCode, String> {
    let args: Vec<String> = args.iter().map(ToString::to_string).collect();
    let mut files = BTreeMap::new();
    for name in command::needs(&args) {
        let bytes = fs::read(&name).map_err(|e| format!("{name}: {e}"))?;
        files.insert(name, String::from_utf8_lossy(&bytes).into_owned());
    }
    let answer = command::run(&args, &files, &pack::library()?);
    if let Some((name, content)) = &answer.file {
        fs::write(name, content).map_err(|e| format!("{name}: {e}"))?;
    }
    // Whoever reads the answer may stop before its end.
    let _ = if answer.code == 2 {
        io::stderr().write_all(answer.text.as_bytes())
    } else {
        io::stdout().write_all(answer.text.as_bytes())
    };
    Ok(ExitCode::from(answer.code))
}
