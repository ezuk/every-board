//! What a file says, once it has been read: players, board, pieces, opening and options.

use std::collections::BTreeMap;
use std::fmt;

use ludii_app::scene::borrowed_pictures;
use ludii_core::board::Relation;
use ludii_core::budget::Budget;
use ludii_core::equipment::{ComponentKind, ContainerKind};
use ludii_core::error::Error;
use ludii_core::game::{Flags, Game};
use ludii_core::language::Call;
use ludii_core::rules::Mode;
use ludii_core::site::SiteType;
use serde::Serialize;

use crate::names::Names;
use crate::playing::{Playing, dice};
use crate::position::{self, Pieces};
use crate::reading::Read;

/// A summary of a game, to compare with the rulebook.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Meaning {
    /// Its name.
    pub name: String,
    /// What the players are called, the first one first.
    pub players: Vec<String>,
    /// How they take turns.
    pub turns: &'static str,
    /// The boards, one for each game of a match.
    pub boards: Vec<Board>,
    /// Hands and other places beside the board, with how many places they have.
    pub beside: Vec<(String, usize)>,
    /// The pieces, with the player who owns them.
    pub pieces: Vec<Piece>,
    /// Where they are at the start.
    pub opening: Vec<Pieces>,
    /// The player who moves first, if one does.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first: Option<String>,
    /// The phases, if there are several.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub phases: Vec<String>,
    /// What else there is to it, such as dice or scores.
    pub uses: Vec<&'static str>,
    /// What can be chosen before the game.
    pub options: Vec<Heading>,
    /// The rulesets, with the options they stand for.
    pub rulesets: Vec<(String, Vec<String>)>,
}

/// A board.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Board {
    /// How the file describes it.
    pub shape: String,
    /// The kind of place that the rules mean if they do not say: cells, points or lines.
    pub kind: &'static str,
    /// How many of those there are.
    pub places: usize,
    /// How many cells, points and lines there are.
    pub all: [usize; 3],
    /// Where neighbours lie.
    pub ways: Ways,
    /// Every place of the usual kind.
    pub sites: Vec<Site>,
    /// The other kinds of places that the rules speak of.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub others: Vec<Other>,
}

/// Places of another kind than the rules of a game mean if they do not say.
#[derive(Clone, Debug, Serialize)]
pub struct Other {
    /// Cells, points or lines.
    pub kind: &'static str,
    /// All of them, with the kind in front of their names.
    pub sites: Vec<Site>,
}

/// The directions that lead from some place of a board to a neighbour.
#[derive(Clone, Debug, Serialize)]
pub struct Ways {
    /// Across a side, or along a line from point to point.
    pub orthogonal: Vec<&'static str>,
    /// Across a corner.
    pub diagonal: Vec<&'static str>,
    /// What a rule means that names no direction.
    pub adjacent: Vec<&'static str>,
}

/// A place on a board.
#[derive(Clone, Debug, Serialize)]
pub struct Site {
    /// What it is called.
    pub name: String,
    /// Its number.
    pub number: usize,
    /// How far right it is, from 0 to 1.
    pub x: f64,
    /// How far up it is, from 0 to 1.
    pub y: f64,
}

/// A kind of piece.
#[derive(Clone, Debug, Serialize)]
pub struct Piece {
    /// What the rules call it.
    pub name: String,
    /// The number of its owner, or 0.
    pub owner: i32,
    /// Such as piece, die or tile.
    pub kind: &'static str,
    /// The picture it gets, if that has another name than the piece, or `none` if its name is written
    /// on it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub picture: Option<String>,
}

/// Alternatives to choose from.
#[derive(Clone, Debug, Serialize)]
pub struct Heading {
    /// What they are about.
    pub heading: String,
    /// The alternatives.
    pub items: Vec<String>,
    /// The number of the one that is taken without a choice, from 0.
    pub usual: usize,
}

/// Sums a game up.
pub fn meaning(read: &Read, budget: &Budget) -> Result<Meaning, Error> {
    let loaded = &read.loaded;
    let opening = Playing::start(loaded, dice(1), budget)?;
    let (names, game) = (opening.names(), opening.game());
    let players = i32::try_from(crate::playing::players(loaded)).unwrap_or(0);
    let mut borrowed: BTreeMap<usize, Option<String>> =
        borrowed_pictures(game, &loaded.looks[0]).into_iter().collect();
    let components = names.components().iter().enumerate().skip(1);
    let pieces = components.map(|(number, piece)| Piece {
        name: piece.name.clone(),
        owner: if piece.owner <= players { piece.owner } else { 0 },
        kind: match piece.kind {
            ComponentKind::Piece if piece.is_large() => "large piece",
            ComponentKind::Piece => "piece",
            ComponentKind::Die { .. } => "die",
            ComponentKind::Card(_) => "card",
            ComponentKind::Tile { .. } => "tile",
            ComponentKind::Domino(..) => "domino",
        },
        picture: match piece.kind {
            ComponentKind::Piece if !piece.is_large() => {
                borrowed.remove(&number).map(|found| found.unwrap_or_else(|| "none".to_owned()))
            }
            _ => None,
        },
    });
    let phases = if game.phases.len() > 1 {
        game.phases.iter().map(|phase| phase.name.to_string()).collect()
    } else {
        vec![]
    };
    let menu = &loaded.menu;
    Ok(Meaning {
        name: loaded.name.clone(),
        players: (1..=players).map(|player| names.player(player)).collect(),
        turns: match game.mode {
            _ if loaded.game.has_rounds() => "a match of several games",
            Mode::Simultaneous => "all players move at the same time",
            Mode::Simulation => "nobody moves, the game runs by itself",
            Mode::Alternating if players == 1 => "one player",
            Mode::Alternating => "players move in turn",
        },
        boards: loaded.game.games().map(|game| board(game, read)).collect(),
        beside: beside(names),
        pieces: pieces.collect(),
        opening: position::by_piece(names, opening.trial.play()),
        first: opening.movers().first().filter(|_| players > 1).map(|&player| names.player(player)),
        phases,
        uses: uses(game),
        options: menu
            .options
            .iter()
            .map(|group| Heading {
                heading: group.heading.clone(),
                items: group.items.iter().map(|item| item.label.clone()).collect(),
                usual: group.default,
            })
            .collect(),
        rulesets: menu
            .rulesets
            .iter()
            .map(|ruleset| (ruleset.name.clone(), ruleset.options.clone()))
            .collect(),
    })
}

fn board(game: &Game, read: &Read) -> Board {
    let topology = &game.equipment.board.topology;
    let kind = game.default_site;
    let names = Names { words: ludii_app::words::Words { game, look: &read.loaded.looks[0] } };
    let others = [
        (SiteType::Cell, Flags::CELL),
        (SiteType::Vertex, Flags::VERTEX),
        (SiteType::Edge, Flags::EDGE),
    ];
    let others = others.into_iter().filter(|&(other, flag)| other != kind && game.flags.has(flag));
    let others = others.map(|(other, _)| Other { kind: plural(other), sites: sites(names, other) });
    let ways = |relation| {
        let ways = topology.directions(kind, relation).iter();
        ways.map(|way| way.direction().name()).collect()
    };
    Board {
        shape: shape(read),
        kind: plural(kind),
        places: topology.elements(kind).len(),
        all: [topology.cells.len(), topology.vertices.len(), topology.edges.len()],
        ways: Ways {
            orthogonal: ways(Relation::Orthogonal),
            diagonal: ways(Relation::Diagonal),
            adjacent: ways(Relation::Adjacent),
        },
        sites: sites(names, kind),
        others: others.collect(),
    }
}

fn plural(kind: SiteType) -> &'static str {
    match kind {
        SiteType::Cell => "cells",
        SiteType::Vertex => "points",
        SiteType::Edge => "lines",
    }
}

/// All places of one kind.
fn sites(names: Names<'_>, kind: SiteType) -> Vec<Site> {
    let elements = names.words.game.equipment.board.topology.elements(kind);
    let bounds = |along: fn(&ludii_core::board::Element) -> f64| {
        let low = elements.iter().map(along).fold(f64::INFINITY, f64::min);
        let high = elements.iter().map(along).fold(f64::NEG_INFINITY, f64::max);
        (low, (high - low).max(1e-9))
    };
    let (left, width) = bounds(|element| element.centre.x);
    let (bottom, height) = bounds(|element| element.centre.y);
    let round = |value: f64| (value * 1000.0).round() / 1000.0;
    let sites = elements.iter().enumerate().map(|(number, element)| Site {
        name: names.place(ludii_core::play::Place::new(kind, i32::try_from(number).unwrap_or(0))),
        number,
        x: round((element.centre.x - left) / width),
        y: round((element.centre.y - bottom) / height),
    });
    sites.collect()
}

/// How the file describes the board.
fn shape(read: &Read) -> String {
    let is_board = |call: &&Call| call.path().contains("container.board");
    let items = read.call.peek("equipment").call().map(|equipment| equipment.peek("items"));
    let board = items.and_then(|items| items.calls().find(is_board));
    let text = read.text.game.as_str();
    let words = |board: &Call| {
        let text = &text[board.span.start as usize..board.span.end as usize];
        let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
        if line.chars().count() > 160 {
            line.chars().take(160).collect::<String>() + " ..."
        } else {
            line
        }
    };
    board.map_or_else(String::new, words)
}

fn beside(names: Names<'_>) -> Vec<(String, usize)> {
    let containers = &names.words.game.equipment.containers;
    let named = containers.iter().skip(1).map(|container| {
        let what = match container.kind {
            ContainerKind::Dice { .. } => "dice".to_owned(),
            ContainerKind::Deck => "deck".to_owned(),
            _ if container.owner > 0 => format!("hand{}", container.owner),
            _ => "hand".to_owned(),
        };
        (what, container.sites)
    });
    named.collect()
}

/// What a game needs besides pieces that move on a board.
fn uses(game: &Game) -> Vec<&'static str> {
    let features = game.layout.features();
    let has = |flag: Flags| game.flags.has(flag);
    let all = [
        (!features.dice_hands.is_empty(), "dice"),
        (features.dice_hands.is_empty() && game.random, "chance"),
        (has(Flags::HIDDEN), "hidden pieces"),
        (has(Flags::SCORE), "scores"),
        (game.layout.is_stacking(), "stacks"),
        (has(Flags::COUNT) && !game.layout.is_stacking(), "several pieces that count as one"),
        (has(Flags::CARD), "cards"),
        (has(Flags::DOMINOES), "dominoes"),
        (has(Flags::LARGE_PIECE), "pieces that cover several places"),
        (has(Flags::ROTATION), "pieces that are turned"),
        (has(Flags::TRACK), "tracks"),
        (has(Flags::BET), "bets"),
        (has(Flags::VOTE), "votes"),
        (has(Flags::TEAM), "teams"),
        (has(Flags::PUZZLE), "a puzzle to deduce"),
        (has(Flags::BOARDLESS), "a board that grows"),
        (has(Flags::MOVE_AGAIN), "turns with several moves"),
        (game.meta.swap, "the right to swap sides after the first move"),
        (game.meta.no_repeat.is_some(), "a ban on repeated positions"),
    ];
    all.into_iter().filter(|(used, _)| *used).map(|(_, what)| what).collect()
}

impl Board {
    /// Which place has the first number, and which the last.
    fn numbering(&self) -> String {
        match (self.sites.first(), self.sites.last()) {
            (Some(first), Some(last)) => {
                format!(
                    "numbered from {} ({}) to {} ({})",
                    first.number, first.name, last.number, last.name
                )
            }
            _ => "without places".to_owned(),
        }
    }
}

/// The names of places as they lie on the board, from the top row down.
fn rows(sites: &[Site]) -> Vec<Vec<&str>> {
    let mut rows: Vec<(f64, Vec<&Site>)> = vec![];
    for site in sites {
        match rows.iter_mut().find(|(y, _)| (y - site.y).abs() < 0.004) {
            Some((_, row)) => row.push(site),
            None => rows.push((site.y, vec![site])),
        }
    }
    rows.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (_, row) in &mut rows {
        row.sort_by(|a, b| a.x.total_cmp(&b.x));
    }
    let names = rows.into_iter().map(|(_, row)| row.into_iter().map(|site| &*site.name));
    names.map(Iterator::collect).collect()
}

impl fmt::Display for Ways {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let list = |ways: &[&str]| if ways.is_empty() { "none".to_owned() } else { ways.join(" ") };
        write!(
            f,
            "Orthogonal is {}; Diagonal is {}",
            list(&self.orthogonal),
            list(&self.diagonal)
        )?;
        let both = self.orthogonal.len() + self.diagonal.len();
        let unsaid = match self.adjacent.len() {
            count if count == both && !self.diagonal.is_empty() => "both".to_owned(),
            _ if self.adjacent == self.orthogonal => "Orthogonal".to_owned(),
            _ => list(&self.adjacent),
        };
        write!(f, "; no direction means {unsaid}")
    }
}

impl fmt::Display for Meaning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        /// The most places whose names are listed.
        const LISTED: usize = 150;
        let list = |items: &[String]| items.join(", ");
        writeln!(f, "name      {}", self.name)?;
        let players = self.players.iter().enumerate().map(|(n, name)| format!("P{} {name}", n + 1));
        let players: Vec<String> = players.collect();
        let first = self.first.as_ref().map_or(String::new(), |name| format!("; {name} begins"));
        writeln!(f, "players   {} ({}{first})", list(&players), self.turns)?;
        for board in &self.boards {
            writeln!(f, "board     {}", board.shape)?;
            let [cells, points, lines] = board.all;
            writeln!(
                f,
                "          pieces go on its {} {}; it has {cells} cells, {points} points, {lines} \
                 lines",
                board.places, board.kind
            )?;
            if board.places <= LISTED && board.kind != "lines" {
                for row in rows(&board.sites) {
                    writeln!(f, "          {}", row.join(" "))?;
                }
            }
            writeln!(f, "          {}", board.numbering())?;
            writeln!(f, "          {}", board.ways)?;
            for Other { kind, sites } in &board.others {
                let example = sites.first().map_or("", |site| &*site.name);
                let count = sites.len();
                writeln!(
                    f,
                    "          the rules also speak of its {count} {kind}, such as {example}"
                )?;
                if count <= LISTED && *kind != "lines" {
                    for row in rows(sites) {
                        let plain =
                            |name: &str| name.split_once(':').map_or(name, |(_, n)| n).to_owned();
                        let row: Vec<String> = row.into_iter().map(plain).collect();
                        writeln!(f, "          {}", row.join(" "))?;
                    }
                }
            }
        }
        for (name, places) in &self.beside {
            writeln!(
                f,
                "beside    {name}, with {places} place{}",
                if *places == 1 { "" } else { "s" }
            )?;
        }
        let kind = |piece: &Piece| match piece.kind {
            "piece" => piece.name.clone(),
            kind => format!("{} ({kind})", piece.name),
        };
        for owner in 0..=self.players.len() {
            let own = self.pieces.iter().filter(|p| usize::try_from(p.owner) == Ok(owner));
            let own: Vec<String> = own.map(kind).collect();
            if !own.is_empty() {
                let whose = if owner == 0 { "nobody's".to_owned() } else { format!("P{owner}") };
                writeln!(f, "pieces    {whose}: {}", list(&own))?;
            }
        }
        let drawn = self.pieces.iter().filter_map(|piece| {
            Some(match piece.picture.as_deref()? {
                "none" => format!("{} with its name on it", piece.name),
                picture => format!("{} as \"{picture}\"", piece.name),
            })
        });
        let drawn: Vec<String> = drawn.collect();
        if !drawn.is_empty() {
            writeln!(f, "drawn     {}", list(&drawn))?;
        }
        match self.opening.iter().filter(|kind| !kind.places.is_empty()).collect::<Vec<_>>()[..] {
            [] => writeln!(f, "opening   empty")?,
            ref kinds => kinds.iter().try_for_each(|kind| {
                writeln!(f, "opening   {} on {}", kind.piece, kind.places.join(" "))
            })?,
        }
        if !self.phases.is_empty() {
            writeln!(f, "phases    {}", list(&self.phases))?;
        }
        if !self.uses.is_empty() {
            writeln!(f, "uses      {}", self.uses.join(", "))?;
        }
        for group in &self.options {
            let items = group.items.iter().enumerate().map(|(index, item)| {
                if index == group.usual { format!("{item} (usual)") } else { item.clone() }
            });
            writeln!(f, "option    {}: {}", group.heading, items.collect::<Vec<_>>().join(", "))?;
        }
        for (name, options) in &self.rulesets {
            writeln!(f, "ruleset   {name}: {}", list(options))?;
        }
        Ok(())
    }
}
