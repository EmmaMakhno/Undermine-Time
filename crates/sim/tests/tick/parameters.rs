//! Cases 87 to 92, 100 to 102 and 104 to 106 of `F1-numbers-time-jobs.md`: the range of the
//! offset, of the multipliers and of the shifts of the random generator, and the parameters that
//! are at least 1. A test parameter file is
//! given as the texts of the entries, which `TickParameters::read` reads as the build reads the
//! file; build_failures is 1 where the reading returns the failure of the build.

use sim::tick::parameters::{
    FIRST_MULTIPLIER, FIRST_SHIFT, REGION_SIZE, SECOND_SHIFT, SLIDE_TICK_COUNT_MAX,
    SLOW_UPDATE_INTERVAL, STATE_OFFSET, THIRD_SHIFT, TICK_RATE,
};
use sim::tick::{ParameterFailure, Pass, Rule, Schedule, Step, TickParameterTexts, TickParameters};

use crate::common::{compute, id, random_state, test_texts, tick_loop_with};
use crate::support::{expected_number, parameter_number, parameter_text};

fn build_failures(texts: &TickParameterTexts) -> i128 {
    i128::from(TickParameters::read(texts).is_err())
}

// Rule: F-TICK.024
// Case 87 of F1-numbers-time-jobs.md.
#[test]
fn a_multiplier_of_the_random_generator_one_step_below_its_largest_value() {
    let texts = TickParameterTexts {
        first_multiplier: b"18446744073709551614",
        ..test_texts()
    };
    assert_eq!(
        build_failures(&texts),
        expected_number(87, "build_failures")
    );
}

// Rule: F-TICK.024
// Case 88 of F1-numbers-time-jobs.md.
#[test]
fn a_multiplier_of_the_random_generator_at_its_largest_value() {
    let texts = TickParameterTexts {
        first_multiplier: b"18446744073709551615",
        ..test_texts()
    };
    assert_eq!(
        build_failures(&texts),
        expected_number(88, "build_failures")
    );
}

// Rule: F-TICK.024
// Case 89 of F1-numbers-time-jobs.md.
#[test]
fn a_multiplier_of_the_random_generator_one_step_above_its_largest_value() {
    let texts = TickParameterTexts {
        first_multiplier: b"18446744073709551616",
        ..test_texts()
    };
    assert_eq!(
        TickParameters::read(&texts),
        Err(ParameterFailure::OutsideGenerator(FIRST_MULTIPLIER))
    );
    assert_eq!(
        build_failures(&texts),
        expected_number(89, "build_failures")
    );
    let negative = TickParameterTexts {
        state_offset: b"-1",
        ..test_texts()
    };
    assert_eq!(
        TickParameters::read(&negative),
        Err(ParameterFailure::OutsideGenerator(STATE_OFFSET))
    );
    assert_eq!(
        build_failures(&negative),
        expected_number(89, "build_failures_negative")
    );
}

// The last assertion proves that a shift, a count of bits, is read as a whole number (F-FIX.021).
// Rule: F-TICK.024, F-FIX.021
#[test]
fn an_offset_with_a_fraction_and_a_shift_below_zero_stop_the_build() {
    let fraction = TickParameterTexts {
        state_offset: b"5.5",
        ..test_texts()
    };
    assert_eq!(
        TickParameters::read(&fraction),
        Err(ParameterFailure::OutsideGenerator(STATE_OFFSET))
    );
    // Q-F1-006, recommended option 1: a shift below 0 stops the build.
    let shift = TickParameterTexts {
        third_shift: b"-1",
        ..test_texts()
    };
    assert_eq!(
        TickParameters::read(&shift),
        Err(ParameterFailure::ShiftBelowZero(THIRD_SHIFT))
    );
    let shift = TickParameterTexts {
        first_shift: b"0",
        ..test_texts()
    };
    assert!(TickParameters::read(&shift).is_ok());
    // A shift is a count of bits, read as a whole number (F-FIX.021).
    let shift = TickParameterTexts {
        first_shift: b"30.0",
        ..test_texts()
    };
    assert!(matches!(
        TickParameters::read(&shift),
        Err(ParameterFailure::Whole(FIRST_SHIFT, _))
    ));
}

// Rule: F-TICK.024
// Case 100 of F1-numbers-time-jobs.md.
#[test]
fn a_shift_of_the_random_generator_one_step_below_zero() {
    let first = TickParameterTexts {
        first_shift: b"-1",
        ..test_texts()
    };
    let second = TickParameterTexts {
        second_shift: b"-1",
        ..test_texts()
    };
    let third = TickParameterTexts {
        third_shift: b"-1",
        ..test_texts()
    };
    for (texts, identifier) in [
        (&first, FIRST_SHIFT),
        (&second, SECOND_SHIFT),
        (&third, THIRD_SHIFT),
    ] {
        assert_eq!(
            TickParameters::read(texts),
            Err(ParameterFailure::ShiftBelowZero(identifier))
        );
    }
    assert_eq!(
        build_failures(&first),
        expected_number(100, "build_failures")
    );
    assert_eq!(
        build_failures(&second),
        expected_number(100, "build_failures_of_second_shift")
    );
    assert_eq!(
        build_failures(&third),
        expected_number(100, "build_failures_of_third_shift")
    );
}

/// The `random.state` of the start of cases 101 and 104 to 106.
const SHIFT_CASE_STATE: u64 = 1234567;

/// The build of a test parameter file in which `sim.random.first_shift` has the decimal text
/// `shift`, and the number of one draw of F-TICK.024 from `random.state` = 1234567 with the
/// parameters of that build; no draw if the build fails.
fn build_and_draw_with_first_shift(shift: &'static [u8]) -> (i128, Option<i128>) {
    let texts = TickParameterTexts {
        first_shift: shift,
        ..test_texts()
    };
    match TickParameters::read(&texts) {
        Ok(parameters) => {
            let mut state = random_state(SHIFT_CASE_STATE);
            (0, Some(state.draw(parameters.random()) as i128))
        }
        Err(_) => (1, None),
    }
}

// Rule: F-TICK.024
// Case 101 of F1-numbers-time-jobs.md.
#[test]
fn a_shift_of_the_random_generator_at_zero() {
    let (failures, draw) = build_and_draw_with_first_shift(b"0");
    assert_eq!(failures, expected_number(101, "build_failures"));
    assert_eq!(
        draw.unwrap(),
        expected_number(101, "draw_with_first_shift_0")
    );
}

// Rule: F-TICK.024
// Case 102 of F1-numbers-time-jobs.md.
#[test]
fn a_shift_of_the_random_generator_one_step_above_zero() {
    let (failures, _) = build_and_draw_with_first_shift(b"1");
    assert_eq!(failures, expected_number(102, "build_failures"));
}

/// The shift of case `case`, which is `sim.number.bit_count` plus `step` (−1, 0 or +1), checked
/// against the expected number `shift` of the case, the build of a test parameter file with that
/// shift as `sim.random.first_shift`, and the draw of the case.
fn shift_near_the_bit_count(case: u32, step: i64) {
    let shift = parameter_number("sim.number.bit_count") + step;
    assert_eq!(i128::from(shift), expected_number(case, "shift"));
    let text: &'static str = shift.to_string().leak();
    let (failures, draw) = build_and_draw_with_first_shift(text.as_bytes());
    assert_eq!(failures, expected_number(case, "build_failures"));
    assert_eq!(
        draw.unwrap(),
        expected_number(case, "draw_with_first_shift")
    );
}

// Rule: F-TICK.024
// Case 104 of F1-numbers-time-jobs.md.
#[test]
fn a_shift_of_the_random_generator_one_step_below_the_bit_count() {
    shift_near_the_bit_count(104, -1);
}

// Rule: F-TICK.024
// Case 105 of F1-numbers-time-jobs.md.
#[test]
fn a_shift_of_the_random_generator_at_the_bit_count() {
    shift_near_the_bit_count(105, 0);
}

// Rule: F-TICK.024
// Case 106 of F1-numbers-time-jobs.md.
#[test]
fn a_shift_of_the_random_generator_one_step_above_the_bit_count() {
    shift_near_the_bit_count(106, 1);
}

// Rule: F-TICK.035
// Case 90 of F1-numbers-time-jobs.md.
#[test]
fn a_parameter_one_step_below_one() {
    let interval = TickParameterTexts {
        slow_update_interval: b"0",
        ..test_texts()
    };
    assert_eq!(
        TickParameters::read(&interval),
        Err(ParameterFailure::BelowOne(SLOW_UPDATE_INTERVAL))
    );
    assert_eq!(
        build_failures(&interval),
        expected_number(90, "build_failures")
    );
    let tick_rate = TickParameterTexts {
        tick_rate: b"0",
        ..test_texts()
    };
    assert_eq!(
        TickParameters::read(&tick_rate),
        Err(ParameterFailure::BelowOne(TICK_RATE))
    );
    assert_eq!(
        build_failures(&tick_rate),
        expected_number(90, "build_failures_of_tick_rate")
    );
    let slide_limit = TickParameterTexts {
        slide_tick_count_max: b"0",
        ..test_texts()
    };
    assert_eq!(
        TickParameters::read(&slide_limit),
        Err(ParameterFailure::BelowOne(SLIDE_TICK_COUNT_MAX))
    );
    assert_eq!(
        build_failures(&slide_limit),
        expected_number(90, "build_failures_of_slide_limit")
    );
    let region_size = TickParameterTexts {
        region_size: b"0",
        ..test_texts()
    };
    assert_eq!(
        TickParameters::read(&region_size),
        Err(ParameterFailure::BelowOne(REGION_SIZE))
    );
    assert_eq!(
        build_failures(&region_size),
        expected_number(90, "build_failures_of_region_size")
    );
}

/// The world of the probe of case 55: the count of its evaluations.
#[derive(Default)]
struct Updates {
    evaluations: i128,
}

fn count_update(pass: &mut Pass<'_, Updates, ()>) {
    pass.world.evaluations += 1;
}

/// The build of a test parameter file with the update interval `interval`, and the update ticks
/// of the probe of case 55 in the ticks 1 to 20.
fn update_ticks_with_interval(interval: &'static [u8]) -> (i128, i128) {
    let texts = TickParameterTexts {
        slow_update_interval: interval,
        ..test_texts()
    };
    let parameters = match TickParameters::read(&texts) {
        Ok(parameters) => parameters,
        Err(_) => return (1, 0),
    };
    let schedule = Schedule::new(vec![
        Rule::in_step(id("F-TICK.027"), Step::Water, count_update)
            .in_update_ticks_only()
            .as_probe(),
    ])
    .unwrap();
    let mut world = Updates::default();
    let mut tick_loop = tick_loop_with::<()>(parameters, 1, 0, 0);
    compute(&mut tick_loop, &schedule, &mut world, 20);
    (0, world.evaluations)
}

// Rule: F-TICK.035, F-TICK.027
// Case 91 of F1-numbers-time-jobs.md.
#[test]
fn the_update_interval_at_one() {
    let (failures, update_ticks) = update_ticks_with_interval(b"1");
    assert_eq!(failures, expected_number(91, "build_failures"));
    assert_eq!(
        update_ticks,
        expected_number(91, "update_ticks_in_ticks_1_to_20")
    );
}

// Rule: F-TICK.035, F-TICK.027
// Case 92 of F1-numbers-time-jobs.md.
#[test]
fn the_update_interval_one_step_above_one() {
    let (failures, update_ticks) = update_ticks_with_interval(b"2");
    assert_eq!(failures, expected_number(92, "build_failures"));
    assert_eq!(
        update_ticks,
        expected_number(92, "update_ticks_in_ticks_1_to_20")
    );
}

// Rule: F-TICK.024, F-TICK.035
#[test]
fn the_parameters_of_the_build_are_the_entries_of_the_parameter_file() {
    let base = TickParameters::BASE;
    let whole_of = |identifier: &str| parameter_text(identifier).parse::<i64>().unwrap();
    assert_eq!(base.tick_rate().get(), whole_of(TICK_RATE));
    assert_eq!(
        base.slow_update_interval().get(),
        whole_of(SLOW_UPDATE_INTERVAL)
    );
    assert_eq!(
        base.slide_tick_count_max().get(),
        whole_of(SLIDE_TICK_COUNT_MAX)
    );
    assert_eq!(base.region_size().get(), whole_of(REGION_SIZE));
    let random = base.random();
    assert_eq!(
        random.state_offset().to_string(),
        parameter_text(STATE_OFFSET)
    );
    assert_eq!(
        random.first_multiplier().to_string(),
        parameter_text(FIRST_MULTIPLIER)
    );
    assert_eq!(random.first_shift().get(), whole_of(FIRST_SHIFT));
    assert_eq!(random.third_shift().get(), whole_of(THIRD_SHIFT));
}
