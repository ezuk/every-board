//! The earlier positions of a session. Keeping every one takes gigabytes in a long game, so only
//! the latest and every [`SPACING`]th are kept, and the others are played again from those.

use ludii_core::budget::Budget;
use ludii_core::chance::Chance;
use ludii_core::error::Error;
use ludii_core::game::MatchTrial;

use super::{Made, Moment};
use crate::load::Loaded;

/// How many of the latest positions are kept.
const RECENT: usize = 64;
/// How far apart the older positions are that are kept.
const SPACING: usize = 64;

/// One earlier point in time.
#[derive(Clone, Debug)]
struct Past<C> {
    made: Option<Made>,
    round: usize,
    position: Option<Box<(MatchTrial, C)>>,
}

/// Every earlier point in time, oldest first. The first is always kept.
#[derive(Clone, Debug)]
pub(super) struct History<C>(Vec<Past<C>>);

impl<C> Default for History<C> {
    fn default() -> Self {
        Self(vec![])
    }
}

impl<C: Chance + Clone> History<C> {
    pub(super) fn len(&self) -> usize {
        self.0.len()
    }

    pub(super) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// What led to each point, except to the start.
    pub(super) fn made(&self) -> impl DoubleEndedIterator<Item = Option<&Made>> {
        self.0.iter().map(|past| past.made.as_ref())
    }

    /// The round of a match that each point belongs to.
    pub(super) fn rounds(&self) -> impl Iterator<Item = usize> {
        self.0.iter().map(|past| past.round)
    }

    /// The round of the point with a number.
    pub(super) fn round(&self, number: usize) -> Option<usize> {
        self.0.get(number).map(|past| past.round)
    }

    /// The latest of the earlier positions, which is always kept.
    pub(super) fn latest(&self) -> Option<&MatchTrial> {
        self.0.last()?.position.as_deref().map(|(trial, _)| trial)
    }

    pub(super) fn push(&mut self, moment: Moment<C>) {
        let Moment { trial, dice, made } = moment;
        let (round, position) = (trial.round(), Some(Box::new((trial, dice))));
        self.0.push(Past { made, round, position });
        let older = self.0.len().checked_sub(RECENT + 1);
        if let Some(older) = older.filter(|at| at % SPACING != 0) {
            self.0[older].position = None;
        }
    }

    /// The point with a number, played again if its position was not kept.
    pub(super) fn moment(
        &self,
        number: usize,
        loaded: &Loaded,
        budget: &Budget,
    ) -> Result<Option<Moment<C>>, Error> {
        Ok(self.since_kept(number, number, loaded, budget)?.pop())
    }

    /// Goes back to the point with a number, and forgets it and all after it. The next step back
    /// often needs the points just before, so what had to be played again of those stays.
    pub(super) fn back_to(
        &mut self,
        number: usize,
        loaded: &Loaded,
        budget: &Budget,
    ) -> Result<Option<Moment<C>>, Error> {
        let mut played = self.since_kept(number.saturating_sub(1), number, loaded, budget)?;
        let Some(wanted) = played.pop() else { return Ok(None) };
        self.0.truncate(number);
        for (past, moment) in self.0.iter_mut().rev().zip(played.into_iter().rev()) {
            past.position.get_or_insert_with(|| Box::new((moment.trial, moment.dice)));
        }
        Ok(Some(wanted))
    }

    /// Every point from the closest one up to `from` whose position was kept, up to `number`.
    /// Nothing if there is no such point.
    fn since_kept(
        &self,
        from: usize,
        number: usize,
        loaded: &Loaded,
        budget: &Budget,
    ) -> Result<Vec<Moment<C>>, Error> {
        let Some(points) = self.0.get(..=number) else { return Ok(vec![]) };
        let kept = |past: &Past<C>| {
            let (trial, dice) = past.position.as_deref()?.clone();
            Some(Moment { trial, dice, made: past.made.clone() })
        };
        let first = points[..=from].iter().rposition(|past| past.position.is_some());
        let mut played: Vec<Moment<C>> = vec![];
        for past in first.map_or(&[][..], |first| &points[first..]) {
            let next = match (kept(past), played.last(), &past.made) {
                (Some(kept), ..) => kept,
                (None, Some(before), Some(made)) => {
                    before.after(loaded, made.choices.clone(), budget)?
                }
                _ => return Ok(vec![]),
            };
            played.push(next);
        }
        Ok(played)
    }
}
