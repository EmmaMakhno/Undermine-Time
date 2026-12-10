//! What the tests of the number types share: the expected numbers of the cases, which the tests
//! read from `spec/F1-numbers-time-jobs.md` so that no expected number is copied by hand; the
//! entries of `spec/params.toml`, which the tests read on their own; and exact decimal texts.

use std::fs;
use std::path::PathBuf;

use sim::num::text::fixed_of_decimal_text;
use sim::num::{Fixed, Rounding};

/// The file whose cases the tests prove.
const RULE_FILE: &str = "spec/F1-numbers-time-jobs.md";

/// The parameter file of the build.
const PARAMETER_FILE: &str = "spec/params.toml";

fn repository_file(path: &str) -> String {
    let full = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(path);
    fs::read_to_string(&full).unwrap_or_else(|error| panic!("cannot read {path}: {error}"))
}

/// The text of the expected number `name` of case `case` of `F1-numbers-time-jobs.md`, without
/// its unit.
pub fn expected(case: u32, name: &str) -> String {
    let text = repository_file(RULE_FILE);
    let heading = format!("### Case {case}:");
    let mut inside = false;
    for line in text.lines() {
        if line.starts_with('#') {
            inside = line.starts_with(&heading);
            continue;
        }
        if !inside {
            continue;
        }
        let Some(rest) = line.strip_prefix("- Expected: ") else {
            continue;
        };
        let Some((found, value)) = rest.split_once(" = ") else {
            continue;
        };
        if found == name {
            let value = value.split(';').next().unwrap_or_default();
            return value.split(' ').next().unwrap_or_default().to_string();
        }
    }
    panic!("case {case} of {RULE_FILE} has no expected number {name}");
}

/// The statement of the rule `identifier` of `F1-numbers-time-jobs.md`: the text between its
/// heading and the next heading.
pub fn rule_statement(identifier: &str) -> String {
    let text = repository_file(RULE_FILE);
    let heading = format!("### {identifier}");
    let mut inside = false;
    let mut statement = String::new();
    for line in text.lines() {
        if line.starts_with('#') {
            inside = line == heading;
            continue;
        }
        if inside {
            statement.push_str(line);
            statement.push('\n');
        }
    }
    assert!(
        !statement.is_empty(),
        "{RULE_FILE} has no rule {identifier}"
    );
    statement
}

/// An expected number that is a whole number.
pub fn expected_number(case: u32, name: &str) -> i128 {
    let text = expected(case, name);
    text.parse()
        .unwrap_or_else(|_| panic!("the expected number {name} of case {case} is {text}"))
}

/// The decimal text of the entry `identifier` of `spec/params.toml`.
pub fn parameter_text(identifier: &str) -> String {
    let text = repository_file(PARAMETER_FILE);
    let header = format!("[{identifier}]");
    let mut inside = false;
    for line in text.lines() {
        if line.starts_with('[') {
            inside = line == header;
            continue;
        }
        if inside && let Some(rest) = line.strip_prefix("value = \"") {
            return rest.trim_end_matches('"').to_string();
        }
    }
    panic!("{PARAMETER_FILE} has no value for {identifier}");
}

/// An entry of `spec/params.toml` that is a whole number.
pub fn parameter_number(identifier: &str) -> i64 {
    parameter_text(identifier).parse().unwrap()
}

/// Two to the power `sim.fixed.fraction_bit_count`: the raw value of 1.
pub fn one_raw() -> i128 {
    1 << parameter_number("sim.fixed.fraction_bit_count")
}

/// The fixed-point number of a decimal text of a case, converted by F-FIX.009.
pub fn fixed(text: &str) -> Fixed {
    fixed_of_decimal_text(text.as_bytes()).unwrap()
}

/// The exact decimal text of `numerator` divided by `denominator`, whose denominator has no prime
/// factor but 2 and 5: no zero at the end of the digits after the point and no point for a whole
/// number, as the function `decimal_text` of `spec/calc/F1.py` writes it.
pub fn decimal_text(numerator: i128, denominator: i128) -> String {
    assert!(denominator > 0);
    let magnitude = numerator.unsigned_abs();
    let divisor = denominator as u128;
    let mut text = String::new();
    if numerator < 0 {
        text.push('-');
    }
    text.push_str(&(magnitude / divisor).to_string());
    let mut rest = magnitude % divisor;
    if rest != 0 {
        text.push('.');
        let mut digits = 0;
        while rest != 0 {
            rest *= 10;
            text.push(char::from(b'0' + (rest / divisor) as u8));
            rest %= divisor;
            digits += 1;
            assert!(digits <= 128, "the quotient has no exact decimal text");
        }
    }
    text
}

/// The exact decimal text of the value of a fixed-point number.
pub fn value_text(number: Fixed) -> String {
    decimal_text(number.raw() as i128, one_raw())
}

/// The value `numerator` divided by `denominator`, rounded by the default rounding to `places`
/// decimal places, as an exact decimal text (the function `rounded` of `spec/calc/F1.py`).
pub fn rounded_text(numerator: i128, denominator: i128, places: u32) -> String {
    let scale = 10i128.pow(places);
    decimal_text(
        Rounding::DEFAULT.quotient(numerator * scale, denominator),
        scale,
    )
}
