//! Exact products and quotients of numbers without sign of 256 bits, for the durations and
//! rates that are formed from parameters (part (a) of F-TICK.003 and of F-TICK.004, F-TICK.028).
//!
//! The exact value of a parameter has a numerator and a denominator of up to 128 bits each
//! ([`super::Exact`]). Its product with the tick rate, sixty, the interval and two to the power
//! `sim.fixed.fraction_bit_count` needs more than 128 bits, and the rule rounds only the exact
//! quotient. The product of a number of 128 bits and two numbers of 64 bits is below two to the
//! power 256, so a [`Wide`] holds every such product exactly, and its quotient is formed exactly
//! before the one rounding.

use crate::num::Rounding;

/// The count of the parts of 64 bits of a wide number.
const PARTS: usize = 4;

/// The bits of one part.
const PART_BITS: u32 = u64::BITS;

/// A number without sign of 256 bits, in four parts of 64 bits, the lowest part first.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Wide {
    parts: [u64; PARTS],
}

impl Wide {
    const ZERO: Wide = Wide { parts: [0; PARTS] };

    /// The exact product of `value` and the two numbers `first` and `second`. Each factor is
    /// below two to the power of its bits, so the product is below two to the power
    /// (128 + 64 + 64) = 256 and no part of it is lost.
    pub(super) const fn product(value: u128, first: u64, second: u64) -> Wide {
        let number = Wide {
            parts: [value as u64, (value >> PART_BITS) as u64, 0, 0],
        };
        number.times(first).times(second)
    }

    /// The product with `factor`. The callers form only products below two to the power 256
    /// ([`Wide::product`]), so no carry remains after the highest part.
    const fn times(self, factor: u64) -> Wide {
        let mut parts = [0u64; PARTS];
        let mut carry: u128 = 0;
        let mut index = 0;
        while index < PARTS {
            // At most (2^64 - 1) times (2^64 - 1) plus a carry below 2^64: below 2^128.
            let step = self.parts[index] as u128 * factor as u128 + carry;
            parts[index] = step as u64;
            carry = step >> PART_BITS;
            index += 1;
        }
        Wide { parts }
    }

    const fn is_zero(self) -> bool {
        let mut index = 0;
        while index < PARTS {
            if self.parts[index] != 0 {
                return false;
            }
            index += 1;
        }
        true
    }

    /// True if `self` is below `other`.
    const fn is_below(self, other: Wide) -> bool {
        let mut index = PARTS;
        while index > 0 {
            index -= 1;
            if self.parts[index] != other.parts[index] {
                return self.parts[index] < other.parts[index];
            }
        }
        false
    }

    /// `self` minus `other`, taken modulo two to the power 256. The callers subtract only where
    /// the exact difference lies from 0 to two to the power 256 minus 1, so it is exact.
    const fn minus(self, other: Wide) -> Wide {
        let mut parts = [0u64; PARTS];
        let mut borrow = false;
        let mut index = 0;
        while index < PARTS {
            let (first, first_borrow) = self.parts[index].overflowing_sub(other.parts[index]);
            let (second, second_borrow) = first.overflowing_sub(borrow as u64);
            parts[index] = second;
            borrow = first_borrow || second_borrow;
            index += 1;
        }
        Wide { parts }
    }

    /// The bit with the number `bit`, counted from 0 at the lowest bit.
    const fn bit(self, bit: u32) -> bool {
        (self.parts[(bit / PART_BITS) as usize] >> (bit % PART_BITS)) & 1 == 1
    }

    /// The same number with the bit `bit` set.
    const fn with_bit(self, bit: u32) -> Wide {
        let mut parts = self.parts;
        parts[(bit / PART_BITS) as usize] |= 1 << (bit % PART_BITS);
        Wide { parts }
    }

    /// Twice the number plus `lowest`, and whether the exact value reached two to the power 256,
    /// the bit that the result does not hold.
    const fn doubled_plus(self, lowest: bool) -> (Wide, bool) {
        let mut parts = [0u64; PARTS];
        let mut carry = lowest as u64;
        let mut index = 0;
        while index < PARTS {
            parts[index] = (self.parts[index] << 1) | carry;
            carry = self.parts[index] >> (PART_BITS - 1);
            index += 1;
        }
        (Wide { parts }, carry == 1)
    }

    /// The number plus 1; two to the power 256 minus 1 stays as it is, a magnitude far above
    /// every limit of a rule.
    const fn plus_one(self) -> Wide {
        let mut parts = self.parts;
        let mut index = 0;
        while index < PARTS {
            if parts[index] != u64::MAX {
                parts[index] += 1;
                return Wide { parts };
            }
            parts[index] = 0;
            index += 1;
        }
        Wide {
            parts: [u64::MAX; PARTS],
        }
    }

    /// The number as a number of 128 bits without sign; a number that 128 bits cannot hold gives
    /// the largest one, which lies above every limit of a rule as the number does.
    const fn limited_to_128_bits(self) -> u128 {
        if self.parts[2] != 0 || self.parts[3] != 0 {
            u128::MAX
        } else {
            ((self.parts[1] as u128) << PART_BITS) | self.parts[0] as u128
        }
    }

    /// The exact quotient by `divisor`, rounded toward 0, and the remainder, by long division one
    /// bit after another. The divisor is not 0.
    const fn divided_by(self, divisor: Wide) -> (Wide, Wide) {
        let mut quotient = Wide::ZERO;
        let mut remainder = Wide::ZERO;
        let mut bit = PARTS as u32 * PART_BITS;
        while bit > 0 {
            bit -= 1;
            // The remainder is below the divisor; twice it plus one bit is below twice the
            // divisor. Where that reaches two to the power 256 it lies above the divisor, and
            // the difference, below the divisor, is the exact one.
            let (doubled, beyond) = remainder.doubled_plus(self.bit(bit));
            remainder = doubled;
            if beyond || !remainder.is_below(divisor) {
                remainder = remainder.minus(divisor);
                quotient = quotient.with_bit(bit);
            }
        }
        (quotient, remainder)
    }
}

/// The exact quotient of the magnitudes `dividend` and `divisor` (the divisor is not 0), with the
/// sign `negative`, rounded to a whole number by `rounding` (F-FIX.004, F-FIX.007). The result is
/// a number of 128 bits and is not limited to the range of a whole number, which the caller does
/// as its rule states; a magnitude that 128 bits cannot hold gives the largest or the smallest
/// number of 128 bits, which lie beyond every limit of a rule as the exact result does.
/// Rule: F-FIX.004, F-FIX.007
pub(super) const fn rounded_quotient(
    dividend: Wide,
    divisor: Wide,
    negative: bool,
    rounding: Rounding,
) -> i128 {
    let (whole, remainder) = dividend.divided_by(divisor);
    let rest = !remainder.is_zero();
    // True if the magnitude of the result is one above the magnitude rounded toward 0.
    let away_from_zero = match rounding {
        Rounding::Down => negative && rest,
        Rounding::Up => !negative && rest,
        Rounding::TowardZero => false,
        // The part after the point is at least one half: the remainder is not below the
        // divisor minus the remainder.
        Rounding::Nearest => !remainder.is_below(divisor.minus(remainder)),
    };
    let magnitude = if away_from_zero {
        whole.plus_one()
    } else {
        whole
    }
    .limited_to_128_bits();
    if negative {
        if magnitude > i128::MIN.unsigned_abs() {
            i128::MIN
        } else {
            0i128.wrapping_sub_unsigned(magnitude)
        }
    } else if magnitude > i128::MAX as u128 {
        i128::MAX
    } else {
        magnitude as i128
    }
}
