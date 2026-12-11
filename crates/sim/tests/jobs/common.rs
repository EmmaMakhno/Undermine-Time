//! What the tests of the parallel jobs share: the test parameter file, a world of cells, the
//! parallel probe of case 67, and the runners through which a test plays the embedding program
//! (F-JOBS.005): one thread, real threads that take the jobs from a shared queue, the jobs in
//! descending region number, no job at all, and every job twice.

use std::cell::Cell;
use std::sync::Mutex;
use std::thread;

use sim::jobs::{CellWork, Job, JobRunner, MapCell, ParallelRule, Regions};
use sim::num::Whole;
use sim::tick::{RandomState, RuleId, TickLoop, TickParameterTexts, TickParameters, TickValues};

/// The width of the first map of case 63, in cells (line "Start:" of the case). Cases 64 to 66
/// and 69 use the same map.
pub const FIRST_MAP_WIDTH: i64 = 100;

/// The height of the first map of case 63, in cells.
pub const FIRST_MAP_HEIGHT: i64 = 70;

/// The texts of a test parameter file (`F1-numbers-time-jobs.md`, section 9): `params.toml` with
/// `sim.slow_update.interval` 4 ticks and `soil.slide.tick_count_max` 500 soil slides per update.
/// No case of `F-JOBS` names an entry, so `sim.job.region_size` has the value of `params.toml`.
pub fn test_parameters() -> TickParameters {
    parameters_with_slide_limit(b"500")
}

/// The test parameter file of [`test_parameters`] with the text `slide_limit` for
/// `soil.slide.tick_count_max`.
pub fn parameters_with_slide_limit(slide_limit: &'static [u8]) -> TickParameters {
    TickParameters::read(&TickParameterTexts {
        slow_update_interval: b"4",
        slide_tick_count_max: slide_limit,
        ..TickParameterTexts::BASE
    })
    .unwrap()
}

/// `sim.job.region_size` of the test parameter file.
pub fn region_size() -> i64 {
    test_parameters().region_size().get()
}

pub fn whole(value: i64) -> Whole {
    Whole::new(value)
}

pub fn cell(column: i64, row: i64) -> MapCell {
    MapCell::new(whole(column), whole(row))
}

pub fn id(text: &'static str) -> RuleId {
    RuleId::of_text(text)
}

/// The regions of a map `width` cells wide and `height` cells high (F-JOBS.001).
pub fn regions(width: i64, height: i64) -> Regions {
    Regions::new(whole(width), whole(height), &test_parameters())
}

/// A tick loop of `players` players with the test parameter file, whose `sim.tick` is `tick` and
/// whose `random.state` is `random`.
pub fn tick_loop_at<C>(players: i64, tick: i64, random: u64) -> TickLoop<C> {
    tick_loop_with(test_parameters(), players, tick, random)
}

/// A tick loop as [`tick_loop_at`] with the parameters `parameters`.
pub fn tick_loop_with<C>(
    parameters: TickParameters,
    players: i64,
    tick: i64,
    random: u64,
) -> TickLoop<C> {
    let state = RandomState::of_value(random).unwrap();
    let mut tick_loop = TickLoop::new(parameters, whole(players), state);
    tick_loop.restore(TickValues {
        tick: whole(tick),
        random: state,
    });
    tick_loop
}

// The job that a test runner is running on the present thread: its place in the list of jobs,
// which F-JOBS.005 orders by ascending region number. A probe reads it to record which job wrote
// a value; no rule of the simulation can read it.
thread_local! {
    static RUNNING_JOB: Cell<Option<usize>> = const { Cell::new(None) };
}

/// The place of the job that the present thread is running, if a test runner started it.
pub fn running_job() -> Option<usize> {
    RUNNING_JOB.with(Cell::get)
}

/// Runs `job`, the job at the place `place` of the list, on the present thread.
fn run_marked(place: usize, job: &mut dyn Job) {
    RUNNING_JOB.with(|running| running.set(Some(place)));
    job.run();
    RUNNING_JOB.with(|running| running.set(None));
}

/// One thread: the jobs one after another in ascending region number.
pub struct InOrder;

impl JobRunner for InOrder {
    fn run_jobs(&self, jobs: &mut [&mut dyn Job]) {
        for (place, job) in jobs.iter_mut().enumerate() {
            run_marked(place, *job);
        }
    }
}

/// One thread: the jobs one after another in descending region number, so that the job of the
/// highest region number starts first.
pub struct Reversed;

impl JobRunner for Reversed {
    fn run_jobs(&self, jobs: &mut [&mut dyn Job]) {
        for (place, job) in jobs.iter_mut().enumerate().rev() {
            run_marked(place, *job);
        }
    }
}

/// A thread count: the runner starts that many threads of the operating system, and each thread
/// takes the next job that no thread has taken from a shared queue until none is left. Which
/// thread runs which job, and the order in which the jobs start and end, change from one run to
/// the next.
pub struct Threads(pub usize);

impl JobRunner for Threads {
    fn run_jobs(&self, jobs: &mut [&mut dyn Job]) {
        let queue = Mutex::new(jobs.iter_mut().enumerate());
        thread::scope(|scope| {
            for _ in 0..self.0 {
                scope.spawn(|| {
                    loop {
                        let next = queue.lock().unwrap().next();
                        match next {
                            Some((place, job)) => run_marked(place, *job),
                            None => break,
                        }
                    }
                });
            }
        });
    }
}

/// A runner that runs no job: the parallel rule runs every job after the runner has returned.
pub struct NoJob;

impl JobRunner for NoJob {
    fn run_jobs(&self, _jobs: &mut [&mut dyn Job]) {}
}

/// A runner that runs every job twice, on two threads at different times.
pub struct Twice;

impl JobRunner for Twice {
    fn run_jobs(&self, jobs: &mut [&mut dyn Job]) {
        Threads(2).run_jobs(jobs);
        InOrder.run_jobs(jobs);
    }
}

/// A map of cells. Each cell holds two whole numbers, `first` and `second`, in ascending row
/// number and, within one row, in ascending column number. `writers` records, for every value
/// that became a state value at a merge (F-JOBS.004), its cell and the place of the job that
/// wrote it, in the order in which the values became state values.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Grid {
    pub width: i64,
    pub height: i64,
    pub first: Vec<Whole>,
    pub second: Vec<Whole>,
    pub writers: Vec<(MapCell, Option<usize>)>,
}

impl Grid {
    /// A map `width` cells wide and `height` cells high whose `first` number of the cell with the
    /// column number x and the row number y is `value(x, y)`, and whose `second` numbers are 0.
    pub fn new(width: i64, height: i64, value: impl Fn(i64, i64) -> i64) -> Grid {
        let mut first = Vec::new();
        for row in 0..height {
            for column in 0..width {
                first.push(whole(value(column, row)));
            }
        }
        Grid {
            width,
            height,
            second: vec![Whole::ZERO; first.len()],
            first,
            writers: Vec::new(),
        }
    }

    /// The map of case 67: one row whose width is 2 times `sim.job.region_size`, so that it has
    /// two regions. The last cell of region 0 holds 1, the first cell of region 1 holds 2, every
    /// other cell holds 0.
    pub fn of_case_67() -> Grid {
        let size = region_size();
        Grid::new(2 * size, 1, |column, _| {
            if column == size - 1 {
                1
            } else if column == size {
                2
            } else {
                0
            }
        })
    }

    /// The place of the cell in the lists of numbers; `None` for a cell outside the map.
    pub fn index(&self, column: i64, row: i64) -> Option<usize> {
        let inside = (0..self.width).contains(&column) && (0..self.height).contains(&row);
        inside.then(|| (row * self.width + column) as usize)
    }

    /// The `first` number of the cell with the column number x and the row number y; 0 for a cell
    /// outside the map.
    pub fn first_at(&self, column: i64, row: i64) -> Whole {
        self.index(column, row)
            .map_or(Whole::ZERO, |index| self.first[index])
    }

    /// The regions of the map (F-JOBS.001).
    pub fn regions(&self) -> Regions {
        regions(self.width, self.height)
    }

    /// The count of values that a job wrote for a cell outside its own region: a cell whose
    /// region number (F-JOBS.002) differs from the place of the job in the list of jobs, which
    /// is the region number of the job (F-JOBS.005), or a value whose job is unknown.
    pub fn cells_written_outside_own_region(&self) -> usize {
        let regions = self.regions();
        self.writers
            .iter()
            .filter(|(cell, job)| {
                job.map(|place| place as i64) != Some(regions.region_of(*cell).get())
            })
            .count()
    }
}

/// A value that a job of the probe of case 67 writes: the new `first` number of the cell, and
/// the place of the job that wrote it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Written {
    pub value: Whole,
    pub job: Option<usize>,
}

/// The work of the probe of case 67 for one cell: the cell's own number plus the numbers of its
/// left and right neighbours in the row, read as they were when the first job started.
pub fn add_neighbours(grid: &Grid, work: &mut CellWork<'_, Written, ()>) {
    let (column, row) = (work.cell().column().get(), work.cell().row().get());
    let value = grid
        .first_at(column, row)
        .plus(grid.first_at(column - 1, row))
        .plus(grid.first_at(column + 1, row));
    work.write(Written {
        value,
        job: running_job(),
    });
}

/// Makes a value of the probe of case 67 a state value at the merge.
pub fn store_first(grid: &mut Grid, cell: MapCell, written: Written) {
    let index = grid
        .index(cell.column().get(), cell.row().get())
        .expect("a job writes only cells of the map");
    grid.first[index] = written.value;
    grid.writers.push((cell, written.job));
}

/// The parallel probe of case 67: it sets every cell to its own number plus the numbers of its
/// left and right neighbours in the row. It makes no report.
pub const ADD_NEIGHBOURS: ParallelRule<Grid, Written, ()> =
    ParallelRule::new(add_neighbours, store_first);

/// Evaluates the probe of case 67 once on `grid` with `runner`, outside a tick, with the test
/// parameter file; returns the count of reports that the rule applied.
pub fn add_neighbours_once(grid: &mut Grid, runner: &dyn JobRunner) -> usize {
    let (width, height) = (whole(grid.width), whole(grid.height));
    let mut applied = 0;
    ADD_NEIGHBOURS.run(grid, &test_parameters(), width, height, runner, |_, _| {
        applied += 1
    });
    applied
}
