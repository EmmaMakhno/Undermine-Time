//! The cells of the map, the shape of the map (W-TERRAIN.005, W-TERRAIN.019, W-TERRAIN.024),
//! the neighbouring cells of a cell (W-TERRAIN.021), the division of the map into regions
//! (F-JOBS.001) and the region number of a cell (F-JOBS.002).
//!
//! The cells are hexagonal: every row with an odd row number lies half a cell width to the right
//! of the rows with an even row number (W-TERRAIN.020), so that the neighbouring positions of a
//! cell depend on whether its row number is even or odd (W-TERRAIN.021).

use core::cmp::Ordering;

use crate::num::{Rounding, Whole};
use crate::tick::TickParameters;

/// The count of neighbouring positions of a cell (W-TERRAIN.021): a hexagonal cell shares a side
/// with six cells.
pub const NEIGHBOURING_POSITIONS: usize = 6;

/// Two, the divisor that tells an even row number from an odd one (W-TERRAIN.020).
const ROW_PARITY: Whole = Whole::ONE.plus(Whole::ONE);

/// True if the whole number `row` is odd: its remainder in the division by two is not 0
/// (F-FIX.008).
/// Rule: W-TERRAIN.020
const fn is_odd(row: Whole) -> bool {
    row.remainder(ROW_PARITY).get() != Whole::ZERO.get()
}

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

    /// True if the row number of the cell is odd: the row lies half a cell width to the right of
    /// the rows with an even row number (W-TERRAIN.020). A row number below 0 is odd if its
    /// remainder in the division by two is not 0.
    /// Rule: W-TERRAIN.020, W-TERRAIN.021
    pub const fn in_odd_row(self) -> bool {
        is_odd(self.row)
    }

    /// The six neighbouring positions of the cell (W-TERRAIN.021), in this order: east, west,
    /// upper right, upper left, lower right, lower left. East is (x + 1, y) and west (x − 1, y).
    /// For an even row number y, upper right is (x, y − 1), upper left (x − 1, y − 1), lower
    /// right (x, y + 1) and lower left (x − 1, y + 1); for an odd y, upper right is
    /// (x + 1, y − 1), upper left (x, y − 1), lower right (x + 1, y + 1) and lower left
    /// (x, y + 1). A position may be a cell outside the map (W-TERRAIN.019); [`MapShape`] keeps
    /// the neighbouring cells. The column numbers and the row numbers are formed exactly
    /// (F-FIX.018): a cell of the coordinate range of W-TERRAIN.020 reaches no limit.
    /// Rule: W-TERRAIN.021
    pub const fn neighbouring_positions(self) -> [MapCell; NEIGHBOURING_POSITIONS] {
        let (x, y) = (self.column, self.row);
        let (east, west) = (x.plus(Whole::ONE), x.minus(Whole::ONE));
        let (above, below) = (y.minus(Whole::ONE), y.plus(Whole::ONE));
        // The column number of the right and of the left position in the row above and in the
        // row below: the rows with an odd row number lie half a cell to the right.
        let (right, left) = if is_odd(y) { (east, x) } else { (x, west) };
        [
            MapCell::new(east, y),
            MapCell::new(west, y),
            MapCell::new(right, above),
            MapCell::new(left, above),
            MapCell::new(right, below),
            MapCell::new(left, below),
        ]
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

/// The shape of the map: the values `terrain.map_width`, `terrain.map_height` (W-TERRAIN.004)
/// and `terrain.short_odd_rows` (W-TERRAIN.024), which state the cells that W-TERRAIN.005
/// creates. The rows are the row numbers from 0 to the height minus 1. A row holds the column
/// numbers from 0 to the width minus 1, except that a row with an odd row number holds no cell
/// with the column number width minus 1 while `short_odd_rows` is true.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct MapShape {
    width: Whole,
    height: Whole,
    short_odd_rows: bool,
}

impl MapShape {
    /// The map with `terrain.map_width` = `width`, `terrain.map_height` = `height` and
    /// `terrain.short_odd_rows` = `short_odd_rows`.
    /// Rule: W-TERRAIN.004, W-TERRAIN.024
    pub const fn new(width: Whole, height: Whole, short_odd_rows: bool) -> MapShape {
        MapShape {
            width,
            height,
            short_odd_rows,
        }
    }

    /// The map of `width` cells and `height` rows whose rows are all full:
    /// `terrain.short_odd_rows` is false.
    /// Rule: W-TERRAIN.005, W-TERRAIN.024
    pub const fn full(width: Whole, height: Whole) -> MapShape {
        MapShape::new(width, height, false)
    }

    /// `terrain.map_width`, the count of cells of a row with an even row number.
    pub const fn width(&self) -> Whole {
        self.width
    }

    /// `terrain.map_height`, the count of rows.
    pub const fn height(&self) -> Whole {
        self.height
    }

    /// `terrain.short_odd_rows`: true if every row with an odd row number holds one cell fewer
    /// than a row with an even row number.
    pub const fn short_odd_rows(&self) -> bool {
        self.short_odd_rows
    }

    /// The highest column number of a cell of the row `row`, plus 1: the width of the map, or the
    /// width minus 1 for a row with an odd row number while `terrain.short_odd_rows` is true. The
    /// row number itself is not checked against the height.
    /// Rule: W-TERRAIN.005
    pub const fn row_end(&self, row: Whole) -> Whole {
        if self.short_odd_rows && is_odd(row) {
            self.width.minus(Whole::ONE)
        } else {
            self.width
        }
    }

    /// True if the map has the cell `cell`: its row number is 0 or above and below the height,
    /// and its column number is 0 or above and below the end of its row ([`MapShape::row_end`]).
    /// Every other pair is a cell outside the map.
    /// Rule: W-TERRAIN.005, W-TERRAIN.019
    pub const fn has_cell(&self, cell: MapCell) -> bool {
        let (column, row) = (cell.column.get(), cell.row.get());
        row >= Whole::ZERO.get()
            && row < self.height.get()
            && column >= Whole::ZERO.get()
            && column < self.row_end(cell.row).get()
    }

    /// The neighbouring cells of the cell `cell`: those of its neighbouring positions
    /// ([`MapCell::neighbouring_positions`]) that are cells of the map, in the same order. A
    /// neighbouring position that is a cell outside the map (W-TERRAIN.019) is left out.
    /// Rule: W-TERRAIN.021
    pub fn neighbouring_cells(&self, cell: MapCell) -> impl Iterator<Item = MapCell> + use<> {
        let map = *self;
        cell.neighbouring_positions()
            .into_iter()
            .filter(move |position| map.has_cell(*position))
    }
}

/// One region of the map: its region number and the cells that it holds, the columns from
/// `first_column` to `end_column` minus 1 of the rows from `first_row` to `end_row` minus 1, of
/// which a row ends earlier where the map has no cell. A region at the highest column numbers or
/// the highest row numbers of the map, and a region that holds the last column of the rows with
/// an odd row number while `terrain.short_odd_rows` is true, holds only the cells that the map
/// has (F-JOBS.001).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Region {
    number: Whole,
    first_column: Whole,
    end_column: Whole,
    first_row: Whole,
    end_row: Whole,
    map: MapShape,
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

    /// The highest column number of the cells of the region in a row with an even row number,
    /// plus 1.
    pub const fn end_column(&self) -> Whole {
        self.end_column
    }

    /// The highest column number of the cells of the region in the row `row`, plus 1: the end of
    /// the range of columns of the region, or the end of the row of the map if that is lower. For
    /// a row whose cells lie all outside the region's range of columns, it is the first column,
    /// and the region holds no cell of that row.
    /// Rule: F-JOBS.001, W-TERRAIN.005
    pub const fn end_column_of_row(&self, row: Whole) -> Whole {
        let end = smaller(self.end_column, self.map.row_end(row));
        if end.get() < self.first_column.get() {
            self.first_column
        } else {
            end
        }
    }

    /// The lowest row number of the cells of the region.
    pub const fn first_row(&self) -> Whole {
        self.first_row
    }

    /// The highest row number of the cells of the region, plus 1.
    pub const fn end_row(&self) -> Whole {
        self.end_row
    }

    /// True if the region holds the cell `cell`: the cell lies in the ranges of the region and
    /// is a cell of the map. A cell outside the map (W-TERRAIN.019) belongs to no region.
    /// Rule: F-JOBS.001
    pub const fn holds(&self, cell: MapCell) -> bool {
        let (column, row) = (cell.column.get(), cell.row.get());
        column >= self.first_column.get()
            && column < self.end_column_of_row(cell.row).get()
            && row >= self.first_row.get()
            && row < self.end_row.get()
    }

    /// The cells of the region in the order in which its job goes through them: in ascending row
    /// number and, within one row, in ascending column number. Only cells of the map are
    /// gone through.
    /// Rule: F-JOBS.001, F-JOBS.003
    pub fn cells(&self) -> impl Iterator<Item = MapCell> + use<> {
        let region = *self;
        (self.first_row.get()..self.end_row.get()).flat_map(move |row| {
            let row = Whole::new(row);
            (region.first_column.get()..region.end_column_of_row(row).get())
                .map(move |column| MapCell::new(Whole::new(column), row))
        })
    }
}

/// The division of a map into regions (F-JOBS.001): ranges of `sim.job.region_size` column
/// numbers and of `sim.job.region_size` row numbers, side by side from the cell with the column
/// number 0 and the row number 0. The shape of the map ([`MapShape`]) holds the values that
/// `W1-terrain.md` lists; the rule that divides gives them. The division does not depend on the
/// thread count: no thread count enters it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Regions {
    map: MapShape,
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
    /// The regions of a map `width` cells wide and `height` cells high whose rows are all full
    /// (`terrain.short_odd_rows` is false), with the side `sim.job.region_size` of `parameters`;
    /// the same as [`Regions::of_map`] with [`MapShape::full`].
    /// Rule: F-JOBS.001
    pub const fn new(width: Whole, height: Whole, parameters: &TickParameters) -> Regions {
        Regions::of_map(MapShape::full(width, height), parameters)
    }

    /// The regions of the map `map`, with the side `sim.job.region_size` of `parameters`, which
    /// is at least 1 (F-TICK.035). The count of region columns is `terrain.map_width` divided by
    /// the side, rounded up, and the count of region rows `terrain.map_height` divided by the
    /// side, rounded up. While `terrain.short_odd_rows` is true, the regions of the last range of
    /// columns hold no cell of the last column in a row with an odd row number; the count of
    /// region columns does not change.
    /// Rule: F-JOBS.001
    pub const fn of_map(map: MapShape, parameters: &TickParameters) -> Regions {
        let size = parameters.region_size();
        Regions {
            map,
            size,
            columns: regions_along(map.width, size),
            rows: regions_along(map.height, size),
        }
    }

    /// The shape of the map.
    pub const fn map(&self) -> MapShape {
        self.map
    }

    /// The width of the map in cells, `terrain.map_width`.
    pub const fn width(&self) -> Whole {
        self.map.width
    }

    /// The height of the map in cells, `terrain.map_height`.
    pub const fn height(&self) -> Whole {
        self.map.height
    }

    /// `terrain.short_odd_rows` of the map.
    pub const fn short_odd_rows(&self) -> bool {
        self.map.short_odd_rows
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
    /// whole quotient of its column number and the side of a region (F-FIX.008). The formula is
    /// the same for an even and for an odd row number.
    /// Rule: F-JOBS.002
    pub const fn region_of(&self, cell: MapCell) -> Whole {
        cell.row
            .whole_quotient(self.size)
            .times(self.columns)
            .plus(cell.column.whole_quotient(self.size))
    }

    /// The region with the region number `number`, with the cells that it holds; `None` if the
    /// map has no region with this number. Region numbers count the regions row by row from 0
    /// (F-JOBS.002); a region holds only the cells that the map has (F-JOBS.001).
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
            end_column: smaller(first_column.plus(self.size), self.map.width),
            first_row,
            end_row: smaller(first_row.plus(self.size), self.map.height),
            map: self.map,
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
