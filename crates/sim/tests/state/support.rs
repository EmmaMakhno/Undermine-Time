//! What the tests of the state store share: the expected numbers of the cases, which the tests
//! read from `spec/F2-state-snapshots.md`, and for the walk of the cells of a map with shorter odd
//! rows from `spec/W1-terrain.md`, so that no expected number is copied by hand, and the position
//! of an entry in a sequence.

use std::fs;
use std::path::PathBuf;

/// The file whose cases the tests prove.
const RULE_FILE: &str = "spec/F2-state-snapshots.md";

/// The rule file of the terrain, whose case 30 states the cells of a map with shorter odd rows
/// (W-TERRAIN.005, W-TERRAIN.024) that the walk of F-STATE.009 goes through.
const TERRAIN_FILE: &str = "spec/W1-terrain.md";

/// The directory of the repository.
pub fn repository_directory() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The expected number `name` of case `case` of `F2-state-snapshots.md`, a whole number.
pub fn expected(case: u32, name: &str) -> i128 {
    expected_in(RULE_FILE, case, name)
}

/// The expected number `name` of case `case` of `W1-terrain.md`, a whole number; a unit after
/// the number, as in "23 cells", is left out.
pub fn expected_of_terrain(case: u32, name: &str) -> i128 {
    expected_in(TERRAIN_FILE, case, name)
}

/// The expected number `name` of case `case` of the rule file `file`, a whole number.
fn expected_in(file: &str, case: u32, name: &str) -> i128 {
    let path = repository_directory().join(file);
    let text =
        fs::read_to_string(&path).unwrap_or_else(|error| panic!("cannot read {file}: {error}"));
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
            let value = value.split(' ').next().unwrap_or_default();
            return value.parse().unwrap_or_else(|_| {
                panic!("the expected number {name} of case {case} is {value}")
            });
        }
    }
    panic!("case {case} of {file} has no expected number {name}");
}

/// The position, counted from 1, of `entry` in `sequence`.
pub fn position<T: PartialEq + std::fmt::Debug>(sequence: &[T], entry: &T) -> i128 {
    let index = sequence
        .iter()
        .position(|found| found == entry)
        .unwrap_or_else(|| panic!("{entry:?} is not in {sequence:?}"));
    i128::try_from(index).unwrap() + 1
}

/// A count as the tests compare it with an expected number.
pub fn count(value: usize) -> i128 {
    i128::try_from(value).unwrap()
}
