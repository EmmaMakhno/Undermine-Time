//! A parallel rule: the work of its jobs (F-JOBS.003, F-JOBS.006), the reports that they make
//! (F-JOBS.007), the merge of their results in a fixed order (F-JOBS.004), and the evaluation of
//! the rule in a step of a tick.

use alloc::vec::Vec;

use crate::num::Whole;
use crate::tick::{Pass, TickParameters};

use super::regions::{MapCell, MapShape, Region, Regions};
use super::runner::{Job, JobRunner};

/// A report of a job (F-JOBS.007): a change that the job cannot write, because the changed value
/// is not a value of a cell of its own region. It names the cell that the job was going through
/// when it made the report, and the change, whose meaning the parallel rule states.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Report<R> {
    /// The cell that the job was going through.
    pub cell: MapCell,
    /// The change.
    pub change: R,
}

/// What a job can do for the cell that it is going through: read the parameters of its rule,
/// write values of this cell and make reports that name it. It is all that a job receives
/// besides the world, which it reads. It holds no `Pass` of the tick loop and no access to
/// `random.state`, so a job can make no draw of F-TICK.024, F-TICK.025 or F-TICK.036 and cannot
/// change `random.state` (F-JOBS.006).
///
/// A job writes values of the cell that it is going through only. That cell belongs to the
/// region of the job (F-JOBS.003), and the value that the job writes for it depends on what the
/// job read, on the parameters and on the cell, and not on the bounds of the regions: no bound of
/// a region reaches the work of a cell. A change of a value of any other cell, in the region of
/// the job or not, or of a value that belongs to no cell, is a report. F-JOBS.003 and F-JOBS.007
/// do not state whether a job may write a value of another cell of its own region. The code
/// follows the recommended option of the question that the correction of task `PP1-11` hands to
/// the specification lane (`docs/tasks/PP1-11.md`, "Correction after review", and its line in the
/// defects table of `STATUS.md`): under it a change of another cell has the same effect whether
/// that cell lies in the region of the job or not.
pub struct CellWork<'a, V, R> {
    cell: MapCell,
    map: MapShape,
    parameters: &'a TickParameters,
    written: &'a mut Vec<(MapCell, V)>,
    reports: &'a mut Vec<Report<R>>,
}

impl<V, R> CellWork<'_, V, R> {
    /// The cell that the job is going through.
    pub fn cell(&self) -> MapCell {
        self.cell
    }

    /// The shape of the map whose cells the jobs of the rule go through: `terrain.map_width`,
    /// `terrain.map_height` and `terrain.short_odd_rows` (W-TERRAIN.004, W-TERRAIN.024).
    pub fn map(&self) -> MapShape {
        self.map
    }

    /// The neighbouring cells of the cell that the job is going through, in the order of
    /// W-TERRAIN.021: east, west, upper right, upper left, lower right, lower left, where the
    /// four positions in the row above and in the row below depend on whether the row number of
    /// the cell is even or odd. A position that is a cell outside the map (W-TERRAIN.019) is left
    /// out. The job may read the values of these cells, in its own region or in another region
    /// (F-JOBS.003); a change of one of them is a report (F-JOBS.007).
    /// Rule: F-JOBS.003, W-TERRAIN.021
    pub fn neighbouring_cells(&self) -> impl Iterator<Item = MapCell> + use<V, R> {
        self.map.neighbouring_cells(self.cell)
    }

    /// The parameters that the rule of the job holds when it is evaluated, for reading: the
    /// parameters of the `Pass` of the rule ([`Pass::parameters`]) when the rule is evaluated in
    /// a step of a tick. The value that a job writes for a cell may depend on them (F-JOBS.003),
    /// as a rule receives the parameters when it is evaluated (F-STATE.003).
    /// Rule: F-JOBS.003
    pub fn parameters(&self) -> &TickParameters {
        self.parameters
    }

    /// Writes `value`, a value of the cell that the job is going through. The job cannot read
    /// what it has written: it becomes a state value at the merge of F-JOBS.004, and only then
    /// can a rule read it (F-JOBS.003). Two values that a job writes for its cell become state
    /// values in the order in which it wrote them.
    /// Rule: F-JOBS.003
    pub fn write(&mut self, value: V) {
        self.written.push((self.cell, value));
    }

    /// Makes a report that names the cell that the job is going through and the change `change`
    /// (F-JOBS.007). The reports of one cell keep the order in which the job made them
    /// (F-JOBS.004).
    /// Rule: F-JOBS.007
    pub fn report(&mut self, change: R) {
        self.reports.push(Report {
            cell: self.cell,
            change,
        });
    }
}

/// A rule whose work is parallel (F-JOBS.001). `W` is the world that its jobs read, `V` a value
/// that a job writes for a cell, and `R` the change of a report.
///
/// - `work` is the work of one cell: the job of a region calls it for each cell of the region
///   with the world as it is when the first job of the rule starts, and with the [`CellWork`]
///   of the cell, which gives the parameters of the rule (F-JOBS.003).
/// - `store` makes a written value a state value at the merge (F-JOBS.004).
pub struct ParallelRule<W, V, R> {
    work: fn(&W, &mut CellWork<'_, V, R>),
    store: fn(&mut W, MapCell, V),
}

impl<W, V, R> Clone for ParallelRule<W, V, R> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<W, V, R> Copy for ParallelRule<W, V, R> {}

impl<W, V, R> ParallelRule<W, V, R> {
    /// The parallel rule whose jobs do `work` for each cell and whose merge stores a written
    /// value with `store`.
    pub const fn new(
        work: fn(&W, &mut CellWork<'_, V, R>),
        store: fn(&mut W, MapCell, V),
    ) -> ParallelRule<W, V, R> {
        ParallelRule { work, store }
    }
}

/// The job of one region: the world and the parameters that it reads, its region, and the values
/// that it wrote and the reports that it made, which stay in the job until the merge.
struct RegionJob<'w, W, V, R> {
    world: &'w W,
    parameters: &'w TickParameters,
    region: Region,
    map: MapShape,
    work: fn(&W, &mut CellWork<'_, V, R>),
    written: Vec<(MapCell, V)>,
    reports: Vec<Report<R>>,
    ended: bool,
}

impl<W, V, R> RegionJob<'_, W, V, R> {
    /// Goes through the cells of the region in ascending row number and, within one row, in
    /// ascending column number, and does the work of each cell; a cell outside the map
    /// (W-TERRAIN.019) belongs to no region and is not gone through (F-JOBS.001). The job reads only the world and
    /// the parameters that it was given, writes only into its own lists, and makes no draw
    /// (F-JOBS.006). A job that has ended does nothing.
    /// Rule: F-JOBS.003, F-JOBS.006
    fn go_through(&mut self) {
        if self.ended {
            return;
        }
        for cell in self.region.cells() {
            let mut work = CellWork {
                cell,
                map: self.map,
                parameters: self.parameters,
                written: &mut self.written,
                reports: &mut self.reports,
            };
            (self.work)(self.world, &mut work);
        }
        self.ended = true;
    }
}

impl<W: Sync, V: Send, R: Send> Job for RegionJob<'_, W, V, R> {
    /// Rule: F-JOBS.003, F-JOBS.005
    fn run(&mut self) {
        self.go_through();
    }
}

/// The merged list of the reports of a parallel rule (F-JOBS.004): in ascending row number of the
/// cell that each report names, within one row in ascending column number of that cell, and for
/// one cell in the order in which the job made them. The list exists only inside the call that
/// runs the rule ([`ParallelRule::run`], [`ParallelRule::evaluate`]), which applies it before it
/// returns: no public function returns it, and it cannot be copied, so no report is kept after
/// the rule has ended (F-JOBS.007).
struct Reports<R> {
    list: Vec<Report<R>>,
}

impl<R> Reports<R> {
    /// Applies the reports one after another in the order of the list, each completely before the
    /// next, with `apply`. The list is used up: no report is kept after this (F-JOBS.007).
    /// Rule: F-JOBS.007
    fn apply_in_order(self, mut apply: impl FnMut(Report<R>)) {
        for report in self.list {
            apply(report);
        }
    }
}

/// The results of the jobs, in ascending region number: the values that each job wrote, and the
/// reports that it made.
type Results<V, R> = Vec<(Vec<(MapCell, V)>, Vec<Report<R>>)>;

/// Merges the results of the jobs when all jobs have ended. The values written become state
/// values region by region in ascending region number, and within one region in the order in
/// which the job wrote them. The reports of all jobs form one list in ascending row number of the
/// cell that each report names and, within one row, in ascending column number; the sort keeps
/// the order of two reports of the same cell, which one job made one after the other.
/// Rule: F-JOBS.004
fn merge<W, V, R>(
    world: &mut W,
    store: fn(&mut W, MapCell, V),
    results: Results<V, R>,
) -> Reports<R> {
    let mut list = Vec::new();
    for (written, reports) in results {
        for (cell, value) in written {
            store(world, cell, value);
        }
        list.extend(reports);
    }
    // `sort_by` keeps the order of equal elements.
    list.sort_by(|first: &Report<R>, second: &Report<R>| first.cell.compare(second.cell));
    Reports { list }
}

impl<W: Sync, V: Send, R: Send> ParallelRule<W, V, R> {
    /// Divides the map `map` into regions of `sim.job.region_size` cells of `parameters` and the
    /// work of the rule into one job for each
    /// region (F-JOBS.001), has `runner` run the jobs (F-JOBS.005), and merges their results when
    /// all have ended (F-JOBS.004). Every job reads `world` as it is when this function is
    /// called, with every change that the earlier steps and rules of the tick made, and
    /// `parameters`; no job reads what another job writes (F-JOBS.003). Returns the merged list
    /// of reports, which the caller applies before it returns (F-JOBS.007).
    ///
    /// The jobs stand in ascending region number, and the results are merged in that order
    /// whatever the order in which the jobs ran, so the state values after the merge and the
    /// merged list are the same for every thread count and every order (F-JOBS.005).
    /// Rule: F-JOBS.001, F-JOBS.003, F-JOBS.004, F-JOBS.005
    fn run_and_merge(
        &self,
        world: &mut W,
        parameters: &TickParameters,
        map: MapShape,
        runner: &dyn JobRunner,
    ) -> Reports<R> {
        let regions = Regions::of_map(map, parameters);
        let read: &W = world;
        let mut jobs: Vec<RegionJob<'_, W, V, R>> = regions
            .iter()
            .map(|region| RegionJob {
                world: read,
                parameters,
                region,
                map,
                work: self.work,
                written: Vec::new(),
                reports: Vec::new(),
                ended: false,
            })
            .collect();
        let mut started: Vec<&mut dyn Job> =
            jobs.iter_mut().map(|job| job as &mut dyn Job).collect();
        runner.run_jobs(&mut started);
        let results: Results<V, R> = jobs
            .into_iter()
            .map(|mut job| {
                // A job that the runner did not run (F-JOBS.005).
                job.go_through();
                (job.written, job.reports)
            })
            .collect();
        merge(world, self.store, results)
    }

    /// Runs the rule on `world` outside the tick loop, with the parameters `parameters`, on a
    /// map `width` cells wide and `height` cells high whose rows are all full
    /// (`terrain.short_odd_rows` is false): the same as [`ParallelRule::run_on_map`] with
    /// [`MapShape::full`].
    /// Rule: F-JOBS.001, F-JOBS.003, F-JOBS.004, F-JOBS.005, F-JOBS.007
    pub fn run(
        &self,
        world: &mut W,
        parameters: &TickParameters,
        width: Whole,
        height: Whole,
        runner: &dyn JobRunner,
        apply: impl FnMut(&mut W, Report<R>),
    ) {
        self.run_on_map(
            world,
            parameters,
            MapShape::full(width, height),
            runner,
            apply,
        );
    }

    /// Runs the rule on `world` outside the tick loop, with the parameters `parameters`: divides
    /// the map `map` into regions of `sim.job.region_size` cells (F-JOBS.001), runs the jobs with
    /// `runner` and merges their results (F-JOBS.003 to F-JOBS.005), and then applies the reports
    /// one after another in the order of the merged list with `apply`, before it returns; no
    /// report is kept after the rule has ended (F-JOBS.007). `apply` receives the world, which
    /// the jobs have given up.
    /// Rule: F-JOBS.001, F-JOBS.003, F-JOBS.004, F-JOBS.005, F-JOBS.007
    pub fn run_on_map(
        &self,
        world: &mut W,
        parameters: &TickParameters,
        map: MapShape,
        runner: &dyn JobRunner,
        mut apply: impl FnMut(&mut W, Report<R>),
    ) {
        let reports = self.run_and_merge(world, parameters, map, runner);
        reports.apply_in_order(|report| apply(world, report));
    }

    /// Evaluates the rule in a step of a tick on a map `width` cells wide and `height` cells high
    /// whose rows are all full (`terrain.short_odd_rows` is false): the same as
    /// [`ParallelRule::evaluate_on_map`] with [`MapShape::full`].
    /// Rule: F-JOBS.001, F-JOBS.003, F-JOBS.004, F-JOBS.005, F-JOBS.006, F-JOBS.007
    pub fn evaluate<C>(
        &self,
        pass: &mut Pass<'_, W, C>,
        width: Whole,
        height: Whole,
        runner: &dyn JobRunner,
        apply: impl FnMut(&mut Pass<'_, W, C>, Report<R>),
    ) {
        self.evaluate_on_map(pass, MapShape::full(width, height), runner, apply);
    }

    /// Evaluates the rule in a step of a tick: divides the map `map` into regions of
    /// `sim.job.region_size` cells (F-JOBS.001), runs the jobs with `runner`, each of which reads
    /// the parameters of `pass`, and merges their results (F-JOBS.003 to F-JOBS.005), and then
    /// applies the reports one after another in the order of the merged list with `apply`, in the
    /// same step; no report is kept after the rule has ended (F-JOBS.007). The jobs receive no
    /// `Pass`; `apply` receives it, so a rule that applies a report draws, if it draws, after its
    /// jobs have ended (F-JOBS.006, F-TICK.026).
    /// Rule: F-JOBS.001, F-JOBS.003, F-JOBS.004, F-JOBS.005, F-JOBS.006, F-JOBS.007
    pub fn evaluate_on_map<C>(
        &self,
        pass: &mut Pass<'_, W, C>,
        map: MapShape,
        runner: &dyn JobRunner,
        mut apply: impl FnMut(&mut Pass<'_, W, C>, Report<R>),
    ) {
        // The parameters do not change during a match; the jobs read a copy of those of the pass,
        // because the pass gives its world to the jobs at the same time.
        let parameters = *pass.parameters();
        let reports = self.run_and_merge(pass.world, &parameters, map, runner);
        reports.apply_in_order(|report| apply(pass, report));
    }
}
