//! Limits on how much work one call may do, and a way to stop it from another thread.

use std::cell::Cell;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::error::{Error, ErrorKind, Stage};

/// A switch that stops work in progress. Clones share the same switch.
#[derive(Clone, Debug, Default)]
pub struct CancelFlag(Arc<AtomicBool>);

impl CancelFlag {
    /// A switch that has not been pressed.
    pub fn new() -> Self {
        Self::default()
    }

    /// Asks the work holding this flag to stop as soon as it can.
    pub fn cancel(&self) {
        self.0.store(true, Ordering::Relaxed);
    }

    /// Whether [`cancel`](Self::cancel) has been called.
    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
}

/// Why work stopped before it finished.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    /// The caller pressed the [`CancelFlag`].
    Cancelled,
    /// The work limit ran out.
    OutOfBudget,
    /// A rule asked for something impossible, as the text explains.
    Impossible(&'static str),
    /// The rules for the setup name a site that does not exist.
    NoSuchSite(i32),
}

/// How many things rules may make in one call, not counting those that only a test looked at. They
/// fit in the memory of a phone.
const MOST_KEPT: usize = 1 << 21;

/// How many times rules may look ahead from a position that they are looking ahead to already. The
/// stack of every app has room for that.
const DEEPEST: usize = 256;

/// The work one call may still do.
///
/// Every loop that can run long spends from it. A unit is roughly one small step, such as testing one
/// site. Once it stops, it stays stopped, so a loop that only checks [`stopped`](Self::stopped) at its
/// end still notices.
#[derive(Debug)]
pub struct Budget {
    /// What was allowed at first.
    whole: u64,
    left: Cell<u64>,
    until_check: Cell<u32>,
    stopped: Cell<Option<Stop>>,
    /// How many moves and long lists of changes have been made and are still there.
    kept: Cell<usize>,
    /// How many looks ahead are going on, one inside the other.
    depth: Cell<usize>,
    cancel: CancelFlag,
}

/// Units spent between looks at the cancel flag.
const CHECK_EVERY: u32 = 1024;

impl Budget {
    /// Allows `units` of work, stopping early if `cancel` is pressed.
    pub fn new(units: u64, cancel: CancelFlag) -> Self {
        let stopped = cancel.is_cancelled().then_some(Stop::Cancelled);
        Self {
            whole: units,
            left: Cell::new(units),
            until_check: Cell::new(CHECK_EVERY),
            stopped: Cell::new(stopped),
            kept: Cell::new(0),
            depth: Cell::new(0),
            cancel,
        }
    }

    /// Allows any amount of work. For tests and tools only.
    pub fn unlimited() -> Self {
        Self::new(u64::MAX, CancelFlag::new())
    }

    /// Spends `units` and says whether work may continue.
    #[must_use]
    pub fn spend(&self, units: u32) -> bool {
        if self.stopped.get().is_some() {
            return false;
        }
        match self.left.get().checked_sub(u64::from(units)) {
            Some(left) => self.left.set(left),
            None => {
                self.stopped.set(Some(Stop::OutOfBudget));
                return false;
            }
        }
        match self.until_check.get().checked_sub(units) {
            Some(next) => self.until_check.set(next),
            None => {
                self.until_check.set(CHECK_EVERY);
                if self.cancel.is_cancelled() {
                    self.stopped.set(Some(Stop::Cancelled));
                    return false;
                }
            }
        }
        true
    }

    /// How many units can still be spent, so that a caller can tell what a piece of work cost.
    pub fn left(&self) -> u64 {
        self.left.get()
    }

    /// Works something out that is kept, so that later calls get it free. It can use as much as was
    /// allowed at first, and is not counted. So the rest costs the same whatever was kept before.
    pub(crate) fn to_keep<T>(&self, work: impl FnOnce() -> T) -> T {
        let left = self.left.replace(self.whole);
        let result = work();
        self.left.set(left);
        result
    }

    /// Stops all work because a rule cannot be carried out. An earlier reason to stop stays.
    pub fn fail(&self, why: &'static str) {
        self.stop(Stop::Impossible(why));
    }

    /// Stops all work, unless something else has stopped it already.
    pub(crate) fn stop(&self, why: Stop) {
        self.stopped.set(self.stopped.get().or(Some(why)));
    }

    /// How many moves and changes there are.
    pub(crate) fn kept(&self) -> usize {
        self.kept.get()
    }

    /// Makes room for more moves or changes, and says whether work may continue.
    #[must_use]
    pub(crate) fn keep(&self, more: usize) -> bool {
        self.keep_up_to(self.kept.get().saturating_add(more))
    }

    /// Makes room for this many moves and changes in all, and says whether work may continue.
    #[must_use]
    pub(crate) fn keep_up_to(&self, all: usize) -> bool {
        self.kept.set(self.kept.get().max(all));
        if self.kept.get() > MOST_KEPT {
            self.fail("The rules make more moves than there is room for");
        }
        !self.is_spent()
    }

    /// Does something whose moves are gone afterwards, or no longer count.
    pub(crate) fn letting_go<T>(&self, work: impl FnOnce() -> T) -> T {
        let kept = self.kept.get();
        let result = work();
        self.kept.set(kept);
        result
    }

    /// Looks ahead. All work stops if that leads to more of the same without end.
    pub(crate) fn passing<T>(&self, look: impl FnOnce() -> T) -> T {
        let depth = self.depth.get();
        if depth == DEEPEST {
            self.fail("The rules look ahead without end");
        }
        self.depth.set(depth + 1);
        let seen = self.letting_go(look);
        self.depth.set(depth);
        seen
    }

    /// Like [`spend`](Self::spend), for code that returns errors.
    pub fn charge(&self, units: u32, stage: Stage) -> Result<(), Error> {
        if self.spend(units) { Ok(()) } else { self.check(stage) }
    }

    /// Whether work has to stop.
    pub fn is_spent(&self) -> bool {
        self.stopped.get().is_some()
    }

    /// Why work stopped, if it did.
    pub fn stopped(&self) -> Option<Stop> {
        self.stopped.get()
    }

    /// Turns a stop into an error.
    pub fn check(&self, stage: Stage) -> Result<(), Error> {
        match self.stopped.get() {
            None => Ok(()),
            Some(Stop::Cancelled) => Err(Error::new(ErrorKind::Cancelled, stage, "Stopped")),
            Some(Stop::OutOfBudget) => {
                Err(Error::new(ErrorKind::TooMuchWork, stage, "This needs more work than allowed"))
            }
            Some(Stop::Impossible(why)) => Err(Error::new(ErrorKind::Invalid, stage, why)),
            Some(Stop::NoSuchSite(site)) => {
                let message = format!("The setup uses site {site}, which this game does not have");
                Err(Error::new(ErrorKind::Invalid, stage, message))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stops_when_spent_and_stays_stopped() {
        let budget = Budget::new(10, CancelFlag::new());
        assert!(budget.spend(10));
        assert!(!budget.spend(1));
        assert!(!budget.spend(0));
        assert_eq!(budget.stopped(), Some(Stop::OutOfBudget));
        assert_eq!(budget.check(Stage::Playing).unwrap_err().kind(), &ErrorKind::TooMuchWork);
    }

    #[test]
    fn a_rule_that_fails_stops_everything() {
        let budget = Budget::unlimited();
        budget.fail("The first problem");
        budget.fail("Another one");
        assert!(!budget.spend(1));
        let error = budget.check(Stage::Playing).unwrap_err();
        assert_eq!((error.kind(), error.message()), (&ErrorKind::Invalid, "The first problem"));
    }

    #[test]
    fn work_that_is_kept_is_not_counted_but_has_a_limit() {
        let budget = Budget::new(10, CancelFlag::new());
        assert!(budget.spend(8));
        assert!(budget.to_keep(|| budget.spend(5) && budget.to_keep(|| budget.spend(10))));
        assert_eq!(budget.left(), 2);
        assert!(!budget.to_keep(|| budget.spend(11)));
        assert_eq!(budget.stopped(), Some(Stop::OutOfBudget));
    }

    #[test]
    fn stops_when_too_much_is_kept() {
        let budget = Budget::unlimited();
        assert!(budget.passing(|| budget.keep(MOST_KEPT)) && budget.keep(1));
        assert!(!budget.keep(MOST_KEPT));
        assert!(budget.is_spent());
    }

    #[test]
    fn notices_a_cancel_from_elsewhere() {
        let flag = CancelFlag::new();
        let budget = Budget::new(u64::MAX, flag.clone());
        assert!(budget.spend(1));
        flag.cancel();
        let steps = (0..10_000).take_while(|_| budget.spend(1)).count();
        assert!(steps <= CHECK_EVERY as usize + 1);
        assert_eq!(budget.stopped(), Some(Stop::Cancelled));
    }
}
