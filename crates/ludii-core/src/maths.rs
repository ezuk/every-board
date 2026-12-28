//! Trigonometry that gives the same bits on every platform.
//!
//! Board positions are numbered by sorting coordinates, so the Mac, the browser and the iPhone must
//! agree on every digit. These functions also match Java's `StrictMath`, which lets boards be
//! compared with the reference exactly.
//!
//! Sine and cosine follow fdlibm, from which the `libm` crate differs in the last digit for some
//! inputs. Everything else comes from `libm`.

use std::f64::consts::{FRAC_2_PI, FRAC_PI_2};

// fdlibm compares only the top half of an angle's bits, so some angles just past each limit count
// as within it.

/// The top of the largest angle that needs no reduction: a quarter of pi.
const UNREDUCED: u32 = 0x3fe9_21fb;

/// The top of the first angle that is not simply reduced by one quarter turn.
const MANY_QUARTERS: u32 = 0x4002_d97c;

/// The top of the largest angle reduced here. No board comes near it, and `libm` handles the rest.
const MAX_REDUCED: u32 = 0x4139_21fb;

/// Sine of an angle in radians.
pub fn sin(x: f64) -> f64 {
    let high = high_word(x);
    if high <= UNREDUCED {
        return kernel_sin(x, None);
    }
    if high > MAX_REDUCED {
        return libm::sin(x);
    }
    let (quadrant, y, tail) = reduce(x);
    match quadrant {
        0 => kernel_sin(y, Some(tail)),
        1 => kernel_cos(y, tail),
        2 => -kernel_sin(y, Some(tail)),
        _ => -kernel_cos(y, tail),
    }
}

/// Cosine of an angle in radians.
pub fn cos(x: f64) -> f64 {
    let high = high_word(x);
    if high <= UNREDUCED {
        return kernel_cos(x, 0.0);
    }
    if high > MAX_REDUCED {
        return libm::cos(x);
    }
    let (quadrant, y, tail) = reduce(x);
    match quadrant {
        0 => kernel_cos(y, tail),
        1 => -kernel_sin(y, Some(tail)),
        2 => -kernel_cos(y, tail),
        _ => kernel_sin(y, Some(tail)),
    }
}

/// Tangent of an angle in radians.
pub fn tan(x: f64) -> f64 {
    libm::tan(x)
}

/// Arc tangent, in radians.
pub fn atan(x: f64) -> f64 {
    libm::atan(x)
}

/// Angle in radians of the point `(x, y)`.
pub fn atan2(y: f64, x: f64) -> f64 {
    let steep = high_word(y) > high_word(x) + (64 << 20);
    if steep && y.is_finite() && x < 0.0 {
        // A hair left of straight up or down, fdlibm gives a last digit that `libm` does not.
        return 1.570_796_326_794_896_8_f64.copysign(y);
    }
    libm::atan2(y, x)
}

/// Arc cosine, in radians.
pub fn acos(x: f64) -> f64 {
    libm::acos(x)
}

/// Arc sine, in radians.
pub fn asin(x: f64) -> f64 {
    libm::asin(x)
}

/// `x` raised to the power `y`.
pub fn pow(x: f64, y: f64) -> f64 {
    libm::pow(x, y)
}

/// `e` raised to the power `x`.
pub fn exp(x: f64) -> f64 {
    libm::exp(x)
}

/// Natural logarithm.
pub fn ln(x: f64) -> f64 {
    libm::log(x)
}

/// Logarithm to the base 10.
pub fn log10(x: f64) -> f64 {
    libm::log10(x)
}

/// Degrees to radians, multiplying in the same order as Java.
pub fn to_radians(degrees: f64) -> f64 {
    const RADIANS_PER_DEGREE: f64 = 0.017453292519943295;
    degrees * RADIANS_PER_DEGREE
}

/// Radians to degrees, multiplying in the same order as Java.
pub fn to_degrees(radians: f64) -> f64 {
    const DEGREES_PER_RADIAN: f64 = 57.29577951308232;
    radians * DEGREES_PER_RADIAN
}

/// Rounds to the nearest whole number with halves going up, as Java's `Math.round` does.
pub fn round(x: f64) -> i64 {
    let floor = x.floor();
    if x - floor >= 0.5 { floor as i64 + 1 } else { floor as i64 }
}

/// Sine near zero. A reduced angle has a tail, even if it is zero.
fn kernel_sin(x: f64, tail: Option<f64>) -> f64 {
    const S1: f64 = -1.666_666_666_666_663_2e-1;
    const S2: f64 = 8.333_333_333_322_49e-3;
    const S3: f64 = -1.984_126_982_985_795e-4;
    const S4: f64 = 2.755_731_370_707_006_8e-6;
    const S5: f64 = -2.505_076_025_340_686_3e-8;
    const S6: f64 = 1.589_690_995_211_55e-10;
    if high_word(x) < 0x3e40_0000 {
        return x;
    }
    let z = x * x;
    let v = z * x;
    let r = S2 + z * (S3 + z * (S4 + z * (S5 + z * S6)));
    match tail {
        None => x + v * (S1 + z * r),
        Some(tail) => x - ((z * (0.5 * tail - v * r) - tail) - v * S1),
    }
}

fn kernel_cos(x: f64, tail: f64) -> f64 {
    const C1: f64 = 4.166_666_666_666_66e-2;
    const C2: f64 = -1.388_888_888_887_411e-3;
    const C3: f64 = 2.480_158_728_947_673e-5;
    const C4: f64 = -2.755_731_435_139_066_3e-7;
    const C5: f64 = 2.087_572_321_298_175e-9;
    const C6: f64 = -1.135_964_755_778_819_5e-11;
    let high = high_word(x);
    if high < 0x3e40_0000 {
        return 1.0;
    }
    let z = x * x;
    let r = z * (C1 + z * (C2 + z * (C3 + z * (C4 + z * (C5 + z * C6)))));
    if high < 0x3fd3_3333 {
        return 1.0 - (0.5 * z - (z * r - x * tail));
    }
    let q = if high > 0x3fe9_0000 { 0.28125 } else { from_high_word(high - 0x0020_0000) };
    let half = 0.5 * z - q;
    let a = 1.0 - q;
    a - (half - (z * r - x * tail))
}

/// Removes whole quarter turns, returning the quadrant and the remainder as a pair.
fn reduce(x: f64) -> (u32, f64, f64) {
    const PIO2_1: f64 = 1.570_796_326_734_125_6;
    const PIO2_1T: f64 = 6.077_100_506_506_192e-11;
    const PIO2_2: f64 = 6.077_100_506_303_966e-11;
    const PIO2_2T: f64 = 2.022_266_248_795_950_6e-21;
    const PIO2_3: f64 = 2.022_266_248_711_166_5e-21;
    const PIO2_3T: f64 = 8.478_427_660_368_9e-32;

    let t = x.abs();
    let high = high_word(t);
    let n = if high < MANY_QUARTERS { 1.0 } else { (t * FRAC_2_PI + 0.5).trunc() };
    let mut r = t - n * PIO2_1;
    let mut w = n * PIO2_1T;
    let mut y = r - w;
    let exponent = |v: f64| (high_word(v) >> 20) as i32;
    let start = exponent(t);
    // Close to a whole number of quarter turns, the difference needs more digits of pi.
    let close = n >= 32.0 || high == high_word(n * FRAC_PI_2);
    if close && start - exponent(y) > 16 {
        let before = r;
        w = n * PIO2_2;
        r = before - w;
        w = n * PIO2_2T - ((before - r) - w);
        y = r - w;
        if n > 1.0 && start - exponent(y) > 49 {
            let before = r;
            w = n * PIO2_3;
            r = before - w;
            w = n * PIO2_3T - ((before - r) - w);
            y = r - w;
        }
    }
    let tail = (r - y) - w;
    let turns = n as i64;
    if x < 0.0 { ((-turns).rem_euclid(4) as u32, -y, -tail) } else { ((turns % 4) as u32, y, tail) }
}

fn high_word(x: f64) -> u32 {
    (x.abs().to_bits() >> 32) as u32
}

fn from_high_word(high: u32) -> f64 {
    f64::from_bits(u64::from(high) << 32)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Angle, sine and cosine as `StrictMath` computes them. `tools/oracle/MathVectors.java` writes the file.
    const VECTORS: &str = include_str!("../tests/data/trig-vectors.txt");

    #[test]
    fn sine_and_cosine_match_java_exactly() {
        let mut checked = 0;
        for line in VECTORS.lines().filter(|l| !l.starts_with('#')) {
            let bits: Vec<f64> = line
                .split(' ')
                .map(|h| f64::from_bits(u64::from_str_radix(h, 16).unwrap()))
                .collect();
            let [x, want_sin, want_cos] = bits[..] else { panic!("bad line {line}") };
            assert_eq!(sin(x).to_bits(), want_sin.to_bits(), "sin({x})");
            assert_eq!(cos(x).to_bits(), want_cos.to_bits(), "cos({x})");
            checked += 1;
        }
        assert!(checked >= 2000);
    }

    #[test]
    fn angles_beside_the_vertical_match_java() {
        assert_eq!(atan2(8.0, -1.8e-19), 1.570_796_326_794_896_8);
        assert_eq!(atan2(-8.0, -1.8e-19), -1.570_796_326_794_896_8);
        assert_eq!(atan2(8.0, 1.8e-19), FRAC_PI_2);
        assert_eq!(atan2(8.0, 0.0), FRAC_PI_2);
    }

    #[test]
    fn halves_round_up() {
        assert_eq!([round(0.5), round(-0.5), round(-1.5), round(2.4)], [1, 0, -1, 2]);
        assert_eq!(round(0.499_999_999_999_999_94), 0);
        assert_eq!(sin(FRAC_PI_2), 1.0);
    }
}
