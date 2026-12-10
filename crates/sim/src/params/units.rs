//! The unit of a parameter that a rule converts as a duration or as a rate (F-PARAM.011).
//!
//! A rule that converts a parameter by F-TICK.003, F-TICK.004 or F-TICK.028 takes the unit from
//! the base value of the parameter, never from its own source text. It cites the parameter as
//! `param!(id, duration)` or `param!(id, rate)`; the macro evaluates [`Duration::of`] or
//! [`Rate::of`] while the program is built, so that a unit that the rule cannot read stops the
//! build. A changed set changes no unit (F-PARAM.006), so match setup does not check the unit
//! again.

use super::entry::{Parameter, ends_with};

/// The unit text of a duration in seconds.
pub const SECONDS_UNIT: &str = "s";
/// The unit text of a duration in minutes.
pub const MINUTES_UNIT: &str = "minutes";
/// The ending of the unit text of a rate per second.
pub const PER_SECOND_ENDING: &str = "per second";
/// The ending of the unit text of a rate per minute.
pub const PER_MINUTE_ENDING: &str = "per minute";

/// Whether a duration is a duration in seconds or in minutes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TimeUnit {
    Seconds,
    Minutes,
}

/// Whether a rate is a rate per second or per minute.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RateUnit {
    PerSecond,
    PerMinute,
}

impl TimeUnit {
    /// The unit of a parameter that a rule takes as a duration: `s` is seconds and `minutes` is
    /// minutes; every other text is none.
    /// Rule: F-PARAM.011
    pub const fn of_unit(unit: &str) -> Option<TimeUnit> {
        if text_equals(unit, SECONDS_UNIT) {
            Some(TimeUnit::Seconds)
        } else if text_equals(unit, MINUTES_UNIT) {
            Some(TimeUnit::Minutes)
        } else {
            None
        }
    }
}

impl RateUnit {
    /// The unit of a parameter that a rule takes as a rate: a text that ends with `per second`
    /// is per second, one that ends with `per minute` is per minute; every other text is none.
    /// Rule: F-PARAM.011
    pub const fn of_unit(unit: &str) -> Option<RateUnit> {
        if ends_with(unit, PER_SECOND_ENDING) {
            Some(RateUnit::PerSecond)
        } else if ends_with(unit, PER_MINUTE_ENDING) {
            Some(RateUnit::PerMinute)
        } else {
            None
        }
    }
}

const fn text_equals(left: &str, right: &str) -> bool {
    left.len() == right.len() && ends_with(left, right)
}

/// A parameter that a rule takes as a duration, with the unit of its base value.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Duration {
    pub parameter: Parameter,
    pub unit: TimeUnit,
}

/// A parameter that a rule takes as a rate, with the unit of its base value.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Rate {
    pub parameter: Parameter,
    pub unit: RateUnit,
}

impl Duration {
    /// The parameter taken as a duration. The build fails and produces no program if the unit
    /// of its base value is neither `s` nor `minutes`: the macro `param!(id, duration)`
    /// evaluates this function while the program is built.
    /// Rule: F-PARAM.011
    pub const fn of(parameter: Parameter) -> Duration {
        match TimeUnit::of_unit(parameter.entry().unit) {
            Some(unit) => Duration { parameter, unit },
            None => panic!(
                "F-PARAM.011: a rule takes a parameter as a duration, and the unit of its base \
                 value is neither `s` nor `minutes`"
            ),
        }
    }
}

impl Rate {
    /// The parameter taken as a rate. The build fails and produces no program if the unit of
    /// its base value ends with neither `per second` nor `per minute`: the macro
    /// `param!(id, rate)` evaluates this function while the program is built.
    /// Rule: F-PARAM.011
    pub const fn of(parameter: Parameter) -> Rate {
        match RateUnit::of_unit(parameter.entry().unit) {
            Some(unit) => Rate { parameter, unit },
            None => panic!(
                "F-PARAM.011: a rule takes a parameter as a rate, and the unit of its base value \
                 ends with neither `per second` nor `per minute`"
            ),
        }
    }
}
