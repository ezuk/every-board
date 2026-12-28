//! Our side of the text that `tools/oracle/Boards.java` writes, one section at a time.

use std::fmt::Write;

use ludii_core::board::{Area, Board, Goal, Line, Pivot, Relation, Step};
use ludii_core::budget::Budget;
use ludii_core::direction::{Direction, Facing};
use ludii_core::equipment::{ComponentKind, ContainerKind, Equipment};
use ludii_core::site::SiteType;

/// The sections of the dump, in order. All of them are compared.
pub const SECTIONS: [&str; 14] = [
    "size",
    "cells",
    "vertices",
    "edges",
    "neighbours",
    "directions",
    "regions",
    "distances",
    "reach",
    "steps",
    "radials",
    "tracks",
    "components",
    "containers",
];

/// Rewrites the shortest digits of `value` as the correctly rounded ones when both read back.
///
/// Rust and Java choose differently when the value is exactly between two candidates.
fn nearest(shortest: String, value: f64) -> String {
    let (digits, exponent) = shortest.split_at(shortest.find('E').unwrap_or(shortest.len()));
    let fraction = digits.split_once('.').map_or(0, |(_, fraction)| fraction.len());
    let rounded = if exponent.is_empty() {
        format!("{value:.fraction$}")
    } else {
        format!("{value:.fraction$E}")
    };
    if rounded.parse() == Ok(value) { rounded } else { shortest }
}

/// A number as Java's `Double.toString` writes it.
fn number(value: f64) -> String {
    if value == 0.0 || (1e-3..1e7).contains(&value.abs()) {
        return nearest(format!("{value:?}"), value);
    }
    let text = nearest(format!("{value:E}"), value);
    match text.split_once('E') {
        Some((digits, exponent)) if !digits.contains('.') => format!("{digits}.0E{exponent}"),
        _ => text,
    }
}

/// Values joined by commas, or `-` when there are none. Distance tables make most of the dump out of
/// these, so it writes into one string.
fn list<T: std::fmt::Display>(items: impl IntoIterator<Item = T>) -> String {
    let mut out = String::new();
    for item in items {
        if !out.is_empty() {
            out.push(',');
        }
        // Writing to a string cannot fail.
        let _ = write!(out, "{item}");
    }
    if out.is_empty() { "-".to_owned() } else { out }
}

fn or_dash(value: Option<impl ToString>) -> String {
    value.map_or_else(|| "-".to_owned(), |v| v.to_string())
}

/// One section of the dump, in the form of `Boards.java`.
pub fn section(equipment: &Equipment, name: &str) -> String {
    let board = &*equipment.board;
    let mut out = String::new();
    // Writing to a string cannot fail.
    let _ = match name {
        "size" => size(board, &mut out),
        "cells" => elements(board, SiteType::Cell, &mut out),
        "vertices" => elements(board, SiteType::Vertex, &mut out),
        "edges" => elements(board, SiteType::Edge, &mut out),
        "neighbours" => neighbours(board, &mut out),
        "directions" => directions(board, &mut out),
        "regions" => regions(board, &mut out),
        "distances" => distances(board, &mut out),
        "reach" => reach(board, &mut out),
        "steps" => steps(board, &mut out),
        "radials" => radials(board, &mut out),
        "tracks" => tracks(equipment, &mut out),
        "components" => components(equipment, &mut out),
        _ => containers(equipment, &mut out),
    };
    out
}

fn size(board: &Board, out: &mut String) -> std::fmt::Result {
    for kind in SiteType::ALL {
        writeln!(out, "size\t{}\t{}", kind.name(), board.topology.elements(kind).len())?;
    }
    let sides = board.sides_per_cell().map_or_else(|| "-1".to_owned(), |n| n.to_string());
    writeln!(out, "size\tnumEdges\t{sides}")?;
    writeln!(out, "size\tdefaultSite\t{}", board.default_site.name())?;
    let style = board.graph.style;
    writeln!(
        out,
        "size\tgraph\t{}\t{}\t{}",
        or_dash(style.basis.map(|b| b.name())),
        or_dash(style.shape.map(|s| s.name())),
        list(&board.dim),
    )?;
    for kind in SiteType::ALL {
        let duplicate = u8::from(board.duplicate_coordinates[kind.index()]);
        writeln!(out, "size\tduplicateCoordinates\t{}\t{duplicate}", kind.name())?;
    }
    Ok(())
}

fn elements(board: &Board, kind: SiteType, out: &mut String) -> std::fmt::Result {
    let graph = &board.graph;
    let title = match kind {
        SiteType::Vertex => "vertices",
        SiteType::Edge => "edges",
        SiteType::Cell => "cells",
    };
    for (id, e) in board.topology.elements(kind).iter().enumerate() {
        let style = match kind {
            SiteType::Vertex => graph.vertices[id].style,
            SiteType::Edge => graph.edges[id].style,
            SiteType::Cell => graph.faces[id].style,
        };
        write!(
            out,
            "{title}\t{id}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t0\t{}\t{}\t{}\t{}\t{}",
            number(e.centre.x),
            number(e.centre.y),
            number(e.centre.z),
            e.label,
            e.row,
            e.column,
            e.layer,
            e.properties as i64,
            e.phase,
            or_dash(style.basis.map(|b| b.name())),
            or_dash(style.shape.map(|s| s.name())),
            list(&e.cells),
            list(&e.edges),
            list(&e.vertices),
        )?;
        match kind {
            SiteType::Vertex => {
                write!(out, "\t{}", or_dash(graph.vertices[id].pivot.map(Pivot::id)))?
            }
            SiteType::Edge => {
                for tangent in graph.edges[id].tangents {
                    let text = tangent.map(|t| format!("{},{}", number(t.x), number(t.y)));
                    write!(out, "\t{}", or_dash(text))?;
                }
                write!(out, "\t{}", list(&e.crosses))?;
            }
            SiteType::Cell => {}
        }
        out.push('\n');
    }
    Ok(())
}

fn neighbours(board: &Board, out: &mut String) -> std::fmt::Result {
    use Relation::{Adjacent, All, Diagonal, OffDiagonal, Orthogonal};
    for kind in SiteType::ALL {
        for site in 0..board.topology.elements(kind).len() as i32 {
            write!(out, "neighbours\t{}\t{site}", kind.name())?;
            for relation in [Orthogonal, Diagonal, OffDiagonal, Adjacent, All] {
                write!(out, "\t{}", list(board.topology.neighbours(kind, site, relation)))?;
            }
            out.push('\n');
        }
    }
    Ok(())
}

fn facings(found: &[Facing]) -> String {
    list(found.iter().map(|facing| facing.direction().name()))
}

fn directions(board: &Board, out: &mut String) -> std::fmt::Result {
    use Relation::{Adjacent, All, Diagonal, OffDiagonal, Orthogonal};
    let topology = &board.topology;
    for kind in SiteType::ALL {
        let relations = [All, Orthogonal, Diagonal, Adjacent, OffDiagonal];
        write!(out, "directions\t{}\t-", kind.name())?;
        for relation in relations {
            write!(out, "\t{}", facings(topology.directions(kind, relation)))?;
        }
        out.push('\n');
        for site in 0..topology.elements(kind).len() as i32 {
            write!(out, "directions\t{}\t{site}", kind.name())?;
            for relation in relations {
                write!(out, "\t{}", facings(topology.directions_at(kind, site, relation)))?;
            }
            out.push('\n');
        }
    }
    let used = Direction::EVERY.iter().filter(|&&d| topology.uses(d));
    writeln!(out, "directions\ttotal\t{}", list(used.map(|d| d.name())))
}

const AREAS: [(&str, Area); 20] = [
    ("corners", Area::Corners),
    ("cornersConvex", Area::CornersConvex),
    ("cornersConcave", Area::CornersConcave),
    ("major", Area::Major),
    ("minor", Area::Minor),
    ("outer", Area::Outer),
    ("perimeter", Area::Perimeter),
    ("inner", Area::Inner),
    ("interlayer", Area::Interlayer),
    ("top", Area::Top),
    ("bottom", Area::Bottom),
    ("left", Area::Left),
    ("right", Area::Right),
    ("centre", Area::Centre),
    ("axial", Area::Axial),
    ("horizontal", Area::Horizontal),
    ("vertical", Area::Vertical),
    ("angled", Area::Angled),
    ("slash", Area::Slash),
    ("slosh", Area::Slosh),
];

const COMPASS: [&str; 16] = [
    "N", "NNE", "NE", "ENE", "E", "ESE", "SE", "SSE", "S", "SSW", "SW", "WSW", "W", "WNW", "NW",
    "NNW",
];

fn regions(board: &Board, out: &mut String) -> std::fmt::Result {
    let topology = &board.topology;
    for kind in SiteType::ALL {
        for (name, area) in AREAS {
            let sites = list(topology.area(kind, area));
            writeln!(out, "regions\t{}\t{name}\t{sites}", kind.name())?;
        }
        let lines = [
            ("rows", Line::Rows),
            ("columns", Line::Columns),
            ("layers", Line::Layers),
            ("phases", Line::Phases),
        ];
        for (name, line) in lines {
            for (n, sites) in topology.lines(kind, line).iter().enumerate() {
                writeln!(out, "regions\t{}\t{name}\t{n}\t{}", kind.name(), list(sites))?;
            }
        }
        for name in COMPASS {
            let facing = Direction::from_name(name).and_then(Facing::new);
            let area = facing.and_then(Area::side);
            let sites = list(area.map_or(&[][..], |area| topology.area(kind, area)));
            writeln!(out, "regions\t{}\tsides\t{name}\t{sites}", kind.name())?;
        }
    }
    Ok(())
}

const RELATIONS: [(&str, Relation); 5] = [
    ("Adjacent", Relation::Adjacent),
    ("All", Relation::All),
    ("Diagonal", Relation::Diagonal),
    ("Off", Relation::OffDiagonal),
    ("Orthogonal", Relation::Orthogonal),
];

/// The first relation that gives every site the same neighbours as relation `n`, if not itself.
fn same_neighbours(board: &Board, kind: SiteType, n: usize) -> Option<&'static str> {
    let topology = &board.topology;
    let sites = topology.elements(kind).len() as i32;
    let found = RELATIONS[..n].iter().find(|(_, earlier)| {
        (0..sites).all(|site| {
            topology.neighbours(kind, site, *earlier)
                == topology.neighbours(kind, site, RELATIONS[n].1)
        })
    });
    found.map(|(name, _)| *name)
}

fn distances(board: &Board, out: &mut String) -> std::fmt::Result {
    let topology = &board.topology;
    let budget = Budget::unlimited();
    for kind in SiteType::ALL {
        let goals = [("corners", Goal::Corners), ("sides", Goal::Sides), ("centre", Goal::Centre)];
        for (name, goal) in goals {
            let found = topology.distances_to(kind, goal);
            let found = if found.is_empty() { "null".to_owned() } else { list(found) };
            writeln!(out, "distances\t{}\t{name}\t{found}", kind.name())?;
        }
        for (n, (name, relation)) in RELATIONS.iter().enumerate() {
            if let Some(earlier) = same_neighbours(board, kind, n) {
                writeln!(out, "distances\t{}\t{name}\t=\t{earlier}", kind.name())?;
                continue;
            }
            for site in 0..topology.elements(kind).len() as i32 {
                let found = list(topology.distances(kind, site, *relation, &budget));
                writeln!(out, "distances\t{}\t{name}\t{site}\t{found}", kind.name())?;
            }
        }
    }
    Ok(())
}

fn reach(board: &Board, out: &mut String) -> std::fmt::Result {
    let topology = &board.topology;
    let budget = Budget::unlimited();
    for kind in SiteType::ALL {
        for (n, (name, relation)) in RELATIONS.iter().enumerate() {
            if let Some(earlier) = same_neighbours(board, kind, n) {
                writeln!(out, "reach\t{}\t{name}\t=\t{earlier}", kind.name())?;
                continue;
            }
            let sites = 0..topology.elements(kind).len() as i32;
            let found = list(sites.map(|site| topology.furthest(kind, site, *relation, &budget)));
            writeln!(out, "reach\t{}\t{name}\t{found}", kind.name())?;
        }
    }
    Ok(())
}

fn reference_to(step: &Step) -> String {
    format!("{}{}", &step.kind().name()[..1], step.to())
}

fn targets<'a>(found: impl Iterator<Item = &'a Step>) -> String {
    list(found.map(reference_to))
}

fn steps(board: &Board, out: &mut String) -> std::fmt::Result {
    let topology = &board.topology;
    for kind in SiteType::ALL {
        for site in 0..topology.elements(kind).len() as i32 {
            let all = topology.steps(kind, site);
            let start = format!("steps\t{}\t{site}", kind.name());
            let full = all.iter().map(|step| {
                let directions: Vec<&str> = step.directions().map(Direction::name).collect();
                format!("{}:{}", reference_to(step), directions.join("+"))
            });
            writeln!(out, "{start}\tall\t{}", list(full))?;
            for &d in Direction::EVERY {
                if all.iter().any(|s| s.goes(d)) {
                    writeln!(
                        out,
                        "{start}\t{}\t{}",
                        d.name(),
                        targets(all.iter().filter(|s| s.goes(d)))
                    )?;
                }
            }
            for to in SiteType::ALL {
                for &d in Direction::EVERY {
                    let typed: Vec<i32> = topology.step(kind, site, to, d).collect();
                    let filtered = all.iter().filter(|s| s.goes(d) && s.kind() == to);
                    if !typed.iter().copied().eq(filtered.map(|s| s.to())) {
                        let letter = &to.name()[..1];
                        let typed = list(typed.iter().map(|t| format!("{letter}{t}")));
                        writeln!(out, "{start}\tto\t{}\t{}\t{typed}", to.name(), d.name())?;
                    }
                }
            }
        }
    }
    Ok(())
}

fn radials(board: &Board, out: &mut String) -> std::fmt::Result {
    let topology = &board.topology;
    for kind in SiteType::ALL {
        for site in 0..topology.elements(kind).len() as i32 {
            let start = format!("radials\t{}\t{site}", kind.name());
            for (n, radial) in topology.all_radials(kind, site).enumerate() {
                let opposite = radial.opposite().map(|other| other.number());
                writeln!(
                    out,
                    "{start}\t{n}\t{}\t{}\t{}",
                    radial.direction().name(),
                    list(radial.sites()),
                    or_dash(opposite),
                )?;
            }
            for (name, distinct) in [("in", false), ("distinct", true)] {
                for &d in Direction::EVERY {
                    let found: Vec<usize> = if distinct {
                        topology.distinct_radials(kind, site, d).map(|r| r.number()).collect()
                    } else {
                        topology.radials(kind, site, d).map(|r| r.number()).collect()
                    };
                    if !found.is_empty() {
                        writeln!(out, "{start}\t{name}\t{}\t{}", d.name(), list(found))?;
                    }
                }
            }
        }
    }
    Ok(())
}

fn tracks(equipment: &Equipment, out: &mut String) -> std::fmt::Result {
    let tracks = &equipment.board.tracks;
    for (k, track) in tracks.iter().enumerate() {
        writeln!(
            out,
            "tracks\t{k}\t{}\t{}\t{}\t{}\t{}\t{k}",
            track.name,
            track.owner,
            u8::from(track.looped),
            u8::from(track.directed),
            u8::from(track.crosses_itself),
        )?;
        for (j, stop) in track.stops.iter().enumerate() {
            writeln!(
                out,
                "tracks\t{k}\telem\t{j}\t{}\t{}\t{}\t{}\t{}\t{}",
                stop.site,
                stop.previous,
                stop.previous_index,
                stop.next,
                stop.next_index,
                stop.bump,
            )?;
        }
    }
    if !tracks.is_empty() {
        for player in 0..=equipment.players + 1 {
            let owned = (0..).zip(tracks).filter(|(_, track)| track.owner == player);
            writeln!(out, "tracks\towned\t{player}\t{}", list(owned.map(|(k, _): (usize, _)| k)))?;
        }
    }
    Ok(())
}

fn components(equipment: &Equipment, out: &mut String) -> std::fmt::Result {
    let flag = |value: bool| u8::from(value);
    for (index, c) in equipment.components.iter().enumerate().skip(1) {
        let (mut die, mut card, mut tile, mut domino) = (None, None, None, None);
        let class = match &c.kind {
            ComponentKind::Piece => "Piece",
            ComponentKind::Die { faces, count } => {
                die = Some((faces, *count));
                "Die"
            }
            ComponentKind::Card(found) => {
                card = Some(*found);
                "Card"
            }
            ComponentKind::Tile { sides, slots_per_side, slots, paths } => {
                tile = Some((*sides, *slots_per_side, slots.as_deref(), paths.as_deref()));
                "Tile"
            }
            ComponentKind::Domino(low, high) => {
                tile = Some((4, None, None, None));
                domino = Some((*low, *high));
                "Domino"
            }
        };
        let walks = c.walks.as_ref().map(|walks| {
            list(
                walks
                    .iter()
                    .map(|walk| walk.iter().map(|turn| format!("{turn:?}")).collect::<String>()),
            )
        });
        let terminus_count = match &c.kind {
            ComponentKind::Tile { slots_per_side, .. } => {
                slots_per_side.map_or_else(|| "-".to_owned(), |n| n.to_string())
            }
            _ => "-1".to_owned(),
        };
        let paths =
            tile.and_then(|tile| tile.3).map(|paths| {
                list(paths.iter().map(|p| {
                    format!("{}:{}:{}:{}:{}", p.from, p.from_slot, p.to, p.to_slot, p.colour)
                }))
            });
        let fields = [
            index.to_string(),
            c.name.clone(),
            or_dash(c.short_name.as_ref()),
            class.to_owned(),
            c.owner.to_string(),
            c.role.to_string(),
            or_dash(c.facing.map(|facing| facing.direction().name())),
            c.value.to_string(),
            domino.map_or(-1, |d| d.1).to_string(),
            c.max_state.to_string(),
            c.max_count.to_string(),
            c.max_value.to_string(),
            or_dash(walks),
            c.bias.as_ref().map_or_else(|| "-".to_owned(), list),
            flag(c.is_large()).to_string(),
            flag(die.is_some()).to_string(),
            die.map_or_else(|| "-".to_owned(), |d| list(d.0)),
            die.map_or(-1, |d| d.1).to_string(),
            flag(card.is_some()).to_string(),
            card.map_or(-1, |c| c.rank).to_string(),
            card.map_or(-1, |c| c.suit).to_string(),
            card.map_or(-1, |c| c.trump_rank).to_string(),
            card.map_or(-1, |c| c.trump_value).to_string(),
            or_dash(card.map(|c| c.face)),
            flag(tile.is_some()).to_string(),
            tile.map_or(-1, |t| t.0).to_string(),
            terminus_count,
            tile.and_then(|t| t.2).map_or_else(|| "-".to_owned(), list),
            flag(domino.is_some()).to_string(),
            flag(domino.is_some_and(|d| d.0 == d.1)).to_string(),
            or_dash(paths),
            or_dash(c.flips.map(|(a, b)| format!("{a},{b}"))),
        ];
        writeln!(out, "components\t{}", fields.join("\t"))?;
    }
    Ok(())
}

fn containers(equipment: &Equipment, out: &mut String) -> std::fmt::Result {
    let board = &equipment.board;
    for (n, c) in equipment.containers.iter().enumerate() {
        let class = match c.kind {
            ContainerKind::Board => board.kind.name(),
            ContainerKind::Hand => "Hand",
            ContainerKind::Dice { .. } => "Dice",
            ContainerKind::Deck => "Deck",
        };
        let counts = match c.kind {
            ContainerKind::Board => {
                let count = |kind| board.topology.elements(kind).len();
                [count(SiteType::Cell), count(SiteType::Vertex), count(SiteType::Edge)]
            }
            _ => [c.cells.len(), 0, 0],
        };
        writeln!(
            out,
            "containers\t{n}\t{}\t{class}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            c.name,
            c.sites,
            c.first_site,
            c.default_site.name(),
            c.owner,
            c.role,
            counts[0],
            counts[1],
            counts[2],
        )?;
        for (place, at) in c.cells.iter().enumerate() {
            writeln!(
                out,
                "containers\t{n}\tCell\t{place}\t{}\t{}\t{}\t0.0",
                c.first_site + place,
                number(at.x),
                number(at.y),
            )?;
        }
    }
    writeln!(out, "containers\ttotal\t{}", equipment.total_default_sites())?;
    writeln!(out, "containers\tcontainerId\t{}", list(&equipment.container_of))?;
    writeln!(out, "containers\toffset\t{}", list(&equipment.offset))
}
