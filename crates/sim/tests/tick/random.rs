//! Cases 50 to 54 and 93 of `F1-numbers-time-jobs.md`: draws of the random generator, draws
//! below a whole number, draws of a fraction, and two rules that draw in the order of their
//! steps.

use sim::num::{Fixed, Whole};
use sim::tick::{Pass, RandomState, Rule, Schedule, Step, TickParameters};

use crate::common::{compute, id, random_state, test_parameters, tick_loop_at, whole};
use crate::support::{expected_number, parameter_number};

/// The `random.state` of the first start of the cases.
const FIRST_START: u64 = 1234567;

fn parameters() -> TickParameters {
    test_parameters()
}

fn value(state: RandomState) -> i128 {
    state.value() as i128
}

/// The largest value of `random.state`, M minus 1, where M is two to the power
/// `sim.number.bit_count` (the third start of cases 50 and 93).
fn largest_state() -> u64 {
    let bits = parameter_number("sim.number.bit_count");
    u64::try_from((1u128 << bits) - 1).unwrap()
}

// Rule: F-TICK.024
// Case 50 of F1-numbers-time-jobs.md.
#[test]
fn draws_of_the_random_generator() {
    let parameters = parameters();
    let random = parameters.random();
    let mut state = random_state(FIRST_START);
    for draw in 1..=3 {
        let drawn = state.draw(random);
        assert_eq!(drawn as i128, expected_number(50, &format!("draw_{draw}")));
        assert_eq!(
            value(state),
            expected_number(50, &format!("state_after_draw_{draw}"))
        );
    }
    let mut zero = random_state(0);
    assert_eq!(
        zero.draw(random) as i128,
        expected_number(50, "draw_from_state_0")
    );
    let mut largest = random_state(largest_state());
    assert_eq!(
        largest.draw(random) as i128,
        expected_number(50, "draw_from_largest_state")
    );
    assert_eq!(
        value(largest),
        expected_number(50, "state_after_largest_state")
    );
}

// Rule: F-TICK.025
// Case 51 of F1-numbers-time-jobs.md.
#[test]
fn a_draw_below_zero() {
    let mut state = random_state(FIRST_START);
    let number = state.draw_below(whole(0), parameters().random());
    assert_eq!(number.get() as i128, expected_number(51, "number"));
    assert_eq!(value(state), expected_number(51, "random.state"));
}

// Rule: F-TICK.025
// Case 52 of F1-numbers-time-jobs.md.
#[test]
fn a_draw_below_one() {
    let mut state = random_state(FIRST_START);
    let number = state.draw_below(whole(1), parameters().random());
    assert_eq!(number.get() as i128, expected_number(52, "number"));
    assert_eq!(value(state), expected_number(52, "random.state"));
}

// Rule: F-TICK.025
// Case 53 of F1-numbers-time-jobs.md.
#[test]
fn a_draw_below_two_and_draws_below_six() {
    let parameters = parameters();
    let random = parameters.random();
    let mut state = random_state(FIRST_START);
    let number = state.draw_below(whole(2), random);
    assert_eq!(number.get() as i128, expected_number(53, "number"));
    assert_eq!(value(state), expected_number(53, "random.state"));

    let mut state = random_state(FIRST_START);
    for draw in 1..=3 {
        let number = state.draw_below(whole(6), random);
        assert_eq!(
            number.get() as i128,
            expected_number(53, &format!("number_below_6_draw_{draw}"))
        );
    }

    let mut state = random_state(FIRST_START);
    let number = state.draw_below(whole(1_000_000_000_000), random);
    assert_eq!(
        number.get() as i128,
        expected_number(53, "number_below_large_count")
    );
}

// Rule: F-TICK.036, F-TICK.024
// Case 93 of F1-numbers-time-jobs.md.
#[test]
fn draws_of_a_fraction() {
    let parameters = parameters();
    let random = parameters.random();
    let mut state = random_state(FIRST_START);
    let mut first_draws = Vec::new();
    for draw in 1..=3 {
        let fraction = state.draw_fraction(random);
        if draw == 1 {
            first_draws.push(fraction);
        }
        assert_eq!(
            fraction.raw() as i128,
            expected_number(93, &format!("fraction_{draw}_raw"))
        );
    }
    assert_eq!(value(state), expected_number(93, "random.state"));
    let mut zero = random_state(0);
    let fraction = zero.draw_fraction(random);
    first_draws.push(fraction);
    assert_eq!(
        fraction.raw() as i128,
        expected_number(93, "fraction_from_state_0_raw")
    );
    let mut largest = random_state(largest_state());
    first_draws.push(largest.draw_fraction(random));
    let not_below_one = first_draws
        .iter()
        .filter(|fraction| **fraction >= Fixed::ONE || **fraction < Fixed::ZERO)
        .count();
    assert_eq!(
        not_below_one as i128,
        expected_number(93, "fractions_not_below_one")
    );
}

/// The world of the drawing probes: the numbers that the probes drew, with their steps.
#[derive(Default)]
struct Draws {
    numbers: Vec<(Step, Whole)>,
}

fn draw_below_1000(pass: &mut Pass<'_, Draws, ()>) {
    let number = pass.draw_below(whole(1000));
    let step = pass.step();
    pass.world.numbers.push((step, number));
}

// Rule: F-TICK.026, F-TICK.009
// Case 54 of F1-numbers-time-jobs.md.
#[test]
fn two_rules_draw_in_the_order_of_their_steps() {
    // Given in this order: the probe in step_combat, then the probe in step_movement.
    let schedule = Schedule::new(vec![
        Rule::in_step(id("F-TICK.026"), Step::Combat, draw_below_1000).as_probe(),
        Rule::in_step(id("F-TICK.025"), Step::Movement, draw_below_1000).as_probe(),
    ])
    .unwrap();
    let mut world = Draws::default();
    let mut tick_loop = tick_loop_at::<()>(1, 0, FIRST_START);
    compute(&mut tick_loop, &schedule, &mut world, 1);
    let number_of = |step: Step| {
        world
            .numbers
            .iter()
            .find(|(found, _)| *found == step)
            .map(|(_, number)| number.get() as i128)
            .unwrap()
    };
    assert_eq!(
        number_of(Step::Movement),
        expected_number(54, "number_of_probe_in_step_movement")
    );
    assert_eq!(
        number_of(Step::Combat),
        expected_number(54, "number_of_probe_in_step_combat")
    );
    assert_eq!(
        value(tick_loop.random_state()),
        expected_number(54, "random.state")
    );
}

// The last two assertions prove `RandomState::of_seed`, the state that match setup sets from the
// seed of the match (F-SETUP.012).
// Rule: F-TICK.024, F-SETUP.012
#[test]
fn a_state_is_a_number_below_the_modulus_and_a_seed_is_not_below_zero() {
    assert!(RandomState::of_value(largest_state()).is_some());
    assert_eq!(RandomState::of_seed(whole(-1)), None);
    assert_eq!(
        RandomState::of_seed(Whole::LARGEST).map(|state| state.value() as i128),
        Some(Whole::LARGEST.get() as i128)
    );
}
