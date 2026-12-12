//! Target search of task HX-19 on the hex grid (`docs/measurements/hex-speed-gaps.md`,
//! scenario 1). Each unit finds the nearest unit of another player whose centre lies within its
//! range (GDD §10.2), measured between centres in cell widths; of equally near units the one
//! with the lowest identifier. The direct method compares each unit with every unit; the fast
//! method reads only the lists of units of the blocks of 16 x 16 cells that a rectangle around
//! the range circle touches. Both give the same targets.
use crate::units::Unit;
use alloc::vec;
use alloc::vec::Vec;

/// No target.
pub const NONE: u32 = u32::MAX;
/// Side of a block in cells.
pub const B: i32 = 16;

/// Four times the squared distance between the centres of two hex cells given in odd-r offset
/// coordinates, in squared cell widths: with x in half widths and y in rows,
/// (2 dq + dr)^2 + 3 dr^2, as `Grid::within`.
#[inline]
pub fn d4(ac: i32, ar: i32, bc: i32, br: i32) -> i64 {
    let aq = ac - ((ar - (ar & 1)) >> 1);
    let bq = bc - ((br - (br & 1)) >> 1);
    let dq = (bq - aq) as i64;
    let dr = (br - ar) as i64;
    let x = 2 * dq + dr;
    x * x + 3 * dr * dr
}

/// True if a centre at `d4` (from `d4`) lies within `range10` tenths of a cell width:
/// d4 / 4 <= (range10 / 10)^2.
#[inline]
pub fn within10(d4: i64, range10: i64) -> bool {
    d4 * 100 <= 4 * range10 * range10
}

/// The direct method: `out[i]` = target of unit i, or `NONE`.
pub fn direct(units: &[Unit], out: &mut Vec<u32>) {
    out.clear();
    for u in units {
        let (uc, ur, r) = (u.col as i32, u.row as i32, u.range10 as i64);
        let mut best = (i64::MAX, NONE);
        for (j, e) in units.iter().enumerate() {
            if e.player == u.player {
                continue;
            }
            let d = d4(uc, ur, e.col as i32, e.row as i32);
            if d < best.0 && within10(d, r) {
                best = (d, j as u32);
            }
        }
        out.push(best.1);
    }
}

/// Lists of the units standing in each block.
pub struct Blocks {
    bw: i32,
    bh: i32,
    lists: Vec<Vec<u32>>,
    block_of: Vec<u32>,
}

impl Blocks {
    pub fn new(width: usize, height: usize, units: &[Unit]) -> Blocks {
        let bw = (width as i32 + B - 1) / B;
        let bh = (height as i32 + B - 1) / B;
        let mut b = Blocks { bw, bh, lists: vec![Vec::new(); (bw * bh) as usize], block_of: Vec::new() };
        for (i, u) in units.iter().enumerate() {
            let k = b.block(u.col as i32, u.row as i32);
            b.lists[k].push(i as u32);
            b.block_of.push(k as u32);
        }
        b
    }
    #[inline]
    fn block(&self, col: i32, row: i32) -> usize {
        ((row / B) * self.bw + col / B) as usize
    }
    /// Moves unit `i` to the list of the block it now stands in, if that block changed.
    #[inline]
    pub fn update(&mut self, i: u32, u: &Unit) {
        let k = self.block(u.col as i32, u.row as i32);
        let old = self.block_of[i as usize] as usize;
        if k != old {
            let l = &mut self.lists[old];
            let at = l.iter().position(|&x| x == i).unwrap();
            l.swap_remove(at);
            self.lists[k].push(i);
            self.block_of[i as usize] = k as u32;
        }
    }
    /// Calls `f(unit)` for every unit of every block that the rectangle around a circle of
    /// `range10` tenths of a cell width around (col, row) touches. A centre within the circle
    /// lies at most 2 range / sqrt 3 rows and range + 1/2 columns away; 1,155/10,000 bounds
    /// 2 / sqrt 3 / 10 from above.
    #[inline]
    pub fn around<F: FnMut(u32)>(&self, col: i32, row: i32, range10: i32, width: i32, height: i32, mut f: F) {
        let dr = range10 * 1155 / 10_000 + 1;
        let dc = range10 / 10 + 1;
        let (r0, r1) = ((row - dr).max(0) / B, (row + dr).min(height - 1) / B);
        let (c0, c1) = ((col - dc).max(0) / B, (col + dc).min(width - 1) / B);
        for by in r0..=r1 {
            for bx in c0..=c1 {
                for &j in &self.lists[(by * self.bw + bx) as usize] {
                    f(j);
                }
            }
        }
        let _ = self.bh;
    }
}

/// The fast method: `out[i]` = target of unit i, or `NONE`.
pub fn fast(units: &[Unit], blocks: &Blocks, width: i32, height: i32, out: &mut Vec<u32>) {
    out.clear();
    for i in 0..units.len() {
        out.push(fast_one(units, blocks, i, width, height));
    }
}

/// The fast method for unit `i` alone: its target, or `NONE`. It reads the units and the block
/// lists and writes nothing, so that task HX-21 can run it as jobs over ranges of units.
#[inline]
pub fn fast_one(units: &[Unit], blocks: &Blocks, i: usize, width: i32, height: i32) -> u32 {
    let u = &units[i];
    let (uc, ur, r) = (u.col as i32, u.row as i32, u.range10 as i64);
    let mut best = (i64::MAX, NONE);
    blocks.around(uc, ur, u.range10 as i32, width, height, |j| {
        let e = &units[j as usize];
        if e.player == u.player {
            return;
        }
        let d = d4(uc, ur, e.col as i32, e.row as i32);
        if within10(d, r) && (d < best.0 || (d == best.0 && j < best.1)) {
            best = (d, j);
        }
    });
    best.1
}

/// Blast query, direct: every unit of any player whose centre lies within `radius10` tenths of
/// a cell width of (col, row), in ascending identifier.
pub fn blast_direct(units: &[Unit], col: i32, row: i32, radius10: i64, out: &mut Vec<u32>) {
    out.clear();
    for (j, e) in units.iter().enumerate() {
        if within10(d4(col, row, e.col as i32, e.row as i32), radius10) {
            out.push(j as u32);
        }
    }
}

/// Blast query, fast: the same units through the block lists, sorted by identifier.
pub fn blast_fast(units: &[Unit], blocks: &Blocks, col: i32, row: i32, radius10: i64, width: i32, height: i32, out: &mut Vec<u32>) {
    out.clear();
    blocks.around(col, row, radius10 as i32, width, height, |j| {
        let e = &units[j as usize];
        if within10(d4(col, row, e.col as i32, e.row as i32), radius10) {
            out.push(j);
        }
    });
    out.sort_unstable();
}
