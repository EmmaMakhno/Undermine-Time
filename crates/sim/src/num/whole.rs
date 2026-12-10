//! Whole numbers (F-FIX.001), the limiting of sums, differences and products (F-FIX.018), and
//! the whole quotient with its remainder (F-FIX.008).

use core::ops::{Add, Mul, Neg, Sub};

use super::parameters::NUMBER_BIT_COUNT;
use super::rounding::Rounding;

// A whole number is held in a signed integer of 64 bits, so the parameter can name at most 64
// bits; at least 2 bits leave a number above 0.
const _: () = assert!(
    NUMBER_BIT_COUNT >= 2 && NUMBER_BIT_COUNT <= i64::BITS,
    "sim.number.bit_count must lie between 2 and the 64 bits that hold a whole number"
);

/// A whole number: a signed integer of `sim.number.bit_count` bits whose range is the largest
/// whole number, two to the power (bit count minus 1) minus 1, and its negative. The value is
/// always inside this range (F-FIX.001). The type has no floating-point counterpart: no
/// conversion from or to a floating-point number exists.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Default)]
pub struct Whole {
    value: i64,
}

impl Whole {
    /// The largest whole number: two to the power (`sim.number.bit_count` minus 1), minus 1
    /// (F-FIX.001).
    pub const LARGEST: Whole = Whole {
        value: ((1i128 << (NUMBER_BIT_COUNT - 1)) - 1) as i64,
    };

    /// The smallest whole number, the negative of the largest (F-FIX.001).
    pub const SMALLEST: Whole = Whole {
        value: -Whole::LARGEST.value,
    };

    pub const ZERO: Whole = Whole { value: 0 };
    pub const ONE: Whole = Whole { value: 1 };

    /// The exact result `exact` of an operation, limited: above the largest whole number it is
    /// replaced by the largest, below the smallest by the smallest.
    /// Rule: F-FIX.018
    pub const fn limited(exact: i128) -> Whole {
        if exact > Whole::LARGEST.value as i128 {
            Whole::LARGEST
        } else if exact < Whole::SMALLEST.value as i128 {
            Whole::SMALLEST
        } else {
            Whole {
                value: exact as i64,
            }
        }
    }

    /// The whole number `value`, limited as F-FIX.018 states if it lies outside the range.
    /// Rule: F-FIX.018
    pub const fn new(value: i64) -> Whole {
        Whole::limited(value as i128)
    }

    /// The value as an integer of 64 bits.
    pub const fn get(self) -> i64 {
        self.value
    }

    /// The sum, formed exactly and limited.
    /// Rule: F-FIX.018
    pub const fn plus(self, other: Whole) -> Whole {
        Whole::limited(self.value as i128 + other.value as i128)
    }

    /// The difference, formed exactly and limited.
    /// Rule: F-FIX.018
    pub const fn minus(self, other: Whole) -> Whole {
        Whole::limited(self.value as i128 - other.value as i128)
    }

    /// The negative. The range is the same on both sides of 0, so no limit is reached.
    /// Rule: F-FIX.018
    pub const fn negated(self) -> Whole {
        Whole::limited(-(self.value as i128))
    }

    /// The product, formed exactly and limited.
    /// Rule: F-FIX.018
    pub const fn times(self, other: Whole) -> Whole {
        Whole::limited(self.value as i128 * other.value as i128)
    }

    /// The whole quotient: the exact quotient rounded down. For the divisor 0 it is the largest
    /// whole number if the dividend is above 0, the smallest if the dividend is below 0, and 0 if
    /// the dividend is 0.
    /// Rule: F-FIX.008
    pub const fn whole_quotient(self, divisor: Whole) -> Whole {
        if divisor.value == 0 {
            return if self.value > 0 {
                Whole::LARGEST
            } else if self.value < 0 {
                Whole::SMALLEST
            } else {
                Whole::ZERO
            };
        }
        Whole::limited(Rounding::Down.quotient(self.value as i128, divisor.value as i128))
    }

    /// The remainder: the dividend minus the product of the divisor and the whole quotient; 0 for
    /// the divisor 0. Its magnitude is below the magnitude of the divisor, so it needs no limit.
    /// Rule: F-FIX.008
    pub const fn remainder(self, divisor: Whole) -> Whole {
        if divisor.value == 0 {
            return Whole::ZERO;
        }
        let quotient = Rounding::Down.quotient(self.value as i128, divisor.value as i128);
        Whole::limited(self.value as i128 - divisor.value as i128 * quotient)
    }
}

impl Add for Whole {
    type Output = Whole;
    /// Rule: F-FIX.018
    fn add(self, other: Whole) -> Whole {
        self.plus(other)
    }
}

impl Sub for Whole {
    type Output = Whole;
    /// Rule: F-FIX.018
    fn sub(self, other: Whole) -> Whole {
        self.minus(other)
    }
}

impl Neg for Whole {
    type Output = Whole;
    /// Rule: F-FIX.018
    fn neg(self) -> Whole {
        self.negated()
    }
}

impl Mul for Whole {
    type Output = Whole;
    /// Rule: F-FIX.018
    fn mul(self, other: Whole) -> Whole {
        self.times(other)
    }
}
