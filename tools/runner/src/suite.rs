//! Runs one check over many games at once.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::process::Command;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::{fs, thread};

use crate::reference::root;

/// Room for the calls of each thread, less than the iPhone app gives its engine.
const STACK: usize = 8 << 20;

/// How many failures to print. All of them go to the report file.
const SHOWN: usize = 20;

/// Runs `work` on every item, several at a time, and returns the results in the same order.
///
/// A panic becomes an error of that item. The `JOBS` variable limits the number of threads.
pub(crate) fn map<T: Sync, R: Send>(
    items: &[T],
    work: impl Fn(&T) -> Result<R, String> + Sync,
) -> Result<Vec<Result<R, String>>, String> {
    let threads = std::env::var("JOBS").ok().and_then(|jobs| jobs.parse().ok());
    let threads = threads.or_else(|| thread::available_parallelism().ok().map(usize::from));
    let next = AtomicUsize::new(0);
    let results = Mutex::new(vec![]);
    let turn = || {
        while let Some((index, item)) = {
            let index = next.fetch_add(1, Ordering::Relaxed);
            items.get(index).map(|item| (index, item))
        } {
            let result = catch_unwind(AssertUnwindSafe(|| work(item)));
            let result = result.unwrap_or_else(|_| Err("panicked".into()));
            results.lock().map_err(|e| e.to_string())?.push((index, result));
        }
        Ok::<_, String>(())
    };
    thread::scope(|scope| {
        let spawn = |_| thread::Builder::new().stack_size(STACK).spawn_scoped(scope, turn);
        let started: Result<Vec<_>, _> = (0..threads.unwrap_or(1).max(1)).map(spawn).collect();
        for thread in started.map_err(|e| e.to_string())? {
            thread.join().map_err(|_| "a worker thread stopped")??;
        }
        Ok::<_, String>(())
    })?;
    let mut results = results.into_inner().map_err(|e| e.to_string())?;
    results.sort_unstable_by_key(|&(index, _)| index);
    Ok(results.into_iter().map(|(_, result)| result).collect())
}

/// Runs `check` on every item and says whether all of them passed.
///
/// Prints a summary and writes every failure to `target/checks/<name>.tsv`.
pub(crate) fn run<T: Sync>(
    name: &str,
    items: &[T],
    title: impl Fn(&T) -> String,
    check: impl Fn(&T) -> Result<(), String> + Sync,
) -> Result<bool, String> {
    run_some(name, items, title, |item| check(item).map(|()| true))
}

/// Like [`run`], for a check that gives `false` for an item that needs something left out of this
/// version. Those are counted apart.
pub(crate) fn run_some<T: Sync>(
    name: &str,
    items: &[T],
    title: impl Fn(&T) -> String,
    check: impl Fn(&T) -> Result<bool, String> + Sync,
) -> Result<bool, String> {
    judge(name, items.iter().map(title).collect(), map(items, check)?)
}

/// Prints how many results are `true`, `false` or an error, writes every error to
/// `target/checks/<name>.tsv`, and says whether there is none.
pub(crate) fn judge(
    name: &str,
    titles: Vec<String>,
    results: Vec<Result<bool, String>>,
) -> Result<bool, String> {
    let total = results.len();
    let passed = results.iter().filter(|result| **result == Ok(true)).count();
    let unseen = results.iter().filter(|result| **result == Ok(false)).count();
    let failed = |(title, result): (String, Result<bool, String>)| Some((title, result.err()?));
    let failures: Vec<_> = titles.into_iter().zip(results).filter_map(failed).collect();
    for (title, problem) in failures.iter().take(SHOWN) {
        println!("{title}: {problem}");
    }
    if failures.len() > SHOWN {
        println!("... and {} more", failures.len() - SHOWN);
    }
    let unseen = if unseen > 0 { format!(", {unseen} not checked yet") } else { String::new() };
    println!("{name}: {passed} of {total} pass{unseen}");
    let line = |(title, problem): &(String, String)| {
        format!("{title}\t{}\n", problem.replace(['\n', '\t'], " "))
    };
    report(name, &failures.iter().map(line).collect::<String>())?;
    Ok(failures.is_empty() && total > 0)
}

/// Writes `target/checks/<name>.tsv`.
pub(crate) fn report(name: &str, text: &str) -> Result<(), String> {
    let folder = root().join("target/checks");
    fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    fs::write(folder.join(format!("{name}.tsv")), text).map_err(|e| e.to_string())
}

/// Writes `target/checks/<name>.tsv` for `ludii report`: a first line that says what the columns are
/// and which engine was checked, then one line for each game.
pub(crate) fn table(name: &str, columns: &str, lines: &str) -> Result<(), String> {
    report(name, &headed(columns, lines))
}

/// Lines below one that says what the columns are and which engine was checked.
pub(crate) fn headed(columns: &str, lines: &str) -> String {
    format!("# {columns}. Engine {}\n{lines}", revision())
}

/// The commit that is checked out, with a mark if files have been changed since.
pub(crate) fn revision() -> String {
    let mut git = Command::new("git");
    git.current_dir(root()).args(["describe", "--always", "--dirty", "--exclude=*"]);
    let said = git.output().ok().filter(|output| output.status.success());
    let said = said.and_then(|output| String::from_utf8(output.stdout).ok());
    said.map_or_else(|| "unknown".to_owned(), |text| text.trim().to_owned())
}

/// Describes where two texts first differ.
pub(crate) fn difference(ours: &str, java: &str) -> String {
    let same = ours.chars().zip(java.chars()).take_while(|(a, b)| a == b).count();
    let near = |text: &str| -> String {
        text.chars()
            .skip(same.saturating_sub(40))
            .take(120)
            .collect::<String>()
            .escape_debug()
            .collect()
    };
    format!("differs after {same} characters\n  ours {}\n  java {}", near(ours), near(java))
}
