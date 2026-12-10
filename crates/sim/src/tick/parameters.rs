//! The parameters of the tick loop: the tick rate, the six numbers of the random generator, the
//! update interval, the limit of soil slides and the region size.
//!
//! [`TickParameterTexts`] holds the decimal texts of the ten entries, and [`TickParameters::read`]
//! reads them as the rules state: every entry as a whole number (F-FIX.021), except the offset
//! and the two multipliers of the random generator, which are numbers from 0 to M minus 1
//! (F-TICK.024). The build stops if one of the ten is outside its range (F-TICK.024,
//! F-TICK.035, `Q-F1-006`). [`TickParameterTexts::BASE`] holds the texts of the base values of
//! F-PARAM.001, which the loader of task PP1-12 reads from the parameter file of the build and
//! which the rules cite through `param!`, so that the build fails for an entry without a value
//! (F-FIX.022) and for an entry that the file lacks (F-PARAM.004). The compiler evaluates
//! [`TickParameters::BASE`] for every build, so that a value outside its range stops the build.
//!
//! A test parameter file (A-CI.006, part (a)) reaches these texts through the loader. The tests
//! also give a [`TickParameterTexts`] with changed texts to [`TickParameters::read`], which reads
//! them as the build reads the file.

use crate::num::Whole;
use crate::num::parameters::NUMBER_BIT_COUNT;
use crate::num::text::{TextFailure, whole_of_decimal_text};
use crate::params::Parameter;

use super::exact::{Exact, ExactFailure};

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

/// The decimal text of the base value of `parameter` (F-PARAM.001).
const fn text_of(parameter: Parameter) -> &'static [u8] {
    parameter.entry().text.as_bytes()
}

impl TickParameterTexts {
    /// The texts of the base values (F-PARAM.001). `param!` stops the build for an entry that
    /// the parameter file marks `value_missing` (F-FIX.022) or does not hold (F-PARAM.004).
    /// Rule: F-PARAM.001, F-FIX.022
    pub const BASE: TickParameterTexts = TickParameterTexts {
        tick_rate: text_of(param!("sim.tick.rate")),
        state_offset: text_of(param!("sim.random.state_offset")),
        first_shift: text_of(param!("sim.random.first_shift")),
        first_multiplier: text_of(param!("sim.random.first_multiplier")),
        second_shift: text_of(param!("sim.random.second_shift")),
        second_multiplier: text_of(param!("sim.random.second_multiplier")),
        third_shift: text_of(param!("sim.random.third_shift")),
        slow_update_interval: text_of(param!("sim.slow_update.interval")),
        slide_tick_count_max: text_of(param!("soil.slide.tick_count_max")),
        region_size: text_of(param!("sim.job.region_size")),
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

    /// The parameters of the base values. The compiler evaluates the reading for every build
    /// (the constant item after this block), so a value outside its range stops the build and
    /// produces no program.
    pub const BASE: TickParameters = match TickParameters::read(&TickParameterTexts::BASE) {
        Ok(parameters) => parameters,
        Err(ParameterFailure::BelowOne(_)) => {
            panic!("F-TICK.035: a parameter of the tick loop in the parameter file is below 1")
        }
        Err(ParameterFailure::OutsideGenerator(_)) => {
            panic!(
                "F-TICK.024: an offset or a multiplier in the parameter file is outside 0 to M - 1"
            )
        }
        Err(ParameterFailure::ShiftBelowZero(_)) => {
            panic!("F-TICK.024: a shift in the parameter file is below 0 (Q-F1-006)")
        }
        Err(ParameterFailure::Whole(_, _)) => {
            panic!(
                "F-FIX.021: a parameter of the tick loop in the parameter file is not a whole number"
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

// The compiler evaluates the reading of the base values for every build, also for a build in
// which no rule uses `TickParameters::BASE`: a failure of `TickParameters::read` is a failure of
// the build.
// Rule: F-TICK.024, F-TICK.035, F-FIX.021
const _: TickParameters = TickParameters::BASE;
