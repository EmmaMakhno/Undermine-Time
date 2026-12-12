//! The first probe of case 99 of `F1-numbers-time-jobs.md`: a change of another cell is a report,
//! inside a region as across its bound (F-JOBS.003, F-JOBS.007). The build of the second probe is
//! the test `a_job_that_writes_another_cell_is_not_built` of `builds.rs`. Task HX-15.

use sim::jobs::{CellWork, MapCell, ParallelRule, Report};
use sim::num::Whole;

use crate::common::{Grid, InOrder, cell, region_size, test_parameters, whole};
use crate::support::expected_number;

/// The work of the first probe of case 99 for one cell: the job writes the number that it read
/// for the cell, and makes one report that adds 1 to the number of the cell (x + 1, 0), the east
/// neighbouring cell, if the map has that cell. The change of a report is the cell that it
/// changes.
fn write_own_and_report_east(grid: &Grid, work: &mut CellWork<'_, Whole, MapCell>) {
    let (column, row) = (work.cell().column().get(), work.cell().row().get());
    work.write(grid.first_at(column, row));
    if grid.index(column + 1, row).is_some() {
        work.report(cell(column + 1, row));
    }
}

/// Makes the number that a job wrote the `first` number of its cell at the merge.
fn store_number(grid: &mut Grid, at: MapCell, value: Whole) {
    let index = grid.index(at.column().get(), at.row().get()).unwrap();
    grid.first[index] = value;
}

const WRITE_OWN_AND_REPORT_EAST: ParallelRule<Grid, Whole, MapCell> =
    ParallelRule::new(write_own_and_report_east, store_number);

// Rule: F-JOBS.003, F-JOBS.007
// Case 99 of F1-numbers-time-jobs.md.
#[test]
fn a_change_of_another_cell_is_a_report_inside_a_region_as_across_its_bound() {
    let size = region_size();
    // A map of 2 S cells and one row, every cell with the whole number 0.
    let mut grid = Grid::new(2 * size, 1, |_, _| 0);
    assert_eq!(grid.regions().count(), whole(2));
    let mut reports_named = Vec::new();
    WRITE_OWN_AND_REPORT_EAST.run(
        &mut grid,
        &test_parameters(),
        whole(2 * size),
        whole(1),
        &InOrder,
        |grid: &mut Grid, report: Report<MapCell>| {
            // The probe applies each report by adding 1 to the number of the cell that the change
            // names.
            reports_named.push(report.cell);
            let changed = report.change;
            let index = grid
                .index(changed.column().get(), changed.row().get())
                .unwrap();
            grid.first[index] = grid.first[index].plus(Whole::ONE);
        },
    );
    // Each report names the cell that its job was going through.
    let expected_named: Vec<MapCell> = (0..2 * size - 1).map(|column| cell(column, 0)).collect();
    assert_eq!(reports_named, expected_named);
    for (column, name) in [
        (0, "value_of_first_cell_of_region_0"),
        (1, "value_of_second_cell_of_region_0"),
        (size, "value_of_first_cell_of_region_1"),
    ] {
        assert_eq!(
            i128::from(grid.first_at(column, 0).get()),
            expected_number(99, name),
            "{name}"
        );
    }
    let cells_with_1 = grid
        .first
        .iter()
        .filter(|value| **value == Whole::ONE)
        .count();
    assert_eq!(cells_with_1 as i128, expected_number(99, "cells_with_1"));
}
