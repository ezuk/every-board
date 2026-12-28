//! The numbers that a puzzle shows beside some of its sites.

use std::collections::BTreeMap;

use super::{Builder, Result};
use crate::language::Call;
use crate::site::{OFF, SiteType};

/// A number shown for one site or for a group of sites.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hint {
    /// The sites it is about. It is drawn at the first.
    pub sites: Vec<i32>,
    /// The number, 0 if the author gave none.
    pub value: i32,
}

/// The hints of a puzzle, by the kind of site.
#[derive(Clone, Debug, Default)]
pub struct Hints([OfKind; 3]);

/// The hints about one kind of site.
#[derive(Clone, Debug, Default)]
struct OfKind {
    all: Vec<Hint>,
    /// The value of the first hint that starts at each site.
    starts: BTreeMap<i32, i32>,
}

impl Hints {
    /// The hints about one kind of site, in the author's order.
    pub fn of(&self, kind: SiteType) -> &[Hint] {
        &self.0[kind.index()].all
    }

    /// The value of the first hint that starts at a site, or -1.
    pub fn at(&self, kind: SiteType, site: i32) -> i32 {
        self.0[kind.index()].starts.get(&site).copied().unwrap_or(OFF)
    }

    /// Reads every `(hints ...)` of a game. A later one replaces an earlier one of the same kind.
    pub(crate) fn read(items: &[Call], b: &Builder<'_>) -> Result<Self> {
        let mut hints = Self::default();
        for item in items {
            let args = b.args(item);
            let kind = args.or("type", SiteType::Cell)?;
            let records = item.arg("records").calls().map(|record| Hint::read(record, b));
            hints.0[kind.index()] = OfKind::new(records.collect::<Result<_>>()?);
        }
        Ok(hints)
    }
}

impl OfKind {
    fn new(all: Vec<Hint>) -> Self {
        let mut starts = BTreeMap::new();
        for hint in &all {
            if let Some(&first) = hint.sites.first() {
                starts.entry(first).or_insert(hint.value);
            }
        }
        Self { all, starts }
    }
}

impl Hint {
    fn read(record: &Call, b: &Builder<'_>) -> Result<Self> {
        let args = b.args(record);
        let sites = if args.has("region") { args.get("region")? } else { vec![args.get("site")?] };
        Ok(Self { sites, value: args.or("hint", 0)? })
    }
}
