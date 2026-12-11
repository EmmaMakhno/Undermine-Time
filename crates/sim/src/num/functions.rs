//! The working value of the natural logarithm of two (F-FIX.011), the exponential (F-FIX.012),
//! the natural logarithm (F-FIX.013) and the square root (F-FIX.014) of a fixed-point number.
//!
//! The exponential and the logarithm compute with working values: exact whole numbers of 128
//! bits that count working units of 1 divided by two to the power `sim.function.work_bit_count`.
//! No working value is limited. The order of the operations is the order of the rules, so that
//! every machine gives the same bits.

use super::fixed::Fixed;
use super::parameters::{FRACTION_BIT_COUNT, NUMBER_BIT_COUNT, TERM_COUNT, WORK_BIT_COUNT};

// The working values must be whole numbers and fit in 128 bits:
// - F-FIX.012 (a) multiplies a raw value by two to the power (work bits minus fraction bits);
// - F-FIX.013 (b) multiplies a raw value of at most bit count minus 2 significant bits by two to
//   the power (work bits minus that count);
// - a product of two working values below two to the power (work bits plus 1) must fit.
const _: () = assert!(
    WORK_BIT_COUNT >= FRACTION_BIT_COUNT && WORK_BIT_COUNT + 2 >= NUMBER_BIT_COUNT,
    "sim.function.work_bit_count must be at least the fraction bits and the bit count minus 2"
);
const _: () = assert!(
    2 * (WORK_BIT_COUNT + 1) < i128::BITS
        && (NUMBER_BIT_COUNT - 1) + (WORK_BIT_COUNT - FRACTION_BIT_COUNT) < i128::BITS,
    "sim.function.work_bit_count is too large for working values of 128 bits"
);

/// Two to the power (work bits): the working value of 1 (W of F-FIX.012).
const WORK_ONE: i128 = 1 << WORK_BIT_COUNT;

/// The count of terms as the type of the working values.
const TERMS: i128 = TERM_COUNT as i128;

/// The working value of the natural logarithm of two (L of F-FIX.012): the exact natural
/// logarithm of two divided by the working unit, rounded by the default rounding of F-FIX.004.
/// It is a constant of the program (F-FIX.011), which [`ln2_work`] computes when the program is
/// built.
pub const LN2_WORK: i128 = ln2_work();

/// Computes the constant of F-FIX.011 when the program is built. The natural logarithm of two
/// is two times the area hyperbolic tangent of 1/3: the sum over j from 0 of
/// 1 / ((2 j + 1) times 3 to the power (2 j + 1)), times 2. The sum is formed with whole numbers
/// that count two to the power -(128 - 2), rounded down in each term; each term is then below its
/// exact value by less than 2 counts, and the terms that are left out once the power reaches 0
/// add less than 2 counts. Two times the sum is therefore below the exact value by less than 4
/// counts for each term and 4 more. The constant is that result rounded to working units, and the
/// build stops if the exact value could lie on the other side of a tie, so that the rounding is
/// certain.
/// Rule: F-FIX.011
const fn ln2_work() -> i128 {
    let scale_bits = u128::BITS - 2;
    let guard_bits = scale_bits - WORK_BIT_COUNT;
    // 3 to the power (2 j + 1) in the denominator: the first term divides by 3, each next term
    // by 9 more.
    let first_divisor: u128 = 3;
    let next_divisor: u128 = first_divisor * first_divisor;
    let mut power: u128 = (1 << scale_bits) / first_divisor;
    let mut sum: u128 = 0;
    let mut odd: u128 = 1;
    let mut terms: u128 = 0;
    while power > 0 {
        sum += power / odd;
        power /= next_divisor;
        odd += 2;
        terms += 1;
    }
    let below = sum + sum;
    // The exact value lies at most this many counts above `below`.
    let error = 4 * (terms + 1);
    let whole = below >> guard_bits;
    let rest = below & ((1 << guard_bits) - 1);
    let half = 1 << (guard_bits - 1);
    assert!(
        rest >= half || rest + error < half,
        "the working value of ln 2 cannot be rounded with certainty"
    );
    (if rest >= half { whole + 1 } else { whole }) as i128
}

impl Fixed {
    /// The exponential of a fixed-point number x, in the parts of F-FIX.012: (a) s is the raw
    /// value times two to the power (work bits minus fraction bits); (b) k is s divided by L,
    /// rounded down, and r is s minus k times L; (c) the sum and the term start as W, and for i
    /// from 1 to the count of terms the term becomes the term times r divided by W, rounded down,
    /// then divided by i, rounded down, and the sum rises by the term; (d) the result is the sum
    /// times two to the power k and times the working unit, rounded by F-FIX.019.
    /// Rule: F-FIX.012
    pub const fn exp(self) -> Fixed {
        let scaled = self.raw() as i128 * (1 << (WORK_BIT_COUNT - FRACTION_BIT_COUNT));
        // L is above 0, so the Euclidean quotient is the quotient rounded down.
        let k = scaled.div_euclid(LN2_WORK);
        let r = scaled - k * LN2_WORK;
        let mut sum = WORK_ONE;
        let mut term = WORK_ONE;
        let mut i: i128 = 1;
        while i <= TERMS {
            // The term and r are not below 0, so the quotients round down.
            term = term * r / WORK_ONE;
            term /= i;
            sum += term;
            i += 1;
        }
        // The sum times two to the power k counts working units; in smallest units it is the sum
        // times two to the power (k plus fraction bits minus work bits).
        let exponent = k + FRACTION_BIT_COUNT as i128 - WORK_BIT_COUNT as i128;
        Fixed::round_scaled(sum, exponent as i64)
    }

    /// The natural logarithm of a fixed-point number x, in the parts of F-FIX.013: (a) n is the
    /// largest whole number for which two to the power n is not above the raw value; (b) m is the
    /// raw value times two to the power (work bits minus n); (c) s is (m minus W) times W divided
    /// by (m plus W), rounded down; (d) q is s times s divided by W, rounded down; (e) the sum and
    /// the term start as s, and for j from 1 to the count of terms the term becomes the term times
    /// q divided by W, rounded down, and the sum rises by the term divided by (j plus j plus 1),
    /// rounded down; (f) the result is ((n minus fraction bits) times L plus the sum plus the sum)
    /// times the working unit, rounded by F-FIX.019. For a raw value of 0 or below 0 the result is
    /// the smallest fixed-point number.
    /// Rule: F-FIX.013
    pub const fn ln(self) -> Fixed {
        if self.raw() <= 0 {
            return Fixed::SMALLEST;
        }
        let raw = self.raw() as i128;
        let n = (i128::BITS - 1 - raw.leading_zeros()) as i128;
        let m = raw * (1 << (WORK_BIT_COUNT as i128 - n));
        // m is at least W, so every quotient below is of numbers that are not below 0.
        let s = (m - WORK_ONE) * WORK_ONE / (m + WORK_ONE);
        let q = s * s / WORK_ONE;
        let mut sum = s;
        let mut term = s;
        let mut j: i128 = 1;
        while j <= TERMS {
            term = term * q / WORK_ONE;
            sum += term / (j + j + 1);
            j += 1;
        }
        let total = (n - FRACTION_BIT_COUNT as i128) * LN2_WORK + sum + sum;
        Fixed::round_scaled(total, FRACTION_BIT_COUNT as i64 - WORK_BIT_COUNT as i64)
    }

    /// The square root: the fixed-point number whose raw value is the largest whole number whose
    /// square is not above the raw value times two to the power (fraction bits). The square and
    /// the product are exact. For a raw value of 0 or below 0 the result is 0.
    /// Rule: F-FIX.014
    pub const fn sqrt(self) -> Fixed {
        if self.raw() <= 0 {
            return Fixed::ZERO;
        }
        let product = (self.raw() as u128) << FRACTION_BIT_COUNT;
        Fixed::limited(product.isqrt() as i128)
    }
}
