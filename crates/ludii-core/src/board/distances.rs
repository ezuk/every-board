//! How many steps lie between sites.

use std::collections::VecDeque;
use std::sync::OnceLock;

use super::relations::{Relation, Relations};
use crate::budget::Budget;

/// The places that distances are worked out to when a board is built.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Goal {
    /// The nearest corner.
    Corners,
    /// The nearest site on the outline.
    Sides,
    /// The nearest centre.
    Centre,
}

/// The distances from one site to every site.
type Row = OnceLock<Box<[i32]>>;

/// The distances from each site for each relation, worked out when first asked for.
#[derive(Clone, Debug, Default)]
pub(crate) struct Table([OnceLock<Vec<Row>>; 5]);

impl Table {
    /// Steps from `from` to each site. Zero for itself and for sites that cannot be reached.
    ///
    /// Empty if there is no such site or the budget has run out.
    pub(crate) fn from(
        &self,
        relations: &Relations,
        sites: usize,
        from: i32,
        relation: Relation,
        budget: &Budget,
    ) -> &[i32] {
        let rows = self.0[relation as usize].get_or_init(|| vec![OnceLock::new(); sites]);
        let Some((start, row)) = usize::try_from(from).ok().and_then(|i| Some((i, rows.get(i)?)))
        else {
            return &[];
        };
        if let Some(found) = row.get() {
            return found;
        }
        if !budget.to_keep(|| budget.spend(u32::try_from(sites).unwrap_or(u32::MAX))) {
            return &[];
        }
        row.get_or_init(|| {
            let mut distances = vec![0; sites];
            let mut waiting = VecDeque::from([start]);
            while let Some(site) = waiting.pop_front() {
                for &next in relations.neighbours(site as i32, relation) {
                    let next = next as usize;
                    if next != start && distances[next] == 0 {
                        distances[next] = distances[site] + 1;
                        waiting.push_back(next);
                    }
                }
            }
            distances.into()
        })
    }
}

/// Distances from every site to the nearest of `seeds`, counted as Java counts them.
pub(crate) fn to_nearest(
    relations: &Relations,
    sites: usize,
    seeds: &[i32],
    budget: &mut impl FnMut(usize) -> bool,
) -> Vec<i32> {
    let mut distances = vec![-1; sites];
    // The largest distance ever written, which a later seed may have lowered since.
    let mut largest = -1;
    let mut seeded = vec![false; sites];
    let around = |site: i32| relations.neighbours(site, Relation::Adjacent);
    let (mut level, mut onward) = (vec![], vec![]);
    for &seed in seeds {
        distances[seed as usize] = 0;
        seeded[seed as usize] = true;
        level.clear();
        level.extend_from_slice(around(seed));
        let mut distance = 0;
        while !level.is_empty() {
            distance += 1;
            if !budget(level.len()) {
                return distances;
            }
            onward.clear();
            for &site in &level {
                let n = site as usize;
                let known = distances[n];
                if seeded[n] || (known > 0 && known <= distance) {
                    continue;
                }
                largest = largest.max(distance);
                distances[n] = distance;
                onward.extend_from_slice(around(site));
            }
            std::mem::swap(&mut level, &mut onward);
        }
    }
    for distance in &mut distances {
        if *distance == -1 {
            *distance = largest + 1;
        }
    }
    distances
}
