//! What the all-games test needs on top of what players use. Only built with the feature `testing`.
//!
//! `docs/TESTING.md` describes the test itself.

pub mod boards;
mod digest;

use std::sync::Arc;

use ludii_core::chance::Chance;
use serde::{Deserialize, Deserializer};

use crate::chance::Dice;
use crate::scene::Scene;
use crate::session::Session;

pub use digest::digest;

/// The most chance results that one game can be given.
const MOST_NUMBERS: usize = 1 << 20;

/// A list of chance results in place of a seed: 64-bit numbers, turned into dice throws and
/// shuffles as the Java version does. Recorded games replay with the numbers they were played with.
#[derive(Clone, Debug)]
pub struct Listed {
    numbers: Arc<[u64]>,
    at: usize,
}

impl Listed {
    /// Starts at the first of some numbers.
    pub fn new(numbers: Vec<u64>) -> Self {
        Self { numbers: numbers.into(), at: 0 }
    }

    /// The next number. A list that has run out gives zeros.
    fn next(&mut self) -> u64 {
        let number = self.numbers.get(self.at).copied().unwrap_or(0);
        self.at += 1;
        number
    }

    /// Writes numbers as one text, 16 hexadecimal digits each.
    pub fn write(numbers: &[u64]) -> String {
        numbers.iter().map(|number| format!("{number:016x}")).collect()
    }

    /// Reads what [`write`](Self::write) made.
    pub fn read(text: &str) -> Option<Self> {
        let (numbers, rest) = text.as_bytes().as_chunks::<16>();
        if !rest.is_empty() || numbers.len() > MOST_NUMBERS {
            return None;
        }
        let number = |digits: &[u8; 16]| {
            let digits = std::str::from_utf8(digits).ok()?;
            u64::from_str_radix(digits, 16).ok()
        };
        numbers.iter().map(number).collect::<Option<Vec<_>>>().map(Self::new)
    }
}

impl<'de> Deserialize<'de> for Listed {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        let text = String::deserialize(from)?;
        let wrong = "chance results are numbers of 16 hexadecimal digits each";
        Self::read(&text).ok_or_else(|| serde::de::Error::custom(wrong))
    }
}

impl Chance for Listed {
    fn below(&mut self, bound: u32) -> u32 {
        below(bound, || self.next())
    }

    fn unit(&mut self) -> f64 {
        unit(self.next())
    }

    fn fork(&self) -> Box<dyn Chance> {
        Box::new(self.clone())
    }
}

/// The largest bound that Java can ask for, and one more. With a larger one no number would do.
const LARGEST_BOUND: u32 = 1 << 31;

/// A number from 0 up to `bound`, made from 64-bit numbers as Java's generator makes it.
pub fn below(bound: u32, mut next: impl FnMut() -> u64) -> u32 {
    let bound = bound.clamp(1, LARGEST_BOUND);
    let mut bits = || {
        let number = next();
        ((number >> 32) as u32 ^ number as u32) >> 1
    };
    if bound.is_power_of_two() {
        return ((u64::from(bound) * u64::from(bits())) >> 31) as u32;
    }
    // Numbers from the incomplete last block would come up too often. A list that has run out
    // gives zeros, which are never refused.
    loop {
        let bits = bits();
        let value = bits % bound;
        if u64::from(bits - value) + u64::from(bound - 1) <= i32::MAX as u64 {
            return value;
        }
    }
}

/// A number from 0 up to 1, made from a 64-bit number as Java makes it.
pub fn unit(number: u64) -> f64 {
    f64::from_bits(0x3FF0_0000_0000_0000 | number >> 12) - 1.0
}

/// The dice that draw the map of a game that is opened with a list of chance results.
pub fn map() -> Dice {
    Dice::new([0; 32])
}

/// Fails as a fault in the engine would, for the apps to recover from.
pub(crate) fn panic() -> ! {
    panic!("the engine was told to fail")
}

impl<C: Chance + Clone> Session<C> {
    /// The scene as one player sees it, whoever's turn it is, without anything to touch.
    pub fn scene_of(&mut self, player: usize) -> Scene {
        self.scene_without_marks(Some(player))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chance_results_can_be_written_and_read() {
        let numbers = [0, 1, u64::MAX];
        let listed = Listed::read(&Listed::write(&numbers)).map(|listed| listed.numbers.to_vec());
        assert_eq!(listed, Some(numbers.to_vec()));
        assert!(Listed::read("0123").is_none());
        assert!(Listed::read("é000000000000000").is_none());
    }

    #[test]
    fn a_list_that_has_run_out_gives_zeros() {
        let mut listed = Listed::new(vec![u64::MAX - 1]);
        listed.below(6);
        assert_eq!((listed.below(6), listed.below(8), listed.below(u32::MAX)), (0, 0, 0));
        assert_eq!(listed.unit().to_bits(), 0.0_f64.to_bits());
    }
}
