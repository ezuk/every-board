//! Finds out whether two files play the same game.
//!
//! Both are played side by side. At every turn each legal move of one file has to have a move in the
//! other that leads to the same position, with the same player to move and the same result. What the
//! files call things, how they number places and how they are written does not matter.
//!
//! What is compared is what players see: the pieces on the board and in hands, whose turn it is and
//! who has won. What only the rules remember, such as the state of a piece, shows sooner or later in
//! the moves.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt;
use std::hash::{DefaultHasher, Hash, Hasher};

use ludii_app::chance::Dice;
use ludii_app::load::Loaded;
use ludii_core::board::{Element, Point, Topology};
use ludii_core::budget::{Budget, CancelFlag};
use ludii_core::error::{Error, ErrorKind};
use ludii_core::game::{Flags, Game};
use ludii_core::maths;
use ludii_core::play::{Ending, Move, Place};
use ludii_core::site::SiteType;
use serde::Serialize;

use crate::names::{Names, ends};
use crate::playing::{Playing, dice, players};
use crate::position::{self, Item, answers, is_puzzle, items};
use crate::puzzle;

/// How to compare.
#[derive(Clone, Debug)]
pub struct Settings {
    /// How many games to play.
    pub games: usize,
    /// Decides all chance.
    pub seed: u64,
    /// The work that all of it may take.
    pub work: u64,
    /// Pieces of the first file with those of the second that stand for them.
    pub pieces: Vec<(String, String)>,
    /// Places of the first file with those of the second that stand for them.
    pub places: Vec<(String, String)>,
    /// The players of the second file, in the order of those of the first. Empty if they are the same.
    pub players: Vec<i32>,
    /// Whether to leave out what is in hands.
    pub ignore_hands: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            games: 20,
            seed: 1,
            work: 1_500_000_000,
            pieces: vec![],
            places: vec![],
            players: vec![],
            ignore_hands: false,
        }
    }
}

/// What came of a comparison.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Comparison {
    /// What came out of it.
    pub verdict: Verdict,
    /// Whether no difference was found.
    pub same: bool,
    /// How many games were played side by side.
    pub games: usize,
    /// How many of them came to an end.
    pub finished: usize,
    /// How many turns were compared.
    pub turns: usize,
    /// How many legal moves were compared.
    pub moves: usize,
    /// How the places of the boards were matched.
    pub board: String,
    /// Which pieces stand for each other, if their names differ.
    pub pieces: Vec<(String, String)>,
    /// The first difference.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub difference: Option<Difference>,
    /// What else there is to know about it.
    pub notes: Vec<String>,
}

/// What a comparison found out.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Verdict {
    /// Some games were played to their end without a difference.
    Same,
    /// There is a difference.
    Different,
    /// No difference was found, but no game came to its end either.
    Unknown,
}

/// What kind of difference it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// The number of players, or how they take turns.
    Players,
    /// The boards do not have the same places.
    Board,
    /// Pieces stand elsewhere.
    Position,
    /// Another player is to move.
    Turn,
    /// Something is possible in one file only.
    Moves,
    /// One game is over and the other is not, or they have different results.
    Result,
    /// The final scores.
    Score,
    /// Chance works in different ways.
    Chance,
}

/// The first moment at which two files differ.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Difference {
    /// What kind of difference it is.
    pub kind: Kind,
    /// What it is, in words.
    pub message: String,
    /// The number of the game, from 1, or 0 if no game was needed to see it.
    pub game: usize,
    /// The moves that led there, as the first file has them.
    pub moves: Vec<String>,
    /// What can be done only in the first file.
    pub only_first: Vec<String>,
    /// What can be done only in the second file.
    pub only_second: Vec<String>,
    /// The pieces at that moment, as the first file has them.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub position: String,
    /// The pieces in the second file, if they differ.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub other_position: String,
}

/// A place of one kind, by number.
type Site = (SiteType, i32);

/// How the places of the first file lie on the board of the second.
#[derive(Clone, Debug)]
struct Overlay {
    sites: HashMap<Site, Site>,
    how: String,
}

/// One thing in a position, in the names of the second file. A place in a hand stands for the whole
/// hand, and a piece that has no partner yet for any other of its owner.
type Thing = (i32, i32, i32, i32, i32);

/// What the players see after a move.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Seen {
    position: u64,
    movers: Vec<i32>,
    result: Option<Vec<i32>>,
}

/// Which pieces, places and players stand for each other.
struct Pairing<'a> {
    first: &'a Game,
    second: &'a Game,
    overlay: &'a Overlay,
    /// For each piece of the first file that of the second, or 0.
    pieces: Vec<i32>,
    /// For each player of the first file that of the second. Nobody comes first.
    players: Vec<i32>,
    hands: bool,
    values: bool,
    rotations: bool,
}

/// How far one way to match the boards got.
struct Run {
    games: usize,
    finished: usize,
    turns: usize,
    moves: usize,
    difference: Option<Difference>,
    pieces: Vec<i32>,
    picked_differently: Option<(String, String)>,
    ran_out: bool,
    /// Why the rules could not be carried out, if that ended it.
    failed: Option<String>,
    /// The games that stopped where chance could not be made the same in both files.
    unlucky: usize,
}

/// A way to go on from a position: the numbers of the moves to choose one after the other.
type Way = Vec<usize>;
/// Ways of both files that lead to the same, and whether they end the game.
type Ways = Vec<(Way, Way, bool)>;

/// Plays two files side by side.
pub fn compare(first: &Loaded, second: &Loaded, settings: &Settings) -> Result<Comparison, String> {
    let budget = Budget::new(settings.work, CancelFlag::new());
    let start = |loaded| Playing::start(loaded, dice(settings.seed), &budget);
    let a = start(first).map_err(|e| format!("the first file: {e}"))?;
    let b = start(second).map_err(|e| format!("the second file: {e}"))?;
    let nothing = |difference: Option<Difference>, board: &str| Comparison {
        verdict: if difference.is_none() { Verdict::Unknown } else { Verdict::Different },
        same: false,
        games: 0,
        finished: 0,
        turns: 0,
        moves: 0,
        board: board.to_owned(),
        pieces: vec![],
        difference,
        notes: vec![],
    };
    if let Some(message) = different_setup(first, second, &a, &b) {
        return Ok(nothing(Some(Difference::before(Kind::Players, message)), ""));
    }
    let overlays = overlays(&a, &b, settings)?;
    if overlays.is_empty() {
        let places = |playing: &Playing<'_>| {
            let game = playing.game();
            let board = &game.equipment.board.topology;
            format!("{} {}", board.elements(game.default_site).len(), kind_name(game.default_site))
        };
        let message = format!(
            "The boards cannot be laid on each other: pieces go on {} in the first file and on {} \
             in the second",
            places(&a),
            places(&b)
        );
        return Ok(nothing(Some(Difference::before(Kind::Board, message)), ""));
    }
    let mut best: Option<(Run, usize)> = None;
    for (index, overlay) in overlays.iter().enumerate() {
        let mut pairing = Pairing::new(&a, &b, overlay, settings)?;
        let run = pairing.run(&a, &b, settings, &budget);
        let is_same = run.difference.is_none();
        if best.as_ref().is_none_or(|(best, _)| is_same || run.reached() > best.reached()) {
            best = Some((run, index));
        }
        if is_same || budget.is_spent() {
            break;
        }
    }
    let (run, index) = best.ok_or("nothing was compared")?;
    let overlay = &overlays[index];
    let names = (a.names(), b.names());
    let renamed = run.pieces.iter().enumerate().filter(|(_, partner)| **partner > 0);
    let renamed = renamed.map(|(piece, &partner)| {
        (names.0.piece(i32::try_from(piece).unwrap_or(0)), names.1.piece(partner))
    });
    let verdict = match (&run.difference, run.finished) {
        (Some(_), _) => Verdict::Different,
        (None, 0) => Verdict::Unknown,
        (None, _) => Verdict::Same,
    };
    Ok(Comparison {
        verdict,
        same: verdict == Verdict::Same,
        games: run.games,
        finished: run.finished,
        turns: run.turns,
        moves: run.moves,
        board: overlay.how.clone(),
        pieces: renamed.filter(|(first, second)| first != second).collect(),
        notes: notes(&a, &b, &run, settings),
        difference: run.difference,
    })
}

/// What differs before a single move is made.
fn different_setup(
    first: &Loaded,
    second: &Loaded,
    a: &Playing<'_>,
    b: &Playing<'_>,
) -> Option<String> {
    let counts = (players(first), players(second));
    if counts.0 != counts.1 {
        return Some(format!(
            "The first file is for {} players and the second for {}",
            counts.0, counts.1
        ));
    }
    if a.is_together() != b.is_together() {
        let which = if a.is_together() { "first" } else { "second" };
        return Some(format!("Only in the {which} file do all players move at the same time"));
    }
    if first.game.has_rounds() || second.game.has_rounds() {
        return Some("Matches of several games cannot be compared, only the games".to_owned());
    }
    is_puzzle(a.game())
        .ne(&is_puzzle(b.game()))
        .then(|| "Only one of the files is a puzzle whose places get values".to_owned())
}

fn kind_name(kind: SiteType) -> &'static str {
    match kind {
        SiteType::Cell => "cells",
        SiteType::Vertex => "points",
        SiteType::Edge => "lines",
    }
}

/// What was not compared, or is written in another way without being a difference.
fn notes(a: &Playing<'_>, b: &Playing<'_>, run: &Run, settings: &Settings) -> Vec<String> {
    let mut notes = vec![];
    let games = (a.game(), b.game());
    let hands = |game: &Game| game.equipment.containers.iter().any(|c| c.owner > 0);
    match (hands(games.0), hands(games.1)) {
        _ if settings.ignore_hands => notes.push("What is in hands was not compared.".to_owned()),
        (true, false) => notes.push(
            "Only the first file keeps pieces in hands. What is in them was not compared.".into(),
        ),
        (false, true) => notes.push(
            "Only the second file keeps pieces in hands. What is in them was not compared.".into(),
        ),
        _ => {}
    }
    for (flag, what) in [
        (Flags::HIDDEN, "hides something from players"),
        (Flags::SCORE, "counts scores"),
        (Flags::ROTATION, "turns pieces"),
    ] {
        let which = match (games.0.flags.has(flag), games.1.flags.has(flag)) {
            (true, false) => "first",
            (false, true) => "second",
            _ => continue,
        };
        notes.push(format!("Only the {which} file {what}. That was not compared."));
    }
    if let Some((first, second)) = &run.picked_differently {
        notes.push(format!(
            "The same thing is picked in different ways, such as {first} in the first file and \
             {second} in the second. That is no difference in the rules."
        ));
    }
    if run.unlucky > 0 {
        notes.push(format!(
            "In {} of the games chance decided so much, as in a shuffled deck, that it could not be \
             made the same in both files. They were compared up to there.",
            run.unlucky
        ));
    }
    if let Some(why) = &run.failed {
        notes.push(format!(
            "The comparison stopped because the rules cannot be carried out: {why}."
        ));
    }
    if run.ran_out {
        notes.push(
            "The comparison stopped because it had done all the work it may do. Allow more with \
             --work."
                .to_owned(),
        );
    }
    notes
}

impl Difference {
    fn before(kind: Kind, message: String) -> Self {
        Self {
            kind,
            message,
            game: 0,
            moves: vec![],
            only_first: vec![],
            only_second: vec![],
            position: String::new(),
            other_position: String::new(),
        }
    }
}

impl Run {
    /// How far it got, to choose between ways to match the boards.
    fn reached(&self) -> (bool, usize) {
        (self.difference.is_none(), self.turns)
    }
}

/// The ways in which the first board can lie on the second one, the likeliest first.
fn overlays(a: &Playing<'_>, b: &Playing<'_>, settings: &Settings) -> Result<Vec<Overlay>, String> {
    let (first, second) = (a.game(), b.game());
    let kinds = (first.default_site, second.default_site);
    let boards = (&first.equipment.board.topology, &second.equipment.board.topology);
    let elements = (boards.0.elements(kinds.0), boards.1.elements(kinds.1));
    let mut given = HashMap::new();
    for (one, other) in &settings.places {
        let from = a.names().find(one)?;
        let to = b.names().find(other)?;
        given.insert((from.kind, from.site), (to.kind, to.site));
    }
    if given.len() >= elements.0.len() {
        return Ok(vec![Overlay { sites: given, how: "as given".to_owned() }]);
    }
    if elements.0.len() != elements.1.len() || elements.0.is_empty() {
        return Ok(vec![]);
    }
    let mut found: Vec<Overlay> = vec![];
    let mut add = |overlay: Option<Overlay>| {
        if let Some(overlay) = overlay
            && given.iter().all(|(from, to)| overlay.sites.get(from) == Some(to))
            && !found.iter().any(|other| other.sites == overlay.sites)
        {
            found.push(overlay);
        }
    };
    add(by_coordinates(a, b));
    add(by_number(a, b));
    for stretched in [false, true] {
        let points = |elements: &[Element]| {
            levelled(elements.iter().map(|element| element.centre).collect(), stretched)
        };
        let (from, to) = (points(elements.0), points(elements.1));
        for mirrored in [false, true] {
            for turn in 0..12 {
                // A board that was stretched can only be turned by a quarter.
                if stretched && turn % 3 != 0 {
                    continue;
                }
                add(laid(a, b, (&from, &to), mirrored, turn));
            }
        }
    }
    Ok(found)
}

/// Whether the places of one kind have the same numbers on both boards.
fn are_alike(a: &Playing<'_>, b: &Playing<'_>, kind: SiteType) -> bool {
    let (one, other) = (&a.game().equipment.board.topology, &b.game().equipment.board.topology);
    let (one, other) = (one.elements(kind), other.elements(kind));
    let near = |(a, b): (&Element, &Element)| {
        (a.centre.x - b.centre.x).abs() + (a.centre.y - b.centre.y).abs() < 1e-3
            && a.vertices == b.vertices
    };
    one.len() == other.len() && one.iter().zip(other).all(near)
}

/// Matches places that have the same number, if the boards are the same.
fn by_number(a: &Playing<'_>, b: &Playing<'_>) -> Option<Overlay> {
    let kinds = [SiteType::Cell, SiteType::Vertex, SiteType::Edge];
    if a.game().default_site != b.game().default_site
        || !kinds.iter().all(|&kind| are_alike(a, b, kind))
    {
        return None;
    }
    let board = &a.game().equipment.board.topology;
    let places = kinds.iter().flat_map(|&kind| {
        (0..).zip(board.elements(kind)).map(move |(site, _)| ((kind, site), (kind, site)))
    });
    Some(Overlay { sites: places.collect(), how: "by number".to_owned() })
}

/// Matches places that have the same coordinate.
fn by_coordinates(a: &Playing<'_>, b: &Playing<'_>) -> Option<Overlay> {
    let kinds = (a.game().default_site, b.game().default_site);
    let count = a.game().equipment.board.topology.elements(kinds.0).len();
    let mut sites = HashMap::new();
    for site in 0..i32::try_from(count).ok()? {
        let name = a.names().place(Place::new(kinds.0, site));
        if name.contains('#') {
            return None;
        }
        let to = b.names().find(&name).ok()?;
        sites.insert((kinds.0, site), (to.kind, to.site));
    }
    let mut overlay = Overlay { sites, how: "by coordinates".to_owned() };
    // The other kinds of places go along if the boards are the same.
    for kind in [SiteType::Cell, SiteType::Vertex, SiteType::Edge] {
        if kind != kinds.0 && kind != kinds.1 && are_alike(a, b, kind) {
            let count = a.game().equipment.board.topology.elements(kind).len();
            let numbers = 0..i32::try_from(count).ok()?;
            overlay.sites.extend(numbers.map(|site| ((kind, site), (kind, site))));
        }
    }
    Some(overlay)
}

/// What brings a board to the middle and to size one: how far to move it, and by how much to divide.
struct Level {
    middle: (f64, f64),
    size: (f64, f64),
}

fn levelled(points: Vec<Point>, stretched: bool) -> Level {
    let count = points.len().max(1) as f64;
    if stretched {
        let bounds = |along: fn(&Point) -> f64| {
            let low = points.iter().map(along).fold(f64::INFINITY, f64::min);
            let high = points.iter().map(along).fold(f64::NEG_INFINITY, f64::max);
            (f64::midpoint(low, high), ((high - low) / 2.0).max(1e-9))
        };
        let (x, y) = (bounds(|p| p.x), bounds(|p| p.y));
        return Level { middle: (x.0, y.0), size: (x.1, y.1) };
    }
    let middle = (
        points.iter().map(|p| p.x).sum::<f64>() / count,
        points.iter().map(|p| p.y).sum::<f64>() / count,
    );
    let squares = points.iter().map(|p| (p.x - middle.0).powi(2) + (p.y - middle.1).powi(2));
    let size = (squares.sum::<f64>() / count).sqrt().max(1e-9);
    Level { middle, size: (size, size) }
}

/// Lays the first board on the second one, mirrored or not and turned by some twelfths, if every
/// place finds a partner.
fn laid(
    a: &Playing<'_>,
    b: &Playing<'_>,
    (from, to): (&Level, &Level),
    mirrored: bool,
    turn: u32,
) -> Option<Overlay> {
    /// How far apart partners can be, when the board is about one in size.
    const NEAR: f64 = 0.02;
    let angle = f64::from(turn) * std::f64::consts::PI / 6.0;
    let (sin, cos) = (maths::sin(angle), maths::cos(angle));
    let turned = |x: f64, y: f64| {
        let x = if mirrored { -x } else { x };
        (x * cos - y * sin, x * sin + y * cos)
    };
    let grid = |x: f64, y: f64| ((x / NEAR).round() as i64, (y / NEAR).round() as i64);
    let boards = (&a.game().equipment.board.topology, &b.game().equipment.board.topology);
    let kinds = (a.game().default_site, b.game().default_site);
    let mut sites = HashMap::new();
    let pairs = [
        (kinds.0, kinds.1),
        (SiteType::Cell, SiteType::Cell),
        (SiteType::Vertex, SiteType::Vertex),
        (SiteType::Edge, SiteType::Edge),
    ];
    for (index, (one, other)) in pairs.into_iter().enumerate() {
        if index > 0 && (one == kinds.0 || other == kinds.1) {
            continue;
        }
        // Places of the same kind that lie on top of each other differ in shape.
        let shape = |board: &Topology, element: &Element, level: &Level, is_first: bool| {
            let mut spread = [0.0; 3];
            for &corner in element.vertices.iter().filter(|_| one == other) {
                let Some(corner) = board.vertices.get(corner) else { continue };
                let x = (corner.centre.x - element.centre.x) / level.size.0;
                let y = (corner.centre.y - element.centre.y) / level.size.1;
                let (x, y) = if is_first { turned(x, y) } else { (x, y) };
                let part = [x * x, y * y, x * y];
                spread.iter_mut().zip(part).for_each(|(sum, part)| *sum += part);
            }
            spread
        };
        let mut near: HashMap<_, Vec<(f64, f64, i32)>> = HashMap::new();
        for (site, element) in (0..).zip(boards.1.elements(other)) {
            let x = (element.centre.x - to.middle.0) / to.size.0;
            let y = (element.centre.y - to.middle.1) / to.size.1;
            let (column, row) = grid(x, y);
            near.entry((column, row, element.layer)).or_default().push((x, y, site));
        }
        let mut taken = vec![false; boards.1.elements(other).len()];
        for (site, element) in (0i32..).zip(boards.0.elements(one)) {
            let x = (element.centre.x - from.middle.0) / from.size.0;
            let y = (element.centre.y - from.middle.1) / from.size.1;
            let (x, y) = turned(x, y);
            let own_shape = shape(boards.0, element, from, true);
            let (column, row) = grid(x, y);
            let layer = element.layer;
            let around =
                (-1..=1).flat_map(|dx| (-1..=1).map(move |dy| (column + dx, row + dy, layer)));
            let candidates = around.filter_map(|cell| near.get(&cell)).flatten();
            let is_near =
                |other: &&(f64, f64, i32)| (other.0 - x).abs() + (other.1 - y).abs() < NEAR;
            let partners = candidates.filter(is_near).filter(|p| !taken[p.2 as usize]);
            let partners = partners.map(|&(px, py, site)| {
                let element = &boards.1.elements(other)[site as usize];
                let shape = shape(boards.1, element, to, false);
                let difference: f64 =
                    shape.iter().zip(&own_shape).map(|(p, q)| (p - q).abs()).sum();
                ((px - x).abs() + (py - y).abs() + difference, site)
            });
            match partners.min_by(|p, q| p.0.total_cmp(&q.0)) {
                Some((_, partner)) => {
                    taken[partner as usize] = true;
                    sites.insert((one, site), (other, partner));
                }
                None if index == 0 => return None,
                None => {}
            }
        }
    }
    let how = match (mirrored, turn) {
        (false, 0) => "by where they are".to_owned(),
        (false, turn) => {
            format!("by where they are, with the first board turned {} degrees", turn * 30)
        }
        (true, 0) => "by where they are, with the first board mirrored".to_owned(),
        (true, turn) => format!(
            "by where they are, with the first board mirrored and turned {} degrees",
            turn * 30
        ),
    };
    Some(Overlay { sites, how })
}

impl<'a> Pairing<'a> {
    fn new(
        a: &Playing<'a>,
        b: &Playing<'a>,
        overlay: &'a Overlay,
        settings: &Settings,
    ) -> Result<Self, String> {
        let (first, second) = (a.game(), b.game());
        let count = first.layout.features().players;
        let players = if settings.players.is_empty() {
            (0..=i32::try_from(count).unwrap_or(0)).collect()
        } else {
            std::iter::once(0).chain(settings.players.iter().copied()).collect()
        };
        let hands = |game: &Game| game.equipment.containers.iter().any(|c| c.owner > 0);
        let both = |flag: Flags| first.flags.has(flag) && second.flags.has(flag);
        let mut pairing = Self {
            first,
            second,
            overlay,
            pieces: vec![0; first.equipment.components.len()],
            players,
            hands: !settings.ignore_hands && hands(first) && hands(second),
            values: both(Flags::VALUE),
            rotations: both(Flags::ROTATION),
        };
        for (one, other) in &settings.pieces {
            let piece = usize::try_from(a.names().find_piece(one)?).unwrap_or(0);
            pairing.pieces[piece] = b.names().find_piece(other)?;
        }
        pairing.pair_by_name();
        pairing.pair_by_place(a, b);
        pairing.pair_what_is_left();
        Ok(pairing)
    }

    /// The owner of a piece of the first file, as the second one numbers players.
    fn owner(&self, piece: usize) -> i32 {
        let owner = self.first.equipment.components[piece].owner;
        usize::try_from(owner).ok().and_then(|owner| self.players.get(owner)).copied().unwrap_or(0)
    }

    /// The owner of a piece of the second file. Pieces of everyone count as those of nobody.
    fn other_owner(&self, piece: usize) -> i32 {
        let owner = self.second.equipment.components[piece].owner;
        let known = usize::try_from(owner).is_ok_and(|owner| owner < self.players.len());
        if known { owner } else { 0 }
    }

    fn is_free(&self, partner: usize) -> bool {
        i32::try_from(partner).is_ok_and(|partner| !self.pieces.contains(&partner))
    }

    fn pair_by_name(&mut self) {
        let base = |component: &ludii_core::equipment::Component| {
            let name = component.short_name.as_ref().unwrap_or(&component.name);
            name.to_lowercase()
        };
        for piece in 1..self.pieces.len() {
            let name = base(&self.first.equipment.components[piece]);
            let others = self.second.equipment.components.iter().enumerate().skip(1);
            let partner = others.filter(|(other, _)| self.is_free(*other)).find(|(other, c)| {
                base(c) == name && self.other_owner(*other) == self.owner(piece)
            });
            if let Some((partner, _)) = partner.filter(|_| self.pieces[piece] == 0) {
                self.pieces[piece] = i32::try_from(partner).unwrap_or(0);
            }
        }
    }

    /// Pairs pieces that stand on the same place in both files.
    fn pair_by_place(&mut self, a: &Playing<'_>, b: &Playing<'_>) {
        let there = items(b.game(), b.trial.play());
        for item in items(a.game(), a.trial.play()) {
            // The values in puzzles are no pieces.
            let Some(piece) = usize::try_from(item.what).ok().filter(|&p| p < self.pieces.len())
            else {
                continue;
            };
            let Some(&(kind, site)) = self.overlay.sites.get(&(item.at.kind, item.at.site)) else {
                continue;
            };
            let partner = there.iter().find(|other| {
                (other.at.kind, other.at.site, other.at.level) == (kind, site, item.at.level)
            });
            let Some(partner) = partner else { continue };
            let other = usize::try_from(partner.what).unwrap_or(0);
            if other >= self.second.equipment.components.len() {
                continue;
            }
            if self.pieces[piece] == 0
                && self.is_free(other)
                && self.owner(piece) == self.other_owner(other)
            {
                self.pieces[piece] = partner.what;
            }
        }
    }

    /// Pairs the last piece of an owner that has no partner with the last one on the other side.
    fn pair_what_is_left(&mut self) {
        for owner in self.players.clone() {
            let one: Vec<usize> = (1..self.pieces.len())
                .filter(|&piece| self.pieces[piece] == 0 && self.owner(piece) == owner)
                .collect();
            let other: Vec<usize> = (1..self.second.equipment.components.len())
                .filter(|&piece| self.is_free(piece) && self.other_owner(piece) == owner)
                .collect();
            if let ([piece], [partner]) = (one.as_slice(), other.as_slice()) {
                self.pieces[*piece] = i32::try_from(*partner).unwrap_or(0);
            }
        }
    }

    /// A position in terms of the second file.
    fn things(&self, playing: &Playing<'_>, is_first: bool) -> Vec<Thing> {
        let game = playing.game();
        let kind_number = |kind: SiteType| match kind {
            SiteType::Cell => 0,
            SiteType::Vertex => 1,
            SiteType::Edge => 2,
        };
        let place = |kind: SiteType, site: i32| match is_first {
            true => match self.overlay.sites.get(&(kind, site)) {
                Some(&(kind, site)) => (kind_number(kind), site),
                None => (9, site),
            },
            false => (kind_number(kind), site),
        };
        if is_puzzle(game) {
            let answers = answers(game, playing.trial.play()).into_iter();
            let mut things: Vec<Thing> = answers
                .map(|(at, value)| {
                    let (kind, site) = place(at.kind, at.site);
                    (kind, site, 0, value, 0)
                })
                .collect();
            things.sort_unstable();
            return things;
        }
        let mut beside: BTreeMap<(i32, i32), i32> = BTreeMap::new();
        let mut things = vec![];
        for item in items(game, playing.trial.play()).into_iter().filter(|item| !item.is_die) {
            let what = self.what(item.what, is_first);
            if let Some(owner) = self.beside(playing, item.at, is_first) {
                *beside.entry((owner, what)).or_default() += item.count.max(1);
                continue;
            }
            let (kind, site) = place(item.at.kind, item.at.site);
            let detail = if self.values { item.value } else { 0 }
                + if self.rotations { item.rotation * 1000 } else { 0 };
            things.push((kind + 10 * item.at.level, site, what, item.count.max(1), detail));
        }
        if self.hands {
            let hands = beside.into_iter();
            things.extend(hands.map(|((owner, what), count)| (-1, owner, what, count, 0)));
        }
        things.sort_unstable();
        things
    }

    fn seen(&self, playing: &Playing<'_>, is_first: bool) -> Seen {
        let mut hasher = DefaultHasher::new();
        self.things(playing, is_first).hash(&mut hasher);
        Seen {
            position: hasher.finish(),
            movers: self.movers(playing, is_first),
            result: self.result(playing, is_first),
        }
    }

    /// The number of a piece in the second file. Pieces without a partner count by their owner.
    fn what(&self, what: i32, is_first: bool) -> i32 {
        let piece = usize::try_from(what).unwrap_or(0);
        if !is_first {
            return if self.is_free(piece) { -1 - self.other_owner(piece) } else { what };
        }
        match self.pieces.get(piece) {
            Some(0) | None => -1 - self.owner(piece),
            Some(&partner) => partner,
        }
    }

    /// Whose hand a place belongs to, as the second file numbers players. Nothing for the board.
    fn beside(&self, playing: &Playing<'_>, at: Place, is_first: bool) -> Option<i32> {
        let container = playing.trial.play().state.container_index(at.kind, at.site);
        let container =
            playing.game().equipment.containers.get(container).filter(|_| container > 0);
        let owner = usize::try_from(container?.owner).unwrap_or(0);
        Some(match is_first {
            true => self.players.get(owner).copied().unwrap_or(0),
            false if owner < self.players.len() => i32::try_from(owner).unwrap_or(0),
            false => 0,
        })
    }

    fn movers(&self, playing: &Playing<'_>, is_first: bool) -> Vec<i32> {
        let mut movers = playing.movers();
        if is_first {
            let named = |mover: &mut i32| {
                let number = usize::try_from(*mover).unwrap_or(0);
                *mover = self.players.get(number).copied().unwrap_or(*mover);
            };
            movers.iter_mut().for_each(named);
        }
        movers.sort_unstable();
        movers
    }

    /// Who came where, by the player's number in the second file. Nothing while the game goes on.
    fn result(&self, playing: &Playing<'_>, is_first: bool) -> Option<Vec<i32>> {
        let standing = playing.trial.standing();
        standing.outcome?;
        let mut ranks = vec![0; self.players.len()];
        for (player, &partner) in self.players.iter().enumerate().skip(1) {
            let rank = (standing.ranks.get(player).copied().unwrap_or(0.0) * 100.0).round() as i32;
            let to = if is_first { partner } else { player as i32 };
            if let Some(slot) = usize::try_from(to).ok().and_then(|to| ranks.get_mut(to)) {
                *slot = rank;
            }
        }
        Some(ranks)
    }
}

/// Two games side by side.
struct Pair<'a> {
    a: Playing<'a>,
    b: Playing<'a>,
    /// The moves so far, as the first file has them.
    moves: Vec<String>,
    /// The numbers of the game.
    game: usize,
}

/// Why a game is not compared any further.
enum Stop {
    Difference(Box<Difference>),
    RanOut,
    /// The rules cannot be carried out, as the text says.
    Failed(String),
    /// Chance does something that cannot be made the same.
    Unlucky,
}

impl<'a> Pairing<'a> {
    fn run(
        &mut self,
        a: &Playing<'a>,
        b: &Playing<'a>,
        settings: &Settings,
        budget: &Budget,
    ) -> Run {
        let mut run = Run {
            games: 0,
            finished: 0,
            turns: 0,
            moves: 0,
            difference: None,
            pieces: vec![],
            picked_differently: None,
            ran_out: false,
            failed: None,
            unlucky: 0,
        };
        for number in 0..settings.games {
            let seed = settings.seed.wrapping_add(number as u64);
            let mut picks = dice(seed ^ 0x9e37_79b9_7f4a_7c15);
            run.games += 1;
            match self.play(a.loaded, b.loaded, seed, &mut picks, &mut run, budget) {
                Ok(()) => run.finished += 1,
                Err(Stop::Difference(difference)) => {
                    run.difference = Some(*difference);
                    break;
                }
                Err(Stop::RanOut) => {
                    run.ran_out = true;
                    break;
                }
                Err(Stop::Failed(why)) => {
                    run.failed = Some(why);
                    break;
                }
                Err(Stop::Unlucky) => run.unlucky += 1,
            }
        }
        run.pieces.clone_from(&self.pieces);
        run
    }

    /// Plays one game in both files until it is over or they differ.
    fn play(
        &mut self,
        first: &'a Loaded,
        second: &'a Loaded,
        seed: u64,
        picks: &mut Dice,
        run: &mut Run,
        budget: &Budget,
    ) -> Result<(), Stop> {
        /// The most turns of one game.
        const MOST: usize = 1_500;
        let start =
            |loaded: &'a Loaded, luck| Playing::start(loaded, luck, budget).map_err(stopped);
        let (a, b) = (start(first, dice(seed))?, start(second, dice(seed))?);
        let mut pair = Pair { a, b, moves: vec![], game: run.games };
        // Chance is asked again in the first file in one game, and in the second file in the next, so
        // that neither can do what the other never does.
        if run.games.is_multiple_of(2) {
            self.share_luck(&mut pair, true, |luck| start(first, luck))?;
        } else {
            self.share_luck(&mut pair, false, |luck| start(second, luck))?;
        }
        self.check(&pair)?;
        // In every other game, a move that ends it is taken more often, to see more endings.
        let is_hasty = run.games.is_multiple_of(2);
        for _ in 0..MOST {
            self.skip_passes(&mut pair, budget)?;
            if pair.a.trial.is_over() || pair.b.trial.is_over() {
                return self.check_end(&pair);
            }
            run.turns += 1;
            let ways = self.common_ways(&pair, picks, run, budget)?;
            if ways.is_empty() {
                // No place of a puzzle can get another answer.
                return Ok(());
            }
            let ending: Vec<_> = ways.iter().filter(|(_, _, ends)| *ends).collect();
            let (one, other) = if is_hasty && !ending.is_empty() && Playing::pick(picks, 2) == 0 {
                let way = ending[Playing::pick(picks, ending.len())];
                (way.0.clone(), way.1.clone())
            } else {
                let way = &ways[Playing::pick(picks, ways.len())];
                (way.0.clone(), way.1.clone())
            };
            self.make(&mut pair, &one, &other, run, budget)?;
            self.check(&pair)?;
        }
        Err(Stop::RanOut)
    }

    /// Whether the dice of both files show the same, or the pieces that chance has put somewhere
    /// are in the same places.
    fn same_luck(&self, a: &Playing<'_>, b: &Playing<'_>) -> bool {
        let sorted = |playing: &Playing<'_>| {
            let mut thrown = playing.thrown();
            thrown.sort_unstable();
            thrown
        };
        let is_random = a.game().random && b.game().random;
        !is_random || sorted(a) == sorted(b) && self.things(a, true) == self.things(b, false)
    }

    /// The error for a difference in the present position.
    fn differ(&self, pair: &Pair<'_>, kind: Kind, message: String) -> Stop {
        let words =
            |playing: &Playing<'_>| position::in_words(playing.names(), playing.trial.play());
        let is_other = self.things(&pair.a, true) != self.things(&pair.b, false);
        Stop::Difference(Box::new(Difference {
            game: pair.game,
            moves: pair.moves.clone(),
            position: words(&pair.a),
            other_position: if is_other { words(&pair.b) } else { String::new() },
            ..Difference::before(kind, message)
        }))
    }

    /// Checks that both files are in the same position, with the same player to move.
    fn check(&mut self, pair: &Pair<'_>) -> Result<(), Stop> {
        self.pair_by_place(&pair.a, &pair.b);
        if self.things(&pair.a, true) != self.things(&pair.b, false) {
            return Err(self.differ(pair, Kind::Position, "The pieces stand differently".into()));
        }
        Ok(())
    }

    /// Checks the results once one of the games is over.
    fn check_end(&self, pair: &Pair<'_>) -> Result<(), Stop> {
        let (a, b) = (&pair.a, &pair.b);
        let status = |playing: &Playing<'_>| {
            playing.names().words.status(&playing.movers(), playing.trial.standing(), None)
        };
        let by_limit = |playing: &Playing<'_>| {
            let outcome = playing.trial.standing().outcome;
            outcome.is_some_and(|outcome| outcome.ending != Ending::Natural)
        };
        if by_limit(a) || by_limit(b) {
            return Ok(());
        }
        if self.result(a, true) != self.result(b, false) {
            let message =
                format!("The first file says: {}. The second says: {}", status(a), status(b));
            return Err(self.differ(pair, Kind::Result, message));
        }
        let has_scores = |playing: &Playing<'_>| playing.game().flags.has(Flags::SCORE);
        if has_scores(a) && has_scores(b) {
            for player in 1..self.players.len() {
                let score = |playing: &Playing<'_>, player: usize| {
                    playing.trial.standing().scores.get(player).copied().unwrap_or(0)
                };
                let other = usize::try_from(self.players[player]).unwrap_or(0);
                let scores = (score(a, player), score(b, other));
                if scores.0 != scores.1 {
                    let name = a.names().player(player as i32);
                    let message = format!(
                        "{name} ends with a score of {} in the first file and of {} in the second",
                        scores.0, scores.1
                    );
                    return Err(self.differ(pair, Kind::Score, message));
                }
            }
        }
        Ok(())
    }

    /// Goes on in both files while a player can only pass, because files can deal with that in
    /// different ways.
    fn skip_passes(&mut self, pair: &mut Pair<'a>, budget: &Budget) -> Result<(), Stop> {
        for _ in 0..4 * self.players.len() {
            let movers = (self.movers(&pair.a, true), self.movers(&pair.b, false));
            let passes = (pair.a.must_pass(), pair.b.must_pass());
            let over = pair.a.trial.is_over() || pair.b.trial.is_over();
            let (one, other) = match passes {
                _ if over => return Ok(()),
                (false, false) if movers.0 == movers.1 => return Ok(()),
                (true, true) => (true, true),
                (true, false) if movers.0 != movers.1 => (true, false),
                (false, true) if movers.0 != movers.1 => (false, true),
                (false, false) => {
                    let whose = |playing: &Playing<'_>| {
                        playing.names().words.status(
                            &playing.movers(),
                            playing.trial.standing(),
                            None,
                        )
                    };
                    let message = format!(
                        "The first file says: {}. The second says: {}",
                        whose(&pair.a),
                        whose(&pair.b)
                    );
                    return Err(self.differ(pair, Kind::Turn, message));
                }
                (is_first, _) => {
                    let (stuck, free) =
                        if is_first { ("first", "second") } else { ("second", "first") };
                    let message = format!(
                        "The player to move has no move in the {stuck} file, but {} in the {free}",
                        if is_first { pair.b.legal().len() } else { pair.a.legal().len() }
                    );
                    return Err(self.differ(pair, Kind::Moves, message));
                }
            };
            let before = (pair.a.clone(), pair.b.clone());
            if one {
                pair.a.make(&[0], budget).map_err(stopped)?;
            }
            if other {
                pair.b.make(&[0], budget).map_err(stopped)?;
            }
            if one {
                pair.moves.push("pass".to_owned());
            }
            let ways = (one.then(|| vec![0]), other.then(|| vec![0]));
            self.make_luck_same(pair, &before, (&ways.0, &ways.1), budget)?;
        }
        Ok(())
    }

    /// Makes the same moves in both files.
    fn make(
        &mut self,
        pair: &mut Pair<'a>,
        one: &Way,
        other: &Way,
        run: &mut Run,
        budget: &Budget,
    ) -> Result<(), Stop> {
        if pair.a.is_together() {
            let route = one.iter().map(|&at| pair.a.names().route(&pair.a.legal()[at]));
            pair.moves.push(route.collect::<Vec<_>>().join("+"));
            let before = (pair.a.clone(), pair.b.clone());
            pair.a.make(one, budget).map_err(stopped)?;
            pair.b.make(other, budget).map_err(stopped)?;
            let ways = (Some(one.clone()), Some(other.clone()));
            return self.make_luck_same(pair, &before, (&ways.0, &ways.1), budget);
        }
        if let ([a], [b]) = (one.as_slice(), other.as_slice()) {
            let (m, n) = (&pair.a.legal()[*a], &pair.b.legal()[*b]);
            let mapped = ends(m).map(|(from, to)| {
                let place = |at: Place| self.overlay.sites.get(&(at.kind, at.site)).copied();
                (place(from), place(to))
            });
            let there =
                ends(n).map(|(from, to)| (Some((from.kind, from.site)), Some((to.kind, to.site))));
            // Places in hands have no partners.
            let is_known = mapped.is_some_and(|(from, to)| from.is_some() && to.is_some());
            if (is_known || mapped.is_none()) && mapped != there && run.picked_differently.is_none()
            {
                run.picked_differently = Some((pair.a.names().route(m), pair.b.names().route(n)));
            }
        }
        // All but the last step cannot depend on chance, or there would be only one step.
        let steps = |playing: &mut Playing<'a>, way: &Way, moves: &mut Vec<String>| {
            for &at in &way[..way.len() - 1] {
                moves.push(playing.names().route(&playing.legal()[at]));
                playing.make(&[at], budget).map_err(stopped)?;
            }
            Ok::<(), Stop>(())
        };
        let mut unused = vec![];
        steps(&mut pair.a, one, &mut pair.moves)?;
        steps(&mut pair.b, other, &mut unused)?;
        let before = (pair.a.clone(), pair.b.clone());
        let last = |way: &Way| way.last().copied().unwrap_or(0);
        pair.moves.push(pair.a.names().route(&pair.a.legal()[last(one)]));
        pair.a.make(&[last(one)], budget).map_err(stopped)?;
        pair.b.make(&[last(other)], budget).map_err(stopped)?;
        let ways = (Some(vec![last(one)]), Some(vec![last(other)]));
        self.make_luck_same(pair, &before, (&ways.0, &ways.1), budget)
    }

    /// Makes the last move of one file again until chance does the same as in the other.
    fn make_luck_same(
        &self,
        pair: &mut Pair<'a>,
        before: &(Playing<'a>, Playing<'a>),
        ways: (&Option<Way>, &Option<Way>),
        budget: &Budget,
    ) -> Result<(), Stop> {
        let wants_first = pair.game.is_multiple_of(2);
        let (is_first, from, way) = match ways {
            (Some(way), None) => (true, &before.0, way),
            (Some(way), Some(_)) if wants_first => (true, &before.0, way),
            (_, Some(way)) => (false, &before.1, way),
            (None, None) => return Ok(()),
        };
        self.share_luck(pair, is_first, |luck| {
            let mut again = from.clone();
            again.dice = luck;
            again.make(way, budget).map_err(stopped)?;
            Ok(again)
        })
    }

    /// Asks chance again in one of the files until it does the same as in the other. If that never
    /// happens although chance repeats itself, the files differ.
    fn share_luck(
        &self,
        pair: &mut Pair<'a>,
        is_first: bool,
        again: impl Fn(Dice) -> Result<Playing<'a>, Stop>,
    ) -> Result<(), Stop> {
        let sorted = |playing: &Playing<'_>| {
            let mut thrown = playing.thrown();
            thrown.sort_unstable();
            thrown
        };
        // What came of chance, and what came of it when the dice showed the right numbers.
        let (mut all, mut after_throw) = (HashSet::new(), HashSet::new());
        let mut throws = 0;
        for try_number in 0..TRIES {
            if self.same_luck(&pair.a, &pair.b) {
                return Ok(());
            }
            let next = again(dice(try_number.wrapping_mul(0x9e37_79b9).wrapping_add(11)))?;
            let (thrown, things) = (sorted(&next), self.things(&next, is_first));
            if thrown == sorted(if is_first { &pair.b } else { &pair.a }) {
                throws += 1;
                after_throw.insert(things.clone());
            }
            all.insert((thrown, things));
            *(if is_first { &mut pair.a } else { &mut pair.b }) = next;
            if throws >= 50 && after_throw.len() == 1 && !self.same_luck(&pair.a, &pair.b) {
                break;
            }
        }
        let thrown = (sorted(&pair.a), sorted(&pair.b));
        let wanted = if is_first { thrown.1.len() } else { thrown.0.len() };
        if all.iter().all(|(thrown, _)| thrown.len() != wanted) {
            let message = format!(
                "{} dice are thrown in the first file and {} in the second",
                thrown.0.len(),
                thrown.1.len()
            );
            return Err(self.differ(pair, Kind::Chance, message));
        }
        if throws >= 5 && after_throw.len() * 5 <= throws {
            return Err(self.differ(pair, Kind::Position, "The pieces stand differently".into()));
        }
        if all.len() * 20 > TRIES as usize {
            return Err(Stop::Unlucky);
        }
        let (which, other) = if is_first { ("second", "first") } else { ("first", "second") };
        let message = if throws == 0 {
            let numbers = if is_first { thrown.1 } else { thrown.0 };
            let numbers: Vec<String> = numbers.iter().map(ToString::to_string).collect();
            let numbers = numbers.join(" ");
            format!("The dice show {numbers} in the {which} file, and never do in the {other}")
        } else {
            format!("Chance does something in the {which} file that it never does in the {other}")
        };
        Err(self.differ(pair, Kind::Chance, message))
    }

    /// The ways to go on that lead to the same position in both files, and whether each ends the
    /// game. An error if one file has a way that the other lacks.
    fn common_ways(
        &self,
        pair: &Pair<'_>,
        picks: &mut Dice,
        run: &mut Run,
        budget: &Budget,
    ) -> Result<Ways, Stop> {
        if pair.a.is_together() {
            return self.common_choices(pair, run);
        }
        if is_puzzle(pair.a.game()) {
            return self.common_answers(pair, run);
        }
        run.moves += pair.a.legal().len() + pair.b.legal().len();
        if let Some(ways) = self.some_ways(pair, picks, budget)? {
            return Ok(ways);
        }
        let single =
            (self.single_moves(&pair.a, true, budget)?, self.single_moves(&pair.b, false, budget)?);
        if let Some(ways) = matched(&single.0, &single.1) {
            return Ok(ways);
        }
        // The files can divide a turn into steps in different ways.
        let whole =
            (self.whole_turns(&pair.a, true, budget), self.whole_turns(&pair.b, false, budget));
        if let (Some(one), Some(other)) = &whole {
            if let Some(ways) = matched(one, other) {
                return Ok(ways);
            }
            if one.iter().chain(other).any(|(_, way)| way.len() > 1) {
                return Err(self.different_ways(pair, one, other));
            }
        }
        Err(self.different_ways(pair, &single.0, &single.1))
    }

    /// If there are many legal moves that go to the same places in both files, a few of them, provided
    /// that these also lead to the same. The others get their turn in other positions.
    fn some_ways(
        &self,
        pair: &Pair<'_>,
        picks: &mut Dice,
        budget: &Budget,
    ) -> Result<Option<Ways>, Stop> {
        /// With at most so many moves, all of them are looked at.
        const FEW: usize = 60;
        /// How many are looked at otherwise.
        const SOME: usize = 30;
        if pair.a.legal().len() <= FEW || pair.a.legal().len() != pair.b.legal().len() {
            return Ok(None);
        }
        let by_place = |playing: &Playing<'_>, is_first: bool| {
            let there = items(playing.game(), playing.trial.play());
            let moves = playing.legal().iter().enumerate();
            let found: BTreeMap<String, usize> =
                moves.map(|(at, m)| (self.goes(playing, &there, m, is_first), at)).collect();
            found
        };
        let (one, other) = (by_place(&pair.a, true), by_place(&pair.b, false));
        if one.len() != pair.a.legal().len() || !one.keys().eq(other.keys()) {
            return Ok(None);
        }
        let mut both: Vec<(usize, usize)> = one.into_values().zip(other.into_values()).collect();
        let mut ways = vec![];
        for _ in 0..SOME {
            let (a, b) = both.swap_remove(Playing::pick(picks, both.len()));
            let seen =
                (self.after(&pair.a, a, true, budget)?, self.after(&pair.b, b, false, budget)?);
            if seen.0 != seen.1 {
                return Ok(None);
            }
            ways.push((vec![a], vec![b], seen.0.result.is_some()));
        }
        Ok(Some(ways))
    }

    /// What the players see after a legal move.
    fn after(
        &self,
        playing: &Playing<'_>,
        at: usize,
        is_first: bool,
        budget: &Budget,
    ) -> Result<Seen, Stop> {
        let mut next = playing.clone();
        next.make(&[at], budget).map_err(stopped)?;
        skip_own_passes(&mut next, budget)?;
        Ok(self.seen(&next, is_first))
    }

    /// Where a move goes, in the numbers of the second file.
    fn goes(&self, playing: &Playing<'_>, there: &[Item], m: &Move, is_first: bool) -> String {
        // Hands can have their places in another order, so what counts is the piece.
        let place = |at: Place| {
            if let Some(owner) = self.beside(playing, at, is_first) {
                let same = |other: Place| (at.kind, at.site) == (other.kind, other.site);
                let piece = there.iter().find(|item| same(item.at)).map(|item| item.what);
                return (None, owner, piece.map(|what| self.what(what, is_first)));
            }
            let to = self.overlay.sites.get(&(at.kind, at.site)).copied();
            let to = if is_first { to } else { Some((at.kind, at.site)) };
            (to.map(|to| to.0), to.map_or(-1, |to| to.1), None)
        };
        match ends(m) {
            Some((from, to)) => format!("{:?} {:?}", place(from), place(to)),
            None => playing.names().route(m).to_lowercase(),
        }
    }

    /// Each legal move with what the players see after it.
    fn single_moves(
        &self,
        playing: &Playing<'_>,
        is_first: bool,
        budget: &Budget,
    ) -> Result<Vec<(Seen, Way)>, Stop> {
        let moves = 0..playing.legal().len();
        moves.map(|at| Ok((self.after(playing, at, is_first, budget)?, vec![at]))).collect()
    }

    /// Every way to play until it is another player's turn, unless there are too many.
    fn whole_turns(
        &self,
        playing: &Playing<'_>,
        is_first: bool,
        budget: &Budget,
    ) -> Option<Vec<(Seen, Way)>> {
        const MOST: usize = 3_000;
        const DEEPEST: usize = 24;
        // With dice, what comes after the first step cannot be made the same.
        if playing.game().random {
            return None;
        }
        let movers = playing.movers();
        let mut found = vec![];
        let mut open: Vec<(Playing<'_>, Way)> = vec![(playing.clone(), vec![])];
        while let Some((now, way)) = open.pop() {
            for at in 0..now.legal().len() {
                let mut next = now.clone();
                next.make(&[at], budget).ok()?;
                skip_own_passes(&mut next, budget).ok()?;
                let way: Way = way.iter().copied().chain([at]).collect();
                if next.trial.is_over() || next.movers() != movers {
                    found.push((self.seen(&next, is_first), way));
                } else if way.len() < DEEPEST {
                    open.push((next, way));
                } else {
                    return None;
                }
                if found.len() + open.len() > MOST {
                    return None;
                }
            }
        }
        found.sort_by(|a, b| a.1.cmp(&b.1));
        Some(found)
    }

    /// For players who move together: the choices of each, by where they go.
    fn common_choices(&self, pair: &Pair<'_>, run: &mut Run) -> Result<Ways, Stop> {
        let named = |playing: &Playing<'_>, is_first: bool| {
            let mut found: BTreeMap<(i32, String), usize> = BTreeMap::new();
            let there = items(playing.game(), playing.trial.play());
            for (at, m) in playing.legal().iter().enumerate() {
                let mover = usize::try_from(m.mover).unwrap_or(0);
                let mover = if is_first { self.players.get(mover).copied() } else { Some(m.mover) };
                let what = self.goes(playing, &there, m, is_first);
                found.entry((mover.unwrap_or(0), what)).or_insert(at);
            }
            found
        };
        let (one, other) = (named(&pair.a, true), named(&pair.b, false));
        run.moves += pair.a.legal().len() + pair.b.legal().len();
        let only = |these: &BTreeMap<(i32, String), usize>,
                    those: &BTreeMap<(i32, String), usize>,
                    playing: &Playing<'_>| {
            let missing = these.iter().filter(|(key, _)| !those.contains_key(*key));
            let route = missing.map(|(_, &at)| playing.names().route(&playing.legal()[at]));
            route.collect::<Vec<_>>()
        };
        let lists = (only(&one, &other, &pair.a), only(&other, &one, &pair.b));
        if !lists.0.is_empty() || !lists.1.is_empty() {
            return Err(self.other_moves(pair, lists));
        }
        // Every player takes the choice with the same number, among as many as the one with most.
        let mut by_player: BTreeMap<i32, Vec<(usize, usize)>> = BTreeMap::new();
        for ((mover, what), &at) in &one {
            let partner = other[&(*mover, what.clone())];
            by_player.entry(*mover).or_default().push((at, partner));
        }
        let most = by_player.values().map(Vec::len).max().unwrap_or(0);
        let ways = (0..most * 7).map(|number| {
            let chosen = by_player.values().enumerate();
            let chosen =
                chosen.map(|(index, own)| own[(number * (index + 1) + number / 7) % own.len()]);
            let (a, b): (Way, Way) = chosen.unzip();
            (a, b, false)
        });
        Ok(ways.collect())
    }

    /// The answers that can be given to places without one, if both files allow the same answers and
    /// notes. In every other game only for the place with the fewest, which often solves the puzzle.
    fn common_answers(&self, pair: &Pair<'_>, run: &mut Run) -> Result<Ways, Stop> {
        let answers = |playing: &Playing<'_>, is_first: bool| {
            let mut found: BTreeMap<(SiteType, i32, i32, bool), usize> = BTreeMap::new();
            for (at, m) in playing.legal().iter().enumerate() {
                let Some((place, value, is_note)) = puzzle::answer(m) else { continue };
                let own = (place.kind, place.site);
                let site = if is_first { self.overlay.sites.get(&own).copied() } else { Some(own) };
                let (kind, site) = site.unwrap_or((place.kind, -1 - place.site));
                found.insert((kind, site, value, is_note), at);
            }
            found
        };
        let (one, other) = (answers(&pair.a, true), answers(&pair.b, false));
        run.moves += one.len() + other.len();
        let only = |these: &BTreeMap<_, usize>, those: &BTreeMap<_, usize>, of: &Playing<'_>| {
            let missing = these.iter().filter(|(key, _)| !those.contains_key(*key)).take(40);
            let words = missing.map(|(_, &at)| {
                let budget = Budget::new(100_000_000, CancelFlag::new());
                crate::scenario::words_of(of, of.names(), &of.legal()[at], &budget)
            });
            words.collect::<Vec<_>>()
        };
        let lists = (only(&one, &other, &pair.a), only(&other, &one, &pair.b));
        if !lists.0.is_empty() || !lists.1.is_empty() {
            return Err(self.other_moves(pair, lists));
        }
        let partners: HashMap<usize, usize> = one.into_values().zip(other.into_values()).collect();
        let mut open: Vec<Vec<usize>> = puzzle::open(&pair.a).into_values().collect();
        if pair.game.is_multiple_of(2) {
            open = open.into_iter().min_by_key(Vec::len).into_iter().collect();
        }
        let ways = open.into_iter().flatten().map(|at| (vec![at], vec![partners[&at]], false));
        Ok(ways.collect())
    }

    fn different_ways(&self, pair: &Pair<'_>, one: &[(Seen, Way)], other: &[(Seen, Way)]) -> Stop {
        let only = |these: &[(Seen, Way)], those: &[(Seen, Way)], playing: &Playing<'_>| {
            let known: std::collections::HashSet<&Seen> =
                those.iter().map(|(seen, _)| seen).collect();
            let missing = these.iter().filter(|(seen, _)| !known.contains(seen));
            missing.take(40).map(|(_, way)| route_of(playing, way)).collect::<Vec<_>>()
        };
        self.other_moves(pair, (only(one, other, &pair.a), only(other, one, &pair.b)))
    }

    fn other_moves(&self, pair: &Pair<'_>, (first, second): (Vec<String>, Vec<String>)) -> Stop {
        let who = pair.a.movers().first().map_or(String::new(), |&who| pair.a.names().player(who));
        // The same route on both sides leads to different results.
        let same: Vec<&String> = first.iter().filter(|route| second.contains(route)).collect();
        let message = match (first.len(), second.len(), same.first()) {
            (_, _, Some(route)) => format!("{route} leads to something else in the two files"),
            (_, 0, _) => format!("{who} can do something in the first file only"),
            (0, _, _) => format!("{who} can do something in the second file only"),
            _ => format!("{who} can do different things in the two files"),
        };
        let effects = |playing: &Playing<'_>, routes: &[String]| {
            let budget = Budget::new(100_000_000, CancelFlag::new());
            let words = |route: &String| {
                if !same.contains(&route) {
                    return route.clone();
                }
                let m = playing.legal().iter().find(|m| playing.names().route(m) == *route);
                let words = m.map(|m| {
                    let mut next = playing.clone();
                    let at = playing.legal().iter().position(|other| other == m).unwrap_or(0);
                    let mut after = String::new();
                    if next.make(&[at], &budget).is_ok() {
                        if !next.trial.is_over() && next.must_pass() {
                            let who = next.movers().first().map(|&who| next.names().player(who));
                            after = format!("{} can only pass, ", who.unwrap_or_default());
                            let _ = skip_own_passes(&mut next, &budget);
                        }
                        after +=
                            &next.names().words.status(&next.movers(), next.trial.standing(), None);
                    }
                    let words = crate::scenario::words_of(playing, playing.names(), m, &budget);
                    format!("{route} ({words}; then: {after})")
                });
                words.unwrap_or_else(|| route.clone())
            };
            routes.iter().map(words).collect::<Vec<_>>()
        };
        let lists = (effects(&pair.a, &first), effects(&pair.b, &second));
        let message = if lists.0 == lists.1 {
            format!("{message}: in the states, values or directions of the pieces")
        } else {
            message
        };
        match self.differ(pair, Kind::Moves, message) {
            Stop::Difference(difference) => Stop::Difference(Box::new(Difference {
                only_first: lists.0,
                only_second: lists.1,
                ..*difference
            })),
            stop => stop,
        }
    }
}

/// How often chance is asked again until it does the same in both files.
const TRIES: u64 = 3_000;

/// Passes for every player who can do nothing else. Not in games of chance, where the next throw
/// decides who can move.
fn skip_own_passes(playing: &mut Playing<'_>, budget: &Budget) -> Result<(), Stop> {
    for _ in 0..8 {
        if playing.trial.is_over() || playing.game().random || !playing.must_pass() {
            break;
        }
        playing.make(&[0], budget).map_err(stopped)?;
    }
    Ok(())
}

/// Why an error of the engine ends a comparison.
fn stopped(error: Error) -> Stop {
    match error.kind() {
        ErrorKind::TooMuchWork => Stop::RanOut,
        _ => Stop::Failed(error.message().to_owned()),
    }
}

/// Pairs the ways that lead to the same, if both sides have the same ones.
fn matched(one: &[(Seen, Way)], other: &[(Seen, Way)]) -> Option<Ways> {
    let mut partners: HashMap<&Seen, &Way> = HashMap::new();
    other.iter().for_each(|(seen, way)| _ = partners.entry(seen).or_insert(way));
    let mut used: HashMap<&Seen, ()> = HashMap::new();
    let mut ways = vec![];
    for (seen, way) in one {
        let partner = partners.get(seen)?;
        if used.insert(seen, ()).is_none() {
            ways.push((way.clone(), (*partner).clone(), seen.result.is_some()));
        }
    }
    (used.len() == partners.len() && !ways.is_empty()).then_some(ways)
}

/// The steps of a way in the notation of the file.
fn route_of(playing: &Playing<'_>, way: &Way) -> String {
    let budget = Budget::new(1_000_000_000, CancelFlag::new());
    let mut now = playing.clone();
    let mut routes = vec![];
    for &at in way {
        let names: Names<'_> = now.names();
        routes.push(now.legal().get(at).map_or_else(String::new, |m| names.route(m)));
        if now.make(&[at], &budget).is_err() {
            break;
        }
        let _ = skip_own_passes(&mut now, &budget);
    }
    routes.join(", then ")
}

impl fmt::Display for Comparison {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let some = |count: usize, what: &str| {
            format!("{count} {what}{}", if count == 1 { "" } else { "s" })
        };
        let played = format!(
            "{} side by side, {} of them to the end, {} and {}",
            some(self.games, "game"),
            self.finished,
            some(self.turns, "turn"),
            some(self.moves, "legal move")
        );
        match &self.difference {
            None if self.verdict == Verdict::Unknown => writeln!(
                f,
                "No difference was found, but too little was compared to call it the same game: \
                 {played}."
            )?,
            None => writeln!(f, "The files play the same game, as far as {played} can tell.")?,
            Some(difference) => {
                writeln!(f, "The files play different games.")?;
                write!(f, "{difference}")?;
                if self.games > 0 {
                    writeln!(f, "Compared: {played}.")?;
                }
            }
        }
        if !self.board.is_empty() {
            writeln!(f, "The places of the boards were matched {}.", self.board)?;
        }
        if !self.pieces.is_empty() {
            let pairs = self.pieces.iter().map(|(first, second)| format!("{first} = {second}"));
            writeln!(f, "Pieces: {}", pairs.collect::<Vec<_>>().join(", "))?;
        }
        self.notes.iter().try_for_each(|note| writeln!(f, "Note: {note}"))
    }
}

impl fmt::Display for Difference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.moves.len() {
            _ if self.game == 0 => {}
            0 => write!(f, "At the start: ")?,
            count => write!(f, "In game {}, after {count} moves: ", self.game)?,
        }
        writeln!(f, "{}.", self.message)?;
        for (routes, which) in [(&self.only_first, "first"), (&self.only_second, "second")] {
            if !routes.is_empty() {
                let more = routes.len().saturating_sub(12);
                write!(f, "  only in the {which}: {}", routes[..routes.len() - more].join("; "))?;
                writeln!(
                    f,
                    "{}",
                    if more > 0 { format!(" and {more} more") } else { String::new() }
                )?;
            }
        }
        if !self.moves.is_empty() {
            /// How many of the last moves are told. JSON has them all.
            const TOLD: usize = 40;
            let (all, last) = (self.moves.len(), self.moves.iter().rev().take(TOLD).rev());
            let last = last.map(String::as_str).collect::<Vec<_>>().join(", ");
            let which = if all > TOLD { "last moves" } else { "moves" };
            writeln!(f, "  {which}: {last}")?;
        }
        if !self.position.is_empty() {
            writeln!(f, "  position: {}", self.position)?;
        }
        if !self.other_position.is_empty() {
            writeln!(f, "  in the second: {}", self.other_position)?;
        }
        Ok(())
    }
}
