//! Cases 33 to 42, 58, 71 and 94 of `F1-numbers-time-jobs.md`: the count of ticks and the game
//! time, durations as ticks, rates as amounts per tick and per update, and timers.

use sim::num::text::{fixed_of_decimal_text, fixed_of_percent_text};
use sim::num::{Fixed, Whole};
use sim::tick::time::{
    TimeUnit, Timer, amount_per_tick_of_computed_rate, amount_per_tick_of_parameter_rate,
    amount_per_update_of_computed_rate, amount_per_update_of_parameter_rate,
    ticks_of_computed_duration, ticks_of_parameter_duration,
};
use sim::tick::{Exact, Pass, Rule, Schedule, Step, TickParameters};

use crate::common::{compute, id, test_parameters, tick_loop_at, whole};
use crate::support::{decimal_text, expected, expected_number, fixed, parameter_text};

fn exact(text: &str) -> Exact {
    Exact::of_text(text.as_bytes()).unwrap()
}

fn ticks(value: Whole) -> i128 {
    value.get() as i128
}

fn raw(number: Fixed) -> i128 {
    number.raw() as i128
}

/// The ticks of a duration in seconds formed from parameters (part (a) of F-TICK.003).
fn parameter_ticks(text: &str) -> i128 {
    ticks(ticks_of_parameter_duration(
        exact(text),
        TimeUnit::Second,
        &test_parameters(),
    ))
}

/// The ticks of a duration in seconds that a rule computed (part (b) of F-TICK.003).
fn computed_ticks(duration: Fixed) -> i128 {
    ticks(ticks_of_computed_duration(
        duration,
        TimeUnit::Second,
        &test_parameters(),
    ))
}

// The case also names F-FIX.001, F-FIX.002, F-FIX.020 and F-FIX.012, which the tests of the
// number types prove; this test proves the count of ticks of the match by F-TICK.003.
// Rule: F-FIX.001, F-FIX.002, F-FIX.020, F-FIX.012, F-TICK.003
// Case 33 of F1-numbers-time-jobs.md.
#[test]
fn the_format_holds_the_ticks_of_a_match_of_three_hours() {
    let deposit_prisms = 1280;
    assert_eq!(deposit_prisms, expected_number(33, "deposit_prisms"));
    let deposit = Fixed::from_whole(whole(deposit_prisms as i64));
    assert_eq!(raw(deposit), expected_number(33, "deposit_raw"));
    let match_ticks =
        ticks_of_parameter_duration(exact("10800"), TimeUnit::Second, &test_parameters());
    assert_eq!(ticks(match_ticks), expected_number(33, "match_ticks"));
    let fits = deposit < Fixed::LARGEST && match_ticks < Whole::LARGEST;
    assert_eq!(fits as i128, expected_number(33, "fits"));
    assert_eq!(
        raw(Fixed::from_whole(whole(22)).exp()),
        expected_number(33, "exp_22_raw")
    );
}

// Rule: F-TICK.001, F-TICK.002, F-TICK.020
// Case 34 of F1-numbers-time-jobs.md.
#[test]
fn the_count_of_ticks_and_the_game_time() {
    let schedule: Schedule<(), ()> = Schedule::new(Vec::new()).unwrap();
    let mut tick_loop = tick_loop_at::<()>(1, 0, 0);
    compute(&mut tick_loop, &schedule, &mut (), 200);
    assert_eq!(ticks(tick_loop.tick()), expected_number(34, "sim.tick"));
    let time = tick_loop.game_time();
    assert_eq!(
        decimal_text(time.numerator(), time.denominator()),
        expected(34, "game_time")
    );

    let mut one_tick = tick_loop_at::<()>(1, 0, 0);
    compute(&mut one_tick, &schedule, &mut (), 1);
    let time = one_tick.game_time();
    assert_eq!(
        decimal_text(time.numerator(), time.denominator()),
        expected(34, "game_time_of_1_tick")
    );
}

// Rule: F-TICK.003
// Case 35 of F1-numbers-time-jobs.md.
#[test]
fn durations_as_ticks() {
    let parameters = test_parameters();
    let minute = ticks_of_parameter_duration(exact("1"), TimeUnit::Minute, &parameters);
    assert_eq!(ticks(minute), expected_number(35, "minute_ticks"));
    assert_eq!(
        parameter_ticks("0.5"),
        expected_number(35, "half_second_ticks")
    );
    // The product of a parameter of 0.1 s and a parameter of 3, formed exactly: part (a).
    let product = exact("0.1").times(exact("3")).unwrap();
    let product_ticks = ticks_of_parameter_duration(product, TimeUnit::Second, &parameters);
    assert_eq!(
        ticks(product_ticks),
        expected_number(35, "product_of_parameters_ticks")
    );
    // The fixed-point number of "0.1" times the whole number 3 (F-FIX.005): part (b).
    let computed = fixed("0.1").times_whole(whole(3));
    assert_eq!(
        computed_ticks(computed),
        expected_number(35, "computed_product_ticks")
    );
}

// Rule: F-TICK.003
// Case 36 of F1-numbers-time-jobs.md.
#[test]
fn a_duration_one_step_below_a_limit_of_the_rounding() {
    assert_eq!(parameter_ticks("0.2499"), expected_number(36, "ticks"));
    let below = Fixed::from_raw(fixed("0.625").raw() - 1);
    assert_eq!(computed_ticks(below), expected_number(36, "computed_ticks"));
}

// Rule: F-TICK.003
// Case 37 of F1-numbers-time-jobs.md.
#[test]
fn a_duration_at_a_limit_of_the_rounding() {
    assert_eq!(parameter_ticks("0.25"), expected_number(37, "ticks"));
    assert_eq!(
        computed_ticks(fixed("0.625")),
        expected_number(37, "computed_ticks")
    );
    assert_eq!(
        computed_ticks(fixed("0.05")),
        expected_number(37, "computed_ticks_of_nearest_to_one_tick")
    );
}

// Rule: F-TICK.003
// Case 38 of F1-numbers-time-jobs.md.
#[test]
fn a_duration_one_step_above_a_limit_of_the_rounding() {
    assert_eq!(parameter_ticks("0.2501"), expected_number(38, "ticks"));
    let above = Fixed::from_raw(fixed("0.625").raw() + 1);
    assert_eq!(computed_ticks(above), expected_number(38, "computed_ticks"));
}

// Rule: F-TICK.003
// Case 39 of F1-numbers-time-jobs.md.
#[test]
fn a_duration_one_step_below_zero() {
    assert_eq!(
        computed_ticks(Fixed::from_raw(-1)),
        expected_number(39, "ticks")
    );
    assert_eq!(
        computed_ticks(Fixed::from_whole(whole(-1))),
        expected_number(39, "ticks_of_minus_one_second")
    );
    assert_eq!(
        parameter_ticks("-0.5"),
        expected_number(39, "ticks_of_negative_parameter")
    );
}

// Rule: F-TICK.003
// Case 40 of F1-numbers-time-jobs.md.
#[test]
fn a_duration_of_zero() {
    assert_eq!(computed_ticks(Fixed::ZERO), expected_number(40, "ticks"));
}

// Rule: F-TICK.003
// Case 41 of F1-numbers-time-jobs.md.
#[test]
fn a_duration_one_step_above_zero() {
    assert_eq!(
        computed_ticks(Fixed::SMALLEST_UNIT),
        expected_number(41, "ticks")
    );
}

// Rule: F-TICK.003
#[test]
fn a_duration_in_minutes_that_a_rule_computed_and_a_count_above_the_limit() {
    let parameters = test_parameters();
    // Half a minute, computed: the fixed-point number 1 divided by 2.
    let halves = 2;
    let half = Fixed::round_quotient(1 << sim::num::parameters::FRACTION_BIT_COUNT, halves);
    let half_minute = ticks_of_computed_duration(half, TimeUnit::Minute, &parameters);
    // A minute has sixty seconds (F-TICK.003), so half a minute has sixty divided by 2 seconds.
    let seconds_of_a_minute = 60;
    let seconds = seconds_of_a_minute / halves as i64;
    let tick_rate = parameters.tick_rate().get();
    assert_eq!(half_minute.get(), seconds * tick_rate);
    // A duration of parameters whose count of ticks lies far above the largest whole number,
    // and above what 128 bits hold, is limited to the largest whole number.
    let huge = exact("170141183460469231731687303715884105727");
    let limited = ticks_of_parameter_duration(huge, TimeUnit::Minute, &parameters);
    assert_eq!(limited, Whole::LARGEST);
}

// A duration and a rate of parameters whose exact values have parts of up to 128 bits, so that
// their products with the tick rate, the interval and two to the power of the fraction bits do
// not fit 128 bits; the result is still the one rounding of the rule. Each conversion rounds up
// or by the default rounding, and its result does not fall when the value rises. So where a
// value of fewer digits below the value and one above it give the same result, the value gives
// that result too, and it is the expected number. An amount beyond the limits is limited.
// Rule: F-TICK.003, F-TICK.004, F-TICK.028, F-FIX.019, F-FIX.018
#[test]
fn a_duration_and_a_rate_whose_exact_values_have_large_parts() {
    let parameters = test_parameters();
    let duration_ticks =
        |text: &str| ticks_of_parameter_duration(exact(text), TimeUnit::Second, &parameters);
    let long_duration = "1.23456789012345678901234567890123456789";
    let (below, above) = ("1.2345678901", "1.2345678902");
    assert_eq!(duration_ticks(below), duration_ticks(above));
    assert_eq!(duration_ticks(long_duration), duration_ticks(below));

    let per_tick =
        |text: &str| amount_per_tick_of_parameter_rate(exact(text), TimeUnit::Second, &parameters);
    let per_update = |text: &str| {
        amount_per_update_of_parameter_rate(exact(text), TimeUnit::Second, &parameters)
    };
    let long_rate = "1.2345678901234567890123456789012";
    let (below, above) = ("1.23456789012345678901", "1.23456789012345678902");
    assert_eq!(per_tick(below), per_tick(above));
    assert_eq!(per_tick(long_rate), per_tick(below));
    assert_eq!(per_update(below), per_update(above));
    assert_eq!(per_update(long_rate), per_update(below));
    // The default rounding of F-FIX.004 gives a value below 0 the negative of the result of its
    // magnitude.
    assert_eq!(
        per_tick(&format!("-{long_rate}")),
        per_tick(long_rate).negated()
    );
    // A rate whose amount lies beyond the largest fixed-point number is limited (F-FIX.019).
    let huge = "99999999999999999999999999999999999999";
    assert_eq!(per_tick(huge), Fixed::LARGEST);
    assert_eq!(per_tick(&format!("-{huge}")), Fixed::SMALLEST);
}

/// The fixed-point number of the decimal text of a parameter in percent (F-FIX.010).
fn percent(text: &str) -> Fixed {
    fixed_of_percent_text(text.as_bytes()).unwrap()
}

// Rule: F-TICK.004, F-FIX.019
// Case 42 of F1-numbers-time-jobs.md.
#[test]
fn rates_as_amounts_per_tick() {
    let parameters = test_parameters();
    let speed = Exact::of_parameter(
        "unit.move.speed",
        parameter_text("unit.move.speed").as_bytes(),
    )
    .unwrap();
    // The exact quotient before the rounding.
    let quotient = speed
        .divided_by(Exact::of_whole(parameters.tick_rate()))
        .unwrap();
    assert_eq!(
        decimal_text(quotient.numerator(), quotient.denominator()),
        expected(42, "amount_per_tick")
    );
    let amount = amount_per_tick_of_parameter_rate(speed, TimeUnit::Second, &parameters);
    assert_eq!(raw(amount), expected_number(42, "amount_per_tick_raw"));

    let per_minute =
        amount_per_tick_of_parameter_rate(exact("0.01"), TimeUnit::Minute, &parameters);
    assert_eq!(raw(per_minute), expected_number(42, "per_minute_raw"));

    let computed = amount_per_tick_of_computed_rate(fixed("0.3"), TimeUnit::Second, &parameters);
    assert_eq!(raw(computed), expected_number(42, "computed_rate_raw"));
    let of_raw = |value: i64| {
        raw(amount_per_tick_of_computed_rate(
            Fixed::from_raw(value),
            TimeUnit::Second,
            &parameters,
        ))
    };
    assert_eq!(of_raw(10), expected_number(42, "tie_raw"));
    assert_eq!(of_raw(-10), expected_number(42, "negative_tie_raw"));
    assert_eq!(of_raw(9), expected_number(42, "below_tie_raw"));

    let distance = amount.times_whole(whole(10));
    assert_eq!(
        raw(distance),
        expected_number(42, "distance_after_10_ticks_raw")
    );

    // A rate of 10 percent per second as a parameter whose identifier ends with `_percent`.
    let rate = Exact::of_parameter("probe.rate_percent", b"10").unwrap();
    let percent_rate = amount_per_tick_of_parameter_rate(rate, TimeUnit::Second, &parameters);
    assert_eq!(raw(percent_rate), expected_number(42, "percent_rate_raw"));
    // A program that first converts the parameter by F-FIX.010 and then divides rounds twice.
    let two_roundings =
        amount_per_tick_of_computed_rate(percent("10"), TimeUnit::Second, &parameters);
    assert_eq!(
        raw(two_roundings),
        expected_number(42, "percent_rate_in_two_roundings_raw")
    );
    assert_ne!(percent_rate, two_roundings);
}

// Rule: F-TICK.028, F-FIX.019
// Case 58 of F1-numbers-time-jobs.md.
#[test]
fn a_rate_as_an_amount_per_update() {
    let parameters = test_parameters();
    let speed = Exact::of_parameter(
        "unit.move.speed",
        parameter_text("unit.move.speed").as_bytes(),
    )
    .unwrap();
    let per_update = amount_per_update_of_parameter_rate(speed, TimeUnit::Second, &parameters);
    assert_eq!(
        raw(per_update),
        expected_number(58, "amount_per_update_raw")
    );
    let tenth = amount_per_update_of_parameter_rate(exact("0.1"), TimeUnit::Second, &parameters);
    assert_eq!(
        raw(tenth),
        expected_number(58, "amount_per_update_of_tenth_raw")
    );
    let rate = Exact::of_parameter("probe.rate_percent", b"3").unwrap();
    let of_percent = amount_per_update_of_parameter_rate(rate, TimeUnit::Second, &parameters);
    assert_eq!(
        raw(of_percent),
        expected_number(58, "amount_per_update_of_percent_raw")
    );
    let computed = amount_per_update_of_computed_rate(fixed("0.3"), TimeUnit::Second, &parameters);
    assert_eq!(
        raw(computed),
        expected_number(58, "amount_per_update_of_computed_rate_raw")
    );
}

// Rule: F-TICK.028
#[test]
fn a_rate_per_minute_as_an_amount_per_update_is_divided_by_sixty_before_the_one_rounding() {
    let parameters = test_parameters();
    let interval = parameters.slow_update_interval().get() as i128;
    let rate = parameters.tick_rate().get() as i128;
    let one = 1i128 << sim::num::parameters::FRACTION_BIT_COUNT;
    // 0.01 per minute: exactly 1/100 times the interval, divided by sixty and the tick rate.
    let expected_raw = sim::num::Rounding::DEFAULT.quotient(one * interval, 100 * 60 * rate);
    let per_update =
        amount_per_update_of_parameter_rate(exact("0.01"), TimeUnit::Minute, &parameters);
    assert_eq!(raw(per_update), expected_raw);
    let computed = amount_per_update_of_computed_rate(fixed("0.6"), TimeUnit::Minute, &parameters);
    let computed_raw =
        sim::num::Rounding::DEFAULT.quotient(fixed("0.6").raw() as i128 * interval, 60 * rate);
    assert_eq!(raw(computed), computed_raw);
}

/// The world of the timer probes.
#[derive(Default)]
struct Timers {
    /// The count of ticks of the forging time.
    forging_ticks: Whole,
    /// The timers that the owner holds, and the tick number in which each ended.
    timers: Vec<(Timer, Option<Whole>)>,
}

/// The owner of the timers: records the tick number in which each timer ends.
fn owner(pass: &mut Pass<'_, Timers, ()>) {
    let tick_number = pass.tick_number();
    for (timer, ended) in &mut pass.world.timers {
        if ended.is_none() && timer.has_ended(tick_number) {
            *ended = Some(tick_number);
        }
    }
}

/// Starts a timer of the forging time in the tick with the tick number 5.
fn forge(pass: &mut Pass<'_, Timers, ()>) {
    if pass.tick_number() == whole(5) {
        let timer = Timer::start(pass.tick_number(), pass.world.forging_ticks);
        pass.world.timers.push((timer, None));
    }
    owner(pass);
}

// Rule: F-TICK.003, F-TICK.032
// Case 71 of F1-numbers-time-jobs.md.
#[test]
fn a_timer_of_the_forging_time() {
    let parameters: TickParameters = test_parameters();
    let forging = ticks_of_parameter_duration(
        exact(&parameter_text("unit.forge.soldier_time")),
        TimeUnit::Second,
        &parameters,
    );
    assert_eq!(ticks(forging), expected_number(71, "forging_ticks"));
    let schedule = Schedule::new(vec![
        Rule::in_step(id("F-TICK.032"), Step::Work, forge).as_probe(),
    ])
    .unwrap();
    let mut world = Timers {
        forging_ticks: forging,
        ..Timers::default()
    };
    let mut tick_loop = tick_loop_at::<()>(1, 0, 0);
    compute(&mut tick_loop, &schedule, &mut world, 300);
    assert_eq!(world.timers.len(), 1);
    assert_eq!(
        world.timers[0].1.map(ticks),
        Some(expected_number(71, "end_tick"))
    );
}

/// Starts a timer of 0 ticks and one of 1 tick in the tick with the tick number 5.
fn start_two_timers(pass: &mut Pass<'_, Timers, ()>) {
    if pass.tick_number() == whole(5) {
        for count in [0, 1] {
            let timer = Timer::start(pass.tick_number(), whole(count));
            pass.world.timers.push((timer, None));
        }
    }
}

// Rule: F-TICK.032
// Case 94 of F1-numbers-time-jobs.md.
#[test]
fn timers_of_zero_ticks_and_of_one_tick() {
    let schedule = Schedule::new(vec![
        Rule::in_step(id("F-TICK.032"), Step::Work, owner).as_probe(),
        Rule::in_step(id("F-TICK.003"), Step::Behaviour, start_two_timers).as_probe(),
        Rule::in_step(id("F-FIX.004"), Step::Combat, start_two_timers).as_probe(),
    ])
    .unwrap();
    let mut world = Timers::default();
    let mut tick_loop = tick_loop_at::<()>(1, 4, 0);
    compute(&mut tick_loop, &schedule, &mut world, 3);
    let ends: Vec<Option<i128>> = world.timers.iter().map(|(_, end)| end.map(ticks)).collect();
    assert_eq!(
        ends,
        vec![
            Some(expected_number(94, "end_tick_of_0_ticks")),
            Some(expected_number(94, "end_tick_of_1_tick")),
            Some(expected_number(
                94,
                "end_tick_of_0_ticks_started_after_owner"
            )),
            Some(expected_number(
                94,
                "end_tick_of_1_tick_started_after_owner"
            )),
        ]
    );
}

// The first two assertions prove part (a) of F-TICK.004. The third proves that the text of a
// fixed-point number that the tests read is converted by F-FIX.009, and the last five that a text
// outside the form of a decimal text of part (d) of F-PARAM.005 is refused.
// Rule: F-TICK.004, F-PARAM.005, F-FIX.009
#[test]
fn a_parameter_in_percent_enters_divided_by_one_hundred_and_another_parameter_as_its_text() {
    let text = b"10";
    let value = Exact::of_text(text).unwrap();
    // A parameter in percent is divided exactly by one hundred (F-TICK.004).
    let one_hundred = Exact::of_text(b"100").unwrap();
    let percent = Exact::of_parameter("probe.rate_percent", text).unwrap();
    assert_eq!(percent, value.divided_by(one_hundred).unwrap());
    let plain = Exact::of_parameter("probe.rate", text).unwrap();
    assert_eq!(plain, value);
    assert!(fixed_of_decimal_text(b"0.1").is_ok());
    assert!(Exact::of_text(b"1.").is_err());
    assert!(Exact::of_text(b".5").is_err());
    assert!(Exact::of_text(b"").is_err());
    assert!(Exact::of_text(b"-").is_err());
    assert!(Exact::of_text(b"1.2.3").is_err());
}
