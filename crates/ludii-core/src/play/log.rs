//! Lists that only grow, and that are cheap to copy while a game looks ahead.

use std::sync::Arc;

/// How many items are copied one by one before they are set aside to be shared.
const BLOCK: usize = 32;

/// A list that shares its older part with its copies.
#[derive(Clone, Debug, PartialEq)]
pub struct Log<T> {
    /// Full blocks of the older items.
    blocks: Arc<Vec<Arc<[T]>>>,
    /// The newest items, fewer than a block and never none unless the list is empty.
    recent: Vec<T>,
}

impl<T> Default for Log<T> {
    fn default() -> Self {
        Self { blocks: Arc::default(), recent: vec![] }
    }
}

impl<T: Clone> Log<T> {
    /// Adds an item at the end.
    pub fn push(&mut self, item: T) {
        if self.recent.len() == BLOCK {
            Arc::make_mut(&mut self.blocks).push(std::mem::take(&mut self.recent).into());
            self.recent.reserve(BLOCK);
        }
        self.recent.push(item);
    }

    /// Replaces the newest item.
    pub fn replace_last(&mut self, item: T) {
        if let Some(last) = self.recent.last_mut() {
            *last = item;
        }
    }

    /// Forgets everything.
    pub fn clear(&mut self) {
        *self = Self::default();
    }
}

impl<T: Clone> Log<T> {
    /// Forgets all items but the oldest `len`.
    pub(crate) fn cut(&mut self, len: usize) {
        if len >= self.len() {
            return;
        }
        if len == 0 {
            return self.clear();
        }
        // The newest items are never none, so a block that would end the list is taken apart.
        let full = (len - 1) / BLOCK;
        if full < self.blocks.len() {
            let blocks = Arc::make_mut(&mut self.blocks);
            self.recent = blocks.get(full).map_or(vec![], |block| block.to_vec());
            blocks.truncate(full);
        }
        self.recent.truncate(len - full * BLOCK);
    }
}

impl<T> Log<T> {
    /// How many items there are.
    pub fn len(&self) -> usize {
        self.blocks.len() * BLOCK + self.recent.len()
    }

    /// Whether there are none.
    pub fn is_empty(&self) -> bool {
        self.recent.is_empty()
    }

    /// The item at `index`, counted from the oldest.
    pub fn get(&self, index: usize) -> Option<&T> {
        match self.blocks.get(index / BLOCK) {
            Some(block) => block.get(index % BLOCK),
            None => self.recent.get(index - self.blocks.len() * BLOCK),
        }
    }

    /// The newest item.
    pub fn last(&self) -> Option<&T> {
        self.recent.last()
    }

    /// All items, oldest first.
    pub fn iter(&self) -> impl DoubleEndedIterator<Item = &T> {
        self.blocks.iter().flat_map(|block| block.iter()).chain(&self.recent)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copies_grow_apart() {
        let mut log = Log::default();
        log.push(1);
        log.push(2);
        let mut copy = log.clone();
        copy.push(3);
        copy.replace_last(4);
        log.push(5);
        assert_eq!(copy.iter().collect::<Vec<_>>(), [&1, &2, &4]);
        assert_eq!(log.iter().rev().collect::<Vec<_>>(), [&5, &2, &1]);
        assert_eq!((log.get(2), log.get(3), copy.get(2)), (Some(&5), None, Some(&4)));
    }

    #[test]
    fn long_lists_keep_their_order_across_blocks() {
        let mut log = Log::default();
        (0..BLOCK).for_each(|item| log.push(item));
        let mut copy = log.clone();
        copy.push(BLOCK);
        copy.replace_last(0);
        assert_eq!((log.len(), log.last()), (BLOCK, Some(&(BLOCK - 1))));
        assert_eq!((copy.len(), copy.get(BLOCK), copy.get(3)), (BLOCK + 1, Some(&0), Some(&3)));
        assert_eq!(copy.iter().count(), BLOCK + 1);
    }

    #[test]
    fn cutting_keeps_the_oldest_items() {
        for whole in [1, BLOCK, BLOCK + 1, 3 * BLOCK, 3 * BLOCK + 5] {
            let mut full = Log::default();
            (0..whole).for_each(|item| full.push(item));
            for len in 0..=whole + 1 {
                let mut log = full.clone();
                log.cut(len);
                let left = len.min(whole);
                assert!(log.iter().copied().eq(0..left), "{whole} cut to {len}");
                assert_eq!(log.len(), left);
                assert_eq!(log.last().copied(), left.checked_sub(1));
                log.push(left);
                assert!(log.iter().copied().eq(0..=left), "{whole} cut to {len}, then pushed");
                assert!(full.iter().copied().eq(0..whole));
            }
        }
    }

    #[test]
    fn replacing_leaves_copies_alone() {
        let mut log = Log::default();
        log.push(1);
        let copy = log.clone();
        log.replace_last(2);
        assert_eq!((log.last(), copy.last()), (Some(&2), Some(&1)));
    }
}
