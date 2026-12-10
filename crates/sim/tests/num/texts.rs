//! Cases 11 to 15, 76 to 78 and 87 to 89 of `F1-numbers-time-jobs.md`: the conversion of the
//! decimal text of a parameter. A case of the build counts a build failure where the conversion
//! that the build makes returns a failure; the loader of the parameter file (task PP1-12) stops
//! the build with it.

use sim::num::text::{
    ParameterNumber, RANDOM_GENERATOR_IDENTIFIERS, TextFailure, fixed_of_decimal_text,
    fixed_of_percent_text, number_of_parameter, whole_of_decimal_text,
    without_sign_of_decimal_text,
};
use sim::num::{Fixed, Whole};

use crate::support::{
    decimal_text, expected, expected_number, one_raw, parameter_number, parameter_text,
    rule_statement,
};

fn converted(text: &str) -> Result<Fixed, TextFailure> {
    fixed_of_decimal_text(text.as_bytes())
}

fn build_failures<T>(result: &Result<T, TextFailure>) -> i128 {
    result.is_err() as i128
}

fn largest_raw() -> i128 {
    Whole::LARGEST.get() as i128
}

// Rule: F-FIX.009
// Case 11 of F1-numbers-time-jobs.md.
#[test]
fn decimal_text_that_the_format_holds_exactly_and_that_it_does_not() {
    let tenth = converted("0.1").unwrap();
    assert_eq!(tenth.raw() as i128, expected_number(11, "tenth_raw"));
    assert_eq!(
        converted("-0.5").unwrap().raw() as i128,
        expected_number(11, "minus_half_raw")
    );
    assert_eq!(
        converted("6.0").unwrap().raw() as i128,
        expected_number(11, "six_raw")
    );
    // |raw / one - 1/10| = |10 raw - one| / (10 one), exactly.
    let error = (10 * tenth.raw() as i128 - one_raw()).abs();
    assert_eq!(
        decimal_text(error, 10 * one_raw()),
        expected(11, "tenth_error")
    );
}

// Rule: F-FIX.009
// Case 12 of F1-numbers-time-jobs.md.
#[test]
fn decimal_text_one_step_below_the_limit_of_the_build() {
    // The value of the largest fixed-point number plus one quarter of the smallest unit.
    let text = decimal_text(4 * largest_raw() + 1, 4 * one_raw());
    let result = converted(&text);
    assert_eq!(
        build_failures(&result),
        expected_number(12, "build_failures")
    );
    assert_eq!(result.unwrap(), Fixed::LARGEST);
}

// Rule: F-FIX.009
// Case 13 of F1-numbers-time-jobs.md.
#[test]
fn decimal_text_at_the_limit_of_the_build() {
    // The text of the start of the case is the value that case 1 expects as fixed_largest.
    let text = decimal_text(largest_raw(), one_raw());
    assert_eq!(text, expected(1, "fixed_largest"));
    let result = converted(&text);
    assert_eq!(
        build_failures(&result),
        expected_number(13, "build_failures")
    );
    assert_eq!(result.unwrap().raw() as i128, expected_number(13, "raw"));
}

// Rule: F-FIX.009
// Case 14 of F1-numbers-time-jobs.md.
#[test]
fn decimal_text_above_the_limit_of_the_build() {
    // The largest value plus one half of the smallest unit, and the smallest minus one half.
    let above = converted(&decimal_text(2 * largest_raw() + 1, 2 * one_raw()));
    let below = converted(&decimal_text(-2 * largest_raw() - 1, 2 * one_raw()));
    assert_eq!(above, Err(TextFailure::OutOfRange));
    assert_eq!(
        build_failures(&above),
        expected_number(14, "build_failures")
    );
    assert_eq!(
        build_failures(&below),
        expected_number(14, "build_failures_negative")
    );
    // Far beyond the limits, where the whole part alone does not fit in 128 bits.
    let far = format!("{}.5", "9".repeat(60));
    assert_eq!(converted(&far), Err(TextFailure::OutOfRange));
}

// Rule: F-FIX.010
// Case 15 of F1-numbers-time-jobs.md.
#[test]
fn a_parameter_in_percent() {
    let entries = [
        ("unit.move.uphill_percent", "uphill_raw"),
        ("unit.move.downhill_percent", "downhill_raw"),
        ("ladder.climb.up_percent", "percent_without_point_raw"),
    ];
    for (identifier, name) in entries {
        let text = parameter_text(identifier);
        let number = number_of_parameter(identifier, &text).unwrap();
        let ParameterNumber::Fixed(ratio) = number else {
            panic!("{identifier} is not read as a fixed-point number");
        };
        assert_eq!(ratio.raw() as i128, expected_number(15, name));
        assert_eq!(fixed_of_percent_text(text.as_bytes()), Ok(ratio));
    }
    // The entry without a decimal point is a ratio although its text has none.
    assert!(!parameter_text("ladder.climb.up_percent").contains('.'));
    // A percentage below 1 percent and one with more places than the text holds.
    assert_eq!(
        fixed_of_percent_text(b"5").unwrap(),
        converted("0.05").unwrap()
    );
    assert_eq!(
        fixed_of_percent_text(b"-0.25").unwrap(),
        converted("-0.0025").unwrap()
    );
}

// Rule: F-PARAM.005
// The texts that are not in the form of part (d) of F-PARAM.005 fail every conversion.
#[test]
fn a_text_outside_the_form_fails() {
    for text in [
        "", "-", ".5", "5.", "1e5", "+5", "1.2.3", " 1", "1_000", "0x10", "1,5",
    ] {
        let bytes = text.as_bytes();
        assert_eq!(converted(text), Err(TextFailure::Form), "text {text:?}");
        assert_eq!(
            fixed_of_percent_text(bytes),
            Err(TextFailure::Form),
            "text {text:?}"
        );
        assert_eq!(
            whole_of_decimal_text(bytes),
            Err(TextFailure::Form),
            "text {text:?}"
        );
        assert_eq!(
            without_sign_of_decimal_text(bytes),
            Err(TextFailure::Form),
            "text {text:?}"
        );
    }
}

/// The whole number that the build reads for `sim.tick.rate`, which F-TICK.003 uses as a count of
/// ticks, from `text`.
fn tick_rate(text: &str) -> Result<Whole, TextFailure> {
    number_of_parameter("sim.tick.rate", text).and_then(ParameterNumber::whole)
}

// Rule: F-FIX.021
// Case 76 of F1-numbers-time-jobs.md.
#[test]
fn a_parameter_one_step_below_the_largest_whole_number() {
    let upper = tick_rate("9223372036854775806");
    let lower = tick_rate("-9223372036854775806");
    assert_eq!(
        build_failures(&upper),
        expected_number(76, "build_failures")
    );
    assert_eq!(
        build_failures(&lower),
        expected_number(76, "build_failures_negative")
    );
    assert_eq!(upper.unwrap().get() as i128, largest_raw() - 1);
    assert_eq!(lower.unwrap().get() as i128, 1 - largest_raw());
}

// Rule: F-FIX.021
// Case 77 of F1-numbers-time-jobs.md.
#[test]
fn a_parameter_at_the_largest_whole_number() {
    let upper = tick_rate("9223372036854775807");
    let lower = tick_rate("-9223372036854775807");
    assert_eq!(
        build_failures(&upper),
        expected_number(77, "build_failures")
    );
    assert_eq!(
        build_failures(&lower),
        expected_number(77, "build_failures_negative")
    );
    assert_eq!(upper.unwrap(), Whole::LARGEST);
    assert_eq!(lower.unwrap(), Whole::SMALLEST);
}

// Rule: F-FIX.021
// Case 78 of F1-numbers-time-jobs.md.
#[test]
fn a_parameter_one_step_above_the_largest_whole_number_and_a_decimal_point_in_a_count() {
    let upper = tick_rate("9223372036854775808");
    let lower = tick_rate("-9223372036854775808");
    let with_point = tick_rate("20.5");
    assert_eq!(
        build_failures(&upper),
        expected_number(78, "build_failures")
    );
    assert_eq!(
        build_failures(&lower),
        expected_number(78, "build_failures_negative")
    );
    assert_eq!(
        build_failures(&with_point),
        expected_number(78, "build_failures_of_decimal_point")
    );
    assert_eq!(upper, Err(TextFailure::OutOfRange));
    assert_eq!(with_point, Err(TextFailure::NotWhole));
    // The text with a decimal point is read as a fixed-point number (F-FIX.009); only the use as
    // a count fails.
    assert_eq!(
        number_of_parameter("sim.tick.rate", "20.5"),
        Ok(ParameterNumber::Fixed(converted("20.5").unwrap()))
    );
    assert_eq!(whole_of_decimal_text(b"20.5"), Err(TextFailure::NotWhole));
}

/// The number that the build reads from `text` for `identifier`, one of the offset and the two
/// multipliers of the random generator.
fn generator_number(identifier: &str, text: &str) -> Result<u64, TextFailure> {
    match number_of_parameter(identifier, text)? {
        ParameterNumber::WithoutSign(value) => Ok(value),
        other => panic!("{identifier} is read as {other:?}, not as a number without sign"),
    }
}

// Rule: F-FIX.021, F-TICK.024
// The offset and the two multipliers of `spec/params.toml` are read as F-TICK.024 states, not as
// whole numbers: their values lie above the largest whole number.
#[test]
fn the_offset_and_the_multipliers_of_the_random_generator_are_numbers_without_sign() {
    // The three identifiers are those that F-TICK.024 cites as the offset and the multipliers.
    let statement = rule_statement("F-TICK.024");
    for identifier in RANDOM_GENERATOR_IDENTIFIERS {
        assert!(
            statement.contains(&format!("param:{identifier}")),
            "{identifier}"
        );
    }
    for identifier in RANDOM_GENERATOR_IDENTIFIERS {
        let text = parameter_text(identifier);
        let value = generator_number(identifier, &text).unwrap();
        // The exact value of the text, read by the test on its own.
        assert_eq!(value, text.parse::<u64>().unwrap(), "{identifier}");
        // F-FIX.021 does not read them: as whole numbers they would fail the build, and a rule
        // cannot use them where it needs a whole number.
        assert_eq!(
            whole_of_decimal_text(text.as_bytes()),
            Err(TextFailure::OutOfRange)
        );
        assert_eq!(
            number_of_parameter(identifier, &text).and_then(ParameterNumber::whole),
            Err(TextFailure::NotWhole)
        );
        // A decimal point followed only by zeros keeps the value; any other digit after the
        // point makes a value that is not one of the numbers from 0 to M minus 1.
        assert_eq!(
            generator_number(identifier, &format!("{text}.0")),
            Ok(value)
        );
        assert_eq!(
            generator_number(identifier, &format!("{text}.5")),
            Err(TextFailure::OutOfRange)
        );
    }
}

/// M minus 1, where M is two to the power `sim.number.bit_count` (F-TICK.024), formed by the test
/// from the parameter.
fn largest_without_sign() -> u128 {
    (1u128 << parameter_number("sim.number.bit_count")) - 1
}

// Rule: F-TICK.024
// Case 87 of F1-numbers-time-jobs.md.
#[test]
fn a_multiplier_of_the_random_generator_one_step_below_its_largest_value() {
    let text = "18446744073709551614";
    let result = generator_number("sim.random.first_multiplier", text);
    assert_eq!(
        build_failures(&result),
        expected_number(87, "build_failures")
    );
    assert_eq!(result.unwrap() as u128, largest_without_sign() - 1);
}

// Rule: F-TICK.024
// Case 88 of F1-numbers-time-jobs.md.
#[test]
fn a_multiplier_of_the_random_generator_at_its_largest_value() {
    let text = "18446744073709551615";
    let result = generator_number("sim.random.first_multiplier", text);
    assert_eq!(
        build_failures(&result),
        expected_number(88, "build_failures")
    );
    assert_eq!(result.unwrap() as u128, largest_without_sign());
}

// Rule: F-TICK.024
// Case 89 of F1-numbers-time-jobs.md.
#[test]
fn a_multiplier_of_the_random_generator_one_step_above_its_largest_value() {
    let above = generator_number("sim.random.first_multiplier", "18446744073709551616");
    let negative = generator_number("sim.random.state_offset", "-1");
    assert_eq!(
        build_failures(&above),
        expected_number(89, "build_failures")
    );
    assert_eq!(
        build_failures(&negative),
        expected_number(89, "build_failures_negative")
    );
    assert_eq!(above, Err(TextFailure::OutOfRange));
    assert_eq!(negative, Err(TextFailure::OutOfRange));
}
