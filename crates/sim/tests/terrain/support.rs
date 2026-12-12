//! What the tests of the terrain share: the expected numbers of the cases, which the tests read
//! from `spec/W1-terrain.md` so that no expected number is copied by hand, and the maps of the
//! cases.

use std::fs;
use std::path::PathBuf;

use sim::jobs::{MapCell, MapShape};
use sim::num::Whole;

/// The file whose cases the tests prove.
const RULE_FILE: &str = "spec/W1-terrain.md";

/// The directory of the repository.
fn repository_directory() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The expected number `name` of case `case` of `W1-terrain.md`, a whole number; a unit after
/// the number, as in "23 cells", is left out.
pub fn expected(case: u32, name: &str) -> i64 {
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
            let value = value.split(' ').next().unwrap_or_default();
            return value.parse().unwrap_or_else(|_| {
                panic!("the expected number {name} of case {case} is {value}")
            });
        }
    }
    panic!("case {case} of {RULE_FILE} has no expected number {name}");
}

/// The count of cells of a row of the geometry match (`W1-terrain.md`, section 9): `map_width` 5.
pub const GEOMETRY_WIDTH: i64 = 5;

/// The count of rows of the geometry match: `map_height` 5.
pub const GEOMETRY_HEIGHT: i64 = 5;

pub fn whole(value: i64) -> Whole {
    Whole::new(value)
}

/// The cell, or the pair of a column number and a row number, (`column`, `row`).
pub fn cell(column: i64, row: i64) -> MapCell {
    MapCell::new(whole(column), whole(row))
}

/// The column number and the row number of `cell`.
pub fn pair(cell: MapCell) -> (i64, i64) {
    (cell.column().get(), cell.row().get())
}

/// The map of the geometry match: `map_kind` balanced, so `terrain.short_odd_rows` is false by
/// W-TERRAIN.024, and its rows 0 to 4 hold 5 cells each.
pub fn geometry_map() -> MapShape {
    MapShape::new(whole(GEOMETRY_WIDTH), whole(GEOMETRY_HEIGHT), false)
}
