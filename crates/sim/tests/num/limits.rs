//! Cases 1 to 10 and 73 to 75 of `F1-numbers-time-jobs.md`: the limits of the two kinds of
//! number, sums, differences, products, quotients, roundings and conversions.

use sim::num::{Fixed, Rounding, Whole};

use crate::support::{
    decimal_text, expected, expected_number, fixed, one_raw, parameter_number, value_text,
};

fn whole(value: i64) -> Whole {
    Whole::new(value)
}

fn fixed_of_whole(value: i64) -> Fixed {
    Fixed::from_whole(Whole::new(value))
}

fn raw(number: Fixed) -> i128 {
    number.raw() as i128
}

// Rule: F-FIX.001, F-FIX.002
// Case 1 of F1-numbers-time-jobs.md.
#[test]
fn the_limits_of_a_whole_number_and_of_a_fixed_point_number() {
    // The test forms the largest whole number from the parameter on its own.
    let bits = parameter_number("sim.number.bit_count");
    let largest = (1i128 << (bits - 1)) - 1;
    assert_eq!(Whole::LARGEST.get() as i128, largest);
    assert_eq!(Whole::SMALLEST.get() as i128, -largest);

    assert_eq!(
        Whole::LARGEST.get() as i128,
        expected_number(1, "whole_largest")
    );
    assert_eq!(
        Whole::SMALLEST.get() as i128,
        expected_number(1, "whole_smallest")
    );
    assert_eq!(
        value_text(Fixed::SMALLEST_UNIT),
        expected(1, "fixed_smallest_unit")
    );
    assert_eq!(value_text(Fixed::LARGEST), expected(1, "fixed_largest"));
    assert_eq!(value_text(Fixed::SMALLEST), expected(1, "fixed_smallest"));
    assert_eq!(raw(Fixed::ONE), expected_number(1, "raw_of_one"));
    assert_eq!(raw(Fixed::LARGEST), largest);
    assert_eq!(raw(Fixed::SMALLEST), -largest);
}

// Rule: F-FIX.018
// Case 2 of F1-numbers-time-jobs.md.
#[test]
fn a_sum_one_step_below_the_limit_of_a_whole_number() {
    let a = Whole::LARGEST - whole(2);
    let b = Whole::SMALLEST + whole(2);
    assert_eq!(
        (a + Whole::ONE).get() as i128,
        expected_number(2, "sum_upper")
    );
    assert_eq!(
        (b - Whole::ONE).get() as i128,
        expected_number(2, "sum_lower")
    );
}

// Rule: F-FIX.018
// Case 3 of F1-numbers-time-jobs.md.
#[test]
fn a_sum_at_the_limit_of_a_whole_number() {
    let a = Whole::LARGEST - whole(1);
    let b = Whole::SMALLEST + whole(1);
    assert_eq!(
        (a + Whole::ONE).get() as i128,
        expected_number(3, "sum_upper")
    );
    assert_eq!(
        (b - Whole::ONE).get() as i128,
        expected_number(3, "sum_lower")
    );
}

// Rule: F-FIX.018
// Case 4 of F1-numbers-time-jobs.md.
#[test]
fn a_sum_and_a_product_one_step_above_the_limit_of_a_whole_number() {
    let a = Whole::LARGEST;
    let b = Whole::SMALLEST;
    assert_eq!(
        (a + Whole::ONE).get() as i128,
        expected_number(4, "sum_upper")
    );
    assert_eq!(
        (b - Whole::ONE).get() as i128,
        expected_number(4, "sum_lower")
    );
    assert_eq!((a * whole(2)).get() as i128, expected_number(4, "product"));
    // The sum is limited before the difference is formed.
    assert_eq!(
        (a + Whole::ONE - Whole::ONE).get() as i128,
        expected_number(4, "sum_then_difference")
    );
    // The negative of a limit is the other limit, and a product below the smallest whole
    // number is limited to it.
    assert_eq!(-Whole::SMALLEST, Whole::LARGEST);
    assert_eq!(b * whole(2), Whole::SMALLEST);
    assert_eq!(Whole::new(i64::MIN), Whole::SMALLEST);
}

// Rule: F-FIX.002, F-FIX.003, F-FIX.020
// Case 5 of F1-numbers-time-jobs.md.
#[test]
fn sum_and_difference_of_fixed_point_numbers() {
    let a = fixed("1.5");
    let b = fixed("2.25");
    assert_eq!(value_text(a + b), expected(5, "sum"));
    assert_eq!(value_text(a - b), expected(5, "difference"));
    assert_eq!(
        raw(Fixed::LARGEST + Fixed::SMALLEST_UNIT),
        expected_number(5, "sum_at_limit_raw")
    );
    let large = whole(3_000_000_000);
    let negative = fixed_of_whole(-2_000_000_000);
    assert_eq!(
        value_text(large + negative),
        expected(5, "sum_with_whole_number")
    );
    assert_eq!(
        (large == Fixed::LARGEST) as i128,
        expected_number(5, "whole_number_equals_largest")
    );
    // The other forms of F-FIX.003: a whole number subtracted from a fixed-point number and a
    // fixed-point number subtracted from a whole number are converted the same way, and the
    // negative of the smallest fixed-point number is the largest.
    assert_eq!(negative - large, negative - Fixed::LARGEST);
    assert_eq!(large - negative, Fixed::LARGEST - negative);
    assert_eq!(negative + large, large + negative);
    assert_eq!(-Fixed::SMALLEST, Fixed::LARGEST);
    // A whole number is converted before it is compared (F-FIX.002).
    assert!(Fixed::LARGEST >= large && large <= Fixed::LARGEST);
    assert!(fixed("2.5") > whole(2) && whole(3) > fixed("2.5"));
}

// Rule: F-FIX.004
// Case 6 of F1-numbers-time-jobs.md.
#[test]
fn the_default_rounding_at_a_tie_below_a_tie_and_above_a_tie() {
    let nearest = |numerator, denominator| Rounding::DEFAULT.quotient(numerator, denominator);
    assert_eq!(nearest(5, 2), expected_number(6, "half_of_5"));
    assert_eq!(nearest(-5, 2), expected_number(6, "half_of_minus_5"));
    assert_eq!(nearest(7, 3), expected_number(6, "third_of_7"));
    assert_eq!(nearest(-7, 3), expected_number(6, "third_of_minus_7"));
    assert_eq!(nearest(8, 3), expected_number(6, "third_of_8"));
    assert_eq!(nearest(1, 2), expected_number(6, "half_of_1"));
    assert_eq!(nearest(1, 3), expected_number(6, "third_of_1"));
    // A divisor below 0 gives the same quotient as the negative of both numbers.
    assert_eq!(nearest(5, -2), nearest(-5, 2));
    assert_eq!(nearest(-7, -3), nearest(7, 3));
}

// Rule: F-FIX.019, F-FIX.005
// Case 7 of F1-numbers-time-jobs.md.
#[test]
fn products_of_fixed_point_numbers() {
    let half = fixed("0.5");
    let unit = Fixed::SMALLEST_UNIT;
    let below_half = Fixed::from_raw(half.raw() - 1);
    let large = fixed_of_whole(65536);
    assert_eq!(
        value_text(fixed("1.5") * fixed("2.5")),
        expected(7, "product")
    );
    assert_eq!(raw(unit * half), expected_number(7, "product_tie_raw"));
    assert_eq!(
        raw(Fixed::from_raw(-1) * half),
        expected_number(7, "product_negative_tie_raw")
    );
    assert_eq!(
        raw(unit * below_half),
        expected_number(7, "product_below_tie_raw")
    );
    assert_eq!(raw(large * large), expected_number(7, "product_large_raw"));
    assert_eq!(
        raw(fixed_of_whole(-65536) * large),
        expected_number(7, "product_large_negative_raw")
    );
    assert_eq!(
        raw(fixed("0.1") * whole(3)),
        expected_number(7, "product_with_whole_number_raw")
    );
    // The product of a whole number and a fixed-point number in the other order.
    assert_eq!(whole(3) * fixed("0.1"), fixed("0.1") * whole(3));
}

// Rule: F-FIX.019, F-FIX.006
// Case 8 of F1-numbers-time-jobs.md.
#[test]
fn quotients_of_fixed_point_numbers_and_a_divisor_of_0() {
    let one = fixed_of_whole(1);
    let three = fixed_of_whole(3);
    assert_eq!(raw(one / three), expected_number(8, "third_raw"));
    assert_eq!(
        raw(fixed_of_whole(2) / three),
        expected_number(8, "two_thirds_raw")
    );
    assert_eq!(
        raw(one / fixed_of_whole(7)),
        expected_number(8, "seventh_raw")
    );
    assert_eq!(
        raw(fixed_of_whole(-2) / three),
        expected_number(8, "minus_two_thirds_raw")
    );
    assert_eq!(
        value_text(fixed("3.75") / fixed("2.5")),
        expected(8, "quotient")
    );
    assert_eq!(
        raw(Fixed::from_raw(1) / Fixed::ZERO),
        expected_number(8, "positive_by_zero_raw")
    );
    assert_eq!(
        raw(Fixed::from_raw(-1) / Fixed::ZERO),
        expected_number(8, "negative_by_zero_raw")
    );
    assert_eq!(
        raw(Fixed::ZERO / Fixed::ZERO),
        expected_number(8, "zero_by_zero_raw")
    );
    assert_eq!(
        raw(Fixed::LARGEST / Fixed::SMALLEST_UNIT),
        expected_number(8, "large_quotient_raw")
    );
}

// The quotients of case 8 of F1-numbers-time-jobs.md, with whole numbers as dividend or
// divisor: the exact quotients of the values are those of the case, so the results are the
// expected numbers of case 8.
// Rule: F-FIX.006
#[test]
fn quotients_with_whole_numbers_have_the_values_of_case_8() {
    let third = expected_number(8, "third_raw");
    let two_thirds = expected_number(8, "two_thirds_raw");
    let minus_two_thirds = expected_number(8, "minus_two_thirds_raw");
    assert_eq!(raw(fixed_of_whole(1) / whole(3)), third);
    assert_eq!(raw(whole(1) / fixed_of_whole(3)), third);
    assert_eq!(raw(Fixed::quotient_of_wholes(whole(1), whole(3))), third);
    assert_eq!(raw(whole(2) / fixed_of_whole(3)), two_thirds);
    assert_eq!(
        raw(Fixed::quotient_of_wholes(whole(-2), whole(3))),
        minus_two_thirds
    );
    assert_eq!(
        raw(Fixed::quotient_of_wholes(whole(2), whole(-3))),
        minus_two_thirds
    );
    // The divisor 0 in each form.
    let largest = expected_number(8, "positive_by_zero_raw");
    let smallest = expected_number(8, "negative_by_zero_raw");
    assert_eq!(raw(Fixed::SMALLEST_UNIT / Whole::ZERO), largest);
    assert_eq!(raw(whole(-1) / Fixed::ZERO), smallest);
    assert_eq!(raw(Fixed::quotient_of_wholes(Whole::ZERO, Whole::ZERO)), 0);
    // A whole number above the largest whole number that F-FIX.020 does not limit is not
    // converted before the division: its exact value is divided.
    let large = whole(3_000_000_000);
    assert_eq!(value_text(large / fixed_of_whole(2)), "1500000000");
    assert_eq!(
        value_text(Fixed::quotient_of_wholes(large, whole(2))),
        "1500000000"
    );
}

// Rule: F-FIX.007, F-FIX.020
// Case 9 of F1-numbers-time-jobs.md.
#[test]
fn conversions_between_whole_numbers_and_fixed_point_numbers() {
    let positive = fixed("2.5");
    let negative = fixed("-2.5");
    let roundings = [
        (Rounding::Down, "down"),
        (Rounding::Up, "up"),
        (Rounding::TowardZero, "toward_zero"),
        (Rounding::Nearest, "nearest"),
    ];
    for (rounding, name) in roundings {
        assert_eq!(
            positive.to_whole(rounding).get() as i128,
            expected_number(9, &format!("positive_{name}"))
        );
        assert_eq!(
            negative.to_whole(rounding).get() as i128,
            expected_number(9, &format!("negative_{name}"))
        );
    }
    assert_eq!(Rounding::DEFAULT, Rounding::Nearest);
    assert_eq!(raw(fixed_of_whole(3)), expected_number(9, "fixed_of_3_raw"));
    assert_eq!(
        raw(fixed_of_whole(3_000_000_000)),
        expected_number(9, "fixed_of_large_raw")
    );
}

// Rule: F-FIX.008
// Case 10 of F1-numbers-time-jobs.md.
#[test]
fn whole_quotient_and_remainder() {
    let pairs = [
        (7, 2, "quotient", "remainder"),
        (-7, 2, "negative_quotient", "negative_remainder"),
        (7, -2, "quotient_by_negative", "remainder_by_negative"),
        (
            -7,
            -2,
            "negative_quotient_by_negative",
            "negative_remainder_by_negative",
        ),
    ];
    for (dividend, divisor, quotient, remainder) in pairs {
        assert_eq!(
            whole(dividend).whole_quotient(whole(divisor)).get() as i128,
            expected_number(10, quotient)
        );
        assert_eq!(
            whole(dividend).remainder(whole(divisor)).get() as i128,
            expected_number(10, remainder)
        );
    }
    assert_eq!(
        whole(7).whole_quotient(Whole::ZERO).get() as i128,
        expected_number(10, "quotient_by_zero")
    );
    assert_eq!(
        whole(7).remainder(Whole::ZERO).get() as i128,
        expected_number(10, "remainder_by_zero")
    );
    assert_eq!(
        whole(-7).whole_quotient(Whole::ZERO).get() as i128,
        expected_number(10, "negative_quotient_by_zero")
    );
    assert_eq!(
        Whole::ZERO.whole_quotient(Whole::ZERO).get() as i128,
        expected_number(10, "zero_quotient_by_zero")
    );
    // The one quotient whose magnitude rises: the smallest whole number by -1.
    assert_eq!(Whole::SMALLEST.whole_quotient(whole(-1)), Whole::LARGEST);
    assert_eq!(Whole::SMALLEST.remainder(whole(-1)), Whole::ZERO);
}

/// Cases 73 to 75: the conversion of a whole number and of its negative, and whether the raw
/// value differs from the exact product.
fn conversion_case(case: u32) {
    let number = expected_number(case, "whole_number") as i64;
    for (value, name) in [(number, "fixed_raw"), (-number, "negative_fixed_raw")] {
        let converted = fixed_of_whole(value);
        assert_eq!(raw(converted), expected_number(case, name));
        let limited = raw(converted) != value as i128 * one_raw();
        assert_eq!(limited as i128, expected_number(case, "limited"));
    }
}

// Rule: F-FIX.020
// Case 73 of F1-numbers-time-jobs.md.
#[test]
fn a_whole_number_one_step_below_the_largest_that_the_conversion_does_not_limit() {
    assert_eq!(expected_number(73, "whole_number"), 2_147_483_646);
    conversion_case(73);
}

// Rule: F-FIX.020
// Case 74 of F1-numbers-time-jobs.md.
#[test]
fn the_largest_whole_number_that_the_conversion_does_not_limit() {
    assert_eq!(expected_number(74, "whole_number"), 2_147_483_647);
    conversion_case(74);
}

// Rule: F-FIX.020
// Case 75 of F1-numbers-time-jobs.md.
#[test]
fn a_whole_number_one_step_above_the_largest_that_the_conversion_does_not_limit() {
    assert_eq!(expected_number(75, "whole_number"), 2_147_483_648);
    conversion_case(75);
}

// Rule: F-FIX.002
// The decimal texts of the test agree with the exact values that they write.
#[test]
fn the_decimal_text_of_a_test_is_exact() {
    assert_eq!(decimal_text(3, 4), "0.75");
    assert_eq!(decimal_text(-3, 4), "-0.75");
    assert_eq!(decimal_text(8, 4), "2");
    assert_eq!(value_text(Fixed::ONE), "1");
}
