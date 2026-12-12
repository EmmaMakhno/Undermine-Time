//! What the tests of the parallel jobs share: the test parameter file, the maps of the cases of
//! `F-JOBS`, a world of cells, the neighbour probe of section 9 of `F1-numbers-time-jobs.md`, and
//! the runners through which a test plays the embedding program
//! (F-JOBS.005): one thread, real threads that take the jobs from a shared queue, the jobs in
//! descending region number, no job at all, and every job twice.

use std::cell::Cell;
use std::sync::Mutex;
use std::thread;

use sim::jobs::{CellWork, Job, JobRunner, MapCell, ParallelRule, Regions};
use sim::num::Whole;
use sim::tick::{RandomState, RuleId, TickLoop, TickParameterTexts, TickParameters, TickValues};

/// The count of cells of the first map of case 63 (line "Start:" of the case): a map of 100 cells
/// and 70 rows, every row full. Cases 64 to 66 and 69 use the same map.
pub const FIRST_MAP_WIDTH: i64 = 100;

/// The count of rows of the first map of case 63.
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

/// The regions of a map of `width` cells and `height` rows, every row full (F-JOBS.001;
/// `F1-numbers-time-jobs.md`, section 9: `terrain.map_width` = `width`, `terrain.map_height` =
/// `height` and `terrain.short_odd_rows` = false).
pub fn regions(width: i64, height: i64) -> Regions {
    Regions::new(whole(width), whole(height), &test_parameters())
}

/// The regions of a map of `width` cells and `height` rows whose odd rows are one cell shorter
/// (F-JOBS.001; `F1-numbers-time-jobs.md`, section 9: `terrain.short_odd_rows` = true).
///
/// The code before task `HX-16` has no way to name `terrain.short_odd_rows` (W-TERRAIN.024):
/// `Regions::new` reads the width and the height of the map alone. This function is the one place
/// at which the tests give the code a map whose odd rows are one cell shorter; until `HX-16` adds
/// the value to the division of the map, it divides the map as if every row were full, and the
/// tests that use it fail where a region would hold the pair (`width` − 1, y) of an odd row y,
/// which is a cell outside the map (W-TERRAIN.019). `HX-16` makes this function hand the value to
/// the code.
pub fn regions_with_shorter_odd_rows(width: i64, height: i64) -> Regions {
    Regions::new(whole(width), whole(height), &test_parameters())
}

/// True if the map of `width` cells and `height` rows has the cell (`column`, `row`): the cells
/// that W-TERRAIN.005 creates, with the odd rows one cell shorter if `short_odd_rows` is true
/// (`F1-numbers-time-jobs.md`, section 9).
pub fn map_has_cell(width: i64, height: i64, short_odd_rows: bool, column: i64, row: i64) -> bool {
    let row_width = if short_odd_rows && row % 2 == 1 {
        width - 1
    } else {
        width
    };
    (0..height).contains(&row) && (0..row_width).contains(&column)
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

/// A map of cells, every row full. Each cell holds two whole numbers, `first` and `second`, in
/// ascending row number and, within one row, in ascending column number. `writers` records, for
/// every value that became a state value at a merge (F-JOBS.004), its cell and the place of the
/// job that wrote it, in the order in which the values became state values.
/// `other_cells_written` counts the values that a job wrote for a cell other than the cell that it
/// was going through when it wrote them.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Grid {
    pub width: i64,
    pub height: i64,
    pub first: Vec<Whole>,
    pub second: Vec<Whole>,
    pub writers: Vec<(MapCell, Option<usize>)>,
    pub other_cells_written: usize,
}

impl Grid {
    /// A map of `width` cells and `height` rows, every row full, whose `first` number of the cell with the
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
            other_cells_written: 0,
        }
    }

    /// The map of case 67: a map of 2 S cells and 2 S rows, every row full, where S is
    /// `sim.job.region_size`, so that it has the regions 0, 1, 2 and 3. Every cell holds the
    /// whole number 0, except the cells A, B, C and K of [`case_67_cells`].
    pub fn of_case_67() -> Grid {
        let size = region_size();
        Grid::new(2 * size, 2 * size, |column, row| {
            case_67_cells(size)
                .iter()
                .find(|(_, at, _)| *at == (column, row))
                .map_or(0, |(_, _, value)| *value)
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

    /// The neighbouring cells of the cell (`column`, `row`) that the map has, in the order of
    /// W-TERRAIN.021 (`F1-numbers-time-jobs.md`, section 9): (x + 1, y), (x − 1, y), and then,
    /// for an even y, (x, y − 1), (x − 1, y − 1), (x, y + 1), (x − 1, y + 1), and for an odd y,
    /// (x + 1, y − 1), (x, y − 1), (x + 1, y + 1), (x, y + 1). Every odd row is shifted half a
    /// cell to the right (W-TERRAIN.020).
    pub fn neighbouring_cells(&self, column: i64, row: i64) -> Vec<(i64, i64)> {
        let (x, y) = (column, row);
        let pairs = if y % 2 == 0 {
            [
                (x + 1, y),
                (x - 1, y),
                (x, y - 1),
                (x - 1, y - 1),
                (x, y + 1),
                (x - 1, y + 1),
            ]
        } else {
            [
                (x + 1, y),
                (x - 1, y),
                (x + 1, y - 1),
                (x, y - 1),
                (x + 1, y + 1),
                (x, y + 1),
            ]
        };
        pairs
            .into_iter()
            .filter(|&(x, y)| self.index(x, y).is_some())
            .collect()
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

/// The cells of the map of case 67 that the case names, with the region size `size` (S): the
/// letter of the cell, its column number and row number, and the whole number that it holds
/// before the probe (0 for the cells that the case reads only after the probe).
pub fn case_67_cells(size: i64) -> [(char, (i64, i64), i64); 8] {
    [
        ('a', (size, size - 2), 1),
        ('b', (size - 1, size + 1), 2),
        ('c', (size - 1, size - 2), 4),
        ('k', (size, size), 8),
        ('d', (size - 1, size - 3), 0),
        ('e', (size + 1, size - 3), 0),
        ('f', (size - 1, size - 1), 0),
        ('h', (size - 2, size), 0),
    ]
}

/// A value that a job of the neighbour probe writes: the new `first` number of the cell, the
/// place of the job that wrote it, and the cell that the job was going through when it wrote it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Written {
    pub value: Whole,
    pub job: Option<usize>,
    pub gone_through: MapCell,
}

/// The work of the neighbour probe (`F1-numbers-time-jobs.md`, section 9) for one cell: the
/// number of the cell plus the numbers of its neighbouring cells, all read as they were before
/// the probe started (F-JOBS.003), the neighbouring cells in another region included.
pub fn add_neighbours(grid: &Grid, work: &mut CellWork<'_, Written, ()>) {
    let (column, row) = (work.cell().column().get(), work.cell().row().get());
    let value = grid
        .neighbouring_cells(column, row)
        .into_iter()
        .fold(grid.first_at(column, row), |sum, (x, y)| {
            sum.plus(grid.first_at(x, y))
        });
    work.write(Written {
        value,
        job: running_job(),
        gone_through: work.cell(),
    });
}

/// Makes a value of the neighbour probe a state value at the merge, and counts it if the cell for
/// which it became a state value is not the cell that its job was going through.
pub fn store_first(grid: &mut Grid, cell: MapCell, written: Written) {
    let index = grid
        .index(cell.column().get(), cell.row().get())
        .expect("a job writes only cells of the map");
    grid.first[index] = written.value;
    grid.writers.push((cell, written.job));
    if cell != written.gone_through {
        grid.other_cells_written += 1;
    }
}

/// The neighbour probe: it sets every cell to its own number plus the numbers of its neighbouring
/// cells. It makes no report.
pub const ADD_NEIGHBOURS: ParallelRule<Grid, Written, ()> =
    ParallelRule::new(add_neighbours, store_first);

/// Evaluates the neighbour probe once on `grid` with `runner`, outside a tick, with the test
/// parameter file; returns the count of reports that the rule applied.
pub fn add_neighbours_once(grid: &mut Grid, runner: &dyn JobRunner) -> usize {
    let (width, height) = (whole(grid.width), whole(grid.height));
    let mut applied = 0;
    ADD_NEIGHBOURS.run(grid, &test_parameters(), width, height, runner, |_, _| {
        applied += 1
    });
    applied
}
