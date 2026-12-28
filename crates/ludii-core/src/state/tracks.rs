//! How many of each component are at each position of each track, for tracks that loop back.

use std::collections::BTreeMap;
use std::sync::Arc;

use super::kept::{Kept, Rewind};
use super::layout::Layout;

/// The unchanging part of one track.
#[derive(Debug)]
pub(crate) struct TrackSites {
    positions: usize,
    /// The positions at which each site appears, ascending.
    of_site: BTreeMap<i32, Vec<usize>>,
}

impl TrackSites {
    pub(crate) fn new(sites: &[i32]) -> Self {
        let mut of_site: BTreeMap<i32, Vec<usize>> = BTreeMap::new();
        for (position, &site) in sites.iter().enumerate() {
            of_site.entry(site).or_default().push(position);
        }
        Self { positions: sites.len(), of_site }
    }
}

/// Counts of components along tracks. A count may go negative.
#[derive(Clone, Debug, PartialEq)]
pub struct Tracks {
    layout: Arc<Layout>,
    /// For each track, the counts of each component at each position.
    counts: Arc<Vec<Kept<i32>>>,
}

impl Tracks {
    pub(crate) fn new(layout: Arc<Layout>) -> Self {
        let whats = layout.features.owners.len();
        let counts = layout.tracks.iter().map(|t| vec![0; t.positions * whats].into()).collect();
        Self { layout, counts: Arc::new(counts) }
    }

    pub(crate) fn each_list(&mut self, act: &mut dyn FnMut(&mut dyn Rewind)) {
        if !self.counts.is_empty() {
            Arc::make_mut(&mut self.counts).iter_mut().for_each(|counts| act(counts));
        }
    }

    /// The number of tracks counted.
    pub fn len(&self) -> usize {
        self.counts.len()
    }

    /// Whether no tracks are counted.
    pub fn is_empty(&self) -> bool {
        self.counts.is_empty()
    }

    fn at(&self, track: usize, what: i32, position: usize) -> Option<usize> {
        let positions = self.layout.tracks.get(track)?.positions;
        let what = usize::try_from(what).ok()?;
        (position < positions && what < self.layout.features.owners.len())
            .then(|| what * positions + position)
    }

    /// The number of a component at a position.
    pub fn count(&self, track: usize, what: i32, position: usize) -> i32 {
        let at = self.at(track, what, position);
        at.and_then(|at| self.counts.get(track)?.get(at)).copied().unwrap_or(0)
    }

    /// Adds to, or with a negative `change` takes from, the number at a position.
    pub fn add(&mut self, track: usize, what: i32, change: i32, position: usize) {
        if let Some(at) = self.at(track, what, position)
            && let Some(count) =
                Arc::make_mut(&mut self.counts).get_mut(track).and_then(|c| c.edit(at))
        {
            *count = count.wrapping_add(change);
        }
    }

    /// The positions where the number of a component is not zero, ascending.
    pub fn positions_with(&self, track: usize, what: i32) -> impl Iterator<Item = usize> + '_ {
        let positions = self.layout.tracks.get(track).map_or(0, |t| t.positions);
        (0..positions).filter(move |&p| self.count(track, what, p) != 0)
    }

    /// The positions at which a site appears, ascending.
    pub fn positions_of(&self, track: usize, site: i32) -> &[usize] {
        let positions = self.layout.tracks.get(track).and_then(|t| t.of_site.get(&site));
        positions.map_or(&[], Vec::as_slice)
    }

    /// The positions of a site that come after `position`.
    pub fn positions_after(&self, track: usize, site: i32, position: usize) -> &[usize] {
        let all = self.positions_of(track, site);
        &all[all.partition_point(|&p| p <= position)..]
    }
}
