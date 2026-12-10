//! The five entries of the parameter file that the number types read: the bits of a whole
//! number, the fraction bits of a fixed-point number, and the working bits, the count of terms
//! and the error bits of the routines of the exponential and the natural logarithm.
//!
//! Each constant reads the decimal text of the base value of its entry (F-PARAM.001), which the
//! build script makes from the parameter file of the build, so a test parameter file (A-CI.006,
//! part (a)) reaches these constants too. It reads the text and not the number of the base value,
//! because the number of a base value is formed with the limits that these constants fix. An
//! entry without a value stops the build (F-FIX.022, through the macro `param!`); a text with a
//! decimal point stops it too (F-FIX.021). The five entries have the key `origin` and no row of
//! §23, so a changed set of a match cannot change them (F-PARAM.005, part (c)): each is a
//! constant of the program. The value checks of F-PARAM.007 list them as whole numbers
//! (`crate::params::checks`).
//!
//! Task PP1-07; the reading of the base values is task PP1-12.

use super::text::{TextFailure, whole_text_value};
use crate::params::Parameter;

/// The whole number of an entry that a rule uses as a count of bits or of terms. The build stops
/// if the text holds a decimal point, is not a decimal text, or lies outside the counts that a
/// shift of a number can use.
/// Rule: F-FIX.021
const fn count_of_entry(parameter: Parameter) -> u32 {
    match whole_text_value(parameter.entry().text.as_bytes()) {
        Ok(value) => {
            if value < 0 || value > u32::MAX as i128 {
                panic!("a count of bits or of terms in the parameter file lies outside its range");
            }
            value as u32
        }
        Err(TextFailure::NotWhole) => {
            panic!(
                "a count of bits or of terms in the parameter file holds a decimal point (F-FIX.021)"
            )
        }
        Err(TextFailure::Form) => {
            panic!("a count of bits or of terms in the parameter file is not a decimal text")
        }
        Err(TextFailure::OutOfRange) => {
            panic!("a count of bits or of terms in the parameter file lies outside its range")
        }
    }
}

/// `sim.number.bit_count`: the bits of the signed integer of a whole number, the sign included
/// (F-FIX.001).
pub const NUMBER_BIT_COUNT: u32 = count_of_entry(param!("sim.number.bit_count", whole));

/// `sim.fixed.fraction_bit_count`: the smallest unit of a fixed-point number is 1 divided by two
/// to this power (F-FIX.002).
pub const FRACTION_BIT_COUNT: u32 = count_of_entry(param!("sim.fixed.fraction_bit_count", whole));

/// `sim.function.work_bit_count`: the working unit is 1 divided by two to this power
/// (F-FIX.011).
pub const WORK_BIT_COUNT: u32 = count_of_entry(param!("sim.function.work_bit_count", whole));

/// `sim.function.term_count`: the terms that the series of F-FIX.012 and F-FIX.013 add after the
/// first.
pub const TERM_COUNT: u32 = count_of_entry(param!("sim.function.term_count", whole));

/// `sim.function.error_bit_count`: the bound of the error of the exponential (F-FIX.015). The
/// program computes nothing with it; the test of F-FIX.015 reads it.
pub const ERROR_BIT_COUNT: u32 = count_of_entry(param!("sim.function.error_bit_count", whole));
