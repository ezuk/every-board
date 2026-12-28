//! Compares what each game needs with Java's list in `target/oracle/features.tsv`, or in a folder with
//! games of its own.

use std::collections::BTreeMap;
use std::path::Path;

use ludii_core::text::Source;

use crate::pack;
use crate::reference;

pub(crate) fn run(folder: Option<&Path>) -> Result<bool, String> {
    let library = pack::library()?;
    let listed = match folder {
        Some(folder) => folder.join("features.tsv"),
        None => reference::oracle("features.tsv"),
    };
    let (mut right, mut wrong) = (0, 0);
    let mut differences: BTreeMap<String, (usize, String)> = BTreeMap::new();
    for row in reference::rows(&listed)? {
        let [game, choice, fields @ ..] = &row[..] else { continue };
        if folder.is_some() && fields.first().is_some_and(|field| field == "FAIL") {
            continue;
        }
        let wanted = fields.iter().find_map(|field| field.strip_prefix("flags=")).unwrap_or("");
        let choose = |menu: &_| pack::selection(menu, choice);
        let loaded = match folder {
            Some(folder) => {
                let text = reference::read(&folder.join(format!("{game}.lud")))?;
                pack::load_text(Source { name: game, text: &text }, choose, &library)?
            }
            None => pack::load_first(game, choose, &library)?,
        };
        let built = pack::build(&loaded).map_err(|error| format!("{game} ({choice}): {error}"))?;
        let flags: Vec<&str> = built.flags.names().collect();
        let wanted: Vec<&str> = wanted.split(',').filter(|name| !name.is_empty()).collect();
        let missing = wanted.iter().filter(|name| !flags.contains(name)).map(|n| format!("-{n}"));
        let extra = flags.iter().filter(|name| !wanted.contains(name)).map(|n| format!("+{n}"));
        let mut same = true;
        for difference in missing.chain(extra) {
            same = false;
            let entry = differences.entry(difference).or_insert_with(|| (0, String::new()));
            entry.0 += 1;
            if entry.0 <= 4 {
                entry.1 += &format!(" {game} ({choice});");
            }
        }
        *(if same { &mut right } else { &mut wrong }) += 1;
    }
    println!("{right} right, {wrong} wrong");
    for (difference, (count, games)) in &differences {
        println!("{count:6}  {difference}:{games}");
    }
    Ok(wrong == 0)
}
