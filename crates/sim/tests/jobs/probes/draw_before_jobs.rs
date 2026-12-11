//! The probe file against which case 70 of `F1-numbers-time-jobs.md` compares its second probe:
//! the same parallel rule, which draws through its pass before its jobs start, as section 11 of
//! the rule file states for a rule that needs random numbers for parallel work, and whose jobs
//! read the drawn number from the world (F-JOBS.003, F-JOBS.006). The test
//! `a_job_that_draws_is_not_built` of `crates/sim/tests/jobs` gives this file to a test build of
//! the library (A-CI.006) as the probe file `draw_before_jobs`; the build produces the library.
//! Task PP1-11.

use alloc::vec::Vec;

use crate::jobs::{CellWork, MapCell, OneThread, ParallelRule};
use crate::num::Whole;
use crate::tick::Pass;

/// The map of case 67: one row of whole numbers, and the number that the rule drew.
pub struct Row {
    pub cells: Vec<Whole>,
    pub drawn: Whole,
}

fn store(row: &mut Row, cell: MapCell, value: Whole) {
    row.cells[cell.column().get() as usize] = value;
}

/// The work of a cell: its number plus the number that the rule drew.
fn add_drawn(row: &Row, work: &mut CellWork<'_, Whole, ()>) {
    let own = row.cells[work.cell().column().get() as usize];
    work.write(own.plus(row.drawn));
}

const ADD_DRAWN: ParallelRule<Row, Whole, ()> = ParallelRule::new(add_drawn, store);

/// A rule of `step_water` that draws a number below the width of the map, and then divides its
/// work into jobs.
pub fn draw_before_the_jobs(pass: &mut Pass<'_, Row, ()>) {
    let width = Whole::new(pass.world.cells.len() as i64);
    pass.world.drawn = pass.draw_below(width);
    ADD_DRAWN.evaluate(pass, width, Whole::ONE, &OneThread, |_, _| {});
}
