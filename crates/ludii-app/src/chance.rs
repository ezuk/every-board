//! Fair dice and shuffles.

use ludii_core::chance::Chance;
use serde::{Deserialize, Serialize};

/// A random number generator, xoshiro256**, whose whole state can be saved.
///
/// The seed comes from the secure source of the device. The same seed gives the same numbers on
/// every device, so a saved game goes on with the dice it would have had.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(into = "String", try_from = "String")]
pub struct Dice([u64; 4]);

/// Written as 64 hexadecimal digits, because many readers of JSON cut long numbers short.
impl From<Dice> for String {
    fn from(dice: Dice) -> Self {
        dice.0.iter().map(|word| format!("{word:016x}")).collect()
    }
}

impl TryFrom<String> for Dice {
    type Error = &'static str;

    fn try_from(text: String) -> Result<Self, &'static str> {
        let word = |at: usize| u64::from_str_radix(text.get(16 * at..16 * (at + 1))?, 16).ok();
        match (word(0), word(1), word(2), word(3)) {
            (Some(a), Some(b), Some(c), Some(d)) if text.len() == 64 => Ok(Self([a, b, c, d])),
            _ => Err("the dice are not 64 hexadecimal digits"),
        }
    }
}

impl Dice {
    /// Starts from 32 random bytes.
    pub fn new(seed: [u8; 32]) -> Self {
        let mut words = [0; 4];
        for (word, bytes) in words.iter_mut().zip(seed.as_chunks().0) {
            *word = u64::from_le_bytes(*bytes);
        }
        // All zeros would give nothing but zeros.
        if words == [0; 4] {
            words[0] = 1;
        }
        Self(words)
    }

    /// New dice that have nothing to do with these.
    #[must_use]
    pub fn split(&mut self) -> Self {
        Self([self.next(), self.next(), self.next(), self.next() | 1])
    }

    fn next(&mut self) -> u64 {
        let [a, b, c, d] = &mut self.0;
        let result = b.wrapping_mul(5).rotate_left(7).wrapping_mul(9);
        let shifted = *b << 17;
        *c ^= *a;
        *d ^= *b;
        *b ^= *c;
        *a ^= *d;
        *c ^= shifted;
        *d = d.rotate_left(45);
        result
    }
}

impl Chance for Dice {
    fn below(&mut self, bound: u32) -> u32 {
        let bound = u64::from(bound.max(1));
        // Numbers past the last full block would come up too often.
        let limit = u64::MAX - u64::MAX % bound;
        loop {
            let value = self.next();
            if value < limit {
                return (value % bound) as u32;
            }
        }
    }

    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1_u64 << 53) as f64
    }

    fn fork(&self) -> Box<dyn Chance> {
        Box::new(self.clone())
    }
}

/// What a session of the [`Engine`](crate::engine::Engine) draws its chance from.
#[derive(Clone, Debug)]
pub(crate) enum Luck {
    /// The dice that players get.
    Fair(Dice),
    /// The results of a recorded game, for the all-games test.
    #[cfg(feature = "testing")]
    Listed(crate::testing::Listed),
}

impl Luck {
    /// The dice, which can be written into a save.
    pub(crate) fn dice(&self) -> Option<&Dice> {
        match self {
            Self::Fair(dice) => Some(dice),
            #[cfg(feature = "testing")]
            Self::Listed(_) => None,
        }
    }
}

impl From<Dice> for Luck {
    fn from(dice: Dice) -> Self {
        Self::Fair(dice)
    }
}

impl Chance for Luck {
    fn below(&mut self, bound: u32) -> u32 {
        match self {
            Self::Fair(dice) => dice.below(bound),
            #[cfg(feature = "testing")]
            Self::Listed(listed) => listed.below(bound),
        }
    }

    fn unit(&mut self) -> f64 {
        match self {
            Self::Fair(dice) => dice.unit(),
            #[cfg(feature = "testing")]
            Self::Listed(listed) => listed.unit(),
        }
    }

    fn fork(&self) -> Box<dyn Chance> {
        Box::new(self.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dice_are_even_and_repeat_from_a_seed() {
        let mut dice = Dice::new([7; 32]);
        let mut again = dice.clone();
        let mut faces = [0; 6];
        for _ in 0..60_000 {
            let face = dice.below(6);
            assert_eq!(face, again.below(6));
            faces[face as usize] += 1;
        }
        assert!(faces.iter().all(|&times| (9_600..10_400).contains(&times)), "{faces:?}");
    }

    #[test]
    fn dice_can_be_written_and_read() {
        let mut dice = Dice::new([7; 32]);
        dice.below(6);
        let text = String::from(dice.clone());
        assert_eq!(Dice::try_from(text.clone()), Ok(dice));
        assert!(Dice::try_from(text[1..].to_owned()).is_err());
        assert!(Dice::try_from("é".repeat(32)).is_err());
    }

    #[test]
    fn a_seed_of_zeros_still_works() {
        let mut dice = Dice::new([0; 32]);
        assert!((0..100).any(|_| dice.below(100) > 50));
        assert!((0..100).all(|_| (0.0..1.0).contains(&dice.unit())));
    }
}
