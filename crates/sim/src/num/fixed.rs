//! Fixed-point numbers (F-FIX.002): sums and differences (F-FIX.003), the rounding of an exact
//! value (F-FIX.019), products (F-FIX.005), quotients (F-FIX.006), and the conversions between
//! whole numbers and fixed-point numbers (F-FIX.007, F-FIX.020).

use core::cmp::Ordering;
use core::ops::{Add, Div, Mul, Neg, Sub};

use super::parameters::{FRACTION_BIT_COUNT, NUMBER_BIT_COUNT};
use super::rounding::{Rounding, signed};
use super::whole::Whole;

// Every operation forms its exact value in a signed integer of 128 bits. The largest such value
// is the quotient of a whole number by a fixed-point number, whose dividend is the whole number
// times two to the power (fraction bits times 2) (F-FIX.006); the square root multiplies a raw
// value by two to the power (fraction bits) (F-FIX.014).
const _: () = assert!(
    (NUMBER_BIT_COUNT - 1) + 2 * FRACTION_BIT_COUNT < i128::BITS,
    "sim.fixed.fraction_bit_count is too large for the exact values of 128 bits"
);

/// Two to the power (fraction bits): the raw value of the fixed-point number 1.
const ONE_RAW: i128 = 1 << FRACTION_BIT_COUNT;

/// A fixed-point number. Its raw value is a whole number that counts smallest units; the
/// smallest unit is 1 divided by two to the power `sim.fixed.fraction_bit_count`. Two fixed-point
/// numbers are compared by their raw values, which the derived order does (F-FIX.002).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Default)]
pub struct Fixed {
    raw: i64,
}

impl Fixed {
    /// The largest fixed-point number, whose raw value is the largest whole number (F-FIX.002).
    pub const LARGEST: Fixed = Fixed {
        raw: Whole::LARGEST.get(),
    };

    /// The smallest fixed-point number, whose raw value is the smallest whole number
    /// (F-FIX.002).
    pub const SMALLEST: Fixed = Fixed {
        raw: Whole::SMALLEST.get(),
    };

    /// The fixed-point number whose raw value is 1: the smallest unit (F-FIX.002).
    pub const SMALLEST_UNIT: Fixed = Fixed { raw: 1 };

    pub const ZERO: Fixed = Fixed { raw: 0 };

    /// The fixed-point number 1, converted from the whole number 1 (F-FIX.020).
    pub const ONE: Fixed = Fixed::from_whole(Whole::ONE);

    /// The fixed-point number whose raw value is `raw`, limited as F-FIX.018 states.
    /// Rule: F-FIX.002, F-FIX.018
    pub const fn from_raw(raw: i64) -> Fixed {
        Fixed::limited(raw as i128)
    }

    /// The fixed-point number whose raw value is the exact raw value `exact`, limited: above
    /// the largest whole number it is the largest, below the smallest whole number the smallest.
    /// Rule: F-FIX.018
    pub const fn limited(exact: i128) -> Fixed {
        Fixed {
            raw: Whole::limited(exact).get(),
        }
    }

    /// The raw value.
    /// Rule: F-FIX.002
    pub const fn raw(self) -> i64 {
        self.raw
    }

    /// The fixed-point number of an exact value that is given as the quotient `numerator`
    /// divided by `denominator` of smallest units: the quotient is rounded by the default
    /// rounding of F-FIX.004 and limited. The denominator is not 0.
    /// Rule: F-FIX.019
    pub const fn round_quotient(numerator: i128, denominator: i128) -> Fixed {
        Fixed::limited(Rounding::DEFAULT.quotient(numerator, denominator))
    }

    /// The fixed-point number of the exact value `value` times two to the power `exponent`
    /// smallest units: rounded by the default rounding of F-FIX.004 and limited. The exponent can
    /// be any whole number; a result beyond the limits needs no exact product.
    /// Rule: F-FIX.019
    pub const fn round_scaled(value: i128, exponent: i64) -> Fixed {
        if value == 0 {
            return Fixed::ZERO;
        }
        let negative = value < 0;
        let magnitude = value.unsigned_abs();
        let rounded = if exponent >= 0 {
            let shift = exponent.unsigned_abs();
            // A product with more than 127 bits lies beyond every limit.
            if shift >= magnitude.leading_zeros() as u64 {
                return if negative {
                    Fixed::SMALLEST
                } else {
                    Fixed::LARGEST
                };
            }
            magnitude << shift
        } else {
            let shift = exponent.unsigned_abs();
            let bits = u128::BITS as u64;
            let whole = if shift < bits { magnitude >> shift } else { 0 };
            let rest = if shift < bits {
                magnitude & ((1 << shift) - 1)
            } else {
                magnitude
            };
            // The part after the point is at least one half: the rest is at least two to the
            // power (shift minus 1). A tie goes away from 0 (F-FIX.004).
            let half_reached = shift - 1 < bits && rest >= 1 << (shift - 1);
            if half_reached { whole + 1 } else { whole }
        };
        Fixed::limited(signed(negative, rounded))
    }

    /// The fixed-point number whose raw value is the exact product of the whole number and two
    /// to the power (fraction bits), limited.
    /// Rule: F-FIX.020
    pub const fn from_whole(whole: Whole) -> Fixed {
        Fixed::limited(whole.get() as i128 * ONE_RAW)
    }

    /// The whole number of the value, by the rounding that the converting rule names.
    /// Rule: F-FIX.007
    pub const fn to_whole(self, rounding: Rounding) -> Whole {
        Whole::limited(rounding.quotient(self.raw as i128, ONE_RAW))
    }

    /// The sum: the sum of the raw values, limited.
    /// Rule: F-FIX.003
    pub const fn plus(self, other: Fixed) -> Fixed {
        Fixed::limited(self.raw as i128 + other.raw as i128)
    }

    /// The difference: the difference of the raw values, limited.
    /// Rule: F-FIX.003
    pub const fn minus(self, other: Fixed) -> Fixed {
        Fixed::limited(self.raw as i128 - other.raw as i128)
    }

    /// The negative: the negative of the raw value, limited.
    /// Rule: F-FIX.003
    pub const fn negated(self) -> Fixed {
        Fixed::limited(-(self.raw as i128))
    }

    /// The product of two fixed-point numbers: the exact product of their values, rounded by
    /// F-FIX.019.
    /// Rule: F-FIX.005
    pub const fn times(self, other: Fixed) -> Fixed {
        Fixed::round_quotient(self.raw as i128 * other.raw as i128, ONE_RAW)
    }

    /// The product of a fixed-point number and a whole number. Its exact value is a whole count
    /// of smallest units, so the rounding of F-FIX.019 leaves it as it is and only limits it.
    /// Rule: F-FIX.005
    pub const fn times_whole(self, whole: Whole) -> Fixed {
        Fixed::round_quotient(self.raw as i128 * whole.get() as i128, 1)
    }

    /// The quotient of a dividend and a divisor given in smallest units of the result: for the
    /// divisor 0 it is the largest fixed-point number if the dividend is above 0, the smallest if
    /// it is below 0, and 0 if it is 0; otherwise the exact quotient rounded by F-FIX.019.
    /// Rule: F-FIX.006
    const fn quotient(dividend: i128, divisor: i128) -> Fixed {
        if divisor != 0 {
            Fixed::round_quotient(dividend, divisor)
        } else if dividend > 0 {
            Fixed::LARGEST
        } else if dividend < 0 {
            Fixed::SMALLEST
        } else {
            Fixed::ZERO
        }
    }

    /// The quotient of two fixed-point numbers: the exact quotient of their values, rounded by
    /// F-FIX.019; the divisor 0 gives the largest, the smallest or 0.
    /// Rule: F-FIX.006
    pub const fn divided_by(self, divisor: Fixed) -> Fixed {
        Fixed::quotient(self.raw as i128 * ONE_RAW, divisor.raw as i128)
    }

    /// The quotient of a fixed-point number by a whole number.
    /// Rule: F-FIX.006
    pub const fn divided_by_whole(self, divisor: Whole) -> Fixed {
        Fixed::quotient(self.raw as i128, divisor.get() as i128)
    }

    /// The quotient of a whole number by a fixed-point number.
    /// Rule: F-FIX.006
    pub const fn whole_divided_by(dividend: Whole, divisor: Fixed) -> Fixed {
        Fixed::quotient(
            dividend.get() as i128 * ONE_RAW * ONE_RAW,
            divisor.raw as i128,
        )
    }

    /// The quotient of two whole numbers that a rule uses as a fixed-point number.
    /// Rule: F-FIX.006
    pub const fn quotient_of_wholes(dividend: Whole, divisor: Whole) -> Fixed {
        Fixed::quotient(dividend.get() as i128 * ONE_RAW, divisor.get() as i128)
    }
}

impl Add for Fixed {
    type Output = Fixed;
    /// Rule: F-FIX.003
    fn add(self, other: Fixed) -> Fixed {
        self.plus(other)
    }
}

impl Add<Whole> for Fixed {
    type Output = Fixed;
    /// The whole number is first converted by F-FIX.020.
    /// Rule: F-FIX.003
    fn add(self, other: Whole) -> Fixed {
        self.plus(Fixed::from_whole(other))
    }
}

impl Add<Fixed> for Whole {
    type Output = Fixed;
    /// The whole number is first converted by F-FIX.020.
    /// Rule: F-FIX.003
    fn add(self, other: Fixed) -> Fixed {
        Fixed::from_whole(self).plus(other)
    }
}

impl Sub for Fixed {
    type Output = Fixed;
    /// Rule: F-FIX.003
    fn sub(self, other: Fixed) -> Fixed {
        self.minus(other)
    }
}

impl Sub<Whole> for Fixed {
    type Output = Fixed;
    /// The whole number is first converted by F-FIX.020.
    /// Rule: F-FIX.003
    fn sub(self, other: Whole) -> Fixed {
        self.minus(Fixed::from_whole(other))
    }
}

impl Sub<Fixed> for Whole {
    type Output = Fixed;
    /// The whole number is first converted by F-FIX.020.
    /// Rule: F-FIX.003
    fn sub(self, other: Fixed) -> Fixed {
        Fixed::from_whole(self).minus(other)
    }
}

impl Neg for Fixed {
    type Output = Fixed;
    /// Rule: F-FIX.003
    fn neg(self) -> Fixed {
        self.negated()
    }
}

impl Mul for Fixed {
    type Output = Fixed;
    /// Rule: F-FIX.005
    fn mul(self, other: Fixed) -> Fixed {
        self.times(other)
    }
}

impl Mul<Whole> for Fixed {
    type Output = Fixed;
    /// Rule: F-FIX.005
    fn mul(self, other: Whole) -> Fixed {
        self.times_whole(other)
    }
}

impl Mul<Fixed> for Whole {
    type Output = Fixed;
    /// Rule: F-FIX.005
    fn mul(self, other: Fixed) -> Fixed {
        other.times_whole(self)
    }
}

impl Div for Fixed {
    type Output = Fixed;
    /// Rule: F-FIX.006
    fn div(self, other: Fixed) -> Fixed {
        self.divided_by(other)
    }
}

impl Div<Whole> for Fixed {
    type Output = Fixed;
    /// Rule: F-FIX.006
    fn div(self, other: Whole) -> Fixed {
        self.divided_by_whole(other)
    }
}

impl Div<Fixed> for Whole {
    type Output = Fixed;
    /// Rule: F-FIX.006
    fn div(self, other: Fixed) -> Fixed {
        Fixed::whole_divided_by(self, other)
    }
}

impl PartialEq<Whole> for Fixed {
    /// The whole number is first converted by F-FIX.020.
    /// Rule: F-FIX.002
    fn eq(&self, other: &Whole) -> bool {
        *self == Fixed::from_whole(*other)
    }
}

impl PartialEq<Fixed> for Whole {
    /// The whole number is first converted by F-FIX.020.
    /// Rule: F-FIX.002
    fn eq(&self, other: &Fixed) -> bool {
        Fixed::from_whole(*self) == *other
    }
}

impl PartialOrd<Whole> for Fixed {
    /// The whole number is first converted by F-FIX.020.
    /// Rule: F-FIX.002
    fn partial_cmp(&self, other: &Whole) -> Option<Ordering> {
        Some(self.cmp(&Fixed::from_whole(*other)))
    }
}

impl PartialOrd<Fixed> for Whole {
    /// The whole number is first converted by F-FIX.020.
    /// Rule: F-FIX.002
    fn partial_cmp(&self, other: &Fixed) -> Option<Ordering> {
        Some(Fixed::from_whole(*self).cmp(other))
    }
}
