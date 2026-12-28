//! A fixed-length set of small numbers.

use super::kept::Kept;

/// A set of the numbers below its length. Numbers outside it are never members.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Bits {
    pub(crate) words: Kept<u64>,
    len: usize,
}

impl Bits {
    /// An empty set of numbers below `len`.
    pub(crate) fn new(len: usize) -> Self {
        Self { words: vec![0; len.div_ceil(64)].into(), len }
    }

    /// The set of the first `count` numbers below `len`.
    pub(crate) fn first(count: usize, len: usize) -> Self {
        let mut bits = Self::new(len);
        (0..count.min(len)).for_each(|i| bits.set(i, true));
        bits
    }

    /// The members as bits, 64 to a word.
    pub(crate) fn words(&self) -> &[u64] {
        &self.words
    }

    pub(crate) fn len(&self) -> usize {
        self.len
    }

    pub(crate) fn get(&self, i: usize) -> bool {
        self.words.get(i / 64).is_some_and(|word| word >> (i % 64) & 1 != 0)
    }

    pub(crate) fn set(&mut self, i: usize, on: bool) {
        if i < self.len
            && let Some(word) = self.words.edit(i / 64)
        {
            *word = *word & !(1 << (i % 64)) | u64::from(on) << (i % 64);
        }
    }

    /// Adds a number. Returns whether it is new to the set.
    pub(crate) fn add(&mut self, i: usize) -> bool {
        let new = i < self.len && !self.get(i);
        self.set(i, true);
        new
    }

    /// The members in ascending order.
    pub(crate) fn iter(&self) -> impl Iterator<Item = usize> + '_ {
        let words = self.words.iter().zip((0..).step_by(64));
        words.flat_map(|(&word, start)| ones(word).map(move |bit| start + bit as usize))
    }
}

/// The places of the ones in a word, in ascending order.
pub(crate) fn ones(mut word: u64) -> impl Iterator<Item = u32> {
    std::iter::from_fn(move || {
        let bit = word.trailing_zeros();
        (word != 0).then(|| {
            word &= word - 1;
            bit
        })
    })
}
