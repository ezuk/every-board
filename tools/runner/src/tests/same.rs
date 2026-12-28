//! Whether two builds of the engine have shown the same, scenes included.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::Value;

use super::report::{Earlier, Key, key};
use crate::reference;

/// Compares the views of every recording in two reports of the same test pack, and succeeds if
/// both have them all and none differs.
pub(crate) fn same(one: &str, other: &str) -> Result<bool, String> {
    let (left, right) = (Shown::read(one)?, Shown::read(other)?);
    if left.tests != right.tests {
        return Err("The reports are of different test packs".into());
    }
    let different = left.different(&right);
    for (game, recording) in different.iter().take(10) {
        println!("{game} {recording}: the builds show something else");
    }
    let all = left.views.len();
    println!("views   {} of {all} recordings are shown alike", all.saturating_sub(different.len()));
    Ok(different.is_empty())
}

/// What a report says about the views that a build has sent.
#[derive(Debug)]
struct Shown {
    /// The digest of the test pack.
    tests: String,
    /// The digest of all views of each recording.
    views: BTreeMap<Key, String>,
}

impl Shown {
    fn read(report: &str) -> Result<Self, String> {
        Self::parse(&reference::read(Path::new(report))?).map_err(|e| format!("{report}: {e}"))
    }

    fn parse(text: &str) -> Result<Self, String> {
        let header = text.lines().next().unwrap_or_default();
        let header: Value = serde_json::from_str(header).map_err(|e| e.to_string())?;
        let done = Earlier::read(text).done.into_iter();
        let views: BTreeMap<Key, String> =
            done.map(|o| (key(&o.game, &o.recording), o.views)).collect();
        if views.is_empty() || views.values().any(String::is_empty) {
            return Err("It does not say what was shown".into());
        }
        Ok(Self { tests: header["tests"].to_string(), views })
    }

    /// The recordings that only one of them has, or that they show differently.
    fn different<'a>(&'a self, other: &'a Self) -> Vec<&'a Key> {
        let missing = other.views.keys().filter(|key| !self.views.contains_key(key));
        let views = self.views.iter();
        let changed = views.filter(|&(key, views)| other.views.get(key) != Some(views));
        changed.map(|(key, _)| key).chain(missing).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn report(views: &[(&str, &str)]) -> Result<Shown, String> {
        let mut text = "{\"tests\":\"1\"}\n".to_owned();
        for (recording, views) in views {
            text += &format!(
                "{{\"game\":\"a\",\"recording\":\"{recording}\",\"match\":true,\"touch\":true,\
                 \"display\":true,\"problem\":\"\",\"views\":\"{views}\"}}\n"
            );
        }
        Shown::parse(&text)
    }

    #[test]
    fn views_that_differ_or_are_missing_are_noticed() {
        let one = report(&[("1", "aa"), ("2", "bb")]).unwrap();
        let names = |other: &[(&str, &str)]| -> Vec<String> {
            let other = report(other).unwrap();
            one.different(&other).into_iter().map(|(_, recording)| recording.clone()).collect()
        };
        assert!(names(&[("2", "bb"), ("1", "aa")]).is_empty());
        assert_eq!(names(&[("1", "aa"), ("2", "bc")]), ["2"]);
        assert_eq!(names(&[("1", "aa")]), ["2"]);
        assert_eq!(names(&[("1", "aa"), ("2", "bb"), ("3", "cc")]), ["3"]);
    }

    #[test]
    fn a_report_without_views_cannot_be_compared() {
        assert!(report(&[]).is_err());
        assert!(report(&[("1", "aa"), ("2", "")]).is_err());
    }
}
