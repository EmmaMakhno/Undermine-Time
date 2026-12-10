//! The conversion of the decimal text of a parameter into a number: a fixed-point number
//! (F-FIX.009), a ratio from a percentage (F-FIX.010), a whole number (F-FIX.021), or, for the
//! offset and the two multipliers of the random generator, a number without sign (F-TICK.024).
//!
//! The build makes these conversions when it reads the parameter file, and match setup makes
//! them for the texts of a changed set (F-PARAM.006). Every conversion is exact: the text is
//! never read through a binary fraction. The functions return the reason why the build fails
//! instead of a number; the loader of the parameter file (task PP1-12) stops the build with it.

use super::fixed::Fixed;
use super::parameters::{FRACTION_BIT_COUNT, NUMBER_BIT_COUNT};
use super::whole::Whole;

/// Why the build fails for a decimal text.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TextFailure {
    /// The text is not in the form that part (d) of F-PARAM.005 states: the sign `-` or no
    /// sign, at least one digit, and either nothing or a decimal point followed by at least one
    /// digit.
    Form,
    /// The number lies above the largest whole number or below the smallest whole number
    /// (F-FIX.009, F-FIX.021); for a fixed-point number, its raw value does. For the offset and
    /// the two multipliers of the random generator: the value is not one of the numbers from 0 to
    /// M minus 1 (F-TICK.024).
    OutOfRange,
    /// A rule needs a whole number, and the decimal text holds a decimal point (F-FIX.021).
    NotWhole,
}

/// The number that the build forms from the decimal text of a parameter.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ParameterNumber {
    Whole(Whole),
    Fixed(Fixed),
    /// The offset or a multiplier of the random generator: a number from 0 to M minus 1, where M
    /// is two to the power `sim.number.bit_count`. It is not a whole number of F-FIX.001 and is
    /// not limited (F-TICK.024).
    WithoutSign(u64),
}

/// The identifiers of the offset and the two multipliers of the random generator. The build reads
/// them as F-TICK.024 states, and not by F-FIX.009, F-FIX.010 or F-FIX.021 (F-FIX.021,
/// F-PARAM.001).
pub const RANDOM_GENERATOR_IDENTIFIERS: &[&str] = &[
    "sim.random.state_offset",
    "sim.random.first_multiplier",
    "sim.random.second_multiplier",
];

/// The ending of the identifier of a parameter in percent (F-FIX.010).
pub const PERCENT_ENDING: &str = "_percent";

/// A percentage is divided by one hundred, which is ten to this power (F-FIX.010).
const PERCENT_DECIMAL_PLACES: usize = 2;

/// The base of a decimal text.
const DECIMAL_BASE: u128 = 10;

const MINUS: u8 = b'-';
const POINT: u8 = b'.';
const ZERO_DIGIT: u8 = b'0';
const NINE_DIGIT: u8 = b'9';

/// The bytes of `bytes` from `start` to `end`, `end` excluded.
pub(super) const fn slice(bytes: &[u8], start: usize, end: usize) -> &[u8] {
    let (_, rest) = bytes.split_at(start);
    let (part, _) = rest.split_at(end - start);
    part
}

const fn is_digit(byte: u8) -> bool {
    byte >= ZERO_DIGIT && byte <= NINE_DIGIT
}

/// A decimal text taken apart: the sign, the digits before the decimal point, whether the text
/// holds a decimal point, and the digits after it.
#[derive(Clone, Copy)]
struct Parts<'a> {
    negative: bool,
    integer: &'a [u8],
    point: bool,
    fraction: &'a [u8],
}

/// Takes the text apart, or fails if it is not in the form of part (d) of F-PARAM.005: the sign
/// `-` or no sign, then at least one digit, and then either nothing or a decimal point followed by
/// at least one digit. Match setup, which rejects a pair of a changed set whose text is outside
/// this form, is built by a later task.
/// Rule: F-PARAM.005
const fn parts(text: &[u8]) -> Result<Parts<'_>, TextFailure> {
    let length = text.len();
    let negative = length > 0 && text[0] == MINUS;
    let mut index = if negative { 1 } else { 0 };
    let integer_start = index;
    while index < length && is_digit(text[index]) {
        index += 1;
    }
    if index == integer_start {
        return Err(TextFailure::Form);
    }
    let integer = slice(text, integer_start, index);
    if index == length {
        return Ok(Parts {
            negative,
            integer,
            point: false,
            fraction: slice(text, length, length),
        });
    }
    if text[index] != POINT {
        return Err(TextFailure::Form);
    }
    index += 1;
    let fraction_start = index;
    while index < length && is_digit(text[index]) {
        index += 1;
    }
    if index == fraction_start || index != length {
        return Err(TextFailure::Form);
    }
    Ok(Parts {
        negative,
        integer,
        point: true,
        fraction: slice(text, fraction_start, length),
    })
}

/// The digit at `position` of the digits of the text, counted from the first digit before the
/// decimal point; 0 outside the digits.
const fn digit(parts: &Parts, position: isize) -> u128 {
    let integer_count = parts.integer.len() as isize;
    let byte = if position < 0 {
        ZERO_DIGIT
    } else if position < integer_count {
        parts.integer[position as usize]
    } else if position - integer_count < parts.fraction.len() as isize {
        parts.fraction[(position - integer_count) as usize]
    } else {
        ZERO_DIGIT
    };
    (byte - ZERO_DIGIT) as u128
}

/// The raw value of a fixed-point number whose value is the value of the text divided by ten to
/// the power `shift`: the exact value divided exactly by the smallest unit, rounded by the
/// default rounding of F-FIX.004, and not limited. The build fails if the raw value lies above
/// the largest whole number or below the smallest whole number.
/// Rule: F-FIX.009, F-FIX.010
const fn raw_of_parts(parts: &Parts, shift: usize) -> Result<Fixed, TextFailure> {
    let digit_count = (parts.integer.len() + parts.fraction.len()) as isize;
    // The digits before this position form the whole part of the shifted value.
    let point = parts.integer.len() as isize - shift as isize;

    // The whole part, exactly.
    let mut whole: u128 = 0;
    let mut position = 0;
    while position < point {
        whole = match whole.checked_mul(DECIMAL_BASE) {
            Some(product) => match product.checked_add(digit(parts, position)) {
                Some(sum) => sum,
                None => return Err(TextFailure::OutOfRange),
            },
            None => return Err(TextFailure::OutOfRange),
        };
        position += 1;
    }

    // The part after the point, f, as t = f times two to the power (fraction bits + 1),
    // rounded down. It is formed from the last digit to the first: with t' the number of the
    // digits after the present one, t = (digit times two to that power, plus t') divided by
    // ten, rounded down. Rounding down the inner quotient first changes no result, because
    // the outer division is by a whole number.
    let scale: u128 = 1 << (FRACTION_BIT_COUNT + 1);
    let mut scaled_fraction: u128 = 0;
    let mut position = digit_count - 1;
    while position >= point {
        scaled_fraction = (digit(parts, position) * scale + scaled_fraction) / DECIMAL_BASE;
        position -= 1;
    }
    // f times two to the power (fraction bits), rounded by the default rounding: for a value
    // that is not below 0, the nearest whole number with a tie upward, which is (t + 1) / 2
    // rounded down, that is t / 2 rounded up.
    let rounded_fraction = scaled_fraction.div_ceil(2);

    let magnitude = match whole.checked_mul(1 << FRACTION_BIT_COUNT) {
        Some(product) => match product.checked_add(rounded_fraction) {
            Some(sum) => sum,
            None => return Err(TextFailure::OutOfRange),
        },
        None => return Err(TextFailure::OutOfRange),
    };
    // The default rounding of a value below 0 is the negative of the rounding of its magnitude,
    // because a tie goes away from 0 on both sides (F-FIX.004).
    if magnitude > Whole::LARGEST.get() as u128 {
        return Err(TextFailure::OutOfRange);
    }
    let raw = magnitude as i64;
    Ok(Fixed::from_raw(if parts.negative { -raw } else { raw }))
}

/// The fixed-point number of a decimal text: the exact value of the text divided exactly by the
/// smallest unit, rounded by the default rounding to the raw value, which is not limited. The
/// build fails for a raw value above the largest or below the smallest whole number.
/// Rule: F-FIX.009
pub const fn fixed_of_decimal_text(text: &[u8]) -> Result<Fixed, TextFailure> {
    match parts(text) {
        Ok(parts) => raw_of_parts(&parts, 0),
        Err(failure) => Err(failure),
    }
}

/// The fixed-point number of a parameter in percent: the exact value of the text divided by one
/// hundred, converted as F-FIX.009 states, whether or not the text holds a decimal point.
/// Rule: F-FIX.010
pub const fn fixed_of_percent_text(text: &[u8]) -> Result<Fixed, TextFailure> {
    match parts(text) {
        Ok(parts) => raw_of_parts(&parts, PERCENT_DECIMAL_PLACES),
        Err(failure) => Err(failure),
    }
}

/// The exact whole number of a decimal text without a decimal point, as a number of 128 bits.
/// The reading of the counts of bits fails with it before the largest whole number is known.
pub(super) const fn whole_text_value(text: &[u8]) -> Result<i128, TextFailure> {
    let parts = match parts(text) {
        Ok(parts) => parts,
        Err(failure) => return Err(failure),
    };
    if parts.point {
        return Err(TextFailure::NotWhole);
    }
    let mut magnitude: i128 = 0;
    let mut position = 0;
    while position < parts.integer.len() {
        let next = (parts.integer[position] - ZERO_DIGIT) as i128;
        magnitude = match magnitude.checked_mul(DECIMAL_BASE as i128) {
            Some(product) => match product.checked_add(next) {
                Some(sum) => sum,
                None => return Err(TextFailure::OutOfRange),
            },
            None => return Err(TextFailure::OutOfRange),
        };
        position += 1;
    }
    Ok(if parts.negative {
        -magnitude
    } else {
        magnitude
    })
}

/// The whole number of a decimal text that holds no decimal point. The build fails if the value
/// lies above the largest whole number or below the smallest whole number, and if the text holds
/// a decimal point where a rule needs a whole number.
/// Rule: F-FIX.021
pub const fn whole_of_decimal_text(text: &[u8]) -> Result<Whole, TextFailure> {
    match whole_text_value(text) {
        Ok(value) => {
            if value > Whole::LARGEST.get() as i128 || value < Whole::SMALLEST.get() as i128 {
                Err(TextFailure::OutOfRange)
            } else {
                Ok(Whole::new(value as i64))
            }
        }
        Err(failure) => Err(failure),
    }
}

/// The number without sign of the decimal text of the offset or of a multiplier of the random
/// generator: the exact value of the text, which has to be one of the numbers from 0 to M minus 1,
/// where M is two to the power `sim.number.bit_count`. The build fails for any other value: a
/// value below 0, a value above M minus 1, and a value whose digits after the decimal point are
/// not all 0.
/// Rule: F-TICK.024
pub const fn without_sign_of_decimal_text(text: &[u8]) -> Result<u64, TextFailure> {
    let parts = match parts(text) {
        Ok(parts) => parts,
        Err(failure) => return Err(failure),
    };
    let mut position = 0;
    while position < parts.fraction.len() {
        if parts.fraction[position] != ZERO_DIGIT {
            return Err(TextFailure::OutOfRange);
        }
        position += 1;
    }
    let modulus: u128 = 1 << NUMBER_BIT_COUNT;
    // The value stays below the modulus, so the next product and sum fit in 128 bits.
    let mut value: u128 = 0;
    let mut position = 0;
    while position < parts.integer.len() {
        value = value * DECIMAL_BASE + (parts.integer[position] - ZERO_DIGIT) as u128;
        if value >= modulus {
            return Err(TextFailure::OutOfRange);
        }
        position += 1;
    }
    if parts.negative && value != 0 {
        return Err(TextFailure::OutOfRange);
    }
    Ok(value as u64)
}

/// The number that the build forms from the decimal text of the parameter `identifier`: the
/// offset and the two multipliers of the random generator are numbers without sign, read as
/// F-TICK.024 states; a parameter whose identifier ends with `_percent` is a ratio (F-FIX.010);
/// any other parameter whose text holds a decimal point is a fixed-point number (F-FIX.009); every
/// other parameter is a whole number (F-FIX.021).
/// Rule: F-FIX.009, F-FIX.010, F-FIX.021, F-TICK.024
pub fn number_of_parameter(identifier: &str, text: &str) -> Result<ParameterNumber, TextFailure> {
    let bytes = text.as_bytes();
    if RANDOM_GENERATOR_IDENTIFIERS.contains(&identifier) {
        return without_sign_of_decimal_text(bytes).map(ParameterNumber::WithoutSign);
    }
    let parts = parts(bytes)?;
    if identifier.ends_with(PERCENT_ENDING) {
        raw_of_parts(&parts, PERCENT_DECIMAL_PLACES).map(ParameterNumber::Fixed)
    } else if parts.point {
        raw_of_parts(&parts, 0).map(ParameterNumber::Fixed)
    } else {
        whole_of_decimal_text(bytes).map(ParameterNumber::Whole)
    }
}

impl ParameterNumber {
    /// The number of a parameter that a rule uses where its statement needs a whole number: as an
    /// operand of F-FIX.008, as the exponent of a power of two, or as a count of bits, of terms,
    /// of ticks, of cells or of soil slides. The build fails for a parameter that the build did
    /// not read as a whole number.
    /// Rule: F-FIX.021
    pub const fn whole(self) -> Result<Whole, TextFailure> {
        match self {
            ParameterNumber::Whole(whole) => Ok(whole),
            ParameterNumber::Fixed(_) | ParameterNumber::WithoutSign(_) => {
                Err(TextFailure::NotWhole)
            }
        }
    }
}
