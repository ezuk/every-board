//! Java's random numbers, so that recorded games can be replayed.

use ludii_app::testing;
use ludii_core::chance::Chance;

/// The SplitMix64 generator that the Java version draws from.
#[derive(Clone, Debug)]
pub(crate) struct JavaChance(u64);

impl JavaChance {
    /// Continues from a saved state.
    pub(crate) fn restore(state: [u8; 8]) -> Self {
        Self(u64::from_le_bytes(state))
    }

    /// The state, as Java saves it.
    pub(crate) fn state(&self) -> [u8; 8] {
        self.0.to_le_bytes()
    }

    /// The next number, from which throws and shuffles are made.
    pub(crate) fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let z = (self.0 ^ self.0 >> 30).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        let z = (z ^ z >> 27).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ z >> 31
    }
}

impl Chance for JavaChance {
    fn below(&mut self, bound: u32) -> u32 {
        testing::below(bound, || self.next())
    }

    fn unit(&mut self) -> f64 {
        testing::unit(self.next())
    }

    fn fork(&self) -> Box<dyn Chance> {
        Box::new(self.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draws_the_same_numbers_as_java() {
        let start = [1, 0, 0, 0, 0, 0, 0, 0];
        assert_eq!(JavaChance::restore(start).next(), 0x910A_2DEC_8902_5CC1);

        let mut chance = JavaChance::restore(start);
        chance.next();
        assert_eq!([0; 8].map(|_| chance.below(6)), [3, 4, 5, 2, 3, 4, 1, 3]);
        assert_eq!([0; 4].map(|_| chance.below(8)), [5, 3, 4, 1]);
        assert_eq!(chance.unit().to_bits(), 0.530_078_997_501_588_9_f64.to_bits());
        let state = [39, -55, 18, -10, 36, -88, 8, -89].map(i8::cast_unsigned);
        assert_eq!(chance.0.to_le_bytes(), state);
        assert_eq!(chance.below(1), 0);
        let state = [60, 69, 93, 117, -34, 33, 64, 69].map(i8::cast_unsigned);
        assert_eq!(chance.0.to_le_bytes(), state);
    }
}
