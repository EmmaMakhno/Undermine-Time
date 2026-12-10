//! The parameters of the tick loop: the tick rate, the six numbers of the random generator, the
//! update interval, the limit of soil slides and the region size.
//!
//! [`TickParameterTexts`] holds the decimal texts of the ten entries, and [`TickParameters::read`]
//! reads them as the rules state: every entry as a whole number (F-FIX.021), except the offset
//! and the two multipliers of the random generator, which are numbers from 0 to M minus 1
//! (F-TICK.024). The build stops if one of the ten is outside its range (F-TICK.024,
//! F-TICK.035, `Q-F1-006`). [`TickParameters::BASE`] is read from the text of
//! `spec/params.toml` while the compiler evaluates the constants, so that the build fails for a
//! value outside its range and for an entry without a value (F-FIX.022).
//!
//! This reading stands in for the base values of F-PARAM.001 until task PP1-12 builds the loader
//! of the parameter file, as `crate::num::parameters` does for the five widths of the numbers.
//! A test parameter file (A-CI.006, part (a)) is given to the tests as a [`TickParameterTexts`]
//! with changed texts, which [`TickParameters::read`] reads as the build reads the file.

use crate::num::Whole;
use crate::num::parameters::NUMBER_BIT_COUNT;
use crate::num::text::{TextFailure, whole_of_decimal_text};

use super::exact::{Exact, ExactFailure};

/// The text of the parameter file of the build.
const PARAMETER_FILE: &str = include_str!("../../../../spec/params.toml");

/// The start of the line that holds the decimal text of an entry.
const VALUE_KEY: &[u8] = b"value = \"";

/// The character that ends the decimal text.
const QUOTE: u8 = b'"';

/// The characters that open and close the name of an entry, and the end of a line.
const ENTRY_OPEN: u8 = b'[';
const ENTRY_CLOSE: u8 = b']';
const LINE_END: u8 = b'\n';

/// M of F-TICK.024: two to the power `sim.number.bit_count`. A whole number has at most 64 bits
/// (`crate::num::Whole`), so every number from 0 to M minus 1 fits an integer of 64 bits without
/// sign, and the product of two such numbers fits 128 bits.
pub(super) const MODULUS: u128 = 1 << NUMBER_BIT_COUNT;

/// The identifiers of the ten entries.
pub const TICK_RATE: &str = "sim.tick.rate";
pub const STATE_OFFSET: &str = "sim.random.state_offset";
pub const FIRST_SHIFT: &str = "sim.random.first_shift";
pub const FIRST_MULTIPLIER: &str = "sim.random.first_multiplier";
pub const SECOND_SHIFT: &str = "sim.random.second_shift";
pub const SECOND_MULTIPLIER: &str = "sim.random.second_multiplier";
pub const THIRD_SHIFT: &str = "sim.random.third_shift";
pub const SLOW_UPDATE_INTERVAL: &str = "sim.slow_update.interval";
pub const SLIDE_TICK_COUNT_MAX: &str = "soil.slide.tick_count_max";
pub const REGION_SIZE: &str = "sim.job.region_size";

/// The bytes of `bytes` from `start` to `end`, `end` excluded.
const fn slice(bytes: &[u8], start: usize, end: usize) -> &[u8] {
    let (_, rest) = bytes.split_at(start);
    let (part, _) = rest.split_at(end - start);
    part
}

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

/// The decimal text of the key `value` of the entry `identifier` of the parameter file. The build
/// stops if the file holds no such entry or the entry has no key `value`, as an entry marked
/// `value_missing` has none.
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
                panic!("an entry of the tick loop has a value without a closing quote");
            }
            return slice(file, text_start, text_end);
        }
        start = end + 1;
    }
    panic!("an entry that the tick loop reads has no value in spec/params.toml (F-FIX.022)")
}

/// Why the build fails for the parameters of the tick loop. Each variant names the identifier of
/// the entry.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ParameterFailure {
    /// The text cannot be read as a whole number (F-FIX.021).
    Whole(&'static str, TextFailure),
    /// The text of the offset or of a multiplier is no number from 0 to M minus 1 (F-TICK.024).
    OutsideGenerator(&'static str),
    /// The tick rate, the update interval, the limit of soil slides or the region size is below 1
    /// (F-TICK.035).
    BelowOne(&'static str),
    /// A shift of the random generator is below 0 (`Q-F1-006`).
    ShiftBelowZero(&'static str),
}

/// The decimal texts of the ten entries, as a parameter file holds them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct TickParameterTexts {
    pub tick_rate: &'static [u8],
    pub state_offset: &'static [u8],
    pub first_shift: &'static [u8],
    pub first_multiplier: &'static [u8],
    pub second_shift: &'static [u8],
    pub second_multiplier: &'static [u8],
    pub third_shift: &'static [u8],
    pub slow_update_interval: &'static [u8],
    pub slide_tick_count_max: &'static [u8],
    pub region_size: &'static [u8],
}

impl TickParameterTexts {
    /// The texts of `spec/params.toml`.
    pub const BASE: TickParameterTexts = TickParameterTexts {
        tick_rate: entry_text(TICK_RATE),
        state_offset: entry_text(STATE_OFFSET),
        first_shift: entry_text(FIRST_SHIFT),
        first_multiplier: entry_text(FIRST_MULTIPLIER),
        second_shift: entry_text(SECOND_SHIFT),
        second_multiplier: entry_text(SECOND_MULTIPLIER),
        third_shift: entry_text(THIRD_SHIFT),
        slow_update_interval: entry_text(SLOW_UPDATE_INTERVAL),
        slide_tick_count_max: entry_text(SLIDE_TICK_COUNT_MAX),
        region_size: entry_text(REGION_SIZE),
    };
}

/// The six numbers of the random generator of F-TICK.024.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct RandomParameters {
    state_offset: u64,
    first_shift: Whole,
    first_multiplier: u64,
    second_shift: Whole,
    second_multiplier: u64,
    third_shift: Whole,
}

impl RandomParameters {
    /// `sim.random.state_offset`, a number from 0 to M minus 1.
    pub const fn state_offset(&self) -> u64 {
        self.state_offset
    }
    /// `sim.random.first_shift`, not below 0.
    pub const fn first_shift(&self) -> Whole {
        self.first_shift
    }
    /// `sim.random.first_multiplier`, a number from 0 to M minus 1.
    pub const fn first_multiplier(&self) -> u64 {
        self.first_multiplier
    }
    /// `sim.random.second_shift`, not below 0.
    pub const fn second_shift(&self) -> Whole {
        self.second_shift
    }
    /// `sim.random.second_multiplier`, a number from 0 to M minus 1.
    pub const fn second_multiplier(&self) -> u64 {
        self.second_multiplier
    }
    /// `sim.random.third_shift`, not below 0.
    pub const fn third_shift(&self) -> Whole {
        self.third_shift
    }
}

/// The parameters of the tick loop, read and checked. A value of this type exists only if every
/// check of [`TickParameters::read`] has passed, so the tick rate, the update interval, the limit
/// of soil slides and the region size are at least 1 wherever a rule uses them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct TickParameters {
    tick_rate: Whole,
    random: RandomParameters,
    slow_update_interval: Whole,
    slide_tick_count_max: Whole,
    region_size: Whole,
}

/// The whole number of the text of the entry `identifier` (F-FIX.021).
/// Rule: F-FIX.021
const fn whole_entry(identifier: &'static str, text: &[u8]) -> Result<Whole, ParameterFailure> {
    match whole_of_decimal_text(text) {
        Ok(value) => Ok(value),
        Err(failure) => Err(ParameterFailure::Whole(identifier, failure)),
    }
}

/// A whole number that is at least 1 (F-TICK.035).
/// Rule: F-TICK.035
const fn count_entry(identifier: &'static str, text: &[u8]) -> Result<Whole, ParameterFailure> {
    match whole_entry(identifier, text) {
        Ok(value) => {
            if value.get() < Whole::ONE.get() {
                Err(ParameterFailure::BelowOne(identifier))
            } else {
                Ok(value)
            }
        }
        Err(failure) => Err(failure),
    }
}

/// A shift of the random generator: a whole number that is not below 0 (`Q-F1-006`, recommended
/// option 1).
/// Rule: F-TICK.024
const fn shift_entry(identifier: &'static str, text: &[u8]) -> Result<Whole, ParameterFailure> {
    match whole_entry(identifier, text) {
        Ok(value) => {
            if value.get() < Whole::ZERO.get() {
                Err(ParameterFailure::ShiftBelowZero(identifier))
            } else {
                Ok(value)
            }
        }
        Err(failure) => Err(failure),
    }
}

/// The offset or a multiplier of the random generator: the exact value of its decimal text, which
/// has to be a number from 0 to M minus 1. These three entries are not read as whole numbers of
/// F-FIX.001 (F-FIX.021): their values can lie above the largest whole number.
/// Rule: F-TICK.024
const fn generator_entry(identifier: &'static str, text: &[u8]) -> Result<u64, ParameterFailure> {
    match Exact::of_text(text) {
        Ok(value) => {
            let numerator = value.numerator();
            if value.denominator() != 1 || numerator < 0 || numerator as u128 >= MODULUS {
                Err(ParameterFailure::OutsideGenerator(identifier))
            } else {
                Ok(numerator as u64)
            }
        }
        Err(ExactFailure::TooLarge) => Err(ParameterFailure::OutsideGenerator(identifier)),
        Err(_) => Err(ParameterFailure::Whole(identifier, TextFailure::Form)),
    }
}

impl TickParameters {
    /// Reads the ten texts as the build reads the parameter file, and returns the reason why the
    /// build fails if a value lies outside its range.
    /// Rule: F-TICK.024, F-TICK.035
    pub const fn read(texts: &TickParameterTexts) -> Result<TickParameters, ParameterFailure> {
        let tick_rate = match count_entry(TICK_RATE, texts.tick_rate) {
            Ok(value) => value,
            Err(failure) => return Err(failure),
        };
        let state_offset = match generator_entry(STATE_OFFSET, texts.state_offset) {
            Ok(value) => value,
            Err(failure) => return Err(failure),
        };
        let first_shift = match shift_entry(FIRST_SHIFT, texts.first_shift) {
            Ok(value) => value,
            Err(failure) => return Err(failure),
        };
        let first_multiplier = match generator_entry(FIRST_MULTIPLIER, texts.first_multiplier) {
            Ok(value) => value,
            Err(failure) => return Err(failure),
        };
        let second_shift = match shift_entry(SECOND_SHIFT, texts.second_shift) {
            Ok(value) => value,
            Err(failure) => return Err(failure),
        };
        let second_multiplier = match generator_entry(SECOND_MULTIPLIER, texts.second_multiplier) {
            Ok(value) => value,
            Err(failure) => return Err(failure),
        };
        let third_shift = match shift_entry(THIRD_SHIFT, texts.third_shift) {
            Ok(value) => value,
            Err(failure) => return Err(failure),
        };
        let slow_update_interval =
            match count_entry(SLOW_UPDATE_INTERVAL, texts.slow_update_interval) {
                Ok(value) => value,
                Err(failure) => return Err(failure),
            };
        let slide_tick_count_max =
            match count_entry(SLIDE_TICK_COUNT_MAX, texts.slide_tick_count_max) {
                Ok(value) => value,
                Err(failure) => return Err(failure),
            };
        let region_size = match count_entry(REGION_SIZE, texts.region_size) {
            Ok(value) => value,
            Err(failure) => return Err(failure),
        };
        Ok(TickParameters {
            tick_rate,
            random: RandomParameters {
                state_offset,
                first_shift,
                first_multiplier,
                second_shift,
                second_multiplier,
                third_shift,
            },
            slow_update_interval,
            slide_tick_count_max,
            region_size,
        })
    }

    /// The parameters of `spec/params.toml`. The compiler evaluates the reading, so a value
    /// outside its range stops the build and produces no program.
    pub const BASE: TickParameters = match TickParameters::read(&TickParameterTexts::BASE) {
        Ok(parameters) => parameters,
        Err(ParameterFailure::BelowOne(_)) => {
            panic!("a parameter of F-TICK.035 in spec/params.toml is below 1")
        }
        Err(ParameterFailure::OutsideGenerator(_)) => {
            panic!(
                "an offset or a multiplier of F-TICK.024 in spec/params.toml is outside 0 to M - 1"
            )
        }
        Err(ParameterFailure::ShiftBelowZero(_)) => {
            panic!("a shift of F-TICK.024 in spec/params.toml is below 0 (Q-F1-006)")
        }
        Err(ParameterFailure::Whole(_, _)) => {
            panic!(
                "a parameter of the tick loop in spec/params.toml is not a whole number (F-FIX.021)"
            )
        }
    };

    /// `sim.tick.rate`: ticks per second, at least 1.
    pub const fn tick_rate(&self) -> Whole {
        self.tick_rate
    }

    /// The six numbers of the random generator.
    pub const fn random(&self) -> &RandomParameters {
        &self.random
    }

    /// `sim.slow_update.interval`: ticks from one update tick to the next, at least 1.
    pub const fn slow_update_interval(&self) -> Whole {
        self.slow_update_interval
    }

    /// `soil.slide.tick_count_max`: the most soil slides of one update tick, at least 1.
    pub const fn slide_tick_count_max(&self) -> Whole {
        self.slide_tick_count_max
    }

    /// `sim.job.region_size`: the side of a region in cells, at least 1 (F-JOBS.001).
    pub const fn region_size(&self) -> Whole {
        self.region_size
    }
}
