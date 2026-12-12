//! Parallel rules in a tick: cases 95, 70 and 72 of `F1-numbers-time-jobs.md`. A job reads what an
//! earlier step of the same tick changed (F-JOBS.003); a job makes no draw (F-JOBS.006); and two
//! runs of the same match with the neighbour probe of case 67 have the same state after every
//! tick, with 1 thread and with 16 (F-TICK.031, F-JOBS.005). One more test: a job reads the parameters of its
//! rule (F-JOBS.003).

use sim::jobs::{CellWork, JobRunner, MapCell, OneThread, ParallelRule};
use sim::num::Whole;
use sim::tick::{Arrival, Pass, Rule, Schedule, Step, StoredCommand, TickLoop};

use crate::common::{
    Grid, Threads, Written, add_neighbours, id, parameters_with_slide_limit, store_first,
    test_parameters, tick_loop_at, tick_loop_with, whole,
};
use crate::support::expected_number;

/// A world of cells for the probes of a tick, with the thread count on which the embedding
/// program runs the jobs, and the numbers that the probes drew and the commands that they
/// applied.
#[derive(Clone, PartialEq, Eq, Debug)]
struct TickWorld {
    grid: Grid,
    threads: usize,
    drawn: Vec<Whole>,
    applied: Vec<(Whole, Whole, Whole)>,
}

impl TickWorld {
    fn new(grid: Grid, threads: usize) -> TickWorld {
        TickWorld {
            grid,
            threads,
            drawn: Vec::new(),
            applied: Vec::new(),
        }
    }
}

/// The runner of the embedding program: one thread of the library for a thread count of 1, and
/// threads of the operating system otherwise.
fn runner_of(threads: usize) -> Box<dyn JobRunner> {
    if threads == 1 {
        Box::new(OneThread)
    } else {
        Box::new(Threads(threads))
    }
}

fn add_neighbours_in_match(world: &TickWorld, work: &mut CellWork<'_, Written, ()>) {
    add_neighbours(&world.grid, work);
}

fn store_first_in_match(world: &mut TickWorld, cell: MapCell, written: Written) {
    store_first(&mut world.grid, cell, written);
}

/// The neighbour probe of case 67 on the map of a [`TickWorld`].
const ADD_NEIGHBOURS_IN_MATCH: ParallelRule<TickWorld, Written, ()> =
    ParallelRule::new(add_neighbours_in_match, store_first_in_match);

/// The neighbour probe of case 67 as a rule of `step_water`: every cell becomes its own number
/// plus the numbers of its neighbouring cells. It makes no report.
fn add_neighbours_in_step(pass: &mut Pass<'_, TickWorld, ()>) {
    let runner = runner_of(pass.world.threads);
    let (width, height) = (whole(pass.world.grid.width), whole(pass.world.grid.height));
    ADD_NEIGHBOURS_IN_MATCH.evaluate(pass, width, height, runner.as_ref(), |_, _| {
        unreachable!("the neighbour probe makes no report")
    });
}

/// The work of the parallel probe of case 95 for one cell: the first number of the cell, read as
/// it was when the first job started, is written as the second number of the cell.
fn copy_first_to_second(grid: &Grid, work: &mut CellWork<'_, Whole, ()>) {
    let (column, row) = (work.cell().column().get(), work.cell().row().get());
    work.write(grid.first_at(column, row));
}

fn store_second(grid: &mut Grid, cell: MapCell, value: Whole) {
    let index = grid.index(cell.column().get(), cell.row().get()).unwrap();
    grid.second[index] = value;
}

/// The parallel probe of case 95: it copies the first number of each cell into the second number
/// of the same cell.
const COPY_FIRST_TO_SECOND: ParallelRule<Grid, Whole, ()> =
    ParallelRule::new(copy_first_to_second, store_second);

/// The parallel probe of case 95 as a rule of `step_water`, whose jobs run on two threads. The
/// world of case 95 is the map of case 67 alone.
fn copy_in_step(pass: &mut Pass<'_, Grid, ()>) {
    let (width, height) = (whole(pass.world.width), whole(pass.world.height));
    COPY_FIRST_TO_SECOND.evaluate(pass, width, height, &Threads(2), |_, _| {});
}

/// The probe of case 95 in `step_work`: it adds 5 to the cell (0, 0), the first cell of region 0.
fn add_five_in_step(pass: &mut Pass<'_, Grid, ()>) {
    let index = pass.world.index(0, 0).unwrap();
    pass.world.first[index] = pass.world.first[index].plus(whole(5));
}

// Rule: F-JOBS.003
// Case 95 of F1-numbers-time-jobs.md.
#[test]
fn a_job_reads_what_an_earlier_step_of_the_same_tick_changed() {
    let mut grid = Grid::of_case_67();
    grid.first.iter_mut().for_each(|value| *value = Whole::ZERO);
    let schedule = Schedule::new(vec![
        Rule::in_step(id("F-JOBS.003"), Step::Water, copy_in_step).as_probe(),
        Rule::in_step(id("F-TICK.013"), Step::Work, add_five_in_step).as_probe(),
    ])
    .unwrap();
    let mut tick_loop = tick_loop_at::<()>(1, 0, 1234567);
    tick_loop.compute_tick(&schedule, &mut grid);
    // The first cell of region 0 is the cell (0, 0).
    assert_eq!(
        grid.regions().region_of(MapCell::new(whole(0), whole(0))),
        whole(0)
    );
    assert_eq!(
        i128::from(grid.second[grid.index(0, 0).unwrap()].get()),
        expected_number(95, "value_read_by_job")
    );
}

/// The work of a parallel probe for one cell: the limit of soil slides of the parameters that the
/// job received is written as the second number of the cell.
fn write_slide_limit(_: &Grid, work: &mut CellWork<'_, Whole, ()>) {
    let limit = work.parameters().slide_tick_count_max();
    work.write(limit);
}

/// The parallel probe that writes the limit of soil slides into every cell.
const WRITE_SLIDE_LIMIT: ParallelRule<Grid, Whole, ()> =
    ParallelRule::new(write_slide_limit, store_second);

/// The probe that writes the limit of soil slides, as a rule of `step_water` whose jobs run on
/// two threads.
fn write_slide_limit_in_step(pass: &mut Pass<'_, Grid, ()>) {
    let (width, height) = (whole(pass.world.width), whole(pass.world.height));
    WRITE_SLIDE_LIMIT.evaluate(pass, width, height, &Threads(2), |_, _| {});
}

// A job reads the parameters that its rule receives when it is evaluated (F-STATE.003): the value
// that it writes for a cell depends on them (F-JOBS.003). Two tick loops whose parameters differ
// in `soil.slide.tick_count_max` give the jobs of the same probe their own number, in a tick and
// outside one.
// Rule: F-JOBS.003
#[test]
fn a_job_reads_the_parameters_of_its_rule() {
    let base = test_parameters();
    // A second parameter set whose limit of soil slides is 1 above that of the test parameter
    // file.
    let changed_text = (base.slide_tick_count_max().get() + 1).to_string();
    let changed = parameters_with_slide_limit(changed_text.leak().as_bytes());
    assert_ne!(changed.slide_tick_count_max(), base.slide_tick_count_max());
    for parameters in [base, changed] {
        let limit = parameters.slide_tick_count_max();
        // In a tick: the jobs read the parameters of the pass.
        let mut grid = Grid::of_case_67();
        let schedule = Schedule::new(vec![
            Rule::in_step(id("F-JOBS.003"), Step::Water, write_slide_limit_in_step).as_probe(),
        ])
        .unwrap();
        let mut tick_loop = tick_loop_with::<()>(parameters, 1, 0, 1234567);
        tick_loop.compute_tick(&schedule, &mut grid);
        assert!(grid.second.iter().all(|value| *value == limit));
        // Outside a tick: the jobs read the parameters given to the rule.
        let mut grid = Grid::of_case_67();
        let (width, height) = (whole(grid.width), whole(grid.height));
        WRITE_SLIDE_LIMIT.run(&mut grid, &parameters, width, height, &OneThread, |_, _| {});
        assert!(grid.second.iter().all(|value| *value == limit));
    }
}

// Rule: F-JOBS.006, F-TICK.026
// Case 70 of F1-numbers-time-jobs.md.
#[test]
fn a_job_makes_no_draw() {
    // The first probe, evaluated once in a tick. The jobs run on 16 threads; the build of the
    // second probe is the test `a_job_that_draws_is_not_built` of `builds.rs`.
    let mut world = TickWorld::new(Grid::of_case_67(), 16);
    let before = world.grid.clone();
    let schedule = Schedule::new(vec![
        Rule::in_step(id("F-JOBS.003"), Step::Water, add_neighbours_in_step).as_probe(),
    ])
    .unwrap();
    let mut tick_loop = tick_loop_at::<()>(1, 0, 1234567);
    let random_before = tick_loop.random_state();
    tick_loop.compute_tick(&schedule, &mut world);
    // The probe was evaluated: the cells changed.
    assert_ne!(world.grid.first, before.first);
    let random_state_changes = i128::from(tick_loop.random_state() != random_before);
    assert_eq!(
        random_state_changes,
        expected_number(70, "random_state_changes")
    );
}

fn draw_in_match(pass: &mut Pass<'_, TickWorld, ()>) {
    let number = pass.draw_below(whole(1000));
    pass.world.drawn.push(number);
}

fn apply_in_match(pass: &mut Pass<'_, TickWorld, ()>, command: &StoredCommand<()>) {
    let entry = (pass.tick_number(), command.player, command.arrival);
    pass.world.applied.push(entry);
}

fn accept(_: &()) -> bool {
    true
}

/// One run of the match of case 72 with the jobs on `threads` threads: the probes of case 54 (a
/// draw below 1000 in `step_movement` and in `step_combat`), the neighbour probe of case 67 in
/// `step_water`, and a probe that applies the commands of case 47. The state after every tick:
/// the world, `sim.tick`, `random.state` and the count of stored commands.
fn run_match(threads: usize) -> Vec<(TickWorld, i64, u64, usize)> {
    let schedule = Schedule::new(vec![
        Rule::in_step(id("F-TICK.026"), Step::Combat, draw_in_match).as_probe(),
        Rule::in_step(id("F-TICK.025"), Step::Movement, draw_in_match).as_probe(),
        Rule::in_step(id("F-JOBS.003"), Step::Water, add_neighbours_in_step).as_probe(),
        Rule::of_command(id("F-TICK.008"), accept, apply_in_match).as_probe(),
    ])
    .unwrap();
    let mut world = TickWorld::new(Grid::of_case_67(), threads);
    let mut tick_loop: TickLoop<()> = tick_loop_at(3, 6, 1234567);
    for stamp in [7, 8, 9] {
        for (player, arrival) in [(0, 5), (0, 4), (1, 9), (2, 0), (2, 1)] {
            let command = StoredCommand {
                stamp: whole(stamp),
                player: whole(player),
                arrival: whole(arrival),
                content: (),
            };
            tick_loop.receive(Arrival::FromRecording(command)).unwrap();
        }
    }
    let mut states = Vec::new();
    for _ in 0..100 {
        tick_loop.compute_tick(&schedule, &mut world);
        // The thread count, and the record of the jobs that wrote the values, which the runner
        // of the library does not mark, are not part of the state.
        let mut state = world.clone();
        state.threads = 0;
        state.grid.writers.clear();
        states.push((
            state,
            tick_loop.tick().get(),
            tick_loop.random_state().value(),
            tick_loop.stored().len(),
        ));
    }
    states
}

// The case runs the match on the three machines of the determinism test (A-CI.020, task PP1-16).
// This test runs it on one machine, once with 1 thread and once with 16, with the probe of case
// 67 and the probes of cases 54 and 47, without the standard library in the simulation.
// Rule: F-TICK.031, F-JOBS.005
// Case 72 of F1-numbers-time-jobs.md.
#[test]
fn runs_of_the_same_match_with_parallel_jobs_give_the_same_state_after_every_tick() {
    let first = run_match(1);
    let second = run_match(16);
    assert_eq!(first.len(), 100);
    let differences = first
        .iter()
        .zip(&second)
        .filter(|(one, other)| one != other)
        .count();
    assert_eq!(
        differences as i128,
        expected_number(72, "state_differences")
    );
    // The probes were evaluated: two draws in every tick, every stored command applied, and the
    // cells changed by the jobs.
    let (last, _, _, stored) = &first[first.len() - 1];
    assert_eq!(last.drawn.len(), 2 * first.len());
    assert_eq!(last.applied.len(), *stored);
    assert_ne!(first[0].0.grid.first, first[1].0.grid.first);
}
