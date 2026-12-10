//! Probe file of cases 1, 6, 7 and 46 of `F3-parameters-match-setup.md`: a probe that stands in
//! the place of a rule that cites `gate.close.time`, takes it as a duration (F-PARAM.011) and
//! converts it by part (a) of F-TICK.003. Only a test build that names this file reads it
//! (A-CI.006).
//!
//! The conversion of F-TICK.003 is built by task PP1-08; the probe forms it for one parameter:
//! the duration is formed exactly from the decimal text that the parameter set holds, a duration
//! in minutes is multiplied exactly by sixty, the product with param:sim.tick.rate is rounded up,
//! and a duration below 0 gives 0 ticks.

use crate::num::Whole;
use crate::params::{Duration, ParameterSet, TimeUnit};

/// The parameter that the probe cites, taken as a duration with the unit of its base value.
pub const CLOSE_TIME: Duration = param!("gate.close.time", duration);

/// The seconds of one minute, by which F-TICK.003 multiplies a duration in minutes.
const SECONDS_PER_MINUTE: i128 = 60;

/// The base of a decimal text.
const DECIMAL_BASE: i128 = 10;

/// The count of ticks of `gate.close.time` in a match with the parameter set `set`.
/// Rule: F-TICK.003, F-PARAM.004, F-PARAM.011
pub fn close_ticks(set: &ParameterSet) -> Whole {
    let text = set.text(CLOSE_TIME.parameter);
    let negative = text.starts_with('-');
    let digits = text.trim_start_matches('-');
    let mut numerator: i128 = 0;
    let mut denominator: i128 = 1;
    let mut after_point = false;
    for character in digits.chars() {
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
    if negative {
        return Whole::ZERO;
    }
    let rate = set
        .number(param!("sim.tick.rate", whole))
        .whole()
        .unwrap_or(Whole::ZERO)
        .get() as i128;
    let seconds_factor = match CLOSE_TIME.unit {
        TimeUnit::Seconds => 1,
        TimeUnit::Minutes => SECONDS_PER_MINUTE,
    };
    let product = numerator * seconds_factor * rate;
    Whole::limited(product.div_euclid(denominator) + i128::from(product.rem_euclid(denominator) != 0))
}
