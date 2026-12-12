//! Cases 67 and 69 of `F1-numbers-time-jobs.md`: jobs read the state from before their start and
//! the neighbouring cells across the bounds of the regions (F-JOBS.003), and the state is the same with a thread count of 1 and of 16 (F-JOBS.001,
//! F-JOBS.005). One more test runs the jobs in every order that a runner can choose.

use sim::jobs::{JobRunner, OneThread};

use crate::common::{
    FIRST_MAP_HEIGHT, FIRST_MAP_WIDTH, Grid, InOrder, NoJob, Reversed, Threads, Twice,
    add_neighbours_once, case_67_cells, cell, region_size,
};
use crate::support::expected_number;

// The case also names F-JOBS.002, the region number of each cell that it reads.
// Rule: F-JOBS.003, F-JOBS.002
// Case 67 of F1-numbers-time-jobs.md.
#[test]
fn jobs_read_the_state_from_before_their_start_and_the_neighbouring_cells_across_the_bounds() {
    let size = region_size();
    let mut grid = Grid::of_case_67();
    let regions = grid.regions();
    assert_eq!(regions.count().get(), 4);
    // One thread, the jobs one after the other in ascending region number: a job that starts
    // after another has ended still reads the numbers of that region from before the start.
    let reports = add_neighbours_once(&mut grid, &InOrder);
    assert_eq!(reports, 0);
    for (letter, (column, row), _) in case_67_cells(size) {
        assert_eq!(
            i128::from(grid.first_at(column, row).get()),
            expected_number(67, &format!("value_of_{letter}")),
            "value_of_{letter}"
        );
    }
    // The case states the region numbers of the cells A, D, K and H.
    for letter in ['a', 'd', 'k', 'h'] {
        let (_, (column, row), _) = case_67_cells(size)
            .into_iter()
            .find(|(found, _, _)| *found == letter)
            .unwrap();
        let name = format!("region_of_{letter}");
        assert_eq!(
            i128::from(regions.region_of(cell(column, row)).get()),
            expected_number(67, &name),
            "{name}"
        );
    }
    // Every cell was written once, by the job of its own region, for the cell that the job was
    // going through.
    assert_eq!(grid.writers.len(), grid.first.len());
    assert_eq!(grid.cells_written_outside_own_region(), 0);
    assert_eq!(
        grid.other_cells_written as i128,
        expected_number(67, "cells_written_other_than_the_cell_gone_through")
    );
}

/// The state values after each of `count` evaluations of the neighbour probe with `runner`, on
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
