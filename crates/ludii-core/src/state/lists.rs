//! A stack of any height, for cards and boards with large stacks. Java's `ListStack`: five lists
//! that need not agree in length, and a size counted on its own.

use super::site::{Field, Limits, Secret};
use super::stacked::{Secrets, Stack};

/// The tallest stack, and the most entries in one list. Java has no limit.
const MAX_HEIGHT: usize = 1 << 16;

/// Trove's `TIntArrayList`: reading past the end gives whatever was last written there.
#[derive(Clone, Debug, Default, PartialEq)]
struct List {
    /// The entries, and after them what removed ones left behind.
    written: Vec<i32>,
    len: usize,
}

impl List {
    fn get(&self, i: usize) -> i32 {
        self.written.get(i).copied().unwrap_or(0)
    }

    fn push(&mut self, value: i32) {
        if self.len >= MAX_HEIGHT {
            return;
        }
        match self.written.get_mut(self.len) {
            Some(leftover) => *leftover = value,
            None => self.written.push(value),
        }
        self.len += 1;
    }

    fn remove(&mut self, i: usize) {
        if i < self.len {
            self.written.copy_within(i + 1..self.len, i);
            self.len -= 1;
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Lists {
    size: usize,
    /// Indexed by [`Field`].
    lists: [List; 5],
    secrets: Secrets,
}

impl Stack for Lists {
    const PERMANENT: bool = true;

    fn size(&self) -> usize {
        self.size
    }

    fn at(&self, field: Field, level: usize) -> i32 {
        let list = &self.lists[field as usize];
        if level < self.size && level < list.len { list.get(level) } else { 0 }
    }

    /// Java looks the owner up by size, and everything else at the end of its list.
    fn top(&self, field: Field) -> i32 {
        let list = &self.lists[field as usize];
        let height = if field == Field::Who { self.size } else { list.len };
        match height.checked_sub(1) {
            Some(top) if self.size > 0 && list.len > 0 => list.get(top),
            _ => 0,
        }
    }

    fn set_at(&mut self, field: Field, level: usize, value: i32, _: Limits) {
        let list = &mut self.lists[field as usize];
        if level < self.size && level < list.len {
            list.written[level] = value;
        }
    }

    /// Appends rather than overwrites.
    fn set_top(&mut self, field: Field, value: i32, _: Limits) {
        if self.size > 0 || matches!(field, Field::What | Field::Who) {
            self.lists[field as usize].push(value);
        }
    }

    fn grow(&mut self) -> bool {
        let fits = self.size < MAX_HEIGHT;
        self.size += usize::from(fits);
        fits
    }

    fn shrink(&mut self) {
        self.size = self.size.saturating_sub(1);
    }

    fn drop_top(&mut self, _: Limits) {
        for list in &mut self.lists {
            list.len = list.len.saturating_sub(1);
        }
        self.shrink();
    }

    fn drop_level(&mut self, level: usize, _: Limits) {
        for list in &mut self.lists {
            list.remove(level);
        }
        self.shrink();
    }

    // Java forgets to size its lists of secrets, so that it throws on most of these calls. This
    // does what it does for other stacks.
    fn hidden(&self, level: usize, secret: Secret, player: usize, _: Limits) -> bool {
        level < self.size && self.secrets.get(level, secret, player)
    }

    fn set_hidden(&mut self, level: usize, secret: Secret, player: usize, on: bool, _: Limits) {
        if level < self.size {
            self.secrets.set(level, secret, player, on);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn piece(stack: &mut Lists, what: i32, who: i32) {
        stack.grow();
        stack.set_top(Field::What, what, Limits::default());
        stack.set_top(Field::Who, who, Limits::default());
    }

    /// Growing without a new owner shows the owner of the piece that was there before.
    #[test]
    fn a_copy_keeps_what_removed_pieces_left_behind() {
        let mut stack = Lists::default();
        piece(&mut stack, 5, 1);
        piece(&mut stack, 6, 2);
        stack.drop_top(Limits::default());
        stack.grow();
        assert_eq!(stack.top(Field::Who), 2);
        assert_eq!(stack.clone().top(Field::Who), 2);
        assert_eq!(stack.at(Field::Who, 1), 0);
    }
}
