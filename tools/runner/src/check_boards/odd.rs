//! `ludii check boards odd`: random equipment that no game has.
//!
//! `tools/oracle/boards.sh odd` makes up the equipment and has Java build it. The quick check
//! compares the first of these boards with `fixtures/odd-boards.tsv`, without Java.

use std::fs;
use std::path::PathBuf;

use ludii_core::equipment::Equipment;
use ludii_core::text::{Library, Selection, Source};

use super::{Java, combined, differences, digests, equipment, java, write};
use crate::{pack, reference, suite};

/// How many boards the quick check compares.
const QUICK: usize = 1000;

/// What the fixture has in place of a digest for equipment that cannot be built.
const REFUSED: &str = "refused";

/// Builds equipment written as inside `(equipment {...})`.
fn build(text: &str, library: &Library) -> Result<Equipment, String> {
    let game = format!(
        "(game \"Board\" (players 2) (equipment {{{text}}}) \
         (rules (play (move Pass)) (end (if (no Moves Next) (result Next Loss)))))"
    );
    let source = Source { name: "Board", text: &game };
    equipment(&pack::load_text(source, |_| Ok(Selection::default()), library)?.reading)
}

/// Compares every board of `odd-boards.tsv` with Java. If all are the same and `accept` is set,
/// writes the fixture of the quick check.
pub(crate) fn check(accept: bool) -> Result<bool, String> {
    let library = pack::library()?;
    let row = |fields: Vec<String>| {
        let (text, rest) = fields.split_first().ok_or("an empty row")?;
        Ok((text.clone(), java(rest)))
    };
    let rows = reference::rows(&reference::oracle("odd-boards.tsv"))?;
    let rows = rows.into_iter().map(row).collect::<Result<Vec<(String, Java)>, String>>()?;
    let passed = suite::run(
        "boards-odd",
        &rows,
        |(text, _)| text.clone(),
        |(text, java)| match (build(text, &library), java) {
            (Err(_), Err(_)) => Ok(()),
            (Ok(_), Err(why)) => Err(format!("built, but {why}")),
            (Err(problem), Ok(_)) => Err(format!("not built: {problem}")),
            (Ok(ours), Ok(java)) => match differences(&digests(&ours), java)[..] {
                [] => Ok(()),
                ref wrong => Err(format!("differs in {}", wrong.join(", "))),
            },
        },
    )?;
    println!("refused by both: {}", rows.iter().filter(|(_, java)| java.is_err()).count());
    if accept && passed {
        write_fixture(&rows)?;
    }
    Ok(passed)
}

fn fixture() -> PathBuf {
    reference::root().join("fixtures/odd-boards.tsv")
}

fn write_fixture(rows: &[(String, Java)]) -> Result<(), String> {
    let mut text = String::from(
        "# Random equipment, with Java's digest. Written by: ludii check boards odd accept\n",
    );
    for (equipment, java) in rows.iter().take(QUICK) {
        let digest = java.as_ref().map_or(REFUSED.to_owned(), combined);
        text += &format!("{equipment}\t{digest}\n");
    }
    fs::write(fixture(), text).map_err(|e| e.to_string())
}

/// Compares the accepted boards, without Java.
pub(crate) fn quick() -> Result<bool, String> {
    let library = pack::library()?;
    let row = |fields: Vec<String>| match <[String; 2]>::try_from(fields) {
        Ok(row) => Ok(row),
        Err(fields) => Err(format!("a row of {} fields", fields.len())),
    };
    let rows = reference::rows(&fixture())?.into_iter().map(row);
    let rows = rows.collect::<Result<Vec<_>, String>>()?;
    suite::run(
        "boards-odd-quick",
        &rows,
        |[text, _]| text.clone(),
        |[text, digest]| {
            let ours = build(text, &library).map_or(REFUSED.to_owned(), |e| combined(&digests(&e)));
            if ours == *digest { Ok(()) } else { Err(format!("is now {ours}")) }
        },
    )
}

/// Writes our full dump of some equipment, to set beside the one of `boards.sh text`.
pub(crate) fn write_one(text: &str, file: &str) -> Result<bool, String> {
    write(&build(text, &pack::library()?)?, file)
}
