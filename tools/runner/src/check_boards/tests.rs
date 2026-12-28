//! A changed value of any kind has to be noticed.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use ludii_core::board::{Board, Element};
use ludii_core::equipment::Equipment;
use ludii_core::site::SiteType;

use ludii_app::testing::boards::{SECTIONS, combined, digests, section};

use super::{Key, build, differences};
use crate::{pack, reference};

/// Games that together have every kind of line in the dump.
const GAMES: [(&str, &str); 7] = [
    ("board/space/line/Tic-Tac-Toe", "default"),
    ("board/race/escape/Backgammon", "default"),
    ("board/war/replacement/checkmate/chess/Chess", "default"),
    ("board/space/blocking/Domineering", "default"),
    ("dominoes/Block", "default"),
    ("board/space/connection/Trax", "default"),
    ("board/sow/other/Pic", "default"),
];

fn samples() -> Vec<Equipment> {
    let library = pack::library().unwrap();
    GAMES.iter().map(|(game, choice)| build(&Key::new(game, choice), &library).unwrap()).collect()
}

/// What sort of line this is, without its numbers and names.
fn kind(line: &str) -> String {
    let fields: Vec<&str> = line.split('\t').collect();
    let number = |n: usize| fields.get(n).is_some_and(|f| f.parse::<usize>().is_ok());
    let at = |n: usize| fields.get(n).copied().unwrap_or_default();
    let section = at(0);
    let rest = match section {
        "size" if number(2) => "count".to_owned(),
        "size" => at(1).to_owned(),
        "cells" | "vertices" | "edges" | "neighbours" | "components" => String::new(),
        "directions" if at(1) == "total" => "total".to_owned(),
        "directions" if at(2) == "-" => "board".to_owned(),
        "directions" => "site".to_owned(),
        "regions" => at(2).to_owned(),
        "distances" | "reach" if at(3) == "=" => "=".to_owned(),
        "distances" if number(3) => "from".to_owned(),
        "distances" if ["corners", "sides", "centre"].contains(&at(2)) => at(2).to_owned(),
        "reach" => "list".to_owned(),
        "steps" if ["all", "to"].contains(&at(3)) => at(3).to_owned(),
        "steps" => "direction".to_owned(),
        "radials" if number(3) => "radial".to_owned(),
        "radials" => at(3).to_owned(),
        "tracks" if at(1) == "owned" || at(2) == "elem" => {
            if at(1) == "owned" { "owned" } else { "elem" }.to_owned()
        }
        "containers" if number(1) && number(3) => "element".to_owned(),
        "containers" if number(1) => "container".to_owned(),
        "containers" => at(1).to_owned(),
        _ => String::new(),
    };
    format!("{section} {rest}").trim_end().to_owned()
}

/// Every kind of line that the dump has. `steps to` lines only come from a few round boards, and
/// Java never fills its lists of diagonals.
const KINDS: &str = "size count,size numEdges,size defaultSite,size graph,size duplicateCoordinates,\
    cells,vertices,edges,neighbours,directions board,directions site,directions total,\
    regions corners,regions cornersConvex,regions cornersConcave,regions major,regions minor,\
    regions outer,regions perimeter,regions inner,regions interlayer,regions top,regions bottom,\
    regions left,regions right,regions centre,regions axial,regions horizontal,regions vertical,\
    regions angled,regions slash,regions slosh,regions rows,regions columns,regions layers,\
    regions phases,regions sides,distances corners,distances sides,distances centre,distances =,\
    distances from,reach =,reach list,steps all,steps direction,radials radial,radials in,\
    radials distinct,tracks,tracks elem,tracks owned,components,containers container,\
    containers element,containers total,containers containerId,containers offset";

#[test]
fn a_changed_value_in_any_line_is_noticed() {
    let mut seen = BTreeSet::new();
    for equipment in samples() {
        let java = digests(&equipment);
        for name in SECTIONS {
            let text = section(&equipment, name);
            let lines: Vec<&str> = text.lines().collect();
            for (n, line) in lines.iter().enumerate() {
                if !seen.insert(kind(line)) {
                    continue;
                }
                for field in 0..line.split('\t').count() {
                    let mut fields: Vec<String> = line.split('\t').map(str::to_owned).collect();
                    fields[field] += "9";
                    let mut changed: Vec<String> = lines.iter().map(|&l| l.to_owned()).collect();
                    changed[n] = fields.join("\t");
                    let mut ours = java.clone();
                    let text = changed.join("\n") + "\n";
                    ours.insert(name.to_owned(), reference::digest(text.as_bytes()));
                    assert_eq!(differences(&ours, &java), [name], "{line}");
                    assert_ne!(combined(&ours), combined(&java), "{line}");
                }
            }
        }
    }
    let missing: Vec<&str> = KINDS.split(',').filter(|kind| !seen.contains(*kind)).collect();
    assert!(missing.is_empty(), "no sample has {missing:?}");
}

#[test]
fn a_section_that_java_has_and_we_do_not_is_noticed() {
    let equipment = &samples()[0];
    let ours = digests(equipment);
    let mut java = ours.clone();
    java.insert("unknown".to_owned(), "0".to_owned());
    assert_eq!(differences(&ours, &java), ["unknown"]);
    java = ours.clone();
    java.remove("reach");
    assert_eq!(differences(&ours, &java), ["reach"]);
}

type Change = fn(&mut Equipment);

fn board(equipment: &mut Equipment) -> &mut Board {
    Arc::make_mut(&mut equipment.board)
}

fn cell(equipment: &mut Equipment) -> &mut Element {
    &mut board(equipment).topology.cells[0]
}

/// One change to every value that the engine keeps openly, with the section that shows it.
const CHANGES: &[(&str, Change)] = &[
    ("size", |e| board(e).dim.push(1)),
    ("size", |e| board(e).default_site = SiteType::Edge),
    ("size", |e| board(e).duplicate_coordinates[0] ^= true),
    ("cells", |e| cell(e).centre.x += 1e-9),
    ("cells", |e| cell(e).centre.y += 1e-9),
    ("cells", |e| cell(e).centre.z += 1e-9),
    ("cells", |e| cell(e).label.push('x')),
    ("cells", |e| cell(e).row += 1),
    ("cells", |e| cell(e).column += 1),
    ("cells", |e| cell(e).layer += 1),
    ("cells", |e| cell(e).properties ^= 1 << 3),
    ("cells", |e| cell(e).phase += 1),
    ("cells", |e| cell(e).cells.push(1)),
    ("cells", |e| cell(e).edges.push(1)),
    ("cells", |e| cell(e).vertices.push(1)),
    ("vertices", |e| board(e).topology.vertices[0].row += 1),
    ("edges", |e| board(e).topology.edges[0].column += 1),
    ("edges", |e| board(e).topology.edges[0].crosses.push(1)),
    ("tracks", |e| board(e).tracks[0].name.push('x')),
    ("tracks", |e| board(e).tracks[0].owner += 1),
    ("tracks", |e| board(e).tracks[0].looped ^= true),
    ("tracks", |e| board(e).tracks[0].directed ^= true),
    ("tracks", |e| board(e).tracks[0].crosses_itself ^= true),
    ("tracks", |e| board(e).tracks[0].stops[0].site += 1),
    ("tracks", |e| board(e).tracks[0].stops[0].previous += 1),
    ("tracks", |e| board(e).tracks[0].stops[0].previous_index += 1),
    ("tracks", |e| board(e).tracks[0].stops[0].next += 1),
    ("tracks", |e| board(e).tracks[0].stops[0].next_index += 1),
    ("tracks", |e| board(e).tracks[0].stops[0].bump += 1),
    ("components", |e| e.components[1].name.push('x')),
    ("components", |e| e.components[1].owner += 1),
    ("components", |e| e.components[1].value += 1),
    ("components", |e| e.components[1].max_state += 1),
    ("components", |e| e.components[1].max_count += 1),
    ("components", |e| e.components[1].max_value += 1),
    ("containers", |e| e.containers[1].name.push('x')),
    ("containers", |e| e.containers[1].sites += 1),
    ("containers", |e| e.containers[1].first_site += 1),
    ("containers", |e| e.containers[1].owner += 1),
    ("containers", |e| e.containers[1].cells[0].x += 1e-9),
    ("containers", |e| e.container_of[0] += 1),
    ("containers", |e| e.offset[0] += 1),
];

#[test]
fn a_changed_value_of_the_engine_is_noticed() {
    // Backgammon has a track, dice and hands.
    let equipment = samples().swap_remove(1);
    let java: BTreeMap<String, String> = digests(&equipment);
    for (n, (name, change)) in CHANGES.iter().enumerate() {
        let mut changed = equipment.clone();
        change(&mut changed);
        assert!(differences(&digests(&changed), &java).contains(name), "change {n} in {name}");
    }
}
