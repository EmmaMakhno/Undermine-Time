//! Cases 27, 28 and 30 of `W1-terrain.md`: the neighbouring positions of a cell in an even row
//! and in an odd row (W-TERRAIN.020, W-TERRAIN.021), the neighbouring cells at the edge of the map
//! (W-TERRAIN.019, W-TERRAIN.021), and the map whose odd rows are one cell shorter
//! (W-TERRAIN.005, W-TERRAIN.019, W-TERRAIN.021, W-TERRAIN.024). The geometry probe of section 9
//! reads the neighbouring positions and cells of the cells that a case names; the test calls the
//! functions of the code that every rule calls for them: [`MapCell::neighbouring_positions`],
//! [`MapShape::neighbouring_cells`], and [`CellWork::neighbouring_cells`] for the job of a
//! parallel rule (F-JOBS.003).

use sim::jobs::{CellWork, MapCell, MapShape, NEIGHBOURING_POSITIONS, OneThread, ParallelRule};
use sim::tick::TickParameters;

use crate::support::{GEOMETRY_HEIGHT, GEOMETRY_WIDTH, cell, expected, geometry_map, pair, whole};

/// The neighbouring cells of each cell of the map, as a job of a parallel rule receives them for
/// the cell that it is going through (F-JOBS.003, W-TERRAIN.021): the job writes the list for its
/// cell, and the merge keeps it beside the cell (F-JOBS.004).
fn neighbouring_cells_in_jobs(map: MapShape) -> Vec<(MapCell, Vec<MapCell>)> {
    fn work(_: &Vec<(MapCell, Vec<MapCell>)>, cell: &mut CellWork<'_, Vec<MapCell>, ()>) {
        let found: Vec<MapCell> = cell.neighbouring_cells().collect();
        cell.write(found);
    }
    fn store(world: &mut Vec<(MapCell, Vec<MapCell>)>, cell: MapCell, found: Vec<MapCell>) {
        world.push((cell, found));
    }
    let rule = ParallelRule::new(work, store);
    let mut world = Vec::new();
    rule.run_on_map(
        &mut world,
        &TickParameters::BASE,
        map,
        &OneThread,
        |_, _| panic!("the job makes no report"),
    );
    world
}

/// The neighbouring cells of the cell (`column`, `row`) that the job of a parallel rule received
/// on the map `map`; the map must have the cell.
fn neighbouring_cells_of_job(map: MapShape, column: i64, row: i64) -> Vec<MapCell> {
    let found: Vec<Vec<MapCell>> = neighbouring_cells_in_jobs(map)
        .into_iter()
        .filter(|(written, _)| *written == cell(column, row))
        .map(|(_, list)| list)
        .collect();
    assert_eq!(
        found.len(),
        1,
        "the jobs wrote the cell ({column}, {row}) once"
    );
    found.into_iter().next().unwrap()
}

/// The neighbouring cells of the cell (`column`, `row`) of the map `map`, in the order of
/// W-TERRAIN.021. The list that the job of a parallel rule receives for the cell is the same.
fn neighbouring_cells(map: MapShape, column: i64, row: i64) -> Vec<MapCell> {
    let found: Vec<MapCell> = map.neighbouring_cells(cell(column, row)).collect();
    assert_eq!(
        neighbouring_cells_of_job(map, column, row),
        found,
        "the neighbouring cells of ({column}, {row}) in a job"
    );
    found
}

// The six neighbouring positions of the cell (2, 2), in an even row, and of the cell (2, 1), in
// an odd row, in the order east, west, upper right, upper left, lower right, lower left.
// Rule: W-TERRAIN.020, W-TERRAIN.021
// Case 27 of W1-terrain.md.
#[test]
fn the_neighbouring_positions_of_a_cell_in_an_even_row_and_in_an_odd_row() {
    for (column, row) in [(2, 2), (2, 1)] {
        let positions = cell(column, row).neighbouring_positions();
        assert_eq!(positions.len(), NEIGHBOURING_POSITIONS);
        for (place, position) in positions.into_iter().enumerate() {
            let k = place + 1;
            let (found_column, found_row) = pair(position);
            assert_eq!(
                found_column,
                expected(27, &format!("position_{k}_column_{column}_{row}")),
                "position {k} of ({column}, {row})"
            );
            assert_eq!(
                found_row,
                expected(27, &format!("position_{k}_row_{column}_{row}")),
                "position {k} of ({column}, {row})"
            );
        }
    }
    // The row number 2 is even and the row number 1 odd (W-TERRAIN.020).
    assert!(!cell(2, 2).in_odd_row());
    assert!(cell(2, 1).in_odd_row());
}

// The count of neighbouring cells of the cells (0, 0), (4, 1), (0, 1), (4, 4), (2, 2) and (0, 2)
// of the geometry match, and the neighbouring cells of (0, 0) and (4, 1) in their order. A
// neighbouring position that is a cell outside the map is no neighbouring cell.
// Rule: W-TERRAIN.019, W-TERRAIN.021
// Case 28 of W1-terrain.md.
#[test]
fn the_neighbouring_cells_at_the_edge_of_the_map() {
    let map = geometry_map();
    for (column, row) in [(0, 0), (4, 1), (0, 1), (4, 4), (2, 2), (0, 2)] {
        let found = neighbouring_cells(map, column, row);
        assert_eq!(
            found.len() as i64,
            expected(28, &format!("neighbouring_cells_{column}_{row}")),
            "neighbouring cells of ({column}, {row})"
        );
        // Every neighbouring cell is a cell of the map, and every neighbouring position that is
        // a cell of the map is a neighbouring cell (W-TERRAIN.019).
        let inside: Vec<MapCell> = cell(column, row)
            .neighbouring_positions()
            .into_iter()
            .filter(|position| {
                let (x, y) = pair(*position);
                (0..GEOMETRY_WIDTH).contains(&x) && (0..GEOMETRY_HEIGHT).contains(&y)
            })
            .collect();
        assert_eq!(found, inside, "neighbouring cells of ({column}, {row})");
    }
    // The cell (2, 2), whose six neighbouring positions are all cells of the map (GDD §3.2).
    assert_eq!(
        neighbouring_cells(map, 2, 2).len() as i64,
        expected(28, "neighbouring_cells_of_inner_cell")
    );
    for (column, row) in [(0, 0), (4, 1)] {
        for (place, neighbour) in neighbouring_cells(map, column, row).into_iter().enumerate() {
            let k = place + 1;
            let (found_column, found_row) = pair(neighbour);
            assert_eq!(
                found_column,
                expected(28, &format!("neighbouring_cell_{k}_column_{column}_{row}")),
                "neighbouring cell {k} of ({column}, {row})"
            );
            assert_eq!(
                found_row,
                expected(28, &format!("neighbouring_cell_{k}_row_{column}_{row}")),
                "neighbouring cell {k} of ({column}, {row})"
            );
        }
    }
}

// The four matches of case 30, each with `map_width` 5; their `map_height` is 5, 5, 4 and 5. The
// test reads `terrain.short_odd_rows` of each match from the case: W-TERRAIN.024, which sets it
// from the setup values, has no code yet. With it the code gives the count of cells, the highest
// column number of a cell in the row 1, and the counts of neighbouring cells of the cells (4, 0)
// and (3, 1). The prisms of the first match are left out: the terrain of W-TERRAIN.005 to
// W-TERRAIN.014 has no code yet.
// Rule: W-TERRAIN.004, W-TERRAIN.005, W-TERRAIN.019, W-TERRAIN.021, W-TERRAIN.024
// Case 30 of W1-terrain.md.
#[test]
fn a_map_whose_odd_rows_are_one_cell_shorter() {
    let width = 5;
    for (height, suffix) in [
        (5, ""),
        (5, "_of_second_match"),
        (4, "_of_third_match"),
        (5, "_of_fourth_match"),
    ] {
        let short_odd_rows = expected(30, &format!("short_odd_rows{suffix}")) == 1;
        let map = MapShape::new(whole(width), whole(height), short_odd_rows);
        assert_eq!(map.short_odd_rows(), short_odd_rows);
        // The cells of the map: the pairs of the coordinate range of W-TERRAIN.020 that are no
        // cell outside the map (W-TERRAIN.019). Two columns and two rows beyond each edge
        // suffice.
        let cells: Vec<MapCell> = (-2..height + 2)
            .flat_map(|row| (-2..width + 2).map(move |column| cell(column, row)))
            .filter(|found| map.has_cell(*found))
            .collect();
        assert_eq!(
            cells.len() as i64,
            expected(30, &format!("cells{suffix}")),
            "cells{suffix}"
        );
        let highest_in_row_1 = cells
            .iter()
            .filter(|found| found.row() == whole(1))
            .map(|found| found.column().get())
            .max()
            .unwrap();
        assert_eq!(
            highest_in_row_1,
            expected(30, &format!("highest_column_in_row_1{suffix}")),
            "highest_column_in_row_1{suffix}"
        );
        // The end of the row 1 that W-TERRAIN.005 states.
        assert_eq!(map.row_end(whole(1)).get() - 1, highest_in_row_1);
        // The jobs of a parallel rule go through each cell of the map once (F-JOBS.001).
        let in_jobs: Vec<MapCell> = neighbouring_cells_in_jobs(map)
            .into_iter()
            .map(|(found, _)| found)
            .collect();
        assert_eq!(in_jobs.len(), cells.len(), "cells in jobs{suffix}");
        assert!(in_jobs.iter().all(|found| map.has_cell(*found)));
        for (column, row) in [(4, 0), (3, 1)] {
            assert_eq!(
                neighbouring_cells(map, column, row).len() as i64,
                expected(30, &format!("neighbouring_cells_{column}_{row}{suffix}")),
                "neighbouring_cells_{column}_{row}{suffix}"
            );
        }
    }
}
