//! Cases 67 and 69 of `F1-numbers-time-jobs.md`: jobs read the state from before their start
//! (F-JOBS.003), and the state is the same with a thread count of 1 and of 16 (F-JOBS.001,
//! F-JOBS.005). One more test runs the jobs in every order that a runner can choose.

use sim::jobs::{JobRunner, OneThread};

use crate::common::{
    FIRST_MAP_HEIGHT, FIRST_MAP_WIDTH, Grid, InOrder, NoJob, Reversed, Threads, Twice,
    add_neighbours_once, region_size,
};
use crate::support::expected_number;

// Rule: F-JOBS.003
// Case 67 of F1-numbers-time-jobs.md.
#[test]
fn jobs_read_the_state_from_before_their_start() {
    let size = region_size() as usize;
    let mut grid = Grid::of_case_67();
    // One thread, one job after the other: the job of region 1 starts after the job of region 0
    // has ended and still reads the numbers of region 0 from before the start.
    let reports = add_neighbours_once(&mut grid, &InOrder);
    assert_eq!(reports, 0);
    assert_eq!(
        i128::from(grid.first[size - 2].get()),
        expected_number(67, "value_of_cell_before_last_of_region_0")
    );
    assert_eq!(
        i128::from(grid.first[size - 1].get()),
        expected_number(67, "value_of_last_cell_of_region_0")
    );
    assert_eq!(
        i128::from(grid.first[size].get()),
        expected_number(67, "value_of_first_cell_of_region_1")
    );
    assert_eq!(
        i128::from(grid.first[size + 1].get()),
        expected_number(67, "value_of_second_cell_of_region_1")
    );
    // Every cell was written once, by the job of its own region.
    assert_eq!(grid.writers.len(), grid.first.len());
    assert_eq!(
        grid.cells_written_outside_own_region() as i128,
        expected_number(67, "cells_written_outside_own_region")
    );
}

/// The state values after each of `count` evaluations of the probe of case 67 with `runner`, on
/// the first map of case 63 with every cell holding its column number plus its row number.
fn evaluations(runner: &dyn JobRunner, count: usize) -> Vec<Grid> {
    let mut grid = Grid::new(FIRST_MAP_WIDTH, FIRST_MAP_HEIGHT, |column, row| {
        column + row
    });
    let mut states = Vec::new();
    for _ in 0..count {
        add_neighbours_once(&mut grid, runner);
        states.push(grid.clone());
    }
    states
}

/// The count of state values that differ between two runs, after every evaluation.
fn state_differences(one: &[Grid], other: &[Grid]) -> usize {
    assert_eq!(one.len(), other.len());
    one.iter()
        .zip(other)
        .map(|(first_run, second_run)| {
            let differing = |a: &[_], b: &[_]| a.iter().zip(b).filter(|(x, y)| x != y).count();
            differing(&first_run.first, &second_run.first)
                + differing(&first_run.second, &second_run.second)
        })
        .sum()
}

// The test also compares the order in which the values became state values at the merges.
// Rule: F-JOBS.001, F-JOBS.005, F-JOBS.004
// Case 69 of F1-numbers-time-jobs.md.
#[test]
fn the_same_state_with_a_thread_count_of_1_and_of_16() {
    let with_one_thread = evaluations(&Threads(1), 10);
    let with_sixteen_threads = evaluations(&Threads(16), 10);
    assert_eq!(
        state_differences(&with_one_thread, &with_sixteen_threads) as i128,
        expected_number(69, "state_differences")
    );
    // The values became state values in the same order, each written by the job of its own
    // region.
    let last = with_one_thread.len() - 1;
    assert_eq!(
        with_one_thread[last].writers,
        with_sixteen_threads[last].writers
    );
    assert_eq!(
        with_sixteen_threads[last].cells_written_outside_own_region(),
        0
    );
    // The evaluations changed the state, so that a difference could show.
    assert_ne!(with_one_thread[0].first, with_one_thread[1].first);
}

// The runner chooses the thread count and the order in which the jobs start; it may leave a job
// to the parallel rule, which runs it after the runner has returned, and a job that has ended
// does nothing when it is run again. The state after the merge is the same in every case.
// Rule: F-JOBS.005
#[test]
fn the_state_is_the_same_for_every_thread_count_and_every_order() {
    let reference = evaluations(&OneThread, 3);
    let runners: [(&str, &dyn JobRunner); 6] = [
        ("in order", &InOrder),
        ("reversed", &Reversed),
        ("3 threads", &Threads(3)),
        ("16 threads", &Threads(16)),
        ("no job", &NoJob),
        ("twice", &Twice),
    ];
    for (name, runner) in runners {
        let states = evaluations(runner, 3);
        assert_eq!(state_differences(&reference, &states), 0, "{name}");
    }
}
