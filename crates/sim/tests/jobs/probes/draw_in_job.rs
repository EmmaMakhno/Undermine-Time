//! The second probe of case 70 of `F1-numbers-time-jobs.md`: a parallel rule whose job makes a
//! draw of F-TICK.025. The test `a_job_that_draws_is_not_built` of `crates/sim/tests/jobs`
//! gives this file to a test build of the library (A-CI.006) as the probe file `draw_in_job`.
//!
//! A job receives the world for reading and the work of the cell that it is going through, and
//! nothing else (F-JOBS.006). It can draw neither through the pass of the rule that divides its
//! work, because the work of a cell is a function that captures nothing, nor through the work of
//! its cell, which offers no draw. The build fails and produces no program. Task PP1-11.

use alloc::vec::Vec;

use crate::jobs::{CellWork, MapCell, OneThread, ParallelRule};
use crate::num::Whole;
use crate::tick::Pass;

/// The map of case 67: one row of whole numbers.
pub struct Row {
    pub cells: Vec<Whole>,
}

fn store(row: &mut Row, cell: MapCell, value: Whole) {
    row.cells[cell.column().get() as usize] = value;
}

/// A rule of `step_water` whose job draws a number below the width of the map for each cell of
/// its region, through the pass of the rule.
pub fn draw_through_the_pass(pass: &mut Pass<'_, Row, ()>) {
    let width = Whole::new(pass.world.cells.len() as i64);
    let rule = ParallelRule::new(
        |_: &Row, work: &mut CellWork<'_, Whole, ()>| {
            let number = pass.draw_below(width);
            work.write(number);
        },
        store,
    );
    rule.evaluate(pass, width, Whole::ONE, &OneThread, |_, _| {});
}

/// The work of a cell that draws through the work of its cell.
pub fn draw_through_the_cell(row: &Row, work: &mut CellWork<'_, Whole, ()>) {
    let width = Whole::new(row.cells.len() as i64);
    let number = work.draw_below(width);
    work.write(number);
}
