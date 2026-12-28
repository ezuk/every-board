//! Where the games and the results from Java are kept.

use std::fs;
use std::path::{Path, PathBuf};

/// The release of Ludii that everything is compared with.
pub(crate) const VERSION: &str = "1.3.14";

/// The repository that this program was built in.
pub(crate) fn root() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
}

/// The checkout of the Java version. `LUDII` names another folder.
pub(crate) fn ludii() -> PathBuf {
    let folder = std::env::var_os("LUDII").map(PathBuf::from);
    folder.unwrap_or_else(|| "/Users/ezuk/Documents/GitHub/Ludii".into())
}

/// A file that the reference tools wrote, normally under `target/oracle`. `ORACLE` names another
/// folder, for use in worktrees.
pub(crate) fn oracle(name: &str) -> PathBuf {
    let folder = std::env::var_os("ORACLE").map(PathBuf::from);
    folder.unwrap_or_else(|| root().join("target/oracle")).join(name)
}

/// Reads a file, explaining which one is missing when it fails.
pub(crate) fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|problem| format!("{}: {problem}", path.display()))
}

/// The files with an extension in a folder and the folders inside it, in order of their paths. A
/// file stands for itself.
pub(crate) fn files(at: &Path, extension: &str) -> Result<Vec<PathBuf>, String> {
    if !at.is_dir() {
        let fits = at.extension().is_some_and(|other| other == extension);
        return Ok(if fits { vec![at.to_owned()] } else { vec![] });
    }
    let explain = |problem: std::io::Error| format!("{}: {problem}", at.display());
    let mut found = vec![];
    for entry in fs::read_dir(at).map_err(explain)? {
        found.extend(files(&entry.map_err(explain)?.path(), extension)?);
    }
    found.sort();
    Ok(found)
}

/// The rows of a tab-separated file.
pub(crate) fn rows(path: &Path) -> Result<Vec<Vec<String>>, String> {
    let split = |line: &str| line.split('\t').map(str::to_owned).collect();
    Ok(read(path)?.lines().filter(|line| !line.starts_with('#')).map(split).collect())
}

/// The path of every file in the game pack.
pub(crate) fn pack() -> Result<Vec<String>, String> {
    let rows = rows(&root().join("games/manifest.tsv"))?;
    Ok(rows.into_iter().filter_map(|row| row.into_iter().next()).collect())
}

/// The names of the 1,296 games, such as `board/space/line/Tic-Tac-Toe`.
pub(crate) fn games() -> Result<Vec<String>, String> {
    let name = |path: &String| path.strip_prefix("lud/")?.strip_suffix(".lud").map(str::to_owned);
    Ok(pack()?.iter().filter_map(name).collect())
}

/// The 64-bit FNV-1a digest that the reference tools use, in hexadecimal.
pub(crate) fn digest(bytes: &[u8]) -> String {
    let step = |hash: u64, byte: &u8| (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3);
    format!("{:016x}", bytes.iter().fold(0xcbf2_9ce4_8422_2325, step))
}
