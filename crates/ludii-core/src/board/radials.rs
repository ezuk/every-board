//! Radials: the lines of sites that run from a site in each direction.

use std::sync::{LazyLock, OnceLock};

use super::geometry::{Point, ascending};
use super::graph::Graph;
use super::lists::Lists;
use super::steps::{Steps, bearing};
use super::work::{Work, too_large};
use crate::direction::{Direction, Facing};
use crate::error::Error;
use crate::maths;
use crate::site::SiteType;

/// Most sites that all the radials of one kind may hold together.
const MAX_SITES: usize = 8_000_000;

const NONE: u32 = u32::MAX;

/// Most sites of a board that a table of the pairs in line is made for.
const MAX_TABLED: usize = 4096;

/// The bend below which two radials from a site run opposite ways.
static OPPOSITE_BEND: LazyLock<f64> = LazyLock::new(|| maths::tan(0.1));

/// Which direction a radial runs in and where its opposite is.
#[derive(Clone, Copy, Debug)]
struct Line {
    direction: Direction,
    opposite: u32,
}

/// The radials of every site of one kind.
#[derive(Clone, Debug, Default)]
pub(crate) struct Radials {
    /// The sites of each radial, the first being where it starts.
    paths: Lists<i32>,
    lines: Vec<Line>,
    /// The radials of each site, clockwise from north.
    of_site: Lists<u32>,
    /// The radials of each site under each direction, ordered by direction.
    listed: Lists<(Direction, u32)>,
    /// Those of them that do not retrace another, seen from the other side.
    distinct: Lists<(Direction, u32)>,
    /// One bit for each pair of sites that a radial joins, made when first needed.
    in_line: OnceLock<Vec<u64>>,
}

/// One radial.
#[derive(Clone, Copy)]
pub struct Radial<'a> {
    radials: &'a Radials,
    index: u32,
}

impl<'a> Radial<'a> {
    /// Its sites, the first being where it starts. There are at least two.
    pub fn sites(self) -> &'a [i32] {
        self.radials.paths.get(self.index as usize)
    }

    /// The sites after its start, `count` of them at most.
    pub(crate) fn ahead(self, count: i32) -> &'a [i32] {
        let ahead = &self.sites()[1..];
        let count = usize::try_from(count).unwrap_or(0);
        &ahead[..count.min(ahead.len())]
    }

    /// Whether a site comes after its start.
    pub(crate) fn leads_to(self, site: i32) -> bool {
        self.sites()[1..].contains(&site)
    }

    /// The direction it was followed in.
    pub fn direction(self) -> Direction {
        self.radials.lines[self.index as usize].direction
    }

    /// The radial that leaves the same site the other way, if there is one.
    pub fn opposite(self) -> Option<Self> {
        let index = self.radials.lines[self.index as usize].opposite;
        (index != NONE).then_some(Self { index, ..self })
    }

    /// Its place among all the radials of its site, in the order of
    /// [`Topology::all_radials`](super::Topology::all_radials).
    pub fn number(self) -> usize {
        let start = self.sites()[0] as usize;
        let all = self.radials.of_site.get(start);
        all.iter().position(|&index| index == self.index).unwrap_or(0)
    }
}

fn site_index(site: i32) -> usize {
    usize::try_from(site).unwrap_or(usize::MAX)
}

impl Radials {
    /// Whether some radial leads from one site to another. On a very large board the answer is
    /// always yes.
    pub(crate) fn in_line(&self, from: i32, to: i32) -> bool {
        let count = self.of_site.len();
        if count > MAX_TABLED {
            return true;
        }
        let (from, to) = (site_index(from), site_index(to));
        if from >= count || to >= count {
            return false;
        }
        let table = self.in_line.get_or_init(|| self.pairs_in_line(count));
        let at = from * count + to;
        table[at / 64] & (1 << (at % 64)) != 0
    }

    fn pairs_in_line(&self, count: usize) -> Vec<u64> {
        let mut table = vec![0; (count * count).div_ceil(64)];
        for index in 0..self.lines.len() {
            let path = self.paths.get(index);
            for &site in &path[1..] {
                let at = site_index(path[0]) * count + site_index(site);
                table[at / 64] |= 1 << (at % 64);
            }
        }
        table
    }

    /// Every radial from `site`.
    pub(crate) fn all(&self, site: i32) -> impl ExactSizeIterator<Item = Radial<'_>> {
        let indices = self.of_site.get(site_index(site));
        indices.iter().map(|&index| Radial { radials: self, index })
    }

    /// The radials from `site` under `direction`.
    pub(crate) fn under(
        &self,
        site: i32,
        direction: Direction,
        distinct: bool,
    ) -> impl ExactSizeIterator<Item = Radial<'_>> {
        let lists = if distinct { &self.distinct } else { &self.listed };
        let entries = lists.get(site_index(site));
        let start = entries.partition_point(|entry| entry.0 < direction);
        let end = entries.partition_point(|entry| entry.0 <= direction);
        entries[start..end].iter().map(|&(_, index)| Radial { radials: self, index })
    }
}

/// The radials of one site while they are being found. Numbers are positions in `found`.
#[derive(Default)]
struct Found {
    paths: Vec<Vec<u32>>,
    lines: Vec<Line>,
    listed: Vec<Vec<u32>>,
}

/// Follows the steps of every site of one kind as far as they go.
pub(crate) fn radials(
    graph: &Graph,
    steps: &Steps,
    kind: SiteType,
    total: u64,
    work: Work,
) -> Result<Radials, Error> {
    let steps = &steps[kind.index()];
    let count = graph.count(kind);
    let at: Vec<Point> = (0..count).map(|id| graph.position(kind, id)).collect();
    let directions: Vec<Direction> =
        Direction::EVERY.iter().copied().filter(|d| total & d.bit() != 0).collect();
    // The sites that each site steps to in each direction that radials can follow.
    let next = |from: u32, direction: Direction| {
        let found = steps.get(from as usize).iter();
        found
            .filter(move |step| step.kind() == kind && step.goes_to_kind(direction))
            .map(|step| step.to() as u32)
    };

    let tolerance = maths::tan(0.25);
    let mut all = Radials::default();
    let mut on_path = vec![false; count];
    let (mut path, mut waiting, mut best) = (vec![], vec![], vec![]);
    for id in 0..count {
        let mut found = Found { listed: vec![vec![]; Direction::EVERY.len()], ..Found::default() };
        for &direction in &directions {
            let ways = matches!(
                direction,
                Direction::CW | Direction::CCW | Direction::In | Direction::Out
            );
            for first in next(id as u32, direction) {
                path.push(id as u32);
                on_path[id] = true;
                // Sites still to try, with the length of the path that leads to them.
                waiting.push((1, first));
                while let Some((length, site)) = waiting.pop() {
                    for gone in path.drain(length..) {
                        on_path[gone as usize] = false;
                    }
                    if on_path[site as usize] && length > 1 {
                        found.add(&path, direction, &at, work)?;
                        continue;
                    }
                    path.push(site);
                    on_path[site as usize] = true;
                    let previous = at[path[length - 1] as usize];
                    let current = at[site as usize];
                    best.clear();
                    let mut least = tolerance;
                    for onward in next(site, direction) {
                        work.charge(1)?;
                        if ways {
                            best.push(onward);
                            break;
                        }
                        let bend = bend(previous, current, at[onward as usize]);
                        if bend < least {
                            least = bend;
                            best.clear();
                            best.push(onward);
                            if bend == 0.0 {
                                break;
                            }
                        } else if bend == least {
                            best.push(onward);
                        }
                    }
                    if best.is_empty() {
                        found.add(&path, direction, &at, work)?;
                    } else {
                        work.charge(best.len())?;
                        waiting.extend(best.iter().rev().map(|&site| (path.len(), site)));
                    }
                }
                for gone in path.drain(..) {
                    on_path[gone as usize] = false;
                }
            }
        }
        all.keep(found, &at, work)?;
        if all.paths.total() > MAX_SITES {
            return Err(too_large("The board has too many lines of sites"));
        }
    }
    Ok(all)
}

/// How sharply the way bends at `b`, as the tangent of the angle.
fn bend(a: Point, b: Point, c: Point) -> f64 {
    let (vx, vy, vz) = (b.x - a.x, b.y - a.y, b.z - a.z);
    let (ux, uy, uz) = (c.x - b.x, c.y - b.y, c.z - b.z);
    let dot = ux * vx + uy * vy + uz * vz;
    if dot <= 0.0 {
        return f64::INFINITY;
    }
    let (x, y, z) = (vy * uz - vz * uy, vz * ux - vx * uz, vx * uy - vy * ux);
    (x * x + y * y + z * z).sqrt() / dot
}

impl Found {
    /// Keeps a radial unless it is already there, and pairs it with its opposite.
    fn add(
        &mut self,
        path: &[u32],
        direction: Direction,
        at: &[Point],
        work: Work,
    ) -> Result<(), Error> {
        use Direction::{CCW, CW, In, Out};
        work.charge(self.paths.len() + path.len())?;
        let same = self.listed[direction as usize].iter();
        if same.into_iter().any(|&other| self.paths[other as usize] == path) {
            return Ok(());
        }
        let new = self.paths.len() as u32;
        let mut line = Line { direction, opposite: NONE };
        let specific = |d: Direction| Facing::new(d).is_some();
        let origin = at[path[0] as usize];
        let second = at[path[1] as usize];
        for (other, old) in self.lines.iter_mut().enumerate() {
            let paired =
                matches!((direction, old.direction), (CW, CCW) | (CCW, CW) | (In, Out) | (Out, In))
                    || (specific(direction) && specific(old.direction)
                        || direction == old.direction)
                        && bend(second, origin, at[self.paths[other][1] as usize]) < *OPPOSITE_BEND;
            if paired {
                // Only the first pairing is kept on either side.
                if line.opposite == NONE {
                    line.opposite = other as u32;
                }
                if old.opposite == NONE {
                    old.opposite = new;
                }
            }
        }
        self.paths.push(path.to_vec());
        self.lines.push(line);
        self.listed[direction as usize].push(new);
        Ok(())
    }
}

impl Radials {
    /// Adds the radials of one site, ordering them and working out the lists by direction.
    fn keep(&mut self, mut found: Found, at: &[Point], work: Work) -> Result<(), Error> {
        use Direction::{CCW, CW, In, Out, Rotational};
        work.charge(found.paths.len() * 4 + 1)?;
        let mut rotational = std::mem::take(&mut found.listed[Rotational as usize]);
        for direction in [In, Out, CW, CCW] {
            rotational.extend(&found.listed[direction as usize]);
        }
        // Drop a radial that begins another one, the later of two equals first.
        for n in (0..rotational.len()).rev() {
            let short = &found.paths[rotational[n] as usize];
            work.charge(rotational.len())?;
            let covered = rotational
                .iter()
                .enumerate()
                .any(|(other, &long)| other != n && found.paths[long as usize].starts_with(short));
            if covered {
                rotational.remove(n);
            }
        }
        found.listed[Rotational as usize] = rotational;

        let scores: Vec<f64> = found
            .paths
            .iter()
            .map(|path| bearing(at[path[0] as usize], at[path[1] as usize]))
            .collect();
        let sort = |list: &mut Vec<u32>| {
            list.sort_by(|&a, &b| ascending(scores[a as usize], scores[b as usize]));
        };

        let base = self.lines.len() as u32;
        let mut order: Vec<u32> = (0..found.paths.len() as u32).collect();
        sort(&mut order);
        let mut number = vec![0; order.len()];
        for (n, &old) in order.iter().enumerate() {
            number[old as usize] = base + n as u32;
        }

        let (mut listed, mut distinct) = (vec![], vec![]);
        for (&direction, list) in Direction::EVERY.iter().zip(&mut found.listed) {
            if list.is_empty() {
                continue;
            }
            let mut apart: Vec<u32> = vec![];
            for &radial in list.iter() {
                work.charge(apart.len() + 1)?;
                let path = &found.paths[radial as usize];
                let retraced = apart.iter().any(|&other| {
                    let opposite = found.lines[other as usize].opposite;
                    opposite != NONE && found.paths[opposite as usize] == *path
                });
                if !retraced {
                    apart.push(radial);
                }
            }
            sort(list);
            sort(&mut apart);
            listed.extend(list.iter().map(|&r| (direction, number[r as usize])));
            distinct.extend(apart.iter().map(|&r| (direction, number[r as usize])));
        }
        for &old in &order {
            let line = found.lines[old as usize];
            let opposite = number.get(line.opposite as usize).copied().unwrap_or(NONE);
            self.lines.push(Line { opposite, ..line });
            self.paths.push(found.paths[old as usize].iter().map(|&site| site as i32));
        }
        self.of_site.push(base..self.lines.len() as u32);
        self.listed.push(listed);
        self.distinct.push(distinct);
        Ok(())
    }
}
