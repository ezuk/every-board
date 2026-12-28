//! Counts how often the rules of a game came into effect, for authors who look for mistakes.
//!
//! Without the feature `watch` nothing is counted, and rules carry nothing extra.

use crate::text::Span;

/// What a watched rule gives.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Watched {
    /// Whether something is true.
    Condition,
    /// Moves.
    Moves,
    /// Sites.
    Sites,
}

#[cfg(feature = "watch")]
pub use counting::{Probe, Probes, Watch};
#[cfg(not(feature = "watch"))]
pub use nothing::Probes;
#[cfg(not(feature = "watch"))]
pub(crate) use nothing::Watch;

#[cfg(feature = "watch")]
mod counting {
    use std::cell::RefCell;
    use std::fmt;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

    use super::{Span, Watched};

    /// How often one rule of a game came into effect. All copies of a game count together.
    #[derive(Debug)]
    pub struct Probe {
        /// Where the rule is in the expanded text.
        pub span: Span,
        /// What it gives.
        pub kind: Watched,
        asked: AtomicU64,
        gave: AtomicU64,
    }

    impl Probe {
        /// How often the rule was asked.
        pub fn asked(&self) -> u64 {
            self.asked.load(Relaxed)
        }

        /// How often the condition was true, or there were any moves or sites.
        pub fn gave(&self) -> u64 {
            self.gave.load(Relaxed)
        }

        /// Puts the counts back to what they were, for moves that were only thought about.
        pub fn put_back(&self, asked: u64, gave: u64) {
            self.asked.store(asked, Relaxed);
            self.gave.store(gave, Relaxed);
        }
    }

    /// The counters of a game that is being built.
    #[derive(Clone, Debug, Default)]
    pub struct Probes(RefCell<Vec<Arc<Probe>>>);

    impl Probes {
        /// Makes a counter for the rule at a place in the text.
        pub(crate) fn watch(&self, span: Span, kind: Watched) -> Watch {
            let (asked, gave) = Default::default();
            let probe = Arc::new(Probe { span, kind, asked, gave });
            self.0.borrow_mut().push(probe.clone());
            Watch(Some(probe))
        }

        /// All of the counters.
        pub(crate) fn take(&self) -> Vec<Arc<Probe>> {
            self.0.take()
        }
    }

    /// The counter of one rule, or nothing for a rule that the author did not write.
    #[derive(Clone, Default)]
    pub struct Watch(Option<Arc<Probe>>);

    /// Leaves the counts out, so that two moves that are the same also read the same.
    impl fmt::Debug for Watch {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("Watch")
        }
    }

    impl Watch {
        /// Counts one question, and whether the rule came into effect.
        pub(crate) fn note(&self, gave: bool) {
            if let Some(probe) = &self.0 {
                probe.asked.fetch_add(1, Relaxed);
                probe.gave.fetch_add(gave.into(), Relaxed);
            }
        }

        /// Counts that the rule came into effect after all, for a question that is already counted.
        pub(crate) fn note_effect(&self) {
            if let Some(probe) = &self.0 {
                probe.gave.fetch_add(1, Relaxed);
            }
        }
    }
}

#[cfg(not(feature = "watch"))]
mod nothing {
    use super::{Span, Watched};

    /// Counts nothing.
    #[derive(Clone, Debug, Default)]
    pub struct Probes(());

    #[expect(clippy::unused_self, reason = "it counts with the feature")]
    impl Probes {
        pub(crate) fn watch(&self, _: Span, _: Watched) -> Watch {
            Watch(())
        }
    }

    /// Counts nothing.
    #[derive(Clone, Debug, Default)]
    pub(crate) struct Watch(());

    #[expect(clippy::unused_self, reason = "it counts with the feature")]
    impl Watch {
        pub(crate) fn note(&self, _: bool) {}

        pub(crate) fn note_effect(&self) {}
    }
}
