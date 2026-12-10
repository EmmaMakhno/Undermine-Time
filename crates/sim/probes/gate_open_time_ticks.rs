//! Probe file of case 4 of `F3-parameters-match-setup.md`: a probe that stands in the place of
//! a rule that cites `gate.open.time`, which the parameter file marks `formula_only` with the
//! formula T_open = T_close / 3 and the `derived_from` entries `gate.close.time` and
//! `gate.open.time_divisor` (F-PARAM.003). In each evaluation the probe forms the exact quotient
//! of the two decimal texts that the parameter set holds and converts it by part (a) of
//! F-TICK.003; it stores no result. Only a test build that names this file reads it (A-CI.006).

use crate::num::Whole;
use crate::params::{Duration, FormulaEntry, Parameter, ParameterSet, TimeUnit};

/// The entry that the probe cites, and the two entries of its `derived_from`.
pub const OPEN_TIME: FormulaEntry = formula!("gate.open.time");
pub const CLOSE_TIME: Duration = param!("gate.close.time", duration);
pub const DIVISOR: Parameter = param!("gate.open.time_divisor");

/// The seconds of one minute, by which F-TICK.003 multiplies a duration in minutes.
const SECONDS_PER_MINUTE: i128 = 60;

/// The base of a decimal text.
const DECIMAL_BASE: i128 = 10;

/// The exact value of a decimal text as a numerator and a denominator.
fn exact(text: &str) -> (i128, i128) {
    let negative = text.starts_with('-');
    let mut numerator: i128 = 0;
    let mut denominator: i128 = 1;
    let mut after_point = false;
    for character in text.trim_start_matches('-').chars() {
        if character == '.' {
            after_point = true;
            continue;
        }
        let digit = character.to_digit(DECIMAL_BASE as u32).unwrap_or_default() as i128;
        numerator = numerator * DECIMAL_BASE + digit;
        if after_point {
            denominator *= DECIMAL_BASE;
        }
    }
    (if negative { -numerator } else { numerator }, denominator)
}

/// The count of ticks of the opening time in a match with the parameter set `set`, computed
/// from the parameter set each time it is called.
/// Rule: F-PARAM.003, F-TICK.003
pub fn open_ticks(set: &ParameterSet) -> Whole {
    let (close_numerator, close_denominator) = exact(set.text(CLOSE_TIME.parameter));
    let (divisor_numerator, divisor_denominator) = exact(set.text(DIVISOR));
    let rate = set
        .number(param!("sim.tick.rate", whole))
        .whole()
        .unwrap_or(Whole::ZERO)
        .get() as i128;
    let seconds_factor = match CLOSE_TIME.unit {
        TimeUnit::Seconds => 1,
        TimeUnit::Minutes => SECONDS_PER_MINUTE,
    };
    let numerator = close_numerator * divisor_denominator * seconds_factor * rate;
    let denominator = close_denominator * divisor_numerator;
    if denominator <= 0 || numerator < 0 {
        return Whole::ZERO;
    }
    Whole::limited(numerator.div_euclid(denominator) + i128::from(numerator.rem_euclid(denominator) != 0))
}
