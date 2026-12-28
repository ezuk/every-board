//! The ways of looking for a line of play that ends as wanted, from cheap to dear. All of them see
//! both sides, so they may play for any outcome.

use std::collections::{HashMap, HashSet};
use std::time::Instant;

use ludii_ai::{Search, can_play};
use ludii_app::chance::Dice;
use ludii_core::budget::CancelFlag;
use ludii_core::chance::Chance;

use super::table::{Node, Table};
use super::taste::{Places, Taste, key};
use crate::chance::JavaChance;

/// The most moves of one turn that are tried one by one.
const MOST_TRIED: usize = 200;
/// The work of one step of the computer player.
const STEP: u64 = 100_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Way {
    /// Random moves.
    Random,
    /// Random moves, but one that ends the game as wanted is always taken.
    Eager,
    /// Moves that a taste likes: ones that take something, come closer or repeat less.
    Tasteful,
    /// Many lines at once, of which those that a taste likes best are kept.
    Beam,
    /// Goes back to promising positions that have been reached and plays on from them at random.
    Explore,
    /// The computer player in one seat and random moves in the others.
    Computer,
    /// The computer player for one side, and tasteful moves that help it for the others.
    Helped,
}

pub(super) const WAYS: [Way; 7] =
    [Way::Random, Way::Eager, Way::Tasteful, Way::Beam, Way::Explore, Way::Computer, Way::Helped];

impl Way {
    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Random => "random",
            Self::Eager => "eager",
            Self::Tasteful => "tasteful",
            Self::Beam => "beam",
            Self::Explore => "explore",
            Self::Computer => "computer",
            Self::Helped => "helped",
        }
    }

    /// Its part of the time.
    pub(super) fn share(self) -> f64 {
        match self {
            Self::Random | Self::Computer | Self::Helped => 1.0,
            Self::Eager | Self::Tasteful => 2.0,
            Self::Beam | Self::Explore => 3.0,
        }
    }

    pub(super) fn suits(self, table: &Table) -> bool {
        !matches!(self, Self::Computer | Self::Helped) || can_play(&table.game).is_ok()
    }
}

/// One attempt at a line of play.
pub(super) struct Attempt<'a> {
    pub(super) table: &'a Table,
    pub(super) way: Way,
    /// Decides the dice and every choice.
    pub(super) number: u64,
    /// Only a line shorter than this is of use.
    pub(super) cap: usize,
    pub(super) until: Instant,
}

/// What an attempt carries along its line.
struct Player<'a> {
    table: &'a Table,
    way: Way,
    chooser: JavaChance,
    taste: Taste,
    /// How often each position has come up.
    seen: HashMap<u64, u32>,
    /// The player the line is meant to favour.
    winner: i32,
    /// How often a tasteful player moves at random instead.
    whim: u32,
    /// How many moves it looks at before choosing.
    sample: usize,
    thinking: Dice,
    work: u64,
}

impl Attempt<'_> {
    /// Plays one line, and gives where it ends if that is as wanted.
    pub(super) fn run(&self) -> Option<Node> {
        let start = self.table.start(self.number.to_le_bytes()).ok()?;
        let mut chooser = JavaChance::restore((!self.number).to_le_bytes());
        let players = self.table.players().max(1);
        let winner = 1 + i32::try_from(chooser.below(players.unsigned_abs())).unwrap_or(0);
        let places = Places::of(self.table, &start);
        let taste = Taste::draw(usize::try_from(winner).unwrap_or(1), &places, &mut chooser);
        let whim = [5, 20, 50][chooser.below(3) as usize];
        let sample = [6, 16, 64][chooser.below(3) as usize];
        let work = [100_000, 400_000, 1_600_000][chooser.below(3) as usize];
        let mut seed = [0x5a; 32];
        seed[..8].copy_from_slice(&self.number.to_le_bytes());
        let mut player = Player {
            table: self.table,
            way: self.way,
            chooser,
            taste,
            seen: HashMap::new(),
            winner,
            whim,
            sample,
            thinking: Dice::new(seed),
            work,
        };
        match self.way {
            Way::Beam => player.beam(start, self.cap, self.until),
            Way::Explore => player.explore(start, self.cap, self.until),
            _ => player.line(start, self.cap, self.until),
        }
    }
}

impl Player<'_> {
    fn line(&mut self, mut node: Node, cap: usize, until: Instant) -> Option<Node> {
        while !node.trial.is_over() && node.turns + 1 < cap && Instant::now() < until {
            node = self.next(&node)?;
            if self.table.is_met(&node) {
                return Some(node);
            }
        }
        None
    }

    /// Any of the moves, or of each player's moves where all move at once.
    fn any(&mut self, node: &Node) -> Vec<usize> {
        let legal = node.trial.legal();
        if !self.table.is_together(node) {
            let bound = u32::try_from(legal.len()).unwrap_or(u32::MAX);
            return match bound {
                0 => vec![],
                bound => vec![self.chooser.below(bound) as usize],
            };
        }
        let active = node.trial.play().standing.active_players();
        let mut choices = vec![];
        for player in active {
            let theirs: Vec<usize> =
                (0..legal.len()).filter(|&at| legal[at].mover == player).collect();
            if let Ok(bound @ 1..) = u32::try_from(theirs.len()) {
                choices.push(theirs[self.chooser.below(bound) as usize]);
            }
        }
        choices
    }

    /// Up to `most` of the moves, in a random order.
    fn some(&mut self, node: &Node, most: usize) -> Vec<Vec<usize>> {
        if self.table.is_together(node) {
            return (0..most).map(|_| self.any(node)).collect();
        }
        let mut all: Vec<usize> = (0..node.trial.legal().len()).collect();
        let kept = all.len().min(most);
        for at in 0..kept {
            let rest = u32::try_from(all.len() - at).unwrap_or(1);
            all.swap(at, at + self.chooser.below(rest) as usize);
        }
        all.truncate(kept);
        all.into_iter().map(|at| vec![at]).collect()
    }

    fn any_next(&mut self, node: &Node) -> Option<Node> {
        let choices = self.any(node);
        self.table.after(node, choices)
    }

    fn next(&mut self, node: &Node) -> Option<Node> {
        let mover = i32::try_from(node.trial.play().state.turn.mover).unwrap_or(0);
        let own = node.trial.seat_of(mover) == self.winner;
        match self.way {
            Way::Random | Way::Beam | Way::Explore => self.any_next(node),
            Way::Eager => self.eager(node),
            Way::Tasteful => self.tasteful(node),
            Way::Computer if own => self.computer(node, mover),
            Way::Computer => self.any_next(node),
            Way::Helped if own => self.computer(node, mover),
            Way::Helped => self.tasteful(node),
        }
    }

    fn eager(&mut self, node: &Node) -> Option<Node> {
        self.eager_among(node, MOST_TRIED)
    }

    /// Any move, after looking among so many for one that ends the game as wanted.
    fn eager_among(&mut self, node: &Node, most: usize) -> Option<Node> {
        for choices in self.some(node, most) {
            if let Some(next) = self.table.after(node, choices)
                && self.table.is_met(&next)
            {
                return Some(next);
            }
        }
        self.any_next(node)
    }

    /// How much a position is liked, less for one that has come up before.
    fn worth(&mut self, next: &Node) -> f64 {
        let often = self.seen.get(&key(self.table, next)).copied().unwrap_or(0);
        let noise = f64::from(self.chooser.below(1000)) / 1000.0;
        self.taste.score(self.table, next) - 8.0 * f64::from(often) + noise
    }

    fn tasteful(&mut self, node: &Node) -> Option<Node> {
        if self.chooser.below(100) < self.whim {
            return self.any_next(node);
        }
        let mut best: Option<(f64, Node)> = None;
        for choices in self.some(node, self.sample) {
            let Some(next) = self.table.after(node, choices) else { continue };
            if self.table.is_met(&next) {
                return Some(next);
            }
            // An ending of another kind is the last resort.
            let worth = if next.trial.is_over() { f64::MIN } else { self.worth(&next) };
            if best.as_ref().is_none_or(|(most, _)| worth > *most) {
                best = Some((worth, next));
            }
        }
        let next = best?.1;
        *self.seen.entry(key(self.table, &next)).or_default() += 1;
        Some(next)
    }

    fn computer(&mut self, node: &Node, mover: i32) -> Option<Node> {
        if self.table.is_together(node) {
            return self.any_next(node);
        }
        let mut search = Search::new(mover);
        for _ in 0..self.work / STEP {
            search.think(
                &self.table.game,
                &node.trial,
                &mut self.thinking,
                STEP,
                &CancelFlag::new(),
            );
        }
        match search.best(&self.table.game, &node.trial) {
            Some(best) => self.table.after(node, vec![best]),
            None => self.any_next(node),
        }
    }

    fn beam(&mut self, start: Node, cap: usize, until: Instant) -> Option<Node> {
        let width = [4, 32, 256][self.chooser.below(3) as usize];
        let branch = [4, 12, 48][self.chooser.below(3) as usize];
        let mut beam = vec![start];
        while !beam.is_empty() {
            let mut found: Vec<(f64, u64, Node)> = vec![];
            let mut fresh = HashSet::new();
            for node in &beam {
                if Instant::now() >= until || node.turns + 1 >= cap {
                    return None;
                }
                for choices in self.some(node, branch) {
                    let Some(next) = self.table.after(node, choices) else { continue };
                    if self.table.is_met(&next) {
                        return Some(next);
                    }
                    let key = key(self.table, &next);
                    if !next.trial.is_over() && fresh.insert(key) {
                        found.push((self.worth(&next), key, next));
                    }
                }
            }
            found.sort_by(|a, b| b.0.total_cmp(&a.0));
            found.truncate(width);
            beam = found
                .into_iter()
                .map(|(_, key, node)| {
                    *self.seen.entry(key).or_default() += 1;
                    node
                })
                .collect();
        }
        None
    }

    fn explore(&mut self, start: Node, cap: usize, until: Instant) -> Option<Node> {
        let mut archive = Archive::default();
        archive.offer(self.cell(&start), 0.0, start);
        while Instant::now() < until {
            let mut node = archive.choose(&mut self.chooser)?;
            for _ in 0..4 + self.chooser.below(60) {
                if node.turns + 1 >= cap || Instant::now() >= until {
                    break;
                }
                let next = self.eager_among(&node, 4)?;
                if self.table.is_met(&next) {
                    return Some(next);
                }
                if next.trial.is_over() {
                    break;
                }
                let worth = self.taste.score(self.table, &next);
                archive.offer(self.cell(&next), worth, next.clone());
                node = next;
            }
        }
        None
    }

    /// Positions that are about as far along share a place in the archive.
    fn cell(&self, node: &Node) -> u64 {
        let worth = self.taste.score(self.table, node);
        let mover = node.trial.play().state.turn.mover as u64;
        ((worth / 2.0).floor() as i64).unsigned_abs() << 8
            | u64::from(worth < 0.0) << 7
            | (node.turns as u64 / 40) << 40
            | mover
    }
}

/// The most positions that are kept to go back to.
const MOST_KEPT: usize = 4_000;

/// Positions to go on from, each with how much it is liked and how often it has been chosen.
#[derive(Default)]
struct Archive {
    kept: Vec<(f64, u32, Node)>,
    cells: HashMap<u64, usize>,
}

impl Archive {
    /// Keeps a position that is the first of its cell, or the soonest.
    fn offer(&mut self, cell: u64, worth: f64, node: Node) {
        match self.cells.get(&cell) {
            Some(&at) if node.turns < self.kept[at].2.turns => {
                self.kept[at] = (worth, self.kept[at].1, node);
            }
            Some(_) => {}
            None if self.kept.len() < MOST_KEPT => {
                self.cells.insert(cell, self.kept.len());
                self.kept.push((worth, 0, node));
            }
            None => {}
        }
    }

    /// The best of a few, where one that has often been chosen counts for less.
    fn choose(&mut self, chance: &mut dyn Chance) -> Option<Node> {
        let bound = u32::try_from(self.kept.len()).ok().filter(|&n| n > 0)?;
        let liked = |(worth, chosen, _): &(f64, u32, Node)| *worth - 3.0 * f64::from(*chosen);
        let few = (0..6).map(|_| chance.below(bound) as usize);
        let best = few.max_by(|&a, &b| liked(&self.kept[a]).total_cmp(&liked(&self.kept[b])))?;
        self.kept[best].1 += 1;
        Some(self.kept[best].2.clone())
    }
}
