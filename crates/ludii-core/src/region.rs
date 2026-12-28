//! Sets of sites.

use std::fmt;

/// How many words of bits a set keeps in place. Only sites from 256 on need memory of their own.
const FEW: usize = 4;

/// A set of site numbers, always listed from the lowest to the highest.
#[derive(Clone, Default)]
pub struct Region {
    /// The lowest sites as bits, 64 to a word.
    few: [u64; FEW],
    /// The words after those, as far as they are needed.
    more: Vec<u64>,
}

/// Sites above this are left out. No board or hand comes near it.
const HIGHEST: i32 = 1 << 20;

impl Region {
    /// The empty set.
    pub fn new() -> Self {
        Self::default()
    }

    /// The sites from 0 up to but not including `count`.
    pub fn first(count: usize) -> Self {
        (0..HIGHEST).take(count).collect()
    }

    /// The sites whose bits are set, 64 to a word, lowest first.
    pub(crate) fn from_words(words: &[u64]) -> Self {
        let mut region = Self::new();
        let (few, more) = words.split_at(words.len().min(FEW));
        region.few[..few.len()].copy_from_slice(few);
        region.more = more.to_vec();
        region
    }

    fn words(&self) -> impl Iterator<Item = u64> + '_ {
        self.few.iter().chain(&self.more).copied()
    }

    /// The word with this number, unless the set ends before it.
    fn word(&mut self, number: usize) -> Option<&mut u64> {
        match number.checked_sub(FEW) {
            None => self.few.get_mut(number),
            Some(number) => self.more.get_mut(number),
        }
    }

    /// Adds a site. Negative numbers stand for no site and are left out.
    pub fn insert(&mut self, site: i32) {
        if (0..=HIGHEST).contains(&site) {
            let (number, bit) = place(site);
            if number >= FEW + self.more.len() {
                self.more.resize(number + 1 - FEW, 0);
            }
            self.word(number).into_iter().for_each(|word| *word |= bit);
        }
    }

    /// Takes a site away.
    pub fn remove(&mut self, site: i32) {
        if site >= 0 {
            let (number, bit) = place(site);
            self.word(number).into_iter().for_each(|word| *word &= !bit);
        }
    }

    /// Whether the site is in the set.
    pub fn contains(&self, site: i32) -> bool {
        let (number, bit) = place(site);
        let word = match number.checked_sub(FEW) {
            None => self.few.get(number),
            Some(number) => self.more.get(number),
        };
        site >= 0 && word.is_some_and(|word| word & bit != 0)
    }

    /// How many sites there are.
    pub fn len(&self) -> usize {
        self.words().map(|word| word.count_ones() as usize).sum()
    }

    /// Whether there are none.
    pub fn is_empty(&self) -> bool {
        self.words().all(|word| word == 0)
    }

    /// The sites, lowest first.
    pub fn iter(&self) -> impl Iterator<Item = i32> + '_ {
        self.words().enumerate().flat_map(|(index, word)| {
            let rest = |word: &u64| Some(word & (word - 1)).filter(|&rest| rest != 0);
            let bits = std::iter::successors(Some(word).filter(|&word| word != 0), rest);
            bits.map(move |word| index as i32 * 64 + word.trailing_zeros() as i32)
        })
    }

    /// Adds every site of the other set.
    pub fn add_all(&mut self, other: &Self) {
        if other.more.len() > self.more.len() {
            self.more.resize(other.more.len(), 0);
        }
        self.join(other, |mine, theirs| mine | theirs);
    }

    /// Takes away every site of the other set.
    pub fn remove_all(&mut self, other: &Self) {
        self.join(other, |mine, theirs| mine & !theirs);
    }

    /// Keeps only sites that are also in the other set.
    pub fn keep_all(&mut self, other: &Self) {
        self.more.truncate(other.more.len());
        self.join(other, |mine, theirs| mine & theirs);
    }

    /// Changes each word that both sets have.
    fn join(&mut self, other: &Self, change: impl Fn(u64, u64) -> u64) {
        let words = self.few.iter_mut().chain(&mut self.more);
        words.zip(other.words()).for_each(|(mine, theirs)| *mine = change(*mine, theirs));
    }
}

fn place(site: i32) -> (usize, u64) {
    (site as usize / 64, 1 << (site & 63))
}

impl PartialEq for Region {
    fn eq(&self, other: &Self) -> bool {
        let shared = self.more.len().min(other.more.len());
        let (mine, my_rest) = self.more.split_at(shared);
        let (theirs, their_rest) = other.more.split_at(shared);
        self.few == other.few
            && mine == theirs
            && my_rest.iter().chain(their_rest).all(|&word| word == 0)
    }
}

impl Eq for Region {}

impl fmt::Debug for Region {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_set().entries(self.iter()).finish()
    }
}

impl Extend<i32> for Region {
    fn extend<T: IntoIterator<Item = i32>>(&mut self, sites: T) {
        sites.into_iter().for_each(|site| self.insert(site));
    }
}

impl FromIterator<i32> for Region {
    fn from_iter<T: IntoIterator<Item = i32>>(sites: T) -> Self {
        let mut region = Self::new();
        region.extend(sites);
        region
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn region(sites: &[i32]) -> Region {
        sites.iter().copied().collect()
    }

    #[test]
    fn lists_sites_in_order_without_repeats() {
        let region = region(&[200, 3, 64, 3, -1, 0]);
        assert_eq!(region.iter().collect::<Vec<_>>(), [0, 3, 64, 200]);
        assert_eq!(region.len(), 4);
        assert!(region.contains(64) && !region.contains(65) && !region.contains(-1));
        assert_eq!(Region::first(3), [0, 1, 2].into_iter().collect());
    }

    #[test]
    fn combines() {
        let (low, high) = (region(&[1, 2, 3]), region(&[3, 100]));
        let with = |change: fn(&mut Region, &Region), other: &Region| {
            let mut changed = low.clone();
            change(&mut changed, other);
            changed
        };
        assert_eq!(with(Region::add_all, &high), region(&[1, 2, 3, 100]));
        assert_eq!(with(Region::remove_all, &high), region(&[1, 2]));
        assert_eq!(with(Region::keep_all, &high), region(&[3]));
    }

    #[test]
    fn combines_sets_of_any_length() {
        let (short, long) = (region(&[1, 255, 256]), region(&[1, 256, 320, 900]));
        let with = |mine: &Region, change: fn(&mut Region, &Region), other: &Region| {
            let mut changed = mine.clone();
            change(&mut changed, other);
            changed
        };
        for (mine, other) in [(&short, &long), (&long, &short)] {
            assert_eq!(with(mine, Region::add_all, other), region(&[1, 255, 256, 320, 900]));
            assert_eq!(with(mine, Region::keep_all, other), region(&[1, 256]));
        }
        assert_eq!(with(&short, Region::remove_all, &long), region(&[255]));
        assert_eq!(with(&long, Region::remove_all, &short), region(&[320, 900]));
    }

    #[test]
    fn reads_words_of_bits() {
        assert_eq!(Region::from_words(&[]), Region::new());
        assert_eq!(Region::from_words(&[2, 1]), region(&[1, 64]));
        assert_eq!(Region::from_words(&[0, 0, 0, 0, 0, 8]), region(&[323]));
    }

    #[test]
    fn ignores_trailing_space() {
        let mut long = region(&[1, 500]);
        long.remove(500);
        assert_eq!((&long, &region(&[1])), (&region(&[1]), &long));
        assert_ne!(region(&[1, 500]), region(&[1]));
        assert!(!long.is_empty());
    }
}
