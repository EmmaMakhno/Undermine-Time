//! Cases 63 to 66 of `F1-numbers-time-jobs.md`: the division of a map into regions (F-JOBS.001)
//! and the region number of a cell (F-JOBS.002).

use crate::common::{
    FIRST_MAP_HEIGHT, FIRST_MAP_WIDTH, cell, map_has_cell, region_size, regions,
    regions_with_shorter_odd_rows, whole,
};
use crate::support::expected_number;

// The maps of case 63 whose rows are all full. The test
// `the_regions_of_a_map_whose_odd_rows_are_one_cell_shorter` proves the fifth and the sixth map.
// Rule: F-JOBS.001, F-JOBS.002
// Case 63 of F1-numbers-time-jobs.md.
#[test]
fn the_regions_of_a_map() {
    let size = region_size();
    // The first map: 100 cells and 70 rows.
    let (width, height) = (FIRST_MAP_WIDTH, FIRST_MAP_HEIGHT);
    let map = regions(width, height);
    assert_eq!(
        i128::from(map.columns().get()),
        expected_number(63, "region_columns")
    );
    assert_eq!(
        i128::from(map.rows().get()),
        expected_number(63, "region_rows")
    );
    assert_eq!(
        i128::from(map.count().get()),
        expected_number(63, "regions")
    );
    // The cell (99, 69) is the last cell of the first map.
    assert_eq!(
        i128::from(map.region_of(cell(width - 1, height - 1)).get()),
        expected_number(63, "region_of_last_cell")
    );
    // The second map, of 2 S cells and S rows, and the third and fourth map, of 2 S − 1 and of
    // 2 S + 1 cells and S rows.
    for (other_width, name) in [
        (2 * size, "region_columns_of_exact_map"),
        (2 * size - 1, "region_columns_one_cell_below"),
        (2 * size + 1, "region_columns_one_cell_above"),
    ] {
        assert_eq!(
            i128::from(regions(other_width, size).columns().get()),
            expected_number(63, name),
            "{name}"
        );
    }
    // The cells of region 1 of the second map.
    let second = regions(2 * size, size);
    let region_1 = second.region(whole(1)).unwrap();
    assert_eq!(
        region_1.cells().count() as i128,
        expected_number(63, "cells_of_region_1_of_full_rows_exact")
    );
    // The seventh, eighth and ninth map, of S cells and of 2 S − 1, 2 S and 2 S + 1 rows.
    for (other_height, name) in [
        (2 * size - 1, "region_rows_one_row_below"),
        (2 * size, "region_rows_of_exact_height"),
        (2 * size + 1, "region_rows_one_row_above"),
    ] {
        assert_eq!(
            i128::from(regions(size, other_height).rows().get()),
            expected_number(63, name),
            "{name}"
        );
    }
}

// The fifth map of case 63, of 2 S + 1 cells and S rows, and the sixth map, of 2 S cells and S
// rows, both with `terrain.short_odd_rows` = true. A pair whose row number is odd and whose column
// number is `terrain.map_width` minus 1 is a cell outside the map (W-TERRAIN.019) and belongs to no
// region. The test also proves that every cell of a region is a cell of the map and that no region
// holds such a pair.
// Rule: F-JOBS.001, F-JOBS.002
// Case 63 of F1-numbers-time-jobs.md.
#[test]
fn the_regions_of_a_map_whose_odd_rows_are_one_cell_shorter() {
    let size = region_size();
    let fifth = regions_with_shorter_odd_rows(2 * size + 1, size);
    assert_eq!(
        i128::from(fifth.columns().get()),
        expected_number(63, "region_columns_of_shorter_odd_rows")
    );
    let sixth = regions_with_shorter_odd_rows(2 * size, size);
    for (width, map) in [(2 * size + 1, fifth), (2 * size, sixth)] {
        for region in map.iter() {
            for found in region.cells() {
                let (column, row) = (found.column().get(), found.row().get());
                assert!(
                    map_has_cell(width, size, true, column, row),
                    "the region {} of the map of {width} cells holds the cell ({column}, {row}) \
                     outside the map",
                    region.number().get()
                );
            }
            for row in (1..size).step_by(2) {
                assert!(
                    !region.holds(cell(width - 1, row)),
                    "the region {} of the map of {width} cells holds the pair ({}, {row})",
                    region.number().get(),
                    width - 1
                );
            }
        }
    }
    assert_eq!(
        fifth.region(whole(2)).unwrap().cells().count() as i128,
        expected_number(63, "cells_of_region_2_of_shorter_odd_rows")
    );
    assert_eq!(
        sixth.region(whole(1)).unwrap().cells().count() as i128,
        expected_number(63, "cells_of_region_1_of_shorter_odd_rows_exact")
    );
}

/// The region numbers of the two cells of a case of the edge of a region on the first map of case
/// 63: the cell (`column`, 0), and the cell (0, `column`), whose row number is odd for S − 1 and
/// S + 1 and even for S, where S is `sim.job.region_size`. F-JOBS.002 holds for every row number,
/// even or odd.
fn regions_of_edge_cells(column: i64) -> (i128, i128) {
    let map = regions(FIRST_MAP_WIDTH, FIRST_MAP_HEIGHT);
    (
        i128::from(map.region_of(cell(column, 0)).get()),
        i128::from(map.region_of(cell(0, column)).get()),
    )
}

// Rule: F-JOBS.002
// Case 64 of F1-numbers-time-jobs.md.
#[test]
fn a_cell_one_step_below_the_edge_of_a_region() {
    let (in_column, in_row) = regions_of_edge_cells(region_size() - 1);
    assert_eq!(in_column, expected_number(64, "region_of_cell"));
    assert_eq!(in_row, expected_number(64, "region_of_cell_in_row"));
}

// Rule: F-JOBS.002
// Case 65 of F1-numbers-time-jobs.md.
#[test]
fn a_cell_at_the_edge_of_a_region() {
    let (in_column, in_row) = regions_of_edge_cells(region_size());
    assert_eq!(in_column, expected_number(65, "region_of_cell"));
    assert_eq!(in_row, expected_number(65, "region_of_cell_in_row"));
}

// Rule: F-JOBS.002
// Case 66 of F1-numbers-time-jobs.md.
#[test]
fn a_cell_one_step_above_the_edge_of_a_region() {
    let (in_column, in_row) = regions_of_edge_cells(region_size() + 1);
    assert_eq!(in_column, expected_number(66, "region_of_cell"));
    assert_eq!(in_row, expected_number(66, "region_of_cell_in_row"));
}

// Every cell of the map lies in exactly one region, the region whose number F-JOBS.002 gives the
// cell; the regions at the highest column numbers and row numbers hold only the cells that the
// map has; and the regions come in ascending region number.
// Rule: F-JOBS.001, F-JOBS.002
#[test]
fn every_cell_of_a_map_lies_in_the_one_region_that_its_region_number_names() {
    let size = region_size();
    for (width, height) in [
        (FIRST_MAP_WIDTH, FIRST_MAP_HEIGHT),
        (2 * size, 1),
        (1, 1),
        (size, size),
        (size + 1, 3),
    ] {
        let map = regions(width, height);
        let all: Vec<_> = map.iter().collect();
        assert_eq!(all.len() as i64, map.count().get());
        for (place, region) in all.iter().enumerate() {
            assert_eq!(region.number().get(), place as i64);
            assert!(region.end_column().get() <= width && region.end_row().get() <= height);
            assert!(region.end_column().get() - region.first_column().get() <= size);
            assert!(region.end_row().get() - region.first_row().get() <= size);
        }
        let mut cells_in_regions = 0;
        for region in &all {
            for found in region.cells() {
                cells_in_regions += 1;
                assert_eq!(map.region_of(found), region.number());
                assert!(region.holds(found));
            }
        }
        assert_eq!(cells_in_regions, width * height);
        for row in 0..height {
            for column in 0..width {
                let holders = all
                    .iter()
                    .filter(|region| region.holds(cell(column, row)))
                    .count();
                assert_eq!(
                    holders, 1,
                    "the cell {column}, {row} of the map {width} x {height}"
                );
            }
        }
        // No region beyond the last.
        assert!(map.region(map.count()).is_none());
        assert!(map.region(whole(-1)).is_none());
    }
    // A map with no cell has no region.
    assert_eq!(regions(0, FIRST_MAP_HEIGHT).count(), whole(0));
}

// A region holds the cells that the map has whose column number lies in one range of
// `sim.job.region_size` consecutive column numbers and whose row number lies in one range of
// `sim.job.region_size` consecutive row numbers, and a job goes through the cells of its region in ascending row number and, within one row, in ascending
// column number.
// Rule: F-JOBS.001, F-JOBS.003
#[test]
fn the_cells_of_a_region_come_row_by_row() {
    let size = region_size();
    // The first map of case 63.
    let (width, height) = (FIRST_MAP_WIDTH, FIRST_MAP_HEIGHT);
    let map = regions(width, height);
    for region in map.iter() {
        let cells: Vec<_> = region.cells().collect();
        let mut expected = Vec::new();
        let column_of_region = region.number().get() % map.columns().get();
        let row_of_region = region.number().get() / map.columns().get();
        let rows = row_of_region * size..((row_of_region + 1) * size).min(height);
        for row in rows {
            let columns = column_of_region * size..((column_of_region + 1) * size).min(width);
            for column in columns {
                expected.push(cell(column, row));
            }
        }
        assert_eq!(cells, expected);
        assert!(cells.windows(2).all(|pair| pair[0] < pair[1]));
    }
}
