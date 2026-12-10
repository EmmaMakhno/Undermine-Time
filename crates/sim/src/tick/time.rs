//! Durations as counts of ticks (F-TICK.003), rates as amounts per tick (F-TICK.004) and per
//! update (F-TICK.028), update ticks (F-TICK.027), the limit of soil slides (F-TICK.029), and
//! timers (F-TICK.032).
//!
//! A duration or a rate that is formed from parameters alone enters as an [`Exact`] value (part
//! (a) of F-TICK.003 and F-TICK.004); the build forms it. A count of ticks that 128 bits cannot
//! hold lies above the largest whole number and is limited; a rate whose exact amount 128 bits
//! cannot hold returns the reason why the build fails. A duration or a rate that a rule computed
//! enters as a fixed-point number (part (b)).

use crate::num::parameters::FRACTION_BIT_COUNT;
use crate::num::{Fixed, Rounding, Whole};

use super::exact::{Exact, ExactFailure};
use super::parameters::TickParameters;

/// The unit of time of a duration, or of the time in a rate.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TimeUnit {
    Second,
    Minute,
}

/// A minute has sixty seconds: a duration in minutes is multiplied exactly by sixty
/// (F-TICK.003), and a rate per minute is divided exactly by sixty (F-TICK.004, F-TICK.028).
const SECONDS_PER_MINUTE: i128 = 60;

/// Two to the power `sim.fixed.fraction_bit_count`: the raw value of the fixed-point number 1.
const ONE_RAW: i128 = 1 << FRACTION_BIT_COUNT;

impl TimeUnit {
    /// The seconds of one unit.
    const fn seconds(self) -> i128 {
        match self {
            TimeUnit::Second => 1,
            TimeUnit::Minute => SECONDS_PER_MINUTE,
        }
    }
}

/// The product of three numbers, exact; `None` if it does not fit 128 bits.
const fn product_of_three(first: i128, second: i128, third: i128) -> Option<i128> {
    match first.checked_mul(second) {
        Some(product) => product.checked_mul(third),
        None => None,
    }
}

/// The whole count of ticks of an exact count `numerator` divided by `denominator` (the
/// denominator is above 0), rounded by `rounding`: 0 for a count below 0, and limited above the
/// largest whole number. `None` for a numerator that did not fit 128 bits stands for a count
/// above every limit.
const fn whole_ticks(
    numerator: Option<i128>,
    denominator: i128,
    negative: bool,
    rounding: Rounding,
) -> Whole {
    if negative {
        return Whole::ZERO;
    }
    match numerator {
        Some(numerator) => Whole::limited(rounding.quotient(numerator, denominator)),
        None => Whole::LARGEST,
    }
}

/// A duration formed from parameters alone, as a whole count of ticks: the exact duration in
/// seconds, multiplied exactly by `sim.tick.rate`, rounded up. A duration in minutes is first
/// multiplied exactly by sixty. A duration below 0 gives 0 ticks; a count above the largest
/// whole number is limited.
/// Rule: F-TICK.003
pub const fn ticks_of_parameter_duration(
    duration: Exact,
    unit: TimeUnit,
    parameters: &TickParameters,
) -> Whole {
    let numerator = product_of_three(
        duration.numerator(),
        unit.seconds(),
        parameters.tick_rate().get() as i128,
    );
    whole_ticks(
        numerator,
        duration.denominator(),
        duration.is_below_zero(),
        Rounding::Up,
    )
}

/// A duration that a rule computed, a fixed-point number, as a whole count of ticks: its value
/// in seconds, multiplied exactly by `sim.tick.rate`, rounded by the default rounding of
/// F-FIX.004. A duration in minutes is first multiplied exactly by sixty. A duration below 0
/// gives 0 ticks; a count above the largest whole number is limited.
/// Rule: F-TICK.003
pub const fn ticks_of_computed_duration(
    duration: Fixed,
    unit: TimeUnit,
    parameters: &TickParameters,
) -> Whole {
    let numerator = product_of_three(
        duration.raw() as i128,
        unit.seconds(),
        parameters.tick_rate().get() as i128,
    );
    whole_ticks(numerator, ONE_RAW, duration.raw() < 0, Rounding::DEFAULT)
}

/// The fixed-point number of an exact rate `rate` per `unit`, multiplied exactly by `factor` and
/// divided exactly by `sim.tick.rate`, rounded once by F-FIX.019.
const fn amount_of_exact_rate(
    rate: Exact,
    unit: TimeUnit,
    factor: Whole,
    parameters: &TickParameters,
) -> Result<Fixed, ExactFailure> {
    let numerator = match product_of_three(rate.numerator(), factor.get() as i128, ONE_RAW) {
        Some(value) => value,
        None => return Err(ExactFailure::TooLarge),
    };
    let denominator = match product_of_three(
        rate.denominator(),
        unit.seconds(),
        parameters.tick_rate().get() as i128,
    ) {
        Some(value) => value,
        None => return Err(ExactFailure::TooLarge),
    };
    Ok(Fixed::round_quotient(numerator, denominator))
}

/// The fixed-point number of a computed rate `rate` per `unit`, multiplied exactly by `factor`
/// and divided exactly by `sim.tick.rate`, rounded once by F-FIX.019. The raw value of the rate
/// is below two to the power 63, the factor and the tick rate too, so the exact values fit 128
/// bits.
const fn amount_of_computed_rate(
    rate: Fixed,
    unit: TimeUnit,
    factor: Whole,
    parameters: &TickParameters,
) -> Fixed {
    let numerator = rate.raw() as i128 * factor.get() as i128;
    let denominator = unit.seconds() * parameters.tick_rate().get() as i128;
    Fixed::round_quotient(numerator, denominator)
}

/// A rate formed from parameters alone, per second or per minute, as an amount per tick: the
/// exact rate divided exactly by `sim.tick.rate`, and by sixty for a rate per minute, rounded
/// once by F-FIX.019. A parameter in percent enters as its decimal text divided exactly by one
/// hundred ([`Exact::of_parameter`]).
/// Rule: F-TICK.004
pub const fn amount_per_tick_of_parameter_rate(
    rate: Exact,
    unit: TimeUnit,
    parameters: &TickParameters,
) -> Result<Fixed, ExactFailure> {
    amount_of_exact_rate(rate, unit, Whole::ONE, parameters)
}

/// A rate that a rule computed, a fixed-point number per second or per minute, as an amount per
/// tick: its value divided exactly by `sim.tick.rate`, and by sixty for a rate per minute,
/// rounded once by F-FIX.019.
/// Rule: F-TICK.004
pub const fn amount_per_tick_of_computed_rate(
    rate: Fixed,
    unit: TimeUnit,
    parameters: &TickParameters,
) -> Fixed {
    amount_of_computed_rate(rate, unit, Whole::ONE, parameters)
}

/// A rate formed from parameters alone, per second or per minute, as an amount per update of a
/// rule that is evaluated in update ticks only: the exact rate multiplied exactly by
/// `sim.slow_update.interval` and divided exactly by `sim.tick.rate`, and by sixty for a rate per
/// minute, rounded once by F-FIX.019.
/// Rule: F-TICK.028
pub const fn amount_per_update_of_parameter_rate(
    rate: Exact,
    unit: TimeUnit,
    parameters: &TickParameters,
) -> Result<Fixed, ExactFailure> {
    amount_of_exact_rate(rate, unit, parameters.slow_update_interval(), parameters)
}

/// A rate that a rule computed as an amount per update: its value multiplied exactly by
/// `sim.slow_update.interval` and divided exactly by `sim.tick.rate`, and by sixty for a rate
/// per minute, rounded once by F-FIX.019.
/// Rule: F-TICK.028
pub const fn amount_per_update_of_computed_rate(
    rate: Fixed,
    unit: TimeUnit,
    parameters: &TickParameters,
) -> Fixed {
    amount_of_computed_rate(rate, unit, parameters.slow_update_interval(), parameters)
}

/// True if the tick with the tick number `tick_number` is an update tick: the remainder of the
/// tick number divided by `sim.slow_update.interval` is 0 (F-FIX.008).
/// Rule: F-TICK.027
pub const fn is_update_tick(tick_number: Whole, parameters: &TickParameters) -> bool {
    tick_number
        .remainder(parameters.slow_update_interval())
        .get()
        == Whole::ZERO.get()
}

/// The most soil slides that `step_terrain` of the tick with the tick number `tick_number`
/// processes: `soil.slide.tick_count_max` in an update tick, and 0 in every other tick. The soil
/// slides that are due and are not processed stay due; `W4-soil.md` states their order.
/// Rule: F-TICK.029
pub const fn soil_slide_limit(tick_number: Whole, parameters: &TickParameters) -> Whole {
    if is_update_tick(tick_number, parameters) {
        parameters.slide_tick_count_max()
    } else {
        Whole::ZERO
    }
}

/// A timer: the tick number of the tick in which it ends. The rule that owns the timer applies
/// the effect of its end when that rule is evaluated in that tick.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Timer {
    end: Whole,
}

impl Timer {
    /// A timer that starts in the tick with the tick number `tick_number` and lasts the count of
    /// ticks `ticks` (F-TICK.003): it ends in the tick with the tick number `tick_number` plus
    /// `ticks`, limited.
    /// Rule: F-TICK.032
    pub const fn start(tick_number: Whole, ticks: Whole) -> Timer {
        Timer {
            end: tick_number.plus(ticks),
        }
    }

    /// The tick number of the tick in which the timer ends.
    pub const fn end_tick(self) -> Whole {
        self.end
    }

    /// True if the timer has ended when its owner is evaluated in the tick with the tick number
    /// `tick_number`: the end tick is not above it. A timer that ends in tick n ends at the
    /// evaluation of its owner in tick n; a timer of 0 ticks that starts in tick n after its owner
    /// was evaluated in tick n ends at the next evaluation, in tick n plus 1.
    /// Rule: F-TICK.032
    pub const fn has_ended(self, tick_number: Whole) -> bool {
        self.end.get() <= tick_number.get()
    }
}
