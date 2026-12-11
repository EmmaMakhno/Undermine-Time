//! What the tests of the protocol share: the expected numbers of the cases, which the tests read
//! from `spec/N1-protocol-server-bridge.md` so that no expected number is copied by hand, and the
//! values that section 9 of that file defines.

use std::fs;
use std::path::PathBuf;

use protocol::{NamedValue, Row, Value};
use sim::num::Whole;

/// The file whose cases the tests prove.
const RULE_FILE: &str = "spec/N1-protocol-server-bridge.md";

/// The text of the expected number `name` of case `case`, without its source.
pub fn expected_text(case: u32, name: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(RULE_FILE);
    let text = fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("cannot read {RULE_FILE}: {error}"));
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
            let value = value.split(';').next().unwrap_or_default().trim();
            return value.split(' ').next().unwrap_or_default().to_owned();
        }
    }
    panic!("case {case} of {RULE_FILE} has no expected number {name}");
}

/// The expected number `name` of case `case`, a whole number.
pub fn expected(case: u32, name: &str) -> i128 {
    let value = expected_text(case, name);
    value
        .parse()
        .unwrap_or_else(|_| panic!("the expected number {name} of case {case} is {value}"))
}

/// A count as the tests compare it with an expected number.
pub fn count(value: usize) -> i128 {
    i128::try_from(value).unwrap()
}

/// The whole number `value`.
pub fn whole(value: i64) -> Whole {
    Whole::new(value)
}

/// A `whole` value.
pub fn w(value: i64) -> Value {
    Value::Whole(whole(value))
}

/// A `text` value.
pub fn t(text: &str) -> Value {
    Value::text(text)
}

/// A named value.
pub fn named(name: &str, value: Value) -> NamedValue {
    NamedValue::new(name, value)
}

/// The setup values of the base setup of section 9 of `F3-parameters-match-setup.md` without
/// `seed`, in the order in which F-SETUP.001 names them, with the value types of the client setup
/// (section 9 of `N1-protocol-server-bridge.md`).
pub fn client_setup_values() -> Row {
    vec![
        named("player_count", w(2)),
        named("player_kinds", Value::List(vec![t("human"), t("human")])),
        named("teams", Value::List(vec![w(0), w(1)])),
        named("map_kind", t("symmetric")),
        named("map_width", w(128)),
        named("map_height", w(128)),
        named("map_number", w(7)),
        named("match_speed", t("first")),
        named("pause_orders", t("refused")),
        named("recorded_messages", t("none")),
        named("surrendered_player", t("neutral")),
        named("parameter_changes", Value::List(Vec::new())),
    ]
}
