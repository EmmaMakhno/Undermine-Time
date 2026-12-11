//! What the tests of the snapshots share: the expected numbers of the cases, which the tests read
//! from `spec/F2-state-snapshots.md` so that no expected number is copied by hand.

use std::fs;
use std::path::PathBuf;

use sim::num::Whole;
use sim::tick::{Exact, TickParameters};

/// The file whose cases the tests prove.
const RULE_FILE: &str = "spec/F2-state-snapshots.md";

/// The directory of the repository.
pub fn repository_directory() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The text of the expected number `name` of case `case` of `F2-state-snapshots.md`, without its
/// unit and its source.
pub fn expected_text(case: u32, name: &str) -> String {
    let path = repository_directory().join(RULE_FILE);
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

/// The expected number `name` of case `case`, read exactly from its decimal text.
pub fn expected_exact(case: u32, name: &str) -> Exact {
    let value = expected_text(case, name);
    Exact::of_text(value.as_bytes())
        .unwrap_or_else(|_| panic!("the expected number {name} of case {case} is {value}"))
}

/// The game time of `ticks` ticks in seconds: `ticks` divided exactly by `sim.tick.rate`
/// (F-TICK.002).
pub fn seconds_of(ticks: Whole) -> Exact {
    let rate = Exact::of_whole(TickParameters::BASE.tick_rate());
    Exact::of_whole(ticks).divided_by(rate).unwrap()
}

/// The game time of `ticks` ticks in minutes: the seconds divided exactly by the 60 seconds of one
/// minute.
pub fn minutes_of(ticks: Whole) -> Exact {
    let minute = Exact::of_text(b"60").unwrap();
    seconds_of(ticks).divided_by(minute).unwrap()
}

/// A count as the tests compare it with an expected number.
pub fn count(value: usize) -> i128 {
    i128::try_from(value).unwrap()
}

/// A value that is true or false, written as 1 or 0.
pub fn flag(value: bool) -> i128 {
    i128::from(value)
}

/// The position, counted from 1, of `entry` in `sequence`.
pub fn position<T: PartialEq + std::fmt::Debug>(sequence: &[T], entry: &T) -> i128 {
    let index = sequence
        .iter()
        .position(|found| found == entry)
        .unwrap_or_else(|| panic!("{entry:?} is not in {sequence:?}"));
    count(index) + 1
}
