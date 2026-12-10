//! The builds that fail and produce no program: an entry outside the form of an entry
//! (F-PARAM.010), a lower limit (F-SETUP.041), a whole number that a rule needs (F-FIX.021), a
//! unit that a converting rule cannot read (F-PARAM.011), a decimal text outside the limits of a
//! whole number (F-FIX.009, F-FIX.021), a rule that cites an entry without a value (F-FIX.022) or
//! an identifier that the parameter file does not hold, and a formula that reaches an entry
//! without a value (F-PARAM.009): cases 5 and 46 of `F3-parameters-match-setup.md`, and cases 12
//! to 14 and 76 to 79 of `F1-numbers-time-jobs.md`.

use super::builds::{File, TestBuild, build_only, test_build};
use super::support::{F1, ParameterFile, expected, f1, f3, start_texts};

/// 1 if the build failed for the rule `rule`, 0 if it produced a program or failed for another
/// rule only.
fn failures_for(build: &TestBuild, rule: &str) -> i128 {
    i128::from(!build.succeeded && build.errors.contains(rule))
}

/// Makes a test build that only builds the program, and checks that its count of build
/// failures is the expected number `name` of case `case` of F3 and that a failure names `rule`.
fn expect_build(case: u32, name: &str, file: &ParameterFile, probes: &[&str], rule: &str) {
    let build = build_only(&name.replace('_', "-"), File::Text(&file.text()), probes);
    let expected = f3(case, name);
    assert_eq!(build.build_failures(), expected, "{name}: {}", build.errors);
    if expected == 1 {
        assert!(
            build.errors.contains(rule),
            "{name} does not fail by {rule}: {}",
            build.errors
        );
    }
}

// Rule: F-PARAM.009
// Case 5 of F3-parameters-match-setup.md.
#[test]
fn case_5_a_formula_entry_that_reaches_an_entry_without_a_value() {
    let open_time = ParameterFile::setup().value_missing("gate.close.time");
    expect_build(
        5,
        "build_failures_of_gate_open_time",
        &open_time,
        &["gate_open_time_formula"],
        "F-PARAM.009",
    );
    // `tower.build.cost_scale` is marked `value_missing` in `params.toml`.
    expect_build(
        5,
        "build_failures_of_gate_build_cost",
        &ParameterFile::setup(),
        &["gate_build_cost_formula"],
        "F-PARAM.009",
    );
    let both_missing = ParameterFile::setup()
        .value_missing("gate.close.time")
        .value_missing("tower.build.cost_scale");
    expect_build(
        5,
        "build_failures_of_ladder_reach_max",
        &both_missing,
        &["ladder_reach_max_formula"],
        "F-PARAM.009",
    );
}

// Rule: F-PARAM.010
// Case 46 of F3-parameters-match-setup.md, the builds of F-PARAM.010.
#[test]
fn case_46_the_form_of_an_entry() {
    let file = ParameterFile::setup;
    let close = "gate.close.time";
    let builds = [
        (
            "build_failures_with_value_that_is_no_text",
            file().key(close, "value", "3"),
        ),
        (
            "build_failures_with_value_in_another_form",
            file().key(close, "value", "\"3s\""),
        ),
        (
            "build_failures_with_value_and_value_missing",
            file().key(close, "value_missing", "true"),
        ),
        (
            "build_failures_with_none_of_the_three_keys",
            file().without(close, "value"),
        ),
        ("build_failures_without_unit", file().without(close, "unit")),
        (
            "build_failures_without_status",
            file().without(close, "status"),
        ),
        (
            "build_failures_with_other_status",
            file().key(close, "status", "\"open\""),
        ),
        (
            "build_failures_with_rows_and_origin",
            file().key(close, "origin", "\"PLAN.md Part 1.1\""),
        ),
        (
            "build_failures_with_neither_rows_nor_origin",
            file().without(close, "gdd_rows"),
        ),
        (
            "build_failures_without_derived_from",
            file().without("gate.open.time", "derived_from"),
        ),
        ("build_failures_with_setup_test_parameter_file", file()),
    ];
    for (name, file) in &builds {
        expect_build(46, name, file, &[], "F-PARAM.010");
    }
}

// Rule: F-SETUP.041, F-FIX.021, F-PARAM.007
// Case 46 of F3-parameters-match-setup.md, the builds of the lower limits and of the whole
// numbers that F-SETUP.004, F-SETUP.005 and F-SETUP.024 need.
#[test]
fn case_46_the_lower_limits_and_the_whole_numbers_that_stop_the_build() {
    let file = ParameterFile::setup;
    let builds = [
        (
            "build_failures_with_smallest_count_0",
            file().value("match.player.count_min", "0"),
            "F-SETUP.041",
        ),
        (
            "build_failures_with_smallest_count_1",
            file().value("match.player.count_min", "1"),
            "F-SETUP.041",
        ),
        (
            "build_failures_with_smallest_side_0",
            file().value("map.size.side_min", "0"),
            "F-SETUP.041",
        ),
        (
            "build_failures_with_smallest_side_1",
            file().value("map.size.side_min", "1"),
            "F-SETUP.041",
        ),
        (
            "build_failures_with_smallest_count_with_point",
            file().value("match.player.count_min", "2.5"),
            "F-FIX.021",
        ),
        (
            "build_failures_with_largest_side_with_point",
            file().value("map.size.side_max", "256.5"),
            "F-FIX.021",
        ),
        (
            "build_failures_with_pause_limit_with_point",
            file().value("match.pause.player_count_max", "3.5"),
            "F-FIX.021",
        ),
        (
            "build_failures_with_smallest_count_above_largest",
            file().value("match.player.count_min", "9"),
            "F-SETUP.004",
        ),
    ];
    for (name, file, rule) in &builds {
        expect_build(46, name, file, &[], rule);
    }
}

// Rule: F-PARAM.011
// Case 46 of F3-parameters-match-setup.md, the builds of the units.
#[test]
fn case_46_the_units_that_a_converting_rule_reads() {
    let close =
        |unit: &str| ParameterFile::setup().key("gate.close.time", "unit", &format!("{unit:?}"));
    let duration = ["gate_close_time_duration"];
    for (name, unit) in [
        ("build_failures_with_duration_unit_ticks", "ticks"),
        ("build_failures_with_duration_unit_hours", "hours"),
        ("build_failures_with_duration_unit_min", "min"),
        ("build_failures_with_duration_unit_seconds", "seconds"),
        ("build_failures_with_duration_unit_minutes", "minutes"),
    ] {
        expect_build(46, name, &close(unit), &duration, "F-PARAM.011");
    }
    // No rule of the program takes the entry as a duration.
    expect_build(
        46,
        "build_failures_with_unit_hours_and_no_converting_rule",
        &close("hours"),
        &[],
        "F-PARAM.011",
    );
    let speed =
        |unit: &str| ParameterFile::setup().key("unit.move.speed", "unit", &format!("{unit:?}"));
    let rate = ["unit_move_speed_rate"];
    for (name, unit) in [
        ("build_failures_with_rate_unit_cells", "cells"),
        (
            "build_failures_with_rate_unit_cells_per_second_squared",
            "cells per second squared",
        ),
        (
            "build_failures_with_rate_unit_cells_per_minute",
            "cells per minute",
        ),
    ] {
        expect_build(46, name, &speed(unit), &rate, "F-PARAM.011");
    }
}

/// The base of a decimal text.
const DECIMAL_BASE: u32 = 10;

/// The sum of two decimal texts that are not below 0.
fn decimal_sum(left: &str, right: &str) -> String {
    let split = |text: &str| -> (String, String) {
        let (integer, fraction) = text.split_once('.').unwrap_or((text, ""));
        (integer.to_string(), fraction.to_string())
    };
    let (left_integer, left_fraction) = split(left);
    let (right_integer, right_fraction) = split(right);
    let fraction_length = left_fraction.len().max(right_fraction.len());
    let integer_length = left_integer.len().max(right_integer.len());
    let digits = |integer: &str, fraction: &str| -> Vec<u32> {
        let text = format!("{integer:0>integer_length$}{fraction:0<fraction_length$}");
        text.chars()
            .map(|digit| digit.to_digit(DECIMAL_BASE).unwrap())
            .collect()
    };
    let left = digits(&left_integer, &left_fraction);
    let right = digits(&right_integer, &right_fraction);
    let mut sum = Vec::new();
    let mut carry = 0;
    for (a, b) in left.iter().rev().zip(right.iter().rev()) {
        let total = a + b + carry;
        sum.push(total % DECIMAL_BASE);
        carry = total / DECIMAL_BASE;
    }
    if carry > 0 {
        sum.push(carry);
    }
    sum.reverse();
    let text: String = sum
        .iter()
        .map(|digit| char::from_digit(*digit, DECIMAL_BASE).unwrap())
        .collect();
    let (integer, fraction) = text.split_at(text.len() - fraction_length);
    format!("{integer}.{fraction}")
}

/// Half of a decimal text that is not below 0.
fn decimal_half(text: &str) -> String {
    let (integer, fraction) = text.split_once('.').unwrap_or((text, ""));
    let digits: Vec<u32> = format!("{integer}{fraction}0")
        .chars()
        .map(|digit| digit.to_digit(DECIMAL_BASE).unwrap())
        .collect();
    let mut half = String::new();
    let mut rest = 0;
    for digit in digits {
        let value = rest * DECIMAL_BASE + digit;
        half.push(char::from_digit(value / 2, DECIMAL_BASE).unwrap());
        rest = value % 2;
    }
    let (integer, fraction) = half.split_at(integer.len());
    format!("{integer}.{fraction}")
}

// Rule: F-FIX.009
// Cases 12, 13 and 14 of F1-numbers-time-jobs.md: the build reads the decimal texts as the text
// of the parameter `gate.close.time`, which no value check names.
#[test]
fn f1_cases_12_to_14_decimal_text_at_the_limit_of_the_build() {
    let largest = expected(F1, 1, "fixed_largest");
    let unit = expected(F1, 1, "fixed_smallest_unit");
    let half_unit = decimal_half(&unit);
    let quarter_unit = decimal_half(&half_unit);
    let with_text = |text: &str| ParameterFile::setup().value("gate.close.time", text);
    let raw_reader = r#"show("raw", number(parameter("gate.close.time").base_number()));"#;

    let below = build_only(
        "f1-case-12",
        File::Text(&with_text(&decimal_sum(&largest, &quarter_unit)).text()),
        &[],
    );
    assert_eq!(
        below.build_failures(),
        f1(12, "build_failures"),
        "{}",
        below.errors
    );

    let at = test_build(
        "f1-case-13",
        File::Text(&with_text(&largest).text()),
        &[],
        raw_reader,
    );
    assert_eq!(
        at.build_failures(),
        f1(13, "build_failures"),
        "{}",
        at.errors
    );
    assert_eq!(at.number("raw"), f1(13, "raw"));

    let above_text = decimal_sum(&largest, &half_unit);
    let above = build_only(
        "f1-case-14",
        File::Text(&with_text(&above_text).text()),
        &[],
    );
    assert_eq!(
        failures_for(&above, "F-FIX.009"),
        f1(14, "build_failures"),
        "{}",
        above.errors
    );
    let negative = build_only(
        "f1-case-14-negative",
        File::Text(&with_text(&format!("-{above_text}")).text()),
        &[],
    );
    assert_eq!(
        failures_for(&negative, "F-FIX.009"),
        f1(14, "build_failures_negative"),
        "{}",
        negative.errors
    );
}

// Rule: F-FIX.021
// Cases 76, 77 and 78 of F1-numbers-time-jobs.md. The other checks of the build are left out:
// a failure counts if the build fails by F-FIX.021; the negative tick rates fail F-TICK.035.
#[test]
fn f1_cases_76_to_78_a_parameter_at_the_largest_whole_number() {
    let tick_rate = |text: &str| ParameterFile::test().value("sim.tick.rate", text);
    let largest = expected(F1, 1, "whole_largest");
    let largest_number: i128 = largest.parse().unwrap();
    for (case, offset) in [(76, -1), (77, 0), (78, 1)] {
        let positive = (largest_number + offset).to_string();
        let build = build_only(
            &format!("f1-case-{case}"),
            File::Text(&tick_rate(&positive).text()),
            &[],
        );
        assert_eq!(
            failures_for(&build, "F-FIX.021"),
            f1(case, "build_failures"),
            "{}",
            build.errors
        );
        let negative = build_only(
            &format!("f1-case-{case}-negative"),
            File::Text(&tick_rate(&format!("-{positive}")).text()),
            &[],
        );
        assert_eq!(
            failures_for(&negative, "F-FIX.021"),
            f1(case, "build_failures_negative"),
            "{}",
            negative.errors
        );
    }
    let point = build_only(
        "f1-case-78-point",
        File::Text(&tick_rate("20.5").text()),
        &[],
    );
    assert_eq!(
        failures_for(&point, "F-FIX.021"),
        f1(78, "build_failures_of_decimal_point"),
        "{}",
        point.errors
    );
}

// Rule: F-FIX.022
// Case 79 of F1-numbers-time-jobs.md. The program holds the value checks of F-TICK.035 and of
// F-FIX.021, which cite `sim.slow_update.interval` as F-TICK.027 does; F-TICK.027 itself is built
// by task PP1-08.
#[test]
fn f1_case_79_a_rule_cites_a_parameter_without_a_value() {
    let without = ParameterFile::repository().value_missing("sim.slow_update.interval");
    let build = build_only("f1-case-79", File::Text(&without.text()), &[]);
    assert_eq!(
        failures_for(&build, "F-FIX.022"),
        f1(79, "build_failures"),
        "{}",
        build.errors
    );
    let with_value = ParameterFile::test().value("sim.slow_update.interval", "4");
    let build = build_only("f1-case-79-with-value", File::Text(&with_value.text()), &[]);
    assert_eq!(
        build.build_failures(),
        f1(79, "build_failures_with_value"),
        "{}",
        build.errors
    );
}

// Rule: F-TICK.024
// Cases 87, 88 and 89 of F1-numbers-time-jobs.md: the decimal texts of the line `Start:` of each
// case in place of `sim.random.first_multiplier`, and the second text of case 89 in place of
// `sim.random.state_offset`.
#[test]
fn f1_cases_87_to_89_a_multiplier_of_the_random_generator_at_its_largest_value() {
    for case in [87, 88, 89] {
        let texts = start_texts(F1, case);
        let file = ParameterFile::test().value("sim.random.first_multiplier", &texts[0]);
        let build = build_only(&format!("f1-case-{case}"), File::Text(&file.text()), &[]);
        assert_eq!(
            build.build_failures(),
            f1(case, "build_failures"),
            "{}",
            build.errors
        );
        if !build.succeeded {
            assert!(build.errors.contains("F-TICK.024"), "{}", build.errors);
        }
    }
    let texts = start_texts(F1, 89);
    let file = ParameterFile::test().value("sim.random.state_offset", &texts[1]);
    let negative = build_only("f1-case-89-negative", File::Text(&file.text()), &[]);
    assert_eq!(
        failures_for(&negative, "F-TICK.024"),
        f1(89, "build_failures_negative"),
        "{}",
        negative.errors
    );
}

// Rule: F-FIX.022, F-PARAM.004
// The check of task PP1-12: a rule that reads a parameter that the parameter file lacks fails
// the build.
#[test]
fn a_rule_that_reads_a_parameter_the_file_lacks_fails_the_build() {
    let file = ParameterFile::test();
    let absent = build_only(
        "check-absent-entry",
        File::Text(&file.text()),
        &["absent_entry"],
    );
    assert!(!absent.succeeded);
    assert!(
        absent.errors.contains("F-PARAM.004") && absent.errors.contains("gate.close.speed"),
        "{}",
        absent.errors
    );
    let missing = build_only(
        "check-value-missing-entry",
        File::Text(&file.text()),
        &["value_missing_entry"],
    );
    assert!(!missing.succeeded);
    assert!(
        missing.errors.contains("F-FIX.022") && missing.errors.contains("glider.build.time"),
        "{}",
        missing.errors
    );
    // The same file without the probes builds.
    let neither = build_only("check-no-probe", File::Text(&file.text()), &[]);
    assert!(neither.succeeded, "{}", neither.errors);
}
