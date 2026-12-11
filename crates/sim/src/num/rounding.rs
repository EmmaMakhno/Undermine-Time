//! The roundings that turn an exact value into a whole number (F-FIX.004, F-FIX.007).

/// One of the four roundings of F-FIX.007. A rule that converts names its rounding; a rule that
/// names none uses [`Rounding::DEFAULT`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Rounding {
    /// To the largest whole number that is not above the exact value.
    Down,
    /// To the smallest whole number that is not below the exact value.
    Up,
    /// Down for a value above 0, up for a value below 0.
    TowardZero,
    /// The default rounding of F-FIX.004: the whole number with the smallest distance from the
    /// exact value; of two whole numbers with the same distance, the one farther from 0.
    Nearest,
}

impl Rounding {
    /// The default rounding (F-FIX.004), which a rule uses when it names no rounding (F-FIX.007).
    pub const DEFAULT: Rounding = Rounding::Nearest;

    /// The exact quotient `numerator` divided by `denominator`, rounded to a whole number. The
    /// denominator is not 0. The result is exact; it is not limited to the range of a whole
    /// number, which the caller does where a rule states it.
    /// Rule: F-FIX.004, F-FIX.007
    pub const fn quotient(self, numerator: i128, denominator: i128) -> i128 {
        let negative = (numerator < 0) != (denominator < 0);
        let dividend = numerator.unsigned_abs();
        let divisor = denominator.unsigned_abs();
        let whole = dividend / divisor;
        let remainder = dividend % divisor;
        // True if the magnitude of the result is one above the magnitude rounded toward 0.
        let away_from_zero = match self {
            Rounding::Down => negative && remainder != 0,
            Rounding::Up => !negative && remainder != 0,
            Rounding::TowardZero => false,
            // The part after the point is at least one half.
            Rounding::Nearest => remainder >= divisor - remainder,
        };
        let magnitude = if away_from_zero { whole + 1 } else { whole };
        signed(negative, magnitude)
    }
}

/// The number with the sign `negative` and the magnitude `magnitude`. The one magnitude that a
/// number of 128 bits cannot hold, two to the power 127 with the positive sign, arises only from
/// the quotient of the smallest number of 128 bits by -1, which no rule forms; it becomes the
/// largest number of 128 bits, and every result of a rule is limited far below it.
pub(super) const fn signed(negative: bool, magnitude: u128) -> i128 {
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
