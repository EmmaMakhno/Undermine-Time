//! Case 68 of `F1-numbers-time-jobs.md`: the merge puts the reports in the order of their cells
//! (F-JOBS.004, F-JOBS.007). Two more tests: the values written become state values region by
//! region, and a report names the cell that its job was going through.

use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};

use sim::jobs::{CellWork, MapCell, ParallelRule, Report};
use sim::num::Whole;
use sim::tick::{Pass, Rule, Schedule, Step};

use crate::common::{
    FIRST_MAP_HEIGHT, FIRST_MAP_WIDTH, Reversed, Threads, cell, id, region_size, regions,
    test_parameters, tick_loop_at,
};
use crate::support::expected_number;

/// The change of a report of the probe of case 68: the name of the report. The count of reports
/// that exist is kept in `alive`: it rises when a job makes a report and falls when the report
/// ends, so that it shows whether a report is kept after the rule has ended.
#[derive(Debug)]
struct Named {
    name: &'static str,
    alive: Arc<AtomicI64>,
}

impl Named {
    fn new(name: &'static str, alive: &Arc<AtomicI64>) -> Named {
        alive.fetch_add(1, Ordering::SeqCst);
        Named {
            name,
            alive: Arc::clone(alive),
        }
    }
}

impl Drop for Named {
    fn drop(&mut self) {
        self.alive.fetch_sub(1, Ordering::SeqCst);
    }
}

/// The world of case 68: a map of two rows whose width is 2 times `sim.job.region_size`, the
/// names of the reports in the order in which the probe applied them, and the count of reports
/// that exist.
struct Reporting {
    size: i64,
    applied: Vec<&'static str>,
    alive: Arc<AtomicI64>,
}

/// The work of the probe of case 68 for one cell: the job of region 1 makes one report for the
/// cell with the column number `sim.job.region_size` plus 8 and the row number 0; the job of
/// region 0 makes two reports, one after the other, for the cell with the column number 0 and the
/// row number 1.
fn report_two_cells(world: &Reporting, work: &mut CellWork<'_, (), Named>) {
    if work.cell() == cell(world.size + 8, 0) {
        work.report(Named::new("column_cell", &world.alive));
    }
    if work.cell() == cell(0, 1) {
        work.report(Named::new("row_cell_first", &world.alive));
        work.report(Named::new("row_cell_second", &world.alive));
    }
}

fn store_nothing(_: &mut Reporting, _: MapCell, _: ()) {}

const REPORT_TWO_CELLS: ParallelRule<Reporting, (), Named> =
    ParallelRule::new(report_two_cells, store_nothing);

/// The probe applies each report by adding its name to a list.
fn apply_report(pass: &mut Pass<'_, Reporting, ()>, report: Report<Named>) {
    pass.world.applied.push(report.change.name);
}

/// The probe of case 68 as a rule of `step_water`. The embedding program starts the job of region
/// 1 first.
fn report_in_step(pass: &mut Pass<'_, Reporting, ()>) {
    let (width, height) = (Whole::new(2 * pass.world.size), Whole::new(2));
    REPORT_TWO_CELLS.evaluate(pass, width, height, &Reversed, apply_report);
}

// Rule: F-JOBS.004, F-JOBS.007
// Case 68 of F1-numbers-time-jobs.md.
#[test]
fn the_merge_puts_the_reports_in_the_order_of_their_cells() {
    let size = region_size();
    // The map has the regions 0 and 1, and the case names the region of each of the two cells.
    let map = regions(2 * size, 2);
    assert_eq!(map.count().get(), 2);
    assert_eq!(map.region_of(cell(size + 8, 0)).get(), 1);
    assert_eq!(map.region_of(cell(0, 1)).get(), 0);

    let mut world = Reporting {
        size,
        applied: Vec::new(),
        alive: Arc::new(AtomicI64::new(0)),
    };
    let schedule = Schedule::new(vec![
        Rule::in_step(id("F-JOBS.007"), Step::Water, report_in_step).as_probe(),
    ])
    .unwrap();
    let mut tick_loop = tick_loop_at::<()>(1, 0, 1234567);
    tick_loop.compute_tick(&schedule, &mut world);

    let position = |name: &str| {
        let index = world
            .applied
            .iter()
            .position(|found| *found == name)
            .unwrap_or_else(|| panic!("the report {name} was not applied: {:?}", world.applied));
        index as i128 + 1
    };
    // The names of the three reports that the case states: one of the job of region 1 and two of
    // the job of region 0.
    let names = ["column_cell", "row_cell_first", "row_cell_second"];
    for name in names {
        assert_eq!(
            position(name),
            expected_number(68, &format!("position_of_report_of_{name}")),
            "{name}"
        );
    }
    assert_eq!(world.applied.len(), names.len());
    assert_eq!(
        i128::from(world.alive.load(Ordering::SeqCst)),
        expected_number(68, "reports_kept_after_the_rule")
    );
}

/// A world in which the probe records, for each value that becomes a state value, the cell of the
/// value, and for each report the cell that it names and the cell that it changes.
#[derive(Default, Clone, PartialEq, Eq, Debug)]
struct Order {
    stored: Vec<MapCell>,
}

fn write_own_cell(_: &Order, work: &mut CellWork<'_, MapCell, MapCell>) {
    let own = work.cell();
    work.write(own);
    // A change of the cell to the left, which may lie in another region.
    let left = MapCell::new(own.column() - Whole::ONE, own.row());
    work.report(left);
}

fn store_cell(order: &mut Order, cell: MapCell, value: MapCell) {
    assert_eq!(cell, value);
    order.stored.push(cell);
}

const WRITE_OWN_CELL: ParallelRule<Order, MapCell, MapCell> =
    ParallelRule::new(write_own_cell, store_cell);

// The values written become state values region by region in ascending region number, and within
// a region in the order in which its job went through the cells; the reports form one list in the
// order of the cells that they name, each names the cell that its job was going through, and the
// rule applies all of them before it returns. The function that applies the reports records them.
// Rule: F-JOBS.003, F-JOBS.004, F-JOBS.007
#[test]
fn the_values_written_become_state_values_region_by_region() {
    let size = region_size();
    let (width, height) = (FIRST_MAP_WIDTH, FIRST_MAP_HEIGHT);
    let map = regions(width, height);
    let columns = map.columns().get();
    let mut expected = Vec::new();
    for number in 0..map.count().get() {
        let (first_column, first_row) = ((number % columns) * size, (number / columns) * size);
        for row in first_row..(first_row + size).min(height) {
            for column in first_column..(first_column + size).min(width) {
                expected.push(cell(column, row));
            }
        }
    }
    for runner in [&Threads(16) as &dyn sim::jobs::JobRunner, &Reversed] {
        let mut order = Order::default();
        let mut applied: Vec<Report<MapCell>> = Vec::new();
        WRITE_OWN_CELL.run(
            &mut order,
            &test_parameters(),
            Whole::new(width),
            Whole::new(height),
            runner,
            |order: &mut Order, report| {
                // The values written became state values before the first report is applied.
                assert_eq!(order.stored.len(), expected.len());
                applied.push(report);
            },
        );
        assert_eq!(order.stored, expected);
        let named: Vec<MapCell> = applied.iter().map(|report| report.cell).collect();
        let mut by_cell = expected.clone();
        by_cell.sort();
        assert_eq!(named, by_cell);
        for report in &applied {
            assert_eq!(
                report.change,
                MapCell::new(report.cell.column() - Whole::ONE, report.cell.row())
            );
        }
        assert_eq!(applied.len() as i64, width * height);
    }
}
