//! The probe file against which case 99 of `F1-numbers-time-jobs.md` compares its second probe:
//! the same parallel rule, whose job writes the number of the cell that it is going through and
//! makes the change of the east neighbouring cell a report (F-JOBS.003, F-JOBS.007). The test
//! `a_job_that_writes_another_cell_is_not_built` of `crates/sim/tests/jobs` gives this file to a
//! test build of the library (A-CI.006) as the probe file `write_own_cell`; the build produces
//! the library. Task HX-15.

use alloc::vec::Vec;

use crate::jobs::{CellWork, MapCell, OneThread, ParallelRule, Report};
use crate::num::Whole;
use crate::tick::Pass;

/// A map of one row of whole numbers.
pub struct Row {
    pub cells: Vec<Whole>,
}

fn store(row: &mut Row, cell: MapCell, value: Whole) {
    row.cells[cell.column().get() as usize] = value;
}

/// The work of a cell: it writes the number of its own cell, and reports the number for the east
/// neighbouring cell.
fn write_own_report_east(row: &Row, work: &mut CellWork<'_, Whole, MapCell>) {
    let own = row.cells[work.cell().column().get() as usize];
    work.write(own);
    let east = MapCell::new(work.cell().column().plus(Whole::ONE), work.cell().row());
    work.report(east);
}

const WRITE_OWN_REPORT_EAST: ParallelRule<Row, Whole, MapCell> =
    ParallelRule::new(write_own_report_east, store);

/// A rule of `step_water` whose reports add 1 to the number of the cell that they change, if the
/// map has that cell.
pub fn write_own_and_report(pass: &mut Pass<'_, Row, ()>) {
    let width = Whole::new(pass.world.cells.len() as i64);
    WRITE_OWN_REPORT_EAST.evaluate(
        pass,
        width,
        Whole::ONE,
        &OneThread,
        |pass, report: Report<MapCell>| {
            let column = report.change.column().get();
            if let Some(number) = pass.world.cells.get_mut(column as usize) {
                *number = number.plus(Whole::ONE);
            }
        },
    );
}
