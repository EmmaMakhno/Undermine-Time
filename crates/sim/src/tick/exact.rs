//! Exact values: the value of the decimal text of a parameter, and the sums, products and
//! quotients of such values, formed without rounding.
//!
//! Part (a) of F-TICK.003, part (a) of F-TICK.004 and F-TICK.028 form a duration or a rate "from
//! parameters alone ... exactly from the decimal texts of the parameters"; only the one rounding
//! of the rule changes the value. An [`Exact`] holds such a value as a fraction of two integers
//! of 128 bits in lowest terms. The build forms these values when it evaluates the constants of
//! the program; a value whose numerator or denominator does not fit 128 bits, and a quotient by
//! 0, stop the build with an [`ExactFailure`] instead of giving a value that is not exact. The
//! rules state no limit on the digits of a decimal text or on the parts of an exact value, so the
//! limit of 128 bits is recorded in the defects table of `STATUS.md` for the specification: the
//! value of a decimal text of at most 38 digits always fits it, and a longer text can exceed it.
//! The products and the quotient of the conversions of `super::time` are formed in 256 bits and
//! have no such limit.

use crate::num::Whole;
use crate::num::text::PERCENT_ENDING;

/// Why the build fails for an exact value.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ExactFailure {
    /// The text is not a decimal text: the sign `-` or no sign, at least one digit, and either
    /// nothing or a decimal point followed by at least one digit (part (d) of F-PARAM.005).
    Form,
    /// The numerator or the denominator of the exact value does not fit 128 bits.
    TooLarge,
    /// A quotient whose divisor is 0 has no exact value.
    DivisorZero,
}

/// An exact value: `numerator` divided by `denominator`. The denominator is above 0, and the two
/// have no common divisor above 1, so that two equal values have equal parts.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Exact {
    numerator: i128,
    denominator: i128,
}

/// The base of a decimal text.
const DECIMAL_BASE: i128 = 10;

/// A percentage is divided by one hundred, the square of the base (F-FIX.010, F-TICK.004).
const PERCENT_DIVISOR: i128 = DECIMAL_BASE * DECIMAL_BASE;

const MINUS: u8 = b'-';
const POINT: u8 = b'.';
const ZERO_DIGIT: u8 = b'0';
const NINE_DIGIT: u8 = b'9';

const fn is_digit(byte: u8) -> bool {
    byte >= ZERO_DIGIT && byte <= NINE_DIGIT
}

/// True if the text `text` ends with the text `ending`.
const fn ends_with(text: &[u8], ending: &[u8]) -> bool {
    if ending.len() > text.len() {
        return false;
    }
    let start = text.len() - ending.len();
    let mut index = 0;
    while index < ending.len() {
        if text[start + index] != ending[index] {
            return false;
        }
        index += 1;
    }
    true
}

/// The greatest common divisor of two magnitudes; that of 0 and m is m.
const fn common_divisor(first: u128, second: u128) -> u128 {
    let mut a = first;
    let mut b = second;
    while b != 0 {
        let rest = a % b;
        a = b;
        b = rest;
    }
    a
}

impl Exact {
    /// The exact value 0.
    pub const ZERO: Exact = Exact {
        numerator: 0,
        denominator: 1,
    };

    /// The exact value `numerator` divided by `denominator`, in lowest terms with a denominator
    /// above 0.
    const fn reduced(numerator: i128, denominator: i128) -> Result<Exact, ExactFailure> {
        if denominator == 0 {
            return Err(ExactFailure::DivisorZero);
        }
        let divisor = common_divisor(numerator.unsigned_abs(), denominator.unsigned_abs());
        // The divisor is at least 1, because the denominator is not 0, and it divides both parts.
        let mut top = numerator / divisor as i128;
        let mut bottom = denominator / divisor as i128;
        if bottom < 0 {
            // The magnitude of a reduced part fits 127 bits unless it is two to the power 127;
            // the negative of that does not fit.
            top = match top.checked_neg() {
                Some(value) => value,
                None => return Err(ExactFailure::TooLarge),
            };
            bottom = match bottom.checked_neg() {
                Some(value) => value,
                None => return Err(ExactFailure::TooLarge),
            };
        }
        Ok(Exact {
            numerator: top,
            denominator: bottom,
        })
    }

    /// The exact value of a whole number.
    pub const fn of_whole(whole: Whole) -> Exact {
        Exact {
            numerator: whole.get() as i128,
            denominator: 1,
        }
    }

    /// The exact value of a decimal text, which is never read through a binary fraction.
    /// Rule: F-TICK.003, F-TICK.004
    pub const fn of_text(text: &[u8]) -> Result<Exact, ExactFailure> {
        let length = text.len();
        let negative = length > 0 && text[0] == MINUS;
        let mut index = if negative { 1 } else { 0 };
        let integer_start = index;
        let mut digits: i128 = 0;
        let mut denominator: i128 = 1;
        let mut point_seen = false;
        let mut fraction_digits = 0;
        while index < length {
            let byte = text[index];
            if byte == POINT && !point_seen {
                if index == integer_start {
                    return Err(ExactFailure::Form);
                }
                point_seen = true;
            } else if is_digit(byte) {
                digits = match digits.checked_mul(DECIMAL_BASE) {
                    Some(product) => match product.checked_add((byte - ZERO_DIGIT) as i128) {
                        Some(sum) => sum,
                        None => return Err(ExactFailure::TooLarge),
                    },
                    None => return Err(ExactFailure::TooLarge),
                };
                if point_seen {
                    fraction_digits += 1;
                    denominator = match denominator.checked_mul(DECIMAL_BASE) {
                        Some(product) => product,
                        None => return Err(ExactFailure::TooLarge),
                    };
                }
            } else {
                return Err(ExactFailure::Form);
            }
            index += 1;
        }
        if index == integer_start || (point_seen && fraction_digits == 0) {
            return Err(ExactFailure::Form);
        }
        Exact::reduced(if negative { -digits } else { digits }, denominator)
    }

    /// The exact value with which the parameter `identifier` with the decimal text `text`
    /// enters part (a) of F-TICK.004: a parameter whose identifier ends with `_percent` enters as
    /// its decimal text divided exactly by one hundred, every other parameter as its decimal
    /// text. The compiler can evaluate it, so that a failure for a parameter that a constant of
    /// the program forms stops the build.
    /// Rule: F-TICK.004
    pub const fn of_parameter(identifier: &str, text: &[u8]) -> Result<Exact, ExactFailure> {
        let value = match Exact::of_text(text) {
            Ok(value) => value,
            Err(failure) => return Err(failure),
        };
        if ends_with(identifier.as_bytes(), PERCENT_ENDING.as_bytes()) {
            value.divided_by(Exact {
                numerator: PERCENT_DIVISOR,
                denominator: 1,
            })
        } else {
            Ok(value)
        }
    }

    /// The numerator, in lowest terms.
    pub const fn numerator(self) -> i128 {
        self.numerator
    }

    /// The denominator, in lowest terms; it is above 0.
    pub const fn denominator(self) -> i128 {
        self.denominator
    }

    /// True if the value is below 0.
    pub const fn is_below_zero(self) -> bool {
        self.numerator < 0
    }

    /// The exact sum.
    /// Rule: F-TICK.003, F-TICK.004
    pub const fn plus(self, other: Exact) -> Result<Exact, ExactFailure> {
        let first = match self.numerator.checked_mul(other.denominator) {
            Some(value) => value,
            None => return Err(ExactFailure::TooLarge),
        };
        let second = match other.numerator.checked_mul(self.denominator) {
            Some(value) => value,
            None => return Err(ExactFailure::TooLarge),
        };
        let numerator = match first.checked_add(second) {
            Some(value) => value,
            None => return Err(ExactFailure::TooLarge),
        };
        let denominator = match self.denominator.checked_mul(other.denominator) {
            Some(value) => value,
            None => return Err(ExactFailure::TooLarge),
        };
        Exact::reduced(numerator, denominator)
    }

    /// The exact product.
    /// Rule: F-TICK.003, F-TICK.004
    pub const fn times(self, other: Exact) -> Result<Exact, ExactFailure> {
        // Reducing across first keeps the parts as small as the value allows.
        let left = common_divisor(
            self.numerator.unsigned_abs(),
            other.denominator.unsigned_abs(),
        );
        let right = common_divisor(
            other.numerator.unsigned_abs(),
            self.denominator.unsigned_abs(),
        );
        let numerator =
            match (self.numerator / left as i128).checked_mul(other.numerator / right as i128) {
                Some(value) => value,
                None => return Err(ExactFailure::TooLarge),
            };
        let denominator = match (self.denominator / right as i128)
            .checked_mul(other.denominator / left as i128)
        {
            Some(value) => value,
            None => return Err(ExactFailure::TooLarge),
        };
        Exact::reduced(numerator, denominator)
    }

    /// The exact quotient. A divisor of 0 stops the build.
    /// Rule: F-TICK.003, F-TICK.004
    pub const fn divided_by(self, divisor: Exact) -> Result<Exact, ExactFailure> {
        if divisor.numerator == 0 {
            return Err(ExactFailure::DivisorZero);
        }
        self.times(Exact {
            numerator: divisor.denominator,
            denominator: divisor.numerator,
        })
    }
}
