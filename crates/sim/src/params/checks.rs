//! The value checks (F-PARAM.007): the parts of rules that state that the build fails for a
//! value of a parameter.
//!
//! The limits of the largest and of the smallest whole number of F-FIX.009, F-FIX.010 and
//! F-FIX.021 are checked where a number is formed: by the compiler for a base value
//! ([`Number::of_base_value`]) and by match setup for a text of a changed set
//! ([`ParameterSet`](super::ParameterSet)). Every other value check stands in [`VALUE_CHECKS`]:
//! the build evaluates the list with the base values ([`evaluate_at_build`]), and match setup
//! evaluates it once more with the numbers of the parameter set of the match
//! ([`first_failure`]).
//!
//! A rule that needs a parameter as a whole number (F-FIX.021) cites it as
//! `param!(id, whole)`. The build fails if this list holds no check [`Condition::WholeNumber`]
//! for that parameter ([`whole_number`]), so that match setup checks every such parameter.
//!
//! A task that builds a rule with a value check adds the check to this list.

use super::NUMBERS;
use super::entry::{Number, Parameter};

/// What a value check requires of the number of one parameter.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Condition {
    /// The parameter is read as a whole number (F-FIX.021).
    WholeNumber,
    /// The number is not below 1.
    AtLeastOne,
    /// The number is above 0; for a fixed-point number, the raw value is above 0.
    AboveZero,
}

/// One value check on one parameter.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ValueCheck {
    /// The rule that states the check.
    pub rule: &'static str,
    pub parameter: Parameter,
    pub condition: Condition,
    /// The reason of the build failure.
    pub message: &'static str,
}

const fn check(
    rule: &'static str,
    parameter: Parameter,
    condition: Condition,
    message: &'static str,
) -> ValueCheck {
    ValueCheck {
        rule,
        parameter,
        condition,
        message,
    }
}

use Condition::{AboveZero, AtLeastOne, WholeNumber};

/// The value checks of the rules of the program, in the order in which they are evaluated.
/// Rule: F-PARAM.007
pub const VALUE_CHECKS: [ValueCheck; 26] = [
    // F-FIX.021: counts of bits and of terms, read by the number types (F-FIX.001, F-FIX.002,
    // F-FIX.011, F-FIX.012, F-FIX.013, F-FIX.015).
    check(
        "F-FIX.021",
        param!("sim.number.bit_count"),
        WholeNumber,
        "F-FIX.021: sim.number.bit_count is a count of bits and needs a whole number",
    ),
    check(
        "F-FIX.021",
        param!("sim.fixed.fraction_bit_count"),
        WholeNumber,
        "F-FIX.021: sim.fixed.fraction_bit_count is a count of bits and needs a whole number",
    ),
    check(
        "F-FIX.021",
        param!("sim.function.work_bit_count"),
        WholeNumber,
        "F-FIX.021: sim.function.work_bit_count is a count of bits and needs a whole number",
    ),
    check(
        "F-FIX.021",
        param!("sim.function.term_count"),
        WholeNumber,
        "F-FIX.021: sim.function.term_count is a count of terms and needs a whole number",
    ),
    check(
        "F-FIX.021",
        param!("sim.function.error_bit_count"),
        WholeNumber,
        "F-FIX.021: sim.function.error_bit_count is a count of bits and needs a whole number",
    ),
    // F-FIX.021: the exponents of a power of two of the random generator (F-TICK.024).
    check(
        "F-FIX.021",
        param!("sim.random.first_shift"),
        WholeNumber,
        "F-FIX.021: sim.random.first_shift is the exponent of a power of two and needs a whole number",
    ),
    check(
        "F-FIX.021",
        param!("sim.random.second_shift"),
        WholeNumber,
        "F-FIX.021: sim.random.second_shift is the exponent of a power of two and needs a whole number",
    ),
    check(
        "F-FIX.021",
        param!("sim.random.third_shift"),
        WholeNumber,
        "F-FIX.021: sim.random.third_shift is the exponent of a power of two and needs a whole number",
    ),
    // F-FIX.021: the counts of the tick (F-TICK.003, F-TICK.027, F-TICK.029).
    check(
        "F-FIX.021",
        param!("sim.tick.rate"),
        WholeNumber,
        "F-FIX.021: sim.tick.rate is a count of ticks and needs a whole number",
    ),
    check(
        "F-FIX.021",
        param!("sim.slow_update.interval"),
        WholeNumber,
        "F-FIX.021: sim.slow_update.interval is an operand of F-FIX.008 and needs a whole number",
    ),
    check(
        "F-FIX.021",
        param!("soil.slide.tick_count_max"),
        WholeNumber,
        "F-FIX.021: soil.slide.tick_count_max is a count of soil slides and needs a whole number",
    ),
    // F-FIX.021: the limits that match setup needs as whole numbers (F-SETUP.004,
    // F-SETUP.005, F-SETUP.024).
    check(
        "F-FIX.021",
        param!("match.player.count_min"),
        WholeNumber,
        "F-FIX.021: F-SETUP.004 needs match.player.count_min as a whole number",
    ),
    check(
        "F-FIX.021",
        param!("match.player.count_max"),
        WholeNumber,
        "F-FIX.021: F-SETUP.004 needs match.player.count_max as a whole number",
    ),
    check(
        "F-FIX.021",
        param!("map.size.side_min"),
        WholeNumber,
        "F-FIX.021: F-SETUP.005 needs map.size.side_min as a whole number, a count of cells",
    ),
    check(
        "F-FIX.021",
        param!("map.size.side_max"),
        WholeNumber,
        "F-FIX.021: F-SETUP.005 needs map.size.side_max as a whole number, a count of cells",
    ),
    check(
        "F-FIX.021",
        param!("match.pause.player_count_max"),
        WholeNumber,
        "F-FIX.021: F-SETUP.024 needs match.pause.player_count_max as a whole number",
    ),
    // F-TICK.035: four parameters that are not below 1.
    check(
        "F-TICK.035",
        param!("sim.tick.rate"),
        AtLeastOne,
        "F-TICK.035: sim.tick.rate is below 1",
    ),
    check(
        "F-TICK.035",
        param!("sim.slow_update.interval"),
        AtLeastOne,
        "F-TICK.035: sim.slow_update.interval is below 1",
    ),
    check(
        "F-TICK.035",
        param!("soil.slide.tick_count_max"),
        AtLeastOne,
        "F-TICK.035: soil.slide.tick_count_max is below 1",
    ),
    check(
        "F-TICK.035",
        param!("sim.job.region_size"),
        AtLeastOne,
        "F-TICK.035: sim.job.region_size is below 1",
    ),
    // F-SETUP.015: the four speed factors are above 0.
    check(
        "F-SETUP.015",
        param!("match.speed.first_factor"),
        AboveZero,
        "F-SETUP.015: match.speed.first_factor is not above 0",
    ),
    check(
        "F-SETUP.015",
        param!("match.speed.second_factor"),
        AboveZero,
        "F-SETUP.015: match.speed.second_factor is not above 0",
    ),
    check(
        "F-SETUP.015",
        param!("match.speed.third_factor"),
        AboveZero,
        "F-SETUP.015: match.speed.third_factor is not above 0",
    ),
    check(
        "F-SETUP.015",
        param!("match.speed.fourth_factor"),
        AboveZero,
        "F-SETUP.015: match.speed.fourth_factor is not above 0",
    ),
    // F-SETUP.041: the smallest count of players and the smallest side of the map.
    check(
        "F-SETUP.041",
        param!("match.player.count_min"),
        AtLeastOne,
        "F-SETUP.041: match.player.count_min is below 1",
    ),
    check(
        "F-SETUP.041",
        param!("map.size.side_min"),
        AtLeastOne,
        "F-SETUP.041: map.size.side_min is below 1",
    ),
];

/// True if the number of the parameter of `check` meets its condition.
/// Rule: F-PARAM.007, F-FIX.021, F-TICK.035, F-SETUP.015, F-SETUP.041
pub const fn holds(check: &ValueCheck, number: Number) -> bool {
    match check.condition {
        Condition::WholeNumber => number.whole().is_some(),
        Condition::AtLeastOne => number.is_at_least_one(),
        Condition::AboveZero => number.is_above_zero(),
    }
}

/// The place in [`VALUE_CHECKS`] of the first check that fails with `numbers`, the numbers of
/// the base values or of a parameter set in the order of the base values; none if every check
/// holds.
/// Rule: F-PARAM.007
pub const fn first_failure(numbers: &[Number]) -> Option<usize> {
    let mut index = 0;
    while index < VALUE_CHECKS.len() {
        let check = &VALUE_CHECKS[index];
        if !holds(check, numbers[check.parameter.index()]) {
            return Some(index);
        }
        index += 1;
    }
    None
}

/// The build evaluates every value check with the base values and fails and produces no program
/// if one fails. The module `params` evaluates this function in a constant.
/// Rule: F-PARAM.007, F-FIX.021, F-TICK.035, F-SETUP.015, F-SETUP.041
pub const fn evaluate_at_build() {
    if let Some(index) = first_failure(&NUMBERS) {
        panic!("{}", VALUE_CHECKS[index].message);
    }
}

/// The parameter cited as `param!(id, whole)` by a rule that needs it as a whole number. The
/// build fails if [`VALUE_CHECKS`] holds no check [`Condition::WholeNumber`] for it, because
/// match setup would then not check a changed text of it (F-PARAM.007).
/// Rule: F-FIX.021, F-PARAM.007
pub const fn whole_number(parameter: Parameter) -> Parameter {
    let mut index = 0;
    while index < VALUE_CHECKS.len() {
        let check = &VALUE_CHECKS[index];
        if check.parameter.index() == parameter.index()
            && matches!(check.condition, Condition::WholeNumber)
        {
            return parameter;
        }
        index += 1;
    }
    panic!(
        "F-PARAM.007: a rule needs a parameter as a whole number (F-FIX.021), and VALUE_CHECKS in \
         crates/sim/src/params/checks.rs holds no check WholeNumber for it"
    )
}
