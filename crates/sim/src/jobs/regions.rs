//! The cells of the map, the division of the map into regions (F-JOBS.001) and the region
//! number of a cell (F-JOBS.002).

use core::cmp::Ordering;

use crate::num::{Rounding, Whole};
use crate::tick::TickParameters;

/// A cell of the map: its column number x and its row number y, whole numbers that start at 0
/// (F-JOBS.002). Two cells are ordered by their row numbers and, within one row, by their column
/// numbers: the order in which a job goes through the cells of its region (F-JOBS.003) and the
/// order of the merged list of reports (F-JOBS.004).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct MapCell {
    column: Whole,
    row: Whole,
}

impl MapCell {
    /// The cell with the column number `column` and the row number `row`.
    pub const fn new(column: Whole, row: Whole) -> MapCell {
        MapCell { column, row }
    }

    /// The column number x.
    pub const fn column(self) -> Whole {
        self.column
    }

    /// The row number y.
    pub const fn row(self) -> Whole {
        self.row
    }

    /// The order of two cells: first by ascending row number, then, within one row, by ascending
    /// column number.
    /// Rule: F-JOBS.003, F-JOBS.004
    pub const fn compare(self, other: MapCell) -> Ordering {
        let (row, other_row) = (self.row.get(), other.row.get());
        let (column, other_column) = (self.column.get(), other.column.get());
        if row < other_row {
            Ordering::Less
        } else if row > other_row {
            Ordering::Greater
        } else if column < other_column {
            Ordering::Less
        } else if column > other_column {
            Ordering::Greater
        } else {
            Ordering::Equal
        }
    }
}

impl PartialOrd for MapCell {
    /// Rule: F-JOBS.003, F-JOBS.004
    fn partial_cmp(&self, other: &MapCell) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for MapCell {
    /// Rule: F-JOBS.003, F-JOBS.004
    fn cmp(&self, other: &MapCell) -> Ordering {
        self.compare(*other)
    }
}

/// One region of the map: its region number and the cells that it holds, the columns from
/// `first_column` to `end_column` minus 1 of the rows from `first_row` to `end_row` minus 1. A
/// region at the highest column numbers or the highest row numbers of the map holds only the
/// cells that the map has (F-JOBS.001).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Region {
    number: Whole,
    first_column: Whole,
    end_column: Whole,
    first_row: Whole,
    end_row: Whole,
}

impl Region {
    /// The region number (F-JOBS.002).
    pub const fn number(&self) -> Whole {
        self.number
    }

    /// The lowest column number of the cells of the region.
    pub const fn first_column(&self) -> Whole {
        self.first_column
    }

    /// The highest column number of the cells of the region, plus 1.
    pub const fn end_column(&self) -> Whole {
        self.end_column
    }

    /// The lowest row number of the cells of the region.
    pub const fn first_row(&self) -> Whole {
        self.first_row
    }

    /// The highest row number of the cells of the region, plus 1.
    pub const fn end_row(&self) -> Whole {
        self.end_row
    }

    /// True if the region holds the cell `cell`.
    /// Rule: F-JOBS.001
    pub const fn holds(&self, cell: MapCell) -> bool {
        let (column, row) = (cell.column.get(), cell.row.get());
        column >= self.first_column.get()
            && column < self.end_column.get()
            && row >= self.first_row.get()
            && row < self.end_row.get()
    }

    /// The cells of the region in the order in which its job goes through them: in ascending row
    /// number and, within one row, in ascending column number.
    /// Rule: F-JOBS.003
    pub fn cells(&self) -> impl Iterator<Item = MapCell> + use<> {
        let (first_column, end_column) = (self.first_column.get(), self.end_column.get());
        (self.first_row.get()..self.end_row.get()).flat_map(move |row| {
            (first_column..end_column)
                .map(move |column| MapCell::new(Whole::new(column), Whole::new(row)))
        })
    }
}

/// The division of a map into regions (F-JOBS.001): squares with a side of
/// `sim.job.region_size` cells, side by side from the cell with the column number 0 and the row
/// number 0. The width and the height of the map are values that `W1-terrain.md` lists; the rule
/// that divides gives them. The division does not depend on the thread count: no thread count
/// enters it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Regions {
    width: Whole,
    height: Whole,
    size: Whole,
    columns: Whole,
    rows: Whole,
}

/// The count of regions along one side of the map: the length of the side in cells divided by
/// the side of a region, rounded up. A side whose length is below 1 holds no cell and gives no
/// region.
/// Rule: F-JOBS.001
const fn regions_along(length: Whole, size: Whole) -> Whole {
    if length.get() < Whole::ONE.get() {
        return Whole::ZERO;
    }
    // The side of a region is at least 1 (F-TICK.035), so the divisor is not 0.
    Whole::limited(Rounding::Up.quotient(length.get() as i128, size.get() as i128))
}

/// The smaller of two whole numbers.
const fn smaller(first: Whole, second: Whole) -> Whole {
    if first.get() < second.get() {
        first
    } else {
        second
    }
}

impl Regions {
    /// The regions of a map `width` cells wide and `height` cells high, with the side
    /// `sim.job.region_size` of `parameters`, which is at least 1 (F-TICK.035). The count of
    /// region columns is the width divided by the side, rounded up, and the count of region rows
    /// the height divided by the side, rounded up.
    /// Rule: F-JOBS.001
    pub const fn new(width: Whole, height: Whole, parameters: &TickParameters) -> Regions {
        let size = parameters.region_size();
        Regions {
            width,
            height,
            size,
            columns: regions_along(width, size),
            rows: regions_along(height, size),
        }
    }

    /// The width of the map in cells.
    pub const fn width(&self) -> Whole {
        self.width
    }

    /// The height of the map in cells.
    pub const fn height(&self) -> Whole {
        self.height
    }

    /// The side of a region in cells, `sim.job.region_size`.
    pub const fn size(&self) -> Whole {
        self.size
    }

    /// The count of region columns.
    /// Rule: F-JOBS.001
    pub const fn columns(&self) -> Whole {
        self.columns
    }

    /// The count of region rows.
    /// Rule: F-JOBS.001
    pub const fn rows(&self) -> Whole {
        self.rows
    }

    /// The count of regions, which is the count of jobs of a parallel rule: the count of region
    /// columns multiplied by the count of region rows.
    /// Rule: F-JOBS.001
    pub const fn count(&self) -> Whole {
        self.columns.times(self.rows)
    }

    /// The region number of the region that holds the cell `cell`: the whole quotient of its row
    /// number and the side of a region, multiplied by the count of region columns, plus the
    /// whole quotient of its column number and the side of a region (F-FIX.008).
    /// Rule: F-JOBS.002
    pub const fn region_of(&self, cell: MapCell) -> Whole {
        cell.row
            .whole_quotient(self.size)
            .times(self.columns)
            .plus(cell.column.whole_quotient(self.size))
    }

    /// The region with the region number `number`, with the cells that it holds; `None` if the
    /// map has no region with this number. Region numbers count the regions row by row from 0
    /// (F-JOBS.002); the last region of a row of regions and the regions of the last row of
    /// regions hold only the cells that the map has (F-JOBS.001).
    /// Rule: F-JOBS.001, F-JOBS.002
    pub const fn region(&self, number: Whole) -> Option<Region> {
        if number.get() < Whole::ZERO.get() || number.get() >= self.count().get() {
            return None;
        }
        let first_column = number.remainder(self.columns).times(self.size);
        let first_row = number.whole_quotient(self.columns).times(self.size);
        Some(Region {
            number,
            first_column,
            end_column: smaller(first_column.plus(self.size), self.width),
            first_row,
            end_row: smaller(first_row.plus(self.size), self.height),
        })
    }

    /// Every region, in ascending region number.
    /// Rule: F-JOBS.001
    pub fn iter(&self) -> impl Iterator<Item = Region> + use<> {
        let regions = *self;
        (Whole::ZERO.get()..regions.count().get())
            .filter_map(move |number| regions.region(Whole::new(number)))
    }
}
