//! The second probe of case 99 of `F1-numbers-time-jobs.md`: a parallel rule whose job writes the
//! number of the cell (x + 1, 0), the east neighbouring cell of the cell (x, 0) that it is going
//! through. The test `a_job_that_writes_another_cell_is_not_built` of `crates/sim/tests/jobs`
//! gives this file to a test build of the library (A-CI.006) as the probe file
//! `write_other_cell`.
//!
//! A job writes only values of the cell that it is going through (F-JOBS.003). It receives the
//! world for reading and the work of its cell, which writes for that cell alone. It can write the
//! east cell neither through the work of its cell, which offers no write of another cell, nor
//! through the world, which it can only read. The build fails and produces no program. Task
//! HX-15.

use alloc::vec::Vec;

use crate::jobs::{CellWork, MapCell};
use crate::num::Whole;

/// A map of one row of whole numbers.
pub struct Row {
    pub cells: Vec<Whole>,
}

/// The east neighbouring cell of the cell that the job is going through.
fn east_of(cell: MapCell) -> MapCell {
    MapCell::new(cell.column().plus(Whole::ONE), cell.row())
}

/// The work of a cell that writes the number of the east cell through the work of its cell.
pub fn write_east_through_the_cell(row: &Row, work: &mut CellWork<'_, Whole, ()>) {
    let own = row.cells[work.cell().column().get() as usize];
    let east = east_of(work.cell());
    work.write_cell(east, own);
}

/// The work of a cell that writes the number of the east cell into the world that it reads.
pub fn write_east_through_the_world(row: &Row, work: &mut CellWork<'_, Whole, ()>) {
    let own = row.cells[work.cell().column().get() as usize];
    let east = east_of(work.cell());
    row.cells[east.column().get() as usize] = own;
}
