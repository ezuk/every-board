//! Joining the reports of several devices that have shared a run.

use std::fs;
use std::io::ErrorKind;

use super::report::taken_back;
use crate::reference;

/// Adds to a report what several devices have added to their copies of it. With `stopped` the run
/// was stopped from outside, and the recordings that were running are not held against them.
pub(crate) fn join(report: &str, stopped: bool, parts: &[&str]) -> Result<bool, String> {
    let failed = |e: std::io::Error| format!("{report}: {e}");
    let before = match fs::read_to_string(report) {
        Err(e) if e.kind() == ErrorKind::NotFound => String::new(),
        text => text.map_err(failed)?,
    };
    let parts = parts.iter().map(|part| reference::read(part.as_ref()));
    let parts: Vec<String> = parts.collect::<Result<_, _>>()?;
    let Some(joined) = joined(&before, &parts, stopped)? else { return Ok(true) };
    // An interruption leaves either the old report or the new one.
    let new = format!("{report}.new");
    fs::write(&new, joined).and_then(|()| fs::rename(&new, report)).map_err(failed)?;
    Ok(true)
}

/// The report before the run with what each part has added, unless none has added anything.
///
/// Each part has either gone on from the report before the run or, if that was from another build
/// or test pack, begun a new one.
fn joined(before: &str, parts: &[String], stopped: bool) -> Result<Option<String>, String> {
    let before: Vec<&str> = before.lines().collect();
    let mut all: Vec<String> = vec![];
    for part in parts {
        let part: Vec<&str> = part.lines().collect();
        // An app that never started, or had nothing to do, leaves its copy as it was.
        if part == before {
            continue;
        }
        let known = if part.starts_with(&before) { before.len().max(1) } else { 1 };
        let Some((known, added)) = part.split_at_checked(known) else { continue };
        if all.is_empty() {
            all.extend(known.iter().map(|&line| line.to_owned()));
        } else if all[0] != known[0] {
            return Err("The devices have run different builds or test packs".into());
        }
        all.extend(added.iter().map(|&line| line.to_owned()));
        if stopped {
            all.extend(added.last().and_then(|line| taken_back(line)));
        }
    }
    Ok((!all.is_empty()).then(|| all.join("\n") + "\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const OLD: &str = "header\nfirst\nsecond, cut o";

    fn parts(texts: &[&str]) -> Vec<String> {
        texts.iter().map(|&text| text.to_owned()).collect()
    }

    fn started(recording: &str, started: bool) -> String {
        format!("{{\"game\":\"a\",\"recording\":\"{recording}\",\"started\":{started}}}")
    }

    #[test]
    fn what_each_device_has_added_is_kept_once() {
        let parts = parts(&[&format!("{OLD}\nthird\n"), OLD, &format!("{OLD}\nfourth\nfif")]);
        let all = joined(OLD, &parts, false).unwrap().unwrap();
        assert_eq!(all, format!("{OLD}\nthird\nfourth\nfif\n"));
    }

    #[test]
    fn the_first_run_and_a_run_of_another_build_begin_a_new_report() {
        let parts = parts(&["new\nthird\n", "new\nfourth\n"]);
        for before in ["", OLD] {
            let all = joined(before, &parts, false).unwrap().unwrap();
            assert_eq!(all, "new\nthird\nfourth\n");
        }
    }

    /// Otherwise the old report would count for the new build, and what the others did be lost.
    #[test]
    fn a_device_that_never_started_does_not_decide_which_report_it_is() {
        let parts = parts(&[OLD, "new\nthird\n"]);
        assert_eq!(joined(OLD, &parts, false).unwrap().unwrap(), "new\nthird\n");
    }

    #[test]
    fn reports_of_different_builds_are_not_joined() {
        assert!(joined("", &parts(&["new\nthird\n", "other\nfourth\n"]), false).is_err());
        assert!(joined(OLD, &parts(&[&format!("{OLD}\nthird\n"), "new\nx\n"]), false).is_err());
    }

    #[test]
    fn nothing_changes_if_no_device_has_added_anything() {
        assert_eq!(joined(OLD, &parts(&[OLD, OLD]), true).unwrap(), None);
        assert_eq!(joined("", &parts(&["", ""]), true).unwrap(), None);
    }

    #[test]
    fn a_run_that_was_stopped_takes_back_what_was_running() {
        let (first, second) = (started("1", true), started("2", true));
        let parts = parts(&[&format!("h\n{first}\n"), &format!("h\n{second}\ndone\n")]);
        let all = joined("", &parts, true).unwrap().unwrap();
        let back = started("1", false);
        assert_eq!(all, format!("h\n{first}\n{back}\n{second}\ndone\n"));
        assert!(!joined("", &parts, false).unwrap().unwrap().contains(&back));
    }
}
