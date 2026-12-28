//! A stack of up to 31 pieces that keeps what it holds after pieces are taken off.
//! Java's `ChunkStack`.

use super::flat::Slot;
use super::site::{Field, Limits, Secret};
use super::stacked::{Secrets, Stack};

/// The tallest stack Java's hash tables allow.
const MAX_HEIGHT: usize = 31;

/// Levels at and above the size keep their old contents, which the next piece takes over.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Chunks {
    size: usize,
    /// Every level ever written, including freed ones.
    pub(crate) slots: Vec<Slot>,
    /// These stay at their level when pieces above or below come and go.
    secrets: Secrets,
}

/// Java keeps fewer kinds of secret when it stores only owners.
fn keeps(limits: Limits, secret: Secret) -> bool {
    limits.value > 0 || matches!(secret, Secret::All | Secret::What | Secret::Who)
}

impl Stack for Chunks {
    const PERMANENT: bool = false;

    fn size(&self) -> usize {
        self.size
    }

    fn at(&self, field: Field, level: usize) -> i32 {
        let slot = self.slots.get(level).filter(|_| level < self.size);
        slot.map_or(0, |slot| slot.get(field))
    }

    fn top(&self, field: Field) -> i32 {
        self.size.checked_sub(1).map_or(0, |level| self.at(field, level))
    }

    fn set_at(&mut self, field: Field, level: usize, value: i32, limits: Limits) {
        if level < self.size
            && let Some(slot) = self.slots.get_mut(level)
        {
            slot.set(field, value, limits);
        }
    }

    fn set_top(&mut self, field: Field, value: i32, limits: Limits) {
        if let Some(level) = self.size.checked_sub(1) {
            self.set_at(field, level, value, limits);
        }
    }

    fn grow(&mut self) -> bool {
        if self.size >= MAX_HEIGHT {
            return false;
        }
        self.size += 1;
        if self.slots.len() < self.size {
            self.slots.push(Slot::default());
        }
        true
    }

    fn shrink(&mut self) {
        self.size = self.size.saturating_sub(1);
    }

    fn drop_top(&mut self, limits: Limits) {
        for field in Field::ALL {
            self.set_top(field, 0, limits);
        }
        self.shrink();
    }

    fn drop_level(&mut self, level: usize, limits: Limits) {
        self.shift_down(level, limits);
    }

    fn hidden(&self, level: usize, secret: Secret, player: usize, limits: Limits) -> bool {
        level < self.size && keeps(limits, secret) && self.secrets.get(level, secret, player)
    }

    fn set_hidden(
        &mut self,
        level: usize,
        secret: Secret,
        player: usize,
        on: bool,
        limits: Limits,
    ) {
        if level < self.size && keeps(limits, secret) {
            self.secrets.set(level, secret, player, on);
        }
    }
}
