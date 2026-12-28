//! Storage for deduction puzzles: the values each variable may still take.

use super::bits::{Bits, ones};
use super::kept::{Kept, Rewind};
use super::layout::Spec;
use super::site::{LAYERS, SiteType};

/// The variables of one site type, each a set of values kept in `width` words.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Domains {
    words: Kept<u64>,
    width: usize,
}

impl Domains {
    fn new(count: usize, choices: usize, room: usize) -> Self {
        let width = room.div_ceil(64);
        let mut domains = Self { words: vec![0; count * width].into(), width };
        (0..count).for_each(|var| domains.fill(var, choices));
        domains
    }

    fn at(&self, var: usize) -> std::ops::Range<usize> {
        let start = var.saturating_mul(self.width);
        start..start.saturating_add(self.width)
    }

    fn get(&self, var: usize) -> &[u64] {
        self.words.get(self.at(var)).unwrap_or(&[])
    }

    /// Adds the first `count` values.
    fn fill(&mut self, var: usize, count: usize) {
        for (at, start) in self.at(var).zip((0..).step_by(64)) {
            let Some(word) = self.words.edit(at) else { return };
            *word |= match count.saturating_sub(start) {
                left @ 0..64 => (1 << left) - 1,
                _ => u64::MAX,
            };
        }
    }

    fn flip(&mut self, var: usize, value: usize) {
        let at = self.at(var).start + value / 64;
        if value / 64 < self.width
            && let Some(word) = self.words.edit(at)
        {
            *word ^= 1 << (value % 64);
        }
    }
}

/// The variables of a puzzle. Those that do not exist have no values, and writes to them are
/// ignored.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Puzzle {
    /// Indexed by site type.
    domains: [Domains; 3],
    pub(crate) empty: Bits,
}

impl Puzzle {
    pub(crate) fn new(spec: &Spec) -> Self {
        let domains = LAYERS.map(|kind| {
            let i = kind.layer();
            Domains::new(spec.lengths[i], spec.choices[i], spec.room[i])
        });
        // Java puts vertex and edge sites in this set too, so it has room for them.
        let room = spec.lengths.into_iter().fold(spec.sites, usize::max);
        Self { domains, empty: Bits::first(spec.sites, room) }
    }

    pub(crate) fn each_list(&mut self, act: &mut dyn FnMut(&mut dyn Rewind)) {
        self.domains.iter_mut().filter(|d| !d.words.is_empty()).for_each(|d| act(&mut d.words));
    }

    /// The values a variable may take, ascending.
    pub(crate) fn values(&self, kind: SiteType, var: i32) -> impl Iterator<Item = u32> + '_ {
        let words = usize::try_from(var).map_or(&[][..], |var| self.domains[kind.layer()].get(var));
        let words = words.iter().zip((0_u32..).step_by(64));
        words.flat_map(|(&word, start)| ones(word).map(move |bit| start + bit))
    }

    pub(crate) fn resolved(&self, kind: SiteType, var: i32) -> Option<u32> {
        let words = usize::try_from(var).map_or(&[][..], |var| self.domains[kind.layer()].get(var));
        let mut used = words.iter().zip((0_u32..).step_by(64)).filter(|&(&word, _)| word != 0);
        let (&word, start) = used.next()?;
        (word.is_power_of_two() && used.next().is_none()).then(|| start + word.trailing_zeros())
    }

    pub(crate) fn allows(&self, kind: SiteType, var: i32, value: i32) -> bool {
        let (Ok(var), Ok(value)) = (usize::try_from(var), usize::try_from(value)) else {
            return false;
        };
        let word = self.domains[kind.layer()].get(var).get(value / 64);
        word.is_some_and(|word| word >> (value % 64) & 1 != 0)
    }

    pub(crate) fn set(&mut self, spec: &Spec, kind: SiteType, var: i32, value: i32) {
        if let Some((var, value)) = place(spec, kind, var, value) {
            let domains = &mut self.domains[kind.layer()];
            for at in domains.at(var) {
                if let Some(word) = domains.words.edit(at) {
                    *word = 0;
                }
            }
            domains.flip(var, value);
        }
    }

    pub(crate) fn toggle(&mut self, spec: &Spec, kind: SiteType, var: i32, value: i32) {
        if let Some((var, value)) = place(spec, kind, var, value) {
            self.domains[kind.layer()].flip(var, value);
        }
    }

    /// Adds values back. Java's large variant ignores `count` and adds them all.
    pub(crate) fn reset(&mut self, spec: &Spec, kind: SiteType, var: i32, count: i32) {
        let i = kind.layer();
        let count = if spec.is_large_puzzle() {
            spec.choices[i]
        } else {
            usize::try_from(count).unwrap_or(0).min(spec.room[i])
        };
        if let Ok(var) = usize::try_from(var) {
            self.domains[i].fill(var, count);
        }
    }
}

/// A variable and a value as places in a domain, if it has room for the value.
fn place(spec: &Spec, kind: SiteType, var: i32, value: i32) -> Option<(usize, usize)> {
    let value = usize::try_from(value).ok().filter(|&v| v < spec.room[kind.layer()])?;
    Some((usize::try_from(var).ok()?, value))
}
