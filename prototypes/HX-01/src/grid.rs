//! The two grids. Both store a map of `width` x `height` cells in rows: the cell in column
//! `col` and row `row` has the index `row * width + col`. The square grid uses the 4 side
//! neighbours for water and the 8 neighbours with diagonal steps for movement. The hex grid is
//! a grid of pointy-top hexagons in "odd-r" offset coordinates: each odd row is shifted half a
//! cell to the right (Red Blob Games, "Hexagonal Grids", section "Offset coordinates"). It uses
//! its 6 side neighbours for water and for movement.

/// One cell in fixed point: 16 fraction bits.
pub const ONE: i64 = 1 << 16;
/// The length of a diagonal step of the square grid: the square root of 2 in fixed point,
/// rounded to the nearest raw value (92 681.9 rounds to 92 682).
pub const DIAGONAL: i64 = 92_682;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shape {
    Square,
    Hex,
}

#[derive(Clone, Copy)]
pub struct Grid {
    pub shape: Shape,
    pub width: usize,
    pub height: usize,
}

// Hex side neighbours in a fixed order (east, west, upper pair, lower pair), as offsets of
// (column, row), for even rows and for odd rows.
const HEX_EVEN: [(i32, i32); 6] = [(1, 0), (-1, 0), (0, -1), (-1, -1), (0, 1), (-1, 1)];
const HEX_ODD: [(i32, i32); 6] = [(1, 0), (-1, 0), (1, -1), (0, -1), (1, 1), (0, 1)];
const SQ4: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];
const SQ8: [(i32, i32); 8] = [(0, -1), (1, 0), (0, 1), (-1, 0), (1, -1), (1, 1), (-1, 1), (-1, -1)];

impl Grid {
    pub fn new(shape: Shape, width: usize, height: usize) -> Grid {
        Grid { shape, width, height }
    }
    pub fn cells(&self) -> usize {
        self.width * self.height
    }
    #[inline]
    pub fn col_row(&self, c: usize) -> (i32, i32) {
        ((c % self.width) as i32, (c / self.width) as i32)
    }
    #[inline]
    fn at(&self, col: i32, row: i32) -> Option<usize> {
        if col < 0 || row < 0 || col >= self.width as i32 || row >= self.height as i32 {
            None
        } else {
            Some(row as usize * self.width + col as usize)
        }
    }

    /// The cells that share a side with cell `c`, in a fixed order. Returns their count.
    /// Square: 4. Hex: 6. These are the water neighbours at one level.
    #[inline]
    pub fn sides(&self, c: usize, out: &mut [usize; 8]) -> usize {
        let (col, row) = self.col_row(c);
        let table: &[(i32, i32)] = match self.shape {
            Shape::Square => &SQ4,
            Shape::Hex => {
                if row & 1 == 0 {
                    &HEX_EVEN
                } else {
                    &HEX_ODD
                }
            }
        };
        let mut n = 0;
        for &(dc, dr) in table {
            if let Some(x) = self.at(col + dc, row + dr) {
                out[n] = x;
                n += 1;
            }
        }
        n
    }

    /// The cells a unit can step to from cell `c`, with the length of each step in fixed point.
    /// Square: 8 with diagonal steps, which also report the two side cells they pass between.
    /// Hex: the 6 side neighbours, each of length 1.
    #[inline]
    pub fn steps(&self, c: usize, out: &mut [(usize, i64, usize, usize); 8]) -> usize {
        let (col, row) = self.col_row(c);
        let mut n = 0;
        match self.shape {
            Shape::Square => {
                for (i, &(dc, dr)) in SQ8.iter().enumerate() {
                    if let Some(x) = self.at(col + dc, row + dr) {
                        if i < 4 {
                            out[n] = (x, ONE, usize::MAX, usize::MAX);
                        } else {
                            let a = self.at(col + dc, row).unwrap();
                            let b = self.at(col, row + dr).unwrap();
                            out[n] = (x, DIAGONAL, a, b);
                        }
                        n += 1;
                    }
                }
            }
            Shape::Hex => {
                let table = if row & 1 == 0 { &HEX_EVEN } else { &HEX_ODD };
                for &(dc, dr) in table {
                    if let Some(x) = self.at(col + dc, row + dr) {
                        out[n] = (x, ONE, usize::MAX, usize::MAX);
                        n += 1;
                    }
                }
            }
        }
        n
    }

    /// Axial coordinates (q, r) of a hex cell (Red Blob Games, "Conversions", odd-r to axial).
    #[inline]
    pub fn axial(&self, c: usize) -> (i32, i32) {
        let (col, row) = self.col_row(c);
        (col - ((row - (row & 1)) >> 1), row)
    }
    #[inline]
    fn from_axial(&self, q: i32, r: i32) -> Option<usize> {
        self.at(q + ((r - (r & 1)) >> 1), r)
    }

    /// The length of the shortest walk between two cells on flat open ground, in fixed point.
    /// Square: the octile distance. Hex: the hex distance (Red Blob Games, "Distances").
    #[inline]
    pub fn distance(&self, a: usize, b: usize) -> i64 {
        match self.shape {
            Shape::Square => {
                let (ac, ar) = self.col_row(a);
                let (bc, br) = self.col_row(b);
                let dx = (ac - bc).unsigned_abs() as i64;
                let dy = (ar - br).unsigned_abs() as i64;
                let (big, small) = if dx > dy { (dx, dy) } else { (dy, dx) };
                (big - small) * ONE + small * DIAGONAL
            }
            Shape::Hex => self.hex_steps(a, b) as i64 * ONE,
        }
    }
    #[inline]
    pub fn hex_steps(&self, a: usize, b: usize) -> i32 {
        let (aq, ar) = self.axial(a);
        let (bq, br) = self.axial(b);
        let dq = aq - bq;
        let dr = ar - br;
        (dq.abs() + dr.abs() + (dq + dr).abs()) / 2
    }

    /// True if the centre of cell `b` lies within `radius` cell widths of the centre of cell
    /// `a`, by whole-number arithmetic. Hex: a cell width is the distance between the centres
    /// of two side neighbours; with x in half widths and y in rows, the squared distance times 4
    /// is (2 dq + dr)^2 + 3 dr^2.
    #[inline]
    pub fn within(&self, a: usize, b: usize, radius: i32) -> bool {
        match self.shape {
            Shape::Square => {
                let (ac, ar) = self.col_row(a);
                let (bc, br) = self.col_row(b);
                let dx = ac - bc;
                let dy = ar - br;
                dx * dx + dy * dy <= radius * radius
            }
            Shape::Hex => {
                let (aq, ar) = self.axial(a);
                let (bq, br) = self.axial(b);
                let dq = bq - aq;
                let dr = br - ar;
                let x = 2 * dq + dr;
                x * x + 3 * dr * dr <= 4 * radius * radius
            }
        }
    }

    /// Calls `f(cell, i, n)` for every cell of the straight line from `a` to `b`, from the
    /// first cell after `a` to the cell before `b`, where `i` counts the step and `n` is the
    /// count of steps. Square: Bresenham's line. Hex: the line of Red Blob Games ("Line
    /// drawing"), with the linear interpolation done in whole numbers scaled by 1,024 n and a
    /// fixed nudge of (+1, +2, -3) that breaks ties the same way in every run. Returns false as
    /// soon as `f` returns false.
    pub fn line<F: FnMut(usize, i64, i64) -> bool>(&self, a: usize, b: usize, mut f: F) -> bool {
        match self.shape {
            Shape::Square => {
                let (mut x, mut y) = self.col_row(a);
                let (bx, by) = self.col_row(b);
                let dx = (bx - x).abs();
                let dy = -(by - y).abs();
                let sx = if x < bx { 1 } else { -1 };
                let sy = if y < by { 1 } else { -1 };
                let n = if dx > -dy { dx } else { -dy } as i64;
                let mut err = dx + dy;
                let mut i = 0i64;
                loop {
                    let e2 = 2 * err;
                    if e2 >= dy {
                        err += dy;
                        x += sx;
                    }
                    if e2 <= dx {
                        err += dx;
                        y += sy;
                    }
                    i += 1;
                    if x == bx && y == by {
                        return true;
                    }
                    let c = y as usize * self.width + x as usize;
                    if !f(c, i, n) {
                        return false;
                    }
                }
            }
            Shape::Hex => {
                let n = self.hex_steps(a, b) as i64;
                if n <= 1 {
                    return true;
                }
                let (aq, ar) = self.axial(a);
                let (bq, br) = self.axial(b);
                let (aq, ar, bq, br) = (aq as i64, ar as i64, bq as i64, br as i64);
                let (as_, bs) = (-aq - ar, -bq - br);
                // Coordinates are scaled by M n with M = 1024, so a nudge of k moves a
                // coordinate by k / (1,024 n) of a cell. Along the line a coordinate takes values
                // 1 / n of a cell apart; when n is odd, a value that is not a tie can lie
                // 1 / (2 n) of a cell from a rounding boundary. A nudge therefore breaks ties
                // without moving other values across a boundary only if each of its parts is
                // smaller than 1 / (2 n) of a cell. The largest part here, 3 / (1,024 n), meets
                // this. Red Blob Games ("Hexagonal Grids", implementation page, section
                // hex_linedraw) uses (+1e-6, +1e-6, -2e-6), with equal parts on q and r.
                // First version: a nudge (+1, +1, -2) at scale 3 n. Its part on s, 2 / (3 n) of a
                // cell, is larger than 1 / (2 n), so it moved values that were not ties across a
                // rounding boundary (see the report).
                const M: i64 = 1024;
                let scale = M * n;
                let two = 2 * scale;
                let start = |a0: i64, nudge: i64| {
                    let v = 2 * (M * a0 * n + nudge) + scale;
                    (v.div_euclid(two), v.rem_euclid(two))
                };
                let (mut qq, mut qr) = start(aq, 1);
                let (mut rq_, mut rr_) = start(ar, 2);
                let (mut sq, mut sr) = start(as_, -3);
                let (dq6, dr6, ds6) = (2 * M * (bq - aq), 2 * M * (br - ar), 2 * M * (bs - as_));
                let adv = |q: &mut i64, r: &mut i64, d: i64| {
                    *r += d;
                    if *r >= two {
                        *r -= two;
                        *q += 1;
                    } else if *r < 0 {
                        *r += two;
                        *q -= 1;
                    }
                };
                for i in 1..n {
                    adv(&mut qq, &mut qr, dq6);
                    adv(&mut rq_, &mut rr_, dr6);
                    adv(&mut sq, &mut sr, ds6);
                    let (mut rq, mut rr, mut rs) = (qq, rq_, sq);
                    let dq = (scale - qr).abs();
                    let dr = (scale - rr_).abs();
                    let ds = (scale - sr).abs();
                    if dq > dr && dq > ds {
                        rq = -rr - rs;
                    } else if dr > ds {
                        rr = -rq - rs;
                    } else {
                        rs = -rq - rr;
                    }
                    let _ = rs;
                    let c = match self.from_axial(rq as i32, rr as i32) {
                        Some(c) => c,
                        None => return false,
                    };
                    if !f(c, i, n) {
                        return false;
                    }
                }
                true
            }
        }
    }
}
