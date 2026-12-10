//! The five entries of `spec/params.toml` that the number types read: the bits of a whole
//! number, the fraction bits of a fixed-point number, and the working bits, the count of terms
//! and the error bits of the routines of the exponential and the natural logarithm.
//!
//! The compiler reads the parameter file when it builds the library, and the functions of this
//! file read the entries from its text while the constants are evaluated. An entry without a
//! value, a text that is not a whole number, and a text with a decimal point stop the build
//! (F-FIX.021, F-FIX.022). The five entries have the key `origin` and no row of §23, so a
//! changed set of a match cannot change them (F-PARAM.005, part (c)): each is a constant of the
//! program.
//!
//! This file stands in for the base values of F-PARAM.001 until task PP1-12 builds the loader
//! of the parameter file; that task replaces the reading below by its base values. Until then a
//! test parameter file (A-CI.006, part (a)) does not reach these five constants.

use super::text::{TextFailure, slice, whole_text_value};

/// The text of the parameter file of the build.
const PARAMETER_FILE: &str = include_str!("../../../../spec/params.toml");

/// The start of the line that holds the decimal text of an entry.
const VALUE_KEY: &[u8] = b"value = \"";

/// The character that ends the decimal text.
const QUOTE: u8 = b'"';

/// The characters that open and close the name of an entry.
const ENTRY_OPEN: u8 = b'[';
const ENTRY_CLOSE: u8 = b']';
const LINE_END: u8 = b'\n';

const fn line_end(file: &[u8], start: usize) -> usize {
    let mut end = start;
    while end < file.len() && file[end] != LINE_END {
        end += 1;
    }
    end
}

const fn holds_at(file: &[u8], start: usize, part: &[u8]) -> bool {
    if start + part.len() > file.len() {
        return false;
    }
    let mut index = 0;
    while index < part.len() {
        if file[start + index] != part[index] {
            return false;
        }
        index += 1;
    }
    true
}

/// True if the line from `start` to `end` is the line `[<identifier>]` that opens an entry.
const fn opens_entry(file: &[u8], start: usize, end: usize, identifier: &[u8]) -> bool {
    end == start + identifier.len() + 2
        && file[start] == ENTRY_OPEN
        && file[end - 1] == ENTRY_CLOSE
        && holds_at(file, start + 1, identifier)
}

/// The decimal text of the key `value` of the entry `identifier` of the parameter file. The
/// build stops if the file holds no such entry or the entry has no key `value`.
/// Rule: F-FIX.022
const fn entry_text(identifier: &str) -> &'static [u8] {
    let file = PARAMETER_FILE.as_bytes();
    let name = identifier.as_bytes();
    let mut start = 0;
    let mut inside = false;
    while start < file.len() {
        let end = line_end(file, start);
        if start < end && file[start] == ENTRY_OPEN {
            if inside {
                break;
            }
            inside = opens_entry(file, start, end, name);
        } else if inside && holds_at(file, start, VALUE_KEY) {
            let text_start = start + VALUE_KEY.len();
            let mut text_end = text_start;
            while text_end < end && file[text_end] != QUOTE {
                text_end += 1;
            }
            if text_end == end {
                panic!("an entry that the number types read has a value without a closing quote");
            }
            return slice(file, text_start, text_end);
        }
        start = end + 1;
    }
    panic!("an entry that the number types read has no value in spec/params.toml (F-FIX.022)")
}

/// The whole number of an entry that a rule uses as a count of bits or of terms. The build stops
/// if the text holds a decimal point, is not a decimal text, or lies outside the counts that a
/// shift of a number can use.
/// Rule: F-FIX.021
const fn count_of_entry(identifier: &str) -> u32 {
    match whole_text_value(entry_text(identifier)) {
        Ok(value) => {
            if value < 0 || value > u32::MAX as i128 {
                panic!("a count of bits or of terms in spec/params.toml lies outside its range");
            }
            value as u32
        }
        Err(TextFailure::NotWhole) => {
            panic!(
                "a count of bits or of terms in spec/params.toml holds a decimal point (F-FIX.021)"
            )
        }
        Err(TextFailure::Form) => {
            panic!("a count of bits or of terms in spec/params.toml is not a decimal text")
        }
        Err(TextFailure::OutOfRange) => {
            panic!("a count of bits or of terms in spec/params.toml lies outside its range")
        }
    }
}

/// `sim.number.bit_count`: the bits of the signed integer of a whole number, the sign included
/// (F-FIX.001).
pub const NUMBER_BIT_COUNT: u32 = count_of_entry("sim.number.bit_count");

/// `sim.fixed.fraction_bit_count`: the smallest unit of a fixed-point number is 1 divided by two
/// to this power (F-FIX.002).
pub const FRACTION_BIT_COUNT: u32 = count_of_entry("sim.fixed.fraction_bit_count");

/// `sim.function.work_bit_count`: the working unit is 1 divided by two to this power
/// (F-FIX.011).
pub const WORK_BIT_COUNT: u32 = count_of_entry("sim.function.work_bit_count");

/// `sim.function.term_count`: the terms that the series of F-FIX.012 and F-FIX.013 add after the
/// first.
pub const TERM_COUNT: u32 = count_of_entry("sim.function.term_count");

/// `sim.function.error_bit_count`: the bound of the error of the exponential (F-FIX.015). The
/// program computes nothing with it; the test of F-FIX.015 reads it.
pub const ERROR_BIT_COUNT: u32 = count_of_entry("sim.function.error_bit_count");
