//! Builds the rules of every game and lists everything that stands in the way.

use std::collections::BTreeMap;
use std::sync::Mutex;

use crate::pack::{build, gaps, library, load_first, selection};
use crate::{reference, suite};

pub(crate) fn run() -> Result<bool, String> {
    let library = library()?;
    let games = reference::games()?;
    let missing = Mutex::new(BTreeMap::<String, usize>::new());
    let passed = suite::run("rules", &games, Clone::clone, |game| {
        let loaded = load_first(game, |menu| selection(menu, "default"), &library)?;
        let built = build(&loaded);
        let Err(problem) = built else { return Ok(()) };
        let mut reasons = gaps(&loaded).map_err(|e| e.to_string())?;
        if reasons.is_empty() {
            reasons.push(problem.message().to_owned());
        }
        let names = reasons.join(", ");
        let mut missing = missing.lock().map_err(|e| e.to_string())?;
        reasons.into_iter().for_each(|reason| *missing.entry(reason).or_default() += 1);
        Err(names)
    })?;
    let missing = missing.into_inner().map_err(|e| e.to_string())?;
    let mut missing: Vec<_> = missing.into_iter().collect();
    missing.sort_by_key(|&(_, count)| std::cmp::Reverse(count));
    for (what, count) in &missing {
        println!("{count:>5} {what}");
    }
    Ok(passed)
}
