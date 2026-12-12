//! Cases 16 to 33 of `F1-numbers-time-jobs.md`: the working value of ln 2, the exponential, the
//! natural logarithm and the square root, with their results that the GDD states and their errors
//! against reference values.

use sim::num::{Fixed, LN2_WORK, Rounding, Whole};

use crate::reference::{Big, REFERENCE_BITS, Signed, exact_exp, exact_ln, reference_ln2};
use crate::support::{expected, expected_number, fixed, one_raw, parameter_number, rounded_text};

fn fixed_of_whole(value: i64) -> Fixed {
    Fixed::from_whole(Whole::new(value))
}

fn raw(number: Fixed) -> i128 {
    number.raw() as i128
}

fn fraction_bits() -> u64 {
    parameter_number("sim.fixed.fraction_bit_count") as u64
}

fn work_bits() -> i64 {
    parameter_number("sim.function.work_bit_count")
}

fn number_bits() -> i64 {
    parameter_number("sim.number.bit_count")
}

// Rule: F-FIX.011
// Case 16 of F1-numbers-time-jobs.md.
#[test]
fn the_working_value_of_the_natural_logarithm_of_two() {
    assert_eq!(LN2_WORK, expected_number(16, "ln2_work"));
    // The reference value of ln 2, rounded to working units by the default rounding.
    let reference = reference_ln2();
    let shift = REFERENCE_BITS - work_bits() as u64;
    let rounded = reference
        .add(&Big::power_of_two(shift - 1))
        .shr(shift)
        .to_u128();
    assert_eq!(LN2_WORK as u128, rounded);
}

// Rule: F-FIX.012
// Case 17 of F1-numbers-time-jobs.md.
#[test]
fn exponentials() {
    let arguments = [
        (0, "exp_0_raw"),
        (1, "exp_1_raw"),
        (-1, "exp_minus_1_raw"),
        (2, "exp_2_raw"),
        (-2, "exp_minus_2_raw"),
        (-23, "exp_minus_23_raw"),
        (20, "exp_20_raw"),
    ];
    for (argument, name) in arguments {
        assert_eq!(
            raw(fixed_of_whole(argument).exp()),
            expected_number(17, name),
            "{name}"
        );
    }
    assert_eq!(
        raw(fixed("0.1").exp()),
        expected_number(17, "exp_tenth_raw")
    );
}

// Rule: F-FIX.012, F-FIX.005
// Case 18 of F1-numbers-time-jobs.md.
#[test]
fn the_results_of_an_exponential_that_the_gdd_states() {
    let one = one_raw();
    let e_minus_1 = fixed_of_whole(-1).exp();
    let e_minus_2 = fixed_of_whole(-2).exp();
    let e_1 = fixed_of_whole(1).exp();
    let e_2 = fixed_of_whole(2).exp();
    let percent = |number: Fixed, places| rounded_text(raw(number) * 100, one, places);
    let value = |number: Fixed, places| rounded_text(raw(number), one, places);
    assert_eq!(percent(e_minus_1, 2), expected(18, "exp_minus_1_percent"));
    assert_eq!(percent(e_minus_2, 2), expected(18, "exp_minus_2_percent"));
    assert_eq!(value(e_1, 1), expected(18, "exp_1"));
    assert_eq!(value(e_2, 1), expected(18, "exp_2"));
    let complement = Fixed::ONE - e_minus_1;
    assert_eq!(value(complement, 3), expected(18, "one_minus_exp_minus_1"));
    let cube = complement * complement * complement;
    assert_eq!(
        value(cube, 2),
        expected(18, "cube_of_one_minus_exp_minus_1")
    );
    assert_eq!(value(e_1, 3), expected(18, "exp_1_to_three_places"));
    assert_eq!(
        percent(e_minus_1, 0),
        expected(18, "exp_minus_1_whole_percent")
    );
    assert_eq!(
        percent(e_minus_2, 0),
        expected(18, "exp_minus_2_whole_percent")
    );
}

/// The raw value of the smallest argument whose exponential is the largest fixed-point number:
/// (bit count minus fraction bits minus 1) times L, in smallest units, rounded up, as
/// `spec/calc/F1.py` forms it for cases 19 to 21.
fn saturation_argument() -> i128 {
    let exponent = number_bits() - fraction_bits() as i64 - 1;
    Rounding::Up.quotient(
        exponent as i128 * LN2_WORK,
        1 << (work_bits() - fraction_bits() as i64),
    )
}

// Rule: F-FIX.012, F-FIX.019
// Case 19 of F1-numbers-time-jobs.md.
#[test]
fn the_exponential_one_step_below_the_argument_at_which_it_reaches_the_largest_number() {
    let argument = saturation_argument() - 1;
    assert_eq!(argument, expected_number(19, "argument_raw"));
    let result = Fixed::from_raw(argument as i64).exp();
    assert_eq!(raw(result), expected_number(19, "exp_raw"));
    assert!(result < Fixed::LARGEST);
}

// Rule: F-FIX.012, F-FIX.019
// Case 20 of F1-numbers-time-jobs.md.
#[test]
fn the_exponential_at_the_argument_at_which_it_reaches_the_largest_number() {
    let argument = saturation_argument();
    assert_eq!(argument, expected_number(20, "argument_raw"));
    let result = Fixed::from_raw(argument as i64).exp();
    assert_eq!(raw(result), expected_number(20, "exp_raw"));
}

// Rule: F-FIX.012, F-FIX.019
// Case 21 of F1-numbers-time-jobs.md.
#[test]
fn the_exponential_above_that_argument_and_of_the_largest_and_the_smallest_number() {
    let argument = saturation_argument() + 1;
    assert_eq!(argument, expected_number(21, "argument_raw"));
    assert_eq!(
        raw(Fixed::from_raw(argument as i64).exp()),
        expected_number(21, "exp_raw")
    );
    assert_eq!(
        raw(Fixed::LARGEST.exp()),
        expected_number(21, "exp_largest_argument_raw")
    );
    assert_eq!(
        raw(Fixed::SMALLEST.exp()),
        expected_number(21, "exp_smallest_argument_raw")
    );
}

/// The count of arguments whose exponential breaks the bound of F-FIX.015, as the function
/// `exp_error_failures` of `spec/calc/F1.py` counts them: a result that is the largest
/// fixed-point number is not counted when the exact value is not below the value of that
/// number; every other result is compared with the bound.
fn exp_error_failures(arguments: &[i64]) -> usize {
    let ln2 = reference_ln2();
    let fraction = fraction_bits();
    let error_bits = parameter_number("sim.function.error_bit_count") as u64;
    let mut failures = 0;
    for &argument in arguments {
        let result = Fixed::from_raw(argument).exp();
        assert!(result.raw() >= 0);
        let (total, k) =
            exact_exp(argument, fraction, number_bits(), &ln2).unwrap_or((Big::zero(), 0));
        // Every value is multiplied by two to the power d, which makes all of them whole:
        // result: raw times 2^(d - fraction); exact: total times 2^(d + k - 256);
        // bound: 2^(d - fraction) plus the exact value divided by 2^error_bits.
        let lift = (-k).max(0) as u64;
        let d = REFERENCE_BITS + error_bits + lift + fraction;
        let exact_shift = (d as i64 + k - REFERENCE_BITS as i64) as u64;
        let result_scaled = Big::from_u128(result.raw() as u128).shl(d - fraction);
        let exact_scaled = total.shl(exact_shift);
        if result == Fixed::LARGEST {
            let largest_scaled = Big::from_u128(Fixed::LARGEST.raw() as u128).shl(d - fraction);
            if exact_scaled >= largest_scaled {
                continue;
            }
        }
        let difference = if result_scaled >= exact_scaled {
            result_scaled.sub(&exact_scaled)
        } else {
            exact_scaled.sub(&result_scaled)
        };
        let bound = Big::power_of_two(d - fraction).add(&total.shl(exact_shift - error_bits));
        if difference > bound {
            failures += 1;
        }
    }
    failures
}

// Rule: F-FIX.015
// Case 22 of F1-numbers-time-jobs.md.
#[test]
fn the_error_of_the_exponential() {
    // Every fixed-point number from -24 to 21 whose value is a whole multiple of one sixteenth.
    let sixteenth = (one_raw() / 16) as i64;
    let first: Vec<i64> = (-24 * 16..=21 * 16)
        .map(|count| count * sixteenth)
        .collect();
    assert_eq!(first.len(), 721);
    assert_eq!(
        exp_error_failures(&first) as i128,
        expected_number(22, "error_failures")
    );
    let saturation = saturation_argument() as i64;
    let second = [saturation - 1, saturation, 1, -1, Fixed::SMALLEST.raw()];
    assert_eq!(
        exp_error_failures(&second) as i128,
        expected_number(22, "error_failures_near_limit")
    );
}

// Rule: F-FIX.013
// Case 23 of F1-numbers-time-jobs.md.
#[test]
fn natural_logarithms() {
    assert_eq!(raw(fixed_of_whole(1).ln()), expected_number(23, "ln_1_raw"));
    assert_eq!(raw(fixed_of_whole(2).ln()), expected_number(23, "ln_2_raw"));
    assert_eq!(raw(fixed("0.5").ln()), expected_number(23, "ln_half_raw"));
    assert_eq!(
        raw(fixed_of_whole(10).ln()),
        expected_number(23, "ln_10_raw")
    );
    assert_eq!(
        raw(fixed("1.5").ln()),
        expected_number(23, "ln_1_and_a_half_raw")
    );
    let e = Fixed::from_raw(expected_number(17, "exp_1_raw") as i64);
    assert_eq!(raw(e.ln()), expected_number(23, "ln_of_exp_1_raw"));
    assert_eq!(
        raw(Fixed::LARGEST.ln()),
        expected_number(23, "ln_largest_raw")
    );
}

// Rule: F-FIX.013
// Case 24 of F1-numbers-time-jobs.md.
#[test]
fn the_natural_logarithm_one_step_below_0() {
    assert_eq!(raw(Fixed::from_raw(-1).ln()), expected_number(24, "ln_raw"));
    assert_eq!(Fixed::SMALLEST.ln(), Fixed::SMALLEST);
}

// Rule: F-FIX.013
// Case 25 of F1-numbers-time-jobs.md.
#[test]
fn the_natural_logarithm_of_0() {
    assert_eq!(raw(Fixed::ZERO.ln()), expected_number(25, "ln_raw"));
}

// Rule: F-FIX.013
// Case 26 of F1-numbers-time-jobs.md.
#[test]
fn the_natural_logarithm_one_step_above_0() {
    assert_eq!(
        raw(Fixed::SMALLEST_UNIT.ln()),
        expected_number(26, "ln_raw")
    );
}

// Rule: F-FIX.016
// Case 27 of F1-numbers-time-jobs.md.
#[test]
fn the_error_of_the_natural_logarithm() {
    let mut arguments: Vec<i64> = Vec::new();
    // Every power of two from 2^0 to 2^62.
    arguments.extend((0..=62).map(|i| 1i64 << i));
    // 2^i minus 1 for i from 1 to 63.
    arguments.extend((1..=63).map(|i| ((1i128 << i) - 1) as i64));
    // Each of the powers up to 2^61, plus 1.
    arguments.extend((0..=61).map(|i| (1i64 << i) + 1));
    // Every power of three from 3^1 to 3^39.
    arguments.extend((1..=39).map(|i| 3i64.pow(i)));
    // Every fixed-point number above 0 and not above 64 whose value is a whole multiple of 1/16.
    let sixteenth = (one_raw() / 16) as i64;
    arguments.extend((1..=64 * 16).map(|count| count * sixteenth));

    let ln2 = reference_ln2();
    let fraction = fraction_bits();
    // The bound, one smallest unit, in counts of two to the power -256.
    let bound = Big::power_of_two(REFERENCE_BITS - fraction);
    let mut failures = 0;
    for &argument in &arguments {
        let result = Fixed::from_raw(argument).ln();
        let result_scaled = Signed::of_big(
            result.raw() < 0,
            Big::from_u128(result.raw().unsigned_abs() as u128).shl(REFERENCE_BITS - fraction),
        );
        let difference = result_scaled.sub(&exact_ln(argument, fraction, &ln2));
        if difference.magnitude > bound {
            failures += 1;
        }
    }
    assert_eq!(failures as i128, expected_number(27, "error_failures"));
}

// Rule: F-FIX.014
// Case 28 of F1-numbers-time-jobs.md.
#[test]
fn square_roots() {
    assert_eq!(
        raw(fixed_of_whole(4).sqrt()),
        expected_number(28, "sqrt_4_raw")
    );
    let root_of_2 = fixed_of_whole(2).sqrt();
    assert_eq!(raw(root_of_2), expected_number(28, "sqrt_2_raw"));
    assert_eq!(
        raw(fixed_of_whole(5).sqrt()),
        expected_number(28, "sqrt_5_raw")
    );
    assert_eq!(
        raw(fixed("0.25").sqrt()),
        expected_number(28, "sqrt_quarter_raw")
    );
    assert_eq!(
        raw(Fixed::LARGEST.sqrt()),
        expected_number(28, "sqrt_largest_raw")
    );
    let product = raw(fixed_of_whole(2)) * one_raw();
    let below = raw(root_of_2) * raw(root_of_2) <= product;
    let above = (raw(root_of_2) + 1) * (raw(root_of_2) + 1) > product;
    assert_eq!(below as i128, expected_number(28, "square_below"));
    assert_eq!(above as i128, expected_number(28, "square_above"));
}

// Rule: F-FIX.014
// Case 29 of F1-numbers-time-jobs.md.
#[test]
fn the_square_root_one_step_below_0() {
    assert_eq!(
        raw(Fixed::from_raw(-1).sqrt()),
        expected_number(29, "sqrt_raw")
    );
}

// Rule: F-FIX.014
// Case 30 of F1-numbers-time-jobs.md.
#[test]
fn the_square_root_of_0() {
    assert_eq!(raw(Fixed::ZERO.sqrt()), expected_number(30, "sqrt_raw"));
}

// Rule: F-FIX.014
// Case 31 of F1-numbers-time-jobs.md.
#[test]
fn the_square_root_one_step_above_0() {
    assert_eq!(
        raw(Fixed::SMALLEST_UNIT.sqrt()),
        expected_number(31, "sqrt_raw")
    );
}

// Rule: F-FIX.014, F-FIX.006
// Case 32 of F1-numbers-time-jobs.md.
#[test]
fn the_results_of_a_square_root_that_the_gdd_states() {
    let one = one_raw();
    let root = fixed_of_whole(5).sqrt();
    let two = fixed_of_whole(2);
    let level_height = two / (root + Fixed::ONE);
    let golden_ratio = (root + Fixed::ONE) / two;
    let speed = two / root;
    assert_eq!(
        rounded_text(raw(level_height), one, 3),
        expected(32, "level_height")
    );
    assert_eq!(
        rounded_text(raw(golden_ratio), one, 3),
        expected(32, "golden_ratio")
    );
    assert_eq!(
        rounded_text(raw(speed) * 100, one, 1),
        expected(32, "average_hill_speed_percent")
    );
}

// The count of ticks of the match is the product of the whole numbers 10800 s and
// `sim.tick.rate`, the exact duration in ticks that F-TICK.003 (task PP1-08) rounds; this test
// forms it with the product of F-FIX.018. The case also names F-TICK.003, which task PP1-08
// builds and proves.
// Rule: F-FIX.001, F-FIX.002, F-FIX.020, F-FIX.012
// Case 33 of F1-numbers-time-jobs.md.
#[test]
fn the_format_holds_the_largest_quantities_of_the_gdd() {
    let deposit_prisms = 1280;
    assert_eq!(deposit_prisms, expected_number(33, "deposit_prisms"));
    let deposit = fixed_of_whole(deposit_prisms as i64);
    assert_eq!(raw(deposit), expected_number(33, "deposit_raw"));
    let match_ticks = Whole::new(10_800) * Whole::new(parameter_number("sim.tick.rate"));
    assert_eq!(
        match_ticks.get() as i128,
        expected_number(33, "match_ticks")
    );
    let fits = deposit < Fixed::LARGEST && match_ticks < Whole::LARGEST;
    assert_eq!(fits as i128, expected_number(33, "fits"));
    assert_eq!(
        raw(fixed_of_whole(22).exp()),
        expected_number(33, "exp_22_raw")
    );
}
