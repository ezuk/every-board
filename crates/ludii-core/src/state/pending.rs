//! Values that one move leaves for the next.

use super::layout::Features;
use super::memory::MAX_REMEMBERED;

/// Values waiting to be used by the next move.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pending {
    values: Option<Vec<i32>>,
    /// Java hashes each call, not the set, so this keeps which hash entries are switched on.
    pub(crate) marks: Vec<u32>,
    /// Java's number of hash entries.
    entries: u32,
}

impl Pending {
    pub(crate) fn new(features: &Features) -> Self {
        let entries =
            u32::try_from(features.total_default_sites).map_or(2, |n| n.saturating_add(2));
        Self { values: features.flags.pending.then(Vec::new), marks: vec![], entries }
    }

    fn mark(&mut self, value: i32) {
        let Ok(index) = u32::try_from(i64::from(value) + 1) else { return };
        let index = index % self.entries;
        match self.marks.binary_search(&index) {
            Ok(at) => drop(self.marks.remove(at)),
            Err(at) => self.marks.insert(at, index),
        }
    }

    /// Adds a value. Java stores -1 as 1 and fails on anything lower, which is ignored here.
    pub fn set(&mut self, value: i32) {
        let value = if value == -1 { 1 } else { value };
        if value < 0 {
            return;
        }
        self.mark(value);
        if let Some(values) = &mut self.values
            && let Err(at) = values.binary_search(&value)
            && values.len() < MAX_REMEMBERED
        {
            values.insert(at, value);
        }
    }

    /// Takes a value out.
    pub fn remove(&mut self, value: i32) {
        if let Some(values) = &mut self.values {
            values.retain(|&v| v != value);
        }
    }

    /// Takes all values out, as happens at the start of a move.
    pub fn clear(&mut self) {
        let values = self.values.as_mut().map(std::mem::take).unwrap_or_default();
        for value in values {
            self.mark(value);
        }
    }

    /// Puts the values back that there were before. Java hashes them like new ones, so the marks of
    /// values that were set twice are different from then on.
    pub(crate) fn restore(&mut self, before: &Self) {
        self.clear();
        before.values().iter().for_each(|&value| self.set(value));
    }

    /// The values, ascending.
    pub fn values(&self) -> &[i32] {
        self.values.as_deref().unwrap_or(&[])
    }
}
