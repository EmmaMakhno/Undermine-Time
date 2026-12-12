//! Sight, second version: one comparison per cell. The cells around an observer are visited in
//! order of their step count from it (the length of the line from the observer, which equals
//! the step at which that line reaches the cell). Each cell keeps its horizon: the steepest
//! slope, in levels per step, of any ground on the line from the observer to it, its own ground
//! included. A cell takes the horizon of its predecessor, which is the cell before it on the
//! straight line from the observer (`Grid::line`). The cell is visible if its own slope is not
//! below that horizon and it lies within R0 + h. Order, predecessors and squared distances are
//! computed once per grid, and per row parity of the observer on the hex grid. This is the
//! method of height-map viewshed algorithms that derive a cell's horizon from cells nearer the
//! observer (XDraw, Franklin and Ray 1994; not read from the source in this task).
//! Slopes are fractions of whole numbers and compare by cross multiplication.
use crate::grid::{Grid, Shape};
use crate::sight::Observer;
use crate::terrain::World;
use alloc::vec;
use alloc::vec::Vec;

#[derive(Clone, Copy)]
struct Entry {
    dcol: i16,
    drow: i16,
    /// Index of the predecessor in the same table; u32::MAX for a cell next to the observer.
    parent: u32,
    depth: u16,
    /// Squared distance between centres, scaled: square dx² + dy² (compare with R²);
    /// hex (2 dq + dr)² + 3 dr² (compare with 4 R²).
    d2: u32,
}

#[derive(Clone)]
pub struct SightTables {
    shape: Shape,
    /// One table for a square grid; two (even and odd observer row) for hex.
    tables: Vec<Vec<Entry>>,
    /// For each radius R up to the largest, the count of leading entries (sorted by depth)
    /// that can lie within R.
    upto: Vec<Vec<usize>>,
    r_max: i32,
    hn: Vec<i32>,
    hd: Vec<i32>,
}

impl SightTables {
    pub fn new(shape: Shape, r_max: i32) -> SightTables {
        let side = (2 * r_max + 5) as usize;
        let g = Grid::new(shape, side, side);
        let parities: &[usize] = if shape == Shape::Hex { &[0, 1] } else { &[0] };
        let mut tables = Vec::new();
        let mut upto = Vec::new();
        for &par in parities {
            let orow = (side / 2) & !1 | par;
            let ocol = side / 2;
            let o = orow * side + ocol;
            let mut list: Vec<(u16, i16, i16, u32, usize)> = Vec::new();
            for t in 0..g.cells() {
                if t == o || !g.within(o, t, r_max) {
                    continue;
                }
                let (tc, tr) = g.col_row(t);
                let n = match shape {
                    Shape::Square => {
                        let (dx, dy) = ((tc - ocol as i32).abs(), (tr - orow as i32).abs());
                        dx.max(dy)
                    }
                    Shape::Hex => g.hex_steps(o, t),
                };
                let mut last = usize::MAX;
                g.line(o, t, |c, _, _| {
                    last = c;
                    true
                });
                let d2 = match shape {
                    Shape::Square => {
                        let (dx, dy) = (tc - ocol as i32, tr - orow as i32);
                        (dx * dx + dy * dy) as u32
                    }
                    Shape::Hex => {
                        let (oq, or_) = g.axial(o);
                        let (q, r) = g.axial(t);
                        let x = 2 * (q - oq) + (r - or_);
                        (x * x + 3 * (r - or_) * (r - or_)) as u32
                    }
                };
                list.push((n as u16, (tr - orow as i32) as i16, (tc - ocol as i32) as i16, d2, last));
                let _ = t;
            }
            list.sort_by_key(|e| (e.0, e.1, e.2));
            // Map cells of the temporary grid to entry indices to find predecessors.
            let mut index_of = vec![u32::MAX; g.cells()];
            for (i, e) in list.iter().enumerate() {
                let c = (orow as i32 + e.1 as i32) as usize * side + (ocol as i32 + e.2 as i32) as usize;
                index_of[c] = i as u32;
            }
            let table: Vec<Entry> = list
                .iter()
                .map(|e| Entry {
                    dcol: e.2,
                    drow: e.1,
                    parent: if e.4 == usize::MAX { u32::MAX } else { index_of[e.4] },
                    depth: e.0,
                    d2: e.3,
                })
                .collect();
            for (i, e) in table.iter().enumerate() {
                assert!(e.parent == u32::MAX || (e.parent as usize) < i, "predecessor comes first");
            }
            let scale = if shape == Shape::Hex { 4 } else { 1 };
            let mut u = vec![0usize; r_max as usize + 1];
            for r in 0..=r_max as usize {
                let lim = (scale * r * r) as u32;
                u[r] = table.iter().rposition(|e| e.d2 <= lim).map_or(0, |i| i + 1);
            }
            upto.push(u);
            tables.push(table);
        }
        let n = tables[0].len();
        SightTables { shape, tables, upto, r_max, hn: vec![0; n], hd: vec![1; n] }
    }

    /// Marks what the observers see, as `sight::compute` does. Returns the count of cells
    /// examined.
    pub fn compute(&mut self, w: &World, observers: &[Observer], players: usize, seen: &mut Vec<u8>) -> u64 {
        let g = &w.grid;
        let cells = g.cells();
        if seen.len() != players * cells {
            *seen = vec![0; players * cells];
        } else {
            seen.iter_mut().for_each(|s| *s = 0);
        }
        let scale: i64 = if self.shape == Shape::Hex { 4 } else { 1 };
        let mut examined = 0u64;
        let (wd, ht) = (g.width as i32, g.height as i32);
        // The lowest ground of each block of 16 x 16 cells. The game keeps it up to date as
        // terrain changes; here it is computed at the start and its time is measured with the
        // rest. An observer sees no farther than R0 plus its eye minus the lowest ground near
        // it (§10.6), so this bounds the cells it must visit exactly.
        const B: i32 = 16;
        let (bw, bh) = ((wd + B - 1) / B, (ht + B - 1) / B);
        let mut low = vec![i32::MAX; (bw * bh) as usize];
        for c in 0..cells {
            let (col, row) = g.col_row(c);
            let k = ((row / B) * bw + col / B) as usize;
            let gr = w.ground(c);
            if gr < low[k] {
                low[k] = gr;
            }
        }
        // Ground of each cell in one byte, and the index offset of every table entry for this
        // map width, so that an observer away from the map edge needs no edge check.
        let surface: Vec<i8> = (0..cells).map(|c| w.ground(c) as i8).collect();
        let deltas: Vec<Vec<isize>> = self
            .tables
            .iter()
            .map(|tb| tb.iter().map(|e| e.drow as isize * g.width as isize + e.dcol as isize).collect())
            .collect();
        for o in observers {
            let eye = w.ground(o.cell) + 1;
            let (oc, or) = g.col_row(o.cell);
            // First bound from the lowest ground anywhere, then from the blocks it covers.
            let wide = (o.r0 + eye).min(self.r_max) + 1;
            let mut lowest = i32::MAX;
            for by in ((or - wide).max(0) / B)..=((or + wide).min(ht - 1) / B) {
                for bx in ((oc - wide).max(0) / B)..=((oc + wide).min(wd - 1) / B) {
                    lowest = lowest.min(low[(by * bw + bx) as usize]);
                }
            }
            let reach = (o.r0 + (eye - lowest).max(0)).min(self.r_max);
            let t = if self.shape == Shape::Hex { (or & 1) as usize } else { 0 };
            let table = &self.tables[t];
            let end = self.upto[t][reach as usize];
            let base = o.player as usize * cells;
            seen[base + o.cell] = 1;
            // Hex rows lie 0.866 cell widths apart, so a radius of R widths spans up to 1.155 R
            // rows; 6/5 R + 2 bounds rows and columns on both grids.
            let margin = reach * 6 / 5 + 2;
            if oc >= margin && or >= margin && oc + margin < wd && or + margin < ht {
                let d = &deltas[t];
                let oi = o.cell as isize;
                for i in 0..end {
                    let e = table[i];
                    let cell = (oi + d[i]) as usize;
                    let tg = surface[cell] as i32;
                    let (sn, sd) = (tg - eye, e.depth as i32);
                    let (pn, pd) = if e.parent == u32::MAX {
                        (i32::MIN / 4, 1)
                    } else {
                        (self.hn[e.parent as usize], self.hd[e.parent as usize])
                    };
                    if sn as i64 * pd as i64 >= pn as i64 * sd as i64 {
                        self.hn[i] = sn;
                        self.hd[i] = sd;
                        let h = (eye - tg).max(0) as i64;
                        let rr = o.r0 as i64 + h;
                        if (e.d2 as i64) <= scale * rr * rr {
                            seen[base + cell] = 1;
                        }
                    } else {
                        self.hn[i] = pn;
                        self.hd[i] = pd;
                    }
                }
                examined += end as u64;
                continue;
            }
            for i in 0..end {
                let e = table[i];
                let (c, r) = (oc + e.dcol as i32, or + e.drow as i32);
                if c < 0 || r < 0 || c >= wd || r >= ht {
                    // Outside the map: its line ends here, so nothing behind it is visible.
                    self.hn[i] = i32::MAX / 4;
                    self.hd[i] = 1;
                    continue;
                }
                examined += 1;
                let cell = r as usize * g.width + c as usize;
                let tg = w.ground(cell);
                let (sn, sd) = (tg - eye, e.depth as i32);
                let (pn, pd) = if e.parent == u32::MAX {
                    (i32::MIN / 4, 1)
                } else {
                    (self.hn[e.parent as usize], self.hd[e.parent as usize])
                };
                // Visible if sn/sd >= pn/pd.
                let clear = sn as i64 * pd as i64 >= pn as i64 * sd as i64;
                if clear {
                    self.hn[i] = sn;
                    self.hd[i] = sd;
                    let h = (eye - tg).max(0) as i64;
                    let rr = o.r0 as i64 + h;
                    if (e.d2 as i64) <= scale * rr * rr {
                        seen[base + cell] = 1;
                    }
                } else {
                    self.hn[i] = pn;
                    self.hd[i] = pd;
                }
            }
        }
        examined
    }
}

/// Index offsets of the table entries for one map width, and for each table the entry index of
/// every offset (column, row) within the tables' square, for task HX-19.
pub struct Deltas {
    width: usize,
    delta: Vec<Vec<isize>>,
    side: i32,
    index: Vec<Vec<u32>>,
}

/// What one observer's computation read: its reach, the half side `wide` of the window of
/// blocks whose lowest ground it read, the count of table entries it examined and its table.
#[derive(Clone, Copy, Default)]
pub struct Read {
    pub reach: i32,
    pub wide: i32,
    pub end: u32,
    pub table: u8,
}

impl SightTables {
    /// Added for task HX-19; `compute` is unchanged.
    pub fn deltas(&self, width: usize) -> Deltas {
        // Offsets lie within the square of side 2 r_max + 5 that `new` builds the tables on;
        // the index covers twice that side, centred on the observer.
        let h = 2 * self.r_max + 5;
        let side = 2 * h + 1;
        let mut index = Vec::new();
        for tb in &self.tables {
            let mut ix = vec![u32::MAX; (side * side) as usize];
            for (i, e) in tb.iter().enumerate() {
                let k = (e.drow as i32 + h) * side + (e.dcol as i32 + h);
                ix[k as usize] = i as u32;
            }
            index.push(ix);
        }
        Deltas {
            width,
            delta: self
                .tables
                .iter()
                .map(|tb| tb.iter().map(|e| e.drow as isize * width as isize + e.dcol as isize).collect())
                .collect(),
            side,
            index,
        }
    }

    /// One observer of `compute`, for task HX-19: pushes to `out` the cells it marks, its own
    /// cell first, exactly as `compute` marks them. `surface` is the ground of every cell and
    /// `low` the lowest ground of every block of 16 x 16 cells, both kept up to date by the
    /// caller. Returns what the computation read.
    pub fn observe(&mut self, g: &Grid, surface: &[i8], low: &[i32], d: &Deltas, cell: usize, r0: i32, out: &mut Vec<u32>) -> Read {
        debug_assert_eq!(d.width, g.width);
        const B: i32 = 16;
        let scale: i64 = if self.shape == Shape::Hex { 4 } else { 1 };
        let (wd, ht) = (g.width as i32, g.height as i32);
        let bw = (wd + B - 1) / B;
        let eye = surface[cell] as i32 + 1;
        let (oc, or) = g.col_row(cell);
        let wide = (r0 + eye).min(self.r_max) + 1;
        let mut lowest = i32::MAX;
        for by in ((or - wide).max(0) / B)..=((or + wide).min(ht - 1) / B) {
            for bx in ((oc - wide).max(0) / B)..=((oc + wide).min(wd - 1) / B) {
                lowest = lowest.min(low[(by * bw + bx) as usize]);
            }
        }
        let reach = (r0 + (eye - lowest).max(0)).min(self.r_max);
        let t = if self.shape == Shape::Hex { (or & 1) as usize } else { 0 };
        let table = &self.tables[t];
        let end = self.upto[t][reach as usize];
        out.push(cell as u32);
        let margin = reach * 6 / 5 + 2;
        let inside = oc >= margin && or >= margin && oc + margin < wd && or + margin < ht;
        let dl = &d.delta[t];
        for i in 0..end {
            let e = table[i];
            let c = if inside {
                (cell as isize + dl[i]) as usize
            } else {
                let (c, r) = (oc + e.dcol as i32, or + e.drow as i32);
                if c < 0 || r < 0 || c >= wd || r >= ht {
                    self.hn[i] = i32::MAX / 4;
                    self.hd[i] = 1;
                    continue;
                }
                r as usize * g.width + c as usize
            };
            let tg = surface[c] as i32;
            let (sn, sd) = (tg - eye, e.depth as i32);
            let (pn, pd) = if e.parent == u32::MAX {
                (i32::MIN / 4, 1)
            } else {
                (self.hn[e.parent as usize], self.hd[e.parent as usize])
            };
            if sn as i64 * pd as i64 >= pn as i64 * sd as i64 {
                self.hn[i] = sn;
                self.hd[i] = sd;
                let h = (eye - tg).max(0) as i64;
                let rr = r0 as i64 + h;
                if (e.d2 as i64) <= scale * rr * rr {
                    out.push(c as u32);
                }
            } else {
                self.hn[i] = pn;
                self.hd[i] = pd;
            }
        }
        Read { reach, wide, end: end as u32, table: t as u8 }
    }

    /// True if the computation of an observer at `cell` that returned `rd` read the ground of
    /// cell `c`: `c` is the observer's own cell or one of the table entries it examined.
    pub fn examined(&self, g: &Grid, d: &Deltas, cell: usize, rd: &Read, c: usize) -> bool {
        if c == cell {
            return true;
        }
        let (oc, or) = g.col_row(cell);
        let (cc, cr) = g.col_row(c);
        let (dc, dr) = (cc - oc, cr - or);
        let h = (d.side - 1) / 2;
        if dc < -h || dc > h || dr < -h || dr > h {
            return false;
        }
        let i = d.index[rd.table as usize][((dr + h) * d.side + dc + h) as usize];
        i != u32::MAX && i < rd.end
    }
}
