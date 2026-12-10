//! A base value of the program and its number (F-PARAM.001), and an entry marked
//! `formula_only` (F-PARAM.003).

use crate::num::text::{
    PERCENT_ENDING, RANDOM_GENERATOR_IDENTIFIERS, TextFailure, fixed_of_decimal_text,
    fixed_of_percent_text, whole_of_decimal_text, without_sign_of_decimal_text,
};
use crate::num::{Fixed, Whole};

use super::{ENTRIES, FORMULAS, NUMBERS};

/// The status of an entry of the parameter file (F-PARAM.010, part (d); `spec/README.md`
/// section 5.1).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Status {
    Decided,
    Provisional,
    Set,
}

/// A base value of the program without its number (F-PARAM.001): the identifier of the entry,
/// the decimal text of its key `value`, its status, the mark that is true if the entry has the
/// key `gdd_rows` and false if it has the key `origin`, and its unit. The base values are
/// constants of the program: no rule changes one.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Entry {
    pub identifier: &'static str,
    pub text: &'static str,
    pub status: Status,
    pub in_parameter_table: bool,
    pub unit: &'static str,
}

/// The number that the build forms from the decimal text of a parameter (F-PARAM.001).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Number {
    /// A parameter whose decimal text holds no decimal point and whose identifier does not end
    /// with `_percent` (F-FIX.021).
    Whole(Whole),
    /// A parameter whose decimal text holds a decimal point (F-FIX.009), or whose identifier
    /// ends with `_percent` (F-FIX.010).
    Fixed(Fixed),
    /// The offset or one of the two multipliers of the random generator: an exact number from 0
    /// to two to the power param:sim.number.bit_count, minus 1 (F-TICK.024).
    Generator(u64),
}

/// The identifiers of the offset and of the two multipliers that F-TICK.024 reads in place of
/// F-FIX.021; the list of `crate::num::text`.
pub const GENERATOR_CONSTANTS: &[&str] = RANDOM_GENERATOR_IDENTIFIERS;

/// The decimal point of a decimal text.
const POINT: u8 = b'.';

/// True if the two texts are equal, byte by byte.
const fn same_text(left: &str, right: &str) -> bool {
    let (left, right) = (left.as_bytes(), right.as_bytes());
    if left.len() != right.len() {
        return false;
    }
    let mut index = 0;
    while index < left.len() {
        if left[index] != right[index] {
            return false;
        }
        index += 1;
    }
    true
}

/// True if `text` ends with `ending`.
pub(super) const fn ends_with(text: &str, ending: &str) -> bool {
    let (text, ending) = (text.as_bytes(), ending.as_bytes());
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

const fn holds_point(text: &str) -> bool {
    let bytes = text.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == POINT {
            return true;
        }
        index += 1;
    }
    false
}

/// True if `identifier` is one of the three constants that F-TICK.024 reads.
const fn is_generator_constant(identifier: &str) -> bool {
    let mut index = 0;
    while index < GENERATOR_CONSTANTS.len() {
        if same_text(identifier, GENERATOR_CONSTANTS[index]) {
            return true;
        }
        index += 1;
    }
    false
}

impl Number {
    /// The number of the decimal text `text` of the parameter `identifier`, or the reason why
    /// the build fails. A parameter whose identifier ends with `_percent` is a ratio
    /// (F-FIX.010); the offset and the two multipliers of the random generator are read as
    /// F-TICK.024 states; any other parameter whose text holds a decimal point is a fixed-point
    /// number (F-FIX.009); every other parameter is a whole number (F-FIX.021).
    /// Rule: F-PARAM.001, F-PARAM.006, F-FIX.009, F-FIX.010, F-FIX.021, F-TICK.024
    pub const fn of_text(identifier: &str, text: &str) -> Result<Number, TextFailure> {
        let bytes = text.as_bytes();
        if ends_with(identifier, PERCENT_ENDING) {
            match fixed_of_percent_text(bytes) {
                Ok(fixed) => Ok(Number::Fixed(fixed)),
                Err(failure) => Err(failure),
            }
        } else if is_generator_constant(identifier) {
            // The exact value of the text, one of the numbers from 0 to M minus 1, where M is
            // two to the power sim.number.bit_count (F-TICK.024).
            match without_sign_of_decimal_text(bytes) {
                Ok(value) => Ok(Number::Generator(value)),
                Err(failure) => Err(failure),
            }
        } else if holds_point(text) {
            match fixed_of_decimal_text(bytes) {
                Ok(fixed) => Ok(Number::Fixed(fixed)),
                Err(failure) => Err(failure),
            }
        } else {
            match whole_of_decimal_text(bytes) {
                Ok(whole) => Ok(Number::Whole(whole)),
                Err(failure) => Err(failure),
            }
        }
    }

    /// The number of a base value. The compiler evaluates it for every base value when it
    /// builds the program, and a conversion that fails stops the build.
    /// Rule: F-PARAM.001, F-FIX.009, F-FIX.010, F-FIX.021, F-TICK.024
    pub const fn of_base_value(entry: &Entry) -> Number {
        match Number::of_text(entry.identifier, entry.text) {
            Ok(number) => number,
            Err(TextFailure::OutOfRange) => {
                if is_generator_constant(entry.identifier) {
                    panic!(
                        "F-TICK.024: the offset or a multiplier of the random generator is no \
                         number from 0 to two to the power sim.number.bit_count, minus 1"
                    )
                } else {
                    panic!(
                        "F-FIX.009, F-FIX.021: the number of a parameter lies above the largest \
                         whole number or below the smallest whole number"
                    )
                }
            }
            Err(TextFailure::Form) => {
                panic!("F-PARAM.010: the decimal text of a parameter is not in its form")
            }
            Err(TextFailure::NotWhole) => {
                panic!(
                    "F-FIX.021: a parameter that is read as a whole number holds a decimal point"
                )
            }
        }
    }

    /// The whole number, if the parameter was read as one (F-FIX.021).
    pub const fn whole(self) -> Option<Whole> {
        match self {
            Number::Whole(whole) => Some(whole),
            _ => None,
        }
    }

    /// The fixed-point number, if the parameter was read as one (F-FIX.009, F-FIX.010).
    pub const fn fixed(self) -> Option<Fixed> {
        match self {
            Number::Fixed(fixed) => Some(fixed),
            _ => None,
        }
    }

    /// True if the number is above 0.
    pub const fn is_above_zero(self) -> bool {
        match self {
            Number::Whole(whole) => whole.get() > 0,
            Number::Fixed(fixed) => fixed.raw() > 0,
            Number::Generator(value) => value > 0,
        }
    }

    /// True if the number is not below the whole number 1.
    pub const fn is_at_least_one(self) -> bool {
        match self {
            Number::Whole(whole) => whole.get() >= 1,
            Number::Fixed(fixed) => fixed.raw() >= Fixed::ONE.raw(),
            Number::Generator(value) => value >= 1,
        }
    }
}

/// A parameter of the program: the place of its base value in [`ENTRIES`] and [`NUMBERS`]. A
/// rule obtains it with the macro `param!`, which names the identifier of the entry.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Parameter(usize);

impl Parameter {
    /// The parameter at a place of [`ENTRIES`]; the macro `param!` names the place.
    pub const fn at(index: usize) -> Parameter {
        if index >= ENTRIES.len() {
            panic!("F-PARAM.001: the program has no base value at this place");
        }
        Parameter(index)
    }

    /// The place of the base value in [`ENTRIES`] and [`NUMBERS`].
    pub const fn index(self) -> usize {
        self.0
    }

    /// The base value without its number.
    pub const fn entry(self) -> Entry {
        ENTRIES[self.0]
    }

    /// The number of the base value.
    pub const fn base_number(self) -> Number {
        NUMBERS[self.0]
    }

    /// The identifier of the entry.
    pub const fn identifier(self) -> &'static str {
        self.entry().identifier
    }

    /// The parameter whose base value has the identifier `identifier`, if the program holds one.
    /// The program holds none for an entry marked `value_missing` or `formula_only`
    /// (F-PARAM.002).
    /// Rule: F-PARAM.005
    pub fn find(identifier: &str) -> Option<Parameter> {
        ENTRIES
            .binary_search_by(|entry| entry.identifier.as_bytes().cmp(identifier.as_bytes()))
            .ok()
            .map(Parameter)
    }

    /// Every parameter of the program, in the order of [`ENTRIES`].
    pub fn all() -> impl Iterator<Item = Parameter> {
        (0..ENTRIES.len()).map(Parameter)
    }
}

/// An entry of the parameter file marked `formula_only` (F-PARAM.003). The program holds no
/// number for it: the rule that cites it computes its number each time the rule is evaluated,
/// from the values that the parameter set of the match holds for the entries of
/// `derived_from`, and stores no result.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct FormulaEntry {
    pub identifier: &'static str,
    pub status: Status,
    pub in_parameter_table: bool,
    pub unit: &'static str,
    pub derived_from: &'static [&'static str],
}

impl FormulaEntry {
    /// The entry marked `formula_only` with the identifier `identifier`, if the parameter file
    /// of the build holds one.
    pub fn find(identifier: &str) -> Option<FormulaEntry> {
        FORMULAS
            .binary_search_by(|entry| entry.identifier.as_bytes().cmp(identifier.as_bytes()))
            .ok()
            .map(|index| FORMULAS[index])
    }
}
