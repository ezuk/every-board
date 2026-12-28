//! Lists that can go back to what they held before.

use std::ops::Deref;

/// A list that remembers the items it overwrites while someone looks ahead.
///
/// Every look ahead starts with [`begin`](Rewind::begin) and ends with [`back`](Rewind::back). One
/// can go on inside another. [`edit`](Self::edit) is the only way to write. A copy remembers what
/// the original does, so sharing one and copying it on the first write loses nothing.
#[derive(Clone)]
pub(crate) struct Kept<T> {
    items: Vec<T>,
    /// Overwritten items with their places, oldest first.
    old: Vec<(usize, T)>,
    /// How long `old` was when each look ahead began.
    marks: Vec<usize>,
}

/// Something that can go back.
pub(crate) trait Rewind {
    /// Starts to remember.
    fn begin(&mut self);
    /// Puts back what was overwritten since the last [`begin`](Self::begin).
    fn back(&mut self);
    /// Makes what has been written until now stay at the next [`back`](Self::back). Those after it
    /// still put it back.
    fn settle(&mut self);
}

impl<T> From<Vec<T>> for Kept<T> {
    fn from(items: Vec<T>) -> Self {
        Self { items, old: vec![], marks: vec![] }
    }
}

impl<T> Default for Kept<T> {
    fn default() -> Self {
        vec![].into()
    }
}

impl<T: PartialEq> PartialEq for Kept<T> {
    fn eq(&self, other: &Self) -> bool {
        self.items == other.items
    }
}

impl<T: Eq> Eq for Kept<T> {}

impl<T: std::fmt::Debug> std::fmt::Debug for Kept<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.items.fmt(f)
    }
}

impl<T> Deref for Kept<T> {
    type Target = [T];

    fn deref(&self) -> &[T] {
        &self.items
    }
}

impl<T: Clone> Kept<T> {
    /// An item, to change it.
    pub(crate) fn edit(&mut self, at: usize) -> Option<&mut T> {
        let item = self.items.get_mut(at)?;
        if let Some(&mark) = self.marks.last() {
            let just_kept = self.old.get(mark..).and_then(<[_]>::last);
            if just_kept.is_none_or(|&(last, _)| last != at) {
                self.old.push((at, item.clone()));
            }
        }
        Some(item)
    }
}

impl<T> Rewind for Kept<T> {
    fn begin(&mut self) {
        self.marks.push(self.old.len());
    }

    fn back(&mut self) {
        let Some(mark) = self.marks.pop() else { return };
        for (at, item) in self.old.drain(mark..).rev() {
            if let Some(place) = self.items.get_mut(at) {
                *place = item;
            }
        }
        if self.marks.is_empty() {
            self.old.clear();
        }
    }

    fn settle(&mut self) {
        if let Some(mark) = self.marks.last_mut() {
            *mark = self.old.len();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(list: &mut Kept<i32>, at: usize, value: i32) {
        if let Some(item) = list.edit(at) {
            *item = value;
        }
    }

    #[test]
    fn nested_looks_go_back_one_at_a_time() {
        let mut list = Kept::from(vec![1, 2, 3]);
        write(&mut list, 0, 10);
        list.begin();
        write(&mut list, 1, 20);
        write(&mut list, 1, 21);
        write(&mut list, 2, 30);
        write(&mut list, 1, 22);
        list.begin();
        write(&mut list, 1, 23);
        write(&mut list, 0, 11);
        list.back();
        assert_eq!(*list, [10, 22, 30]);
        list.back();
        assert_eq!(*list, [10, 2, 3]);
        list.back();
        assert_eq!(*list, [10, 2, 3]);
    }

    #[test]
    fn what_is_settled_stays_until_an_earlier_look_goes_back() {
        let mut list = Kept::from(vec![1, 2]);
        list.begin();
        list.begin();
        write(&mut list, 0, 10);
        list.settle();
        write(&mut list, 0, 11);
        write(&mut list, 1, 20);
        list.back();
        assert_eq!(*list, [10, 2]);
        list.back();
        assert_eq!(*list, [1, 2]);
    }

    #[test]
    fn a_copy_made_half_way_goes_back_like_the_original() {
        let mut list = Kept::from(vec![1, 2]);
        list.begin();
        write(&mut list, 0, 10);
        let mut copy = list.clone();
        write(&mut copy, 1, 20);
        copy.back();
        assert_eq!((&*copy, &*list), (&[1, 2][..], &[10, 2][..]));
    }
}
