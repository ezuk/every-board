//! Command-line checks for the engine against the Java reference.

mod art;
mod author;
mod chance;
mod check_author;
mod check_back;
mod check_boards;
mod check_choices;
mod check_examples;
mod check_flags;
mod check_language;
mod check_pages;
mod check_pieces;
mod check_properties;
mod check_rules;
mod check_scenes;
mod check_state;
mod check_storage;
mod check_text;
mod check_traces;
mod checklist;
mod computer;
mod digest;
mod display;
mod draw;
mod endings;
mod inventory;
mod json;
mod pack;
mod paint;
mod position;
mod recording;
mod reference;
mod replay;
mod report;
mod score;
mod speed;
mod suite;
mod tests;
mod touch;
mod trace;
mod tree;

use std::path::Path;
use std::process::ExitCode;

use ludii_core::play::notation;

const USAGE: &str = "\
For authors of games, described in docs/AUTHOR-TOOL.md:
       ludii try|read|describe|expand|moves|picture|test|compare|rule|help
For work on the engine:
       ludii check tree|text|notation|language|rules|state|storage|pieces|pages
       ludii check language choices [<part of a name>...]
       ludii check flags [<folder with games and features.tsv>]
       ludii check choices [<part of a name>...]
       ludii check author [arguments [accept] | positions | <part of a name>...]
       ludii check boards [accept | quick | dump <game> <choice> <file>]
       ludii check boards odd [accept | dump <equipment> <file>]
       ludii check computer [<part of a name>...]
       ludii check back [<part of a name>...]
       ludii check examples [try <texts.json> <results.json> | usage <file>]
       ludii check properties [<part of a name>...]
       ludii check scenes [accept]
       ludii check traces [<file or folder> [<results>]]
       ludii duel core|<game> [games] [work]
       ludii check storage <folder>
       ludii score [accept | games <part of a name>...]
       ludii display [<part of a name>...]
       ludii endings find <folder> <seconds> <round> <part of a name>...
       ludii endings solved <folder> <seconds> <part of a name|choice>...
       ludii endings again <folder>
       ludii endings keep <folder>
       ludii endings whole <game> <most positions> <folder>
       ludii check endings [<part of a name>...]
       ludii show <game> <recording> <turn>
       ludii draw <game> <recording> <turn> <file.svg> [coordinates] [labels] [unseen] [<site>...]
       ludii draw saved <save> <file.svg> [coordinates] [labels] [unseen] [<site>...]
       ludii draw openings <folder> [<part of a name>...]
       ludii draw moments <folder> <game>...
       ludii paint write <folder> [all | <part of a name>...]
       ludii paint check <folder> <folder of an app>
       ludii paint sample [accept]
       ludii pack <folder>
       ludii tests <folder> [<part of a name>...]
       ludii tests records <folder> [<folder of records>]
       ludii tests check <folder> <report> [--break digest|touch|drawing]
       ludii tests count <folder> <report>
       ludii tests same <report> <report>
       ludii tests join <report> [--stopped] <report of a device>...
       ludii shorten <trace> <file>
       ludii report [<folder with more results>...]
       ludii speed [<game>...]
       ludii inventory|checklist|opponents [accept]
       ludii art";

/// Where `ludii art` puts the pictures of pieces.
const ART: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../crates/ludii-app/src/scene/art.bin");

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    if author::is_one(&args) {
        return author::run(&args).unwrap_or_else(|problem| {
            eprintln!("{problem}");
            ExitCode::from(2)
        });
    }
    let passed = match args[..] {
        ["check", "tree"] => check_tree(),
        ["check", "computer", ref wanted @ ..] => computer::check(wanted),
        ["report", ref folders @ ..] => report::run(folders),
        ["opponents"] => computer::list(false),
        ["opponents", "accept"] => computer::list(true),
        ["duel", game] => computer::duel(game, "", ""),
        ["duel", game, games] => computer::duel(game, games, ""),
        ["duel", game, games, work] => computer::duel(game, games, work),
        ["check", "notation"] => check_notation(),
        ["score"] => score::run(false),
        ["display", ref wanted @ ..] => display::survey(wanted),
        ["endings", "find", out, seconds, round, ref wanted @ ..] => {
            endings::find(out, seconds, round, wanted)
        }
        ["endings", "solved", out, seconds, ref wanted @ ..] => {
            endings::solved(out, seconds, wanted)
        }
        ["endings", "again", out] => endings::again(out),
        ["endings", "keep", folder] => endings::keep(folder),
        ["endings", "whole", game, most, out] => endings::whole(game, most, out),
        ["check", "endings", ref wanted @ ..] => endings::check(wanted),
        ["score", "accept"] => score::run(true),
        ["score", "games", ref wanted @ ..] => score::some(wanted),
        ["show", game, recording, turn] => match (recording.parse(), turn.parse()) {
            (Ok(recording), Ok(turn)) => score::show(game, recording, turn),
            _ => Err(USAGE.into()),
        },
        ["draw", "openings", folder, ref wanted @ ..] => draw::openings(folder, wanted),
        ["draw", "saved", save, file, ref extras @ ..] => draw::saved(save, file, extras),
        ["draw", "moments", folder, ref games @ ..] => draw::moments(folder, games),
        ["draw", game, recording, turn, file, ref extras @ ..] => {
            match (recording.parse(), turn.parse()) {
                (Ok(recording), Ok(turn)) => draw::draw(game, recording, turn, file, extras),
                _ => Err(USAGE.into()),
            }
        }
        ["shorten", from, to] => digest::shorten(from, to),
        ["speed", ref wanted @ ..] => speed::run(wanted),
        ["inventory"] => inventory::run(false),
        ["inventory", "accept"] => inventory::run(true),
        ["checklist"] => checklist::run(false),
        ["checklist", "accept"] => checklist::run(true),
        ["paint", "write", folder, ref wanted @ ..] => paint::write(folder, wanted),
        ["paint", "check", folder, painted] => paint::check(folder, painted),
        ["paint", "sample"] => paint::sample(false),
        ["paint", "sample", "accept"] => paint::sample(true),
        ["pack", folder] => pack::write(folder),
        ["tests", "check", folder, report] => tests::check(folder, report, None),
        ["tests", "check", folder, report, "--break", fault] => match tests::Break::named(fault) {
            Some(fault) => tests::check(folder, report, Some(fault)),
            None => Err(USAGE.into()),
        },
        ["tests", "check", ..] => Err(USAGE.into()),
        ["tests", "count", folder, report] => tests::tally(folder, report),
        ["tests", "same", one, other] => tests::same(one, other),
        ["tests", "count", ..] => Err(USAGE.into()),
        ["tests", "join", report, "--stopped", ref parts @ ..] => tests::join(report, true, parts),
        ["tests", "join", report, ref parts @ ..] => tests::join(report, false, parts),
        ["tests", "join"] => Err(USAGE.into()),
        ["tests", "records", folder] => tests::records(folder, None),
        ["tests", "records", folder, from] => tests::records(folder, Some(from)),
        ["tests", folder, ref wanted @ ..] => tests::write(folder, wanted),
        ["art"] => art::write(ART),
        ["check", "back", ref wanted @ ..] => check_back::run(wanted),
        ["check", "language"] => check_language::check(),
        ["check", "language", "choices", ref wanted @ ..] => check_language::check_choices(wanted),
        ["check", "pages"] => check_pages::run(),
        ["check", "flags"] => check_flags::run(None),
        ["check", "flags", folder] => check_flags::run(Some(Path::new(folder))),
        ["check", "text"] => check_text::run(),
        ["check", "author", "arguments"] => check_author::arguments(false),
        ["check", "author", "arguments", "accept"] => check_author::arguments(true),
        ["check", "author", "positions"] => check_author::positions(),
        ["check", "author", ref wanted @ ..] => check_author::run(wanted),
        ["check", "choices", ref wanted @ ..] => check_choices::run(wanted),
        ["check", "properties", ref wanted @ ..] => check_properties::run(wanted),
        ["check", "examples"] => check_examples::run(),
        ["check", "examples", "try", from, to] => check_examples::attempt(from, to),
        ["check", "examples", "usage", file] => check_examples::usage(file),
        ["check", "storage"] => check_storage::run(),
        ["check", "storage", folder] => check_storage::run_in(folder),
        ["check", "rules"] => check_rules::run(),
        ["check", "traces"] => check_traces::run(None, None),
        ["check", "traces", folder] => check_traces::run(Some(folder), None),
        ["check", "traces", folder, results] => check_traces::run(Some(folder), Some(results)),
        ["check", "boards"] => check_boards::check(),
        ["check", "scenes"] => check_scenes::run(false),
        ["check", "scenes", "accept"] => check_scenes::run(true),
        ["check", "pieces"] => check_pieces::check(),
        ["check", "boards", "accept"] => check_boards::accept(),
        ["check", "boards", "quick"] => check_boards::quick(),
        ["check", "boards", "dump", game, choice, file] => {
            check_boards::write_one(game, choice, file)
        }
        ["check", "boards", "odd"] => check_boards::odd::check(false),
        ["check", "boards", "odd", "accept"] => check_boards::odd::check(true),
        ["check", "boards", "odd", "dump", equipment, file] => {
            check_boards::odd::write_one(equipment, file)
        }
        ["check", "state"] => check_state::run(),
        _ => Err(USAGE.into()),
    };
    match passed {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(problem) => {
            eprintln!("{problem}");
            ExitCode::from(2)
        }
    }
}

/// Reads and rewrites every call tree from Java, to prove that the reader and writer lose nothing.
fn check_tree() -> Result<bool, String> {
    let games = reference::games()?;
    suite::run("tree", &games, Clone::clone, |game| {
        let text = reference::read(&reference::oracle(&format!("calls/{game}.txt")))?;
        for java in text.lines().filter(|line| *line != "-") {
            let ours = tree::write(&tree::read(java)?);
            if ours != java {
                return Err(suite::difference(&ours, java));
            }
        }
        Ok(())
    })
}

/// Reads and rewrites every move of every recording.
fn check_notation() -> Result<bool, String> {
    let games = reference::games()?;
    let paths: Vec<_> = games.iter().flat_map(|game| recording::paths(game)).collect();
    suite::run(
        "notation",
        &paths,
        |path| path.display().to_string(),
        |path| {
            let text = reference::read(path)?;
            let moves = text.lines().filter_map(|line| line.trim_end().strip_prefix("Move="));
            let recording = recording::load(path)?;
            for (java, m) in moves.zip(&recording.moves) {
                let ours = notation::write_move(m);
                if ours != java {
                    return Err(suite::difference(&ours, java));
                }
            }
            Ok(())
        },
    )
}
