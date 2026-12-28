//! What a player who is after an ending likes about a position. Every play draws its own taste, so
//! that many different kinds of line are tried. None of it knows the rules of any game.

use std::hash::{DefaultHasher, Hash, Hasher};

use ludii_core::chance::Chance;
use ludii_core::equipment::ContainerKind;
use ludii_core::site::SiteType;

use super::table::{Node, Table};

/// How strongly a feature can pull, either way.
const PULLS: [f64; 9] = [-4.0, -2.0, -1.0, 0.0, 0.0, 0.0, 1.0, 2.0, 4.0];

/// One piece, or one heap of them, on a site.
struct Heap {
    owner: usize,
    component: i32,
    site: i32,
    level: usize,
    count: i32,
    /// The middle of its site, if that is on the board.
    at: Option<(f64, f64)>,
}

fn middle(table: &Table, node: &Node, site: i32) -> Option<(f64, f64)> {
    let game = table.game.game(&node.trial);
    let element = game.equipment.board.topology.element(game.default_site, site)?;
    Some((element.centre.x, element.centre.y))
}

/// Everything on the sites of the board and of the hands.
fn heaps(table: &Table, node: &Node) -> Vec<Heap> {
    let game = table.game.game(&node.trial);
    let state = &node.trial.play().state;
    let stacking = state.layout().is_stacking();
    let board = game.equipment.board.topology.elements(game.default_site).len();
    let cells = game.equipment.containers.first().map_or(0, |board| board.sites);
    let all = game.equipment.total_default_sites();
    let hands = (cells..all).map(|site| (SiteType::Cell, site, false));
    let sites = (0..board).map(|site| (game.default_site, site, true)).chain(hands);
    let mut heaps = vec![];
    for (kind, site, on_board) in sites {
        let Ok(site) = i32::try_from(site) else { continue };
        let Some(held) = state.container(state.container_index(kind, site)) else { continue };
        let levels = if stacking { held.stack_size(kind, site) } else { 1 };
        for level in 0..levels {
            let component = held.what_at(kind, site, level);
            let count = if stacking { 1 } else { held.count(kind, site) };
            if component == 0 && count == 0 {
                continue;
            }
            let owner = usize::try_from(held.who_at(kind, site, level)).unwrap_or(0);
            let at = on_board.then(|| middle(table, node, site)).flatten();
            heaps.push(Heap { owner, component, site, level, count: count.max(1), at });
        }
    }
    heaps
}

/// The sites of the hands that belong to a player.
fn hands(table: &Table, node: &Node, player: usize) -> Vec<std::ops::Range<i32>> {
    let containers = &table.game.game(&node.trial).equipment.containers;
    let theirs = containers.iter().filter(|container| {
        container.kind == ContainerKind::Hand && usize::try_from(container.owner) == Ok(player)
    });
    theirs.map(|container| container.numbers()).collect()
}

fn hashed(value: impl Hash) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

/// A number for a position that does not depend on how it was reached.
pub(super) fn key(table: &Table, node: &Node) -> u64 {
    let mover = node.trial.play().state.turn.mover;
    let each = heaps(table, node)
        .into_iter()
        .map(|h| hashed((h.owner, h.component, h.site, h.level, h.count)));
    each.fold(hashed(mover), u64::wrapping_add)
}

/// The name that pieces of a kind share, whoever owns them.
fn kind(table: &Table, node: &Node, component: i32) -> Option<String> {
    let equipment = &table.game.game(&node.trial).equipment;
    equipment.component(component)?.short_name.clone()
}

/// A place that wants a piece, of one kind if that matters.
#[derive(Clone)]
pub(super) struct Target {
    kind: Option<String>,
    at: (f64, f64),
}

impl Target {
    fn any(at: (f64, f64)) -> Self {
        Self { kind: None, at }
    }
}

/// Places that a game may send pieces to: where each player's pieces began, which is where many
/// games send the others, the regions that the game names, the stretches of its tracks and the
/// corners of its cells.
pub(super) struct Places {
    homes: Vec<Vec<Target>>,
    regions: Vec<Vec<Target>>,
    tracks: Vec<Vec<(f64, f64)>>,
    /// The corners of each cell, where pieces go on the corners.
    cells: Vec<Vec<Target>>,
}

impl Places {
    pub(super) fn of(table: &Table, start: &Node) -> Self {
        let players = usize::try_from(table.players()).unwrap_or(0);
        let mut homes = vec![vec![]; players + 2];
        for heap in heaps(table, start) {
            if let (Some(home), Some(at)) = (homes.get_mut(heap.owner), heap.at) {
                home.push(Target { kind: kind(table, start, heap.component), at });
            }
        }
        let point = |site| middle(table, start, site);
        let game = table.game.game(&start.trial);
        let regions = game.regions.iter().filter_map(|region| {
            let sites = region.first_sites()?;
            let sites: Vec<_> =
                sites.iter().filter_map(|site| point(site).map(Target::any)).collect();
            (!sites.is_empty()).then_some(sites)
        });
        let tracks = game.equipment.board.tracks.iter();
        let tracks = tracks.map(|track| track.stops.iter().filter_map(|s| point(s.site)).collect());
        let cells = match game.default_site {
            SiteType::Vertex => game.equipment.board.topology.elements(SiteType::Cell),
            _ => &[],
        };
        let corners = cells.iter().map(|cell| {
            let corners = cell.vertices.iter().filter_map(|&v| i32::try_from(v).ok());
            corners.filter_map(|v| point(v).map(Target::any)).collect()
        });
        Self {
            homes,
            regions: regions.collect(),
            tracks: tracks.collect(),
            cells: corners.collect(),
        }
    }

    /// The places a player may be after.
    fn target(&self, winner: usize, chance: &mut dyn Chance) -> Vec<Target> {
        let others = || {
            let homes = self.homes.iter().enumerate();
            let others = homes.filter(|&(owner, _)| owner != winner && owner > 0);
            others.flat_map(|(_, home)| home.iter().cloned())
        };
        let below = |chance: &mut dyn Chance, n: usize| chance.below(n.max(1) as u32) as usize;
        let chosen = match below(chance, 5) {
            0 => {
                let at = below(chance, self.regions.len());
                self.regions.get(at).cloned()
            }
            // Each kind of piece where the others' pieces of that kind began.
            1 => Some(others().collect()),
            2 => self.stretch(winner, chance),
            3 => {
                let at = below(chance, self.cells.len());
                self.cells.get(at).cloned()
            }
            _ => None,
        };
        chosen.unwrap_or_else(|| others().map(|t| Target::any(t.at)).collect())
    }

    /// Some sites in a row on a track, each to hold the same share of the player's pieces.
    fn stretch(&self, winner: usize, chance: &mut dyn Chance) -> Option<Vec<Target>> {
        let below = |chance: &mut dyn Chance, n: usize| chance.below(n.max(1) as u32) as usize;
        let pieces = self.homes.get(winner)?.len();
        let track = self.tracks.get(below(chance, self.tracks.len()))?;
        let shares: Vec<usize> = (1..=pieces)
            .filter(|share| pieces % share == 0 && pieces / share <= track.len())
            .collect();
        let share = *shares.get(below(chance, shares.len()))?;
        let start = below(chance, track.len());
        let sites = track.iter().cycle().skip(start).take(pieces / share);
        let targets = sites.flat_map(|&at| std::iter::repeat_n(Target::any(at), share));
        Some(targets.collect())
    }
}

/// How far the pieces are from the targets, when each target takes one piece.
fn distance(targets: &[Target], mut pieces: Vec<(Option<String>, (f64, f64))>) -> f64 {
    let mut total = 0.0;
    for target in targets {
        let (a, b) = target.at;
        let squared = |(x, y): (f64, f64)| (a - x) * (a - x) + (b - y) * (b - y);
        let fits = |kind: &Option<String>| target.kind.is_none() || *kind == target.kind;
        let each = pieces.iter().enumerate().filter(|(_, piece)| fits(&piece.0));
        let each = each.map(|(at, piece)| (at, squared(piece.1)));
        let Some((at, nearest)) = each.min_by(|a, b| a.1.total_cmp(&b.1)) else {
            continue;
        };
        total += nearest.sqrt();
        pieces.swap_remove(at);
    }
    total
}

/// The likes of one play.
pub(super) struct Taste {
    /// The player it wants to win.
    winner: usize,
    pulls: [f64; 8],
    /// Which sites it likes, by chance.
    ground: u64,
    /// Where it wants its pieces.
    targets: Vec<Target>,
}

impl Taste {
    pub(super) fn draw(winner: usize, places: &Places, chance: &mut dyn Chance) -> Self {
        let targets = places.target(winner, chance);
        let mut pull = || PULLS[chance.below(PULLS.len() as u32) as usize];
        let mut pulls: [f64; 8] = std::array::from_fn(|_| pull());
        // Some think of nothing but getting their pieces there.
        if chance.below(4) == 0 {
            pulls = [0.0, 0.0, 0.0, 0.0, 1.0, -4.0, 0.0, 0.0];
        }
        Self { winner, pulls, ground: u64::from(chance.below(1 << 30)), targets }
    }

    /// How much it likes a position. More is better.
    pub(super) fn score(&self, table: &Table, node: &Node) -> f64 {
        let (mut own, mut others, mut ground) = (0.0, 0.0, 0.0);
        let mut pieces = vec![];
        let held_by_winner = hands(table, node, self.winner);
        // What the winner has in hand, less what the others have.
        let mut held = 0.0;
        for heap in heaps(table, node) {
            let count = f64::from(heap.count);
            let taste = hashed((self.ground, heap.owner, heap.component, heap.site)) % 1024;
            ground += count * taste as f64 / 1024.0;
            if heap.at.is_none() {
                let mine = held_by_winner.iter().any(|hand| hand.contains(&heap.site));
                held += if mine { count } else { -count };
            }
            if heap.owner == self.winner {
                own += count;
                pieces.extend(heap.at.map(|at| (kind(table, node, heap.component), at)));
            } else {
                others += count;
            }
        }
        let mover = node.trial.play().state.turn.mover;
        let moves = node.trial.legal().len() as f64;
        let (mine, theirs) = match mover == self.winner {
            true => (moves, 0.0),
            false => (0.0, moves),
        };
        let scores = &node.trial.standing().scores;
        let score = |player: usize| f64::from(scores.get(player).copied().unwrap_or(0));
        let best_other = (1..scores.len()).filter(|&p| p != self.winner).map(score);
        let lead = score(self.winner) - best_other.fold(0.0, f64::max);
        let near = distance(&self.targets, pieces);
        let features = [own, others, mine / 4.0, theirs / 4.0, lead, near, ground, held];
        features.iter().zip(self.pulls).map(|(feature, pull)| feature * pull).sum()
    }
}
