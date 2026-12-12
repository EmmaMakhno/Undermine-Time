//! Target finding of task HX-24 on the hex grid (`docs/measurements/hex-targets.md`, group 1).
//! Every method here finds, for each unit, the nearest unit of another player whose centre lies
//! within its range (GDD §10.2); of equally near units the one with the lowest identifier
//! (`spec/README.md`, condition 5); none if no such unit exists. They give the same targets as
//! `targets::direct` and differ only in the work they do:
//!
//! - `search16_range`: the 16-block method of task HX-19, one unit range at a time (B16, D-B16).
//! - `StepSets`: the players that stepped in each block in one tick, for searching again only on
//!   change (A, AB).
//! - `Blocks8`: 8-blocks with lists sorted by cell index and an early end (B, D-B).
//! - `Reach8`: per 8-block and player, the units of other players within the largest range (C).
use crate::targets::{d4, within10, Blocks, NONE};
use crate::units::{Unit, PLAYERS};
use alloc::vec;
use alloc::vec::Vec;

/// Side of an 8-block in cells.
pub const B8: i32 = 8;
/// The largest range of §10.2 in tenths of a cell width: 4.6 + 0.4 x 6 soldiers.
pub const RANGE10_MAX: i32 = 70;

/// The largest value of `d4` (four times the squared distance in cell widths) that still lies
/// within `range10` tenths of a cell width: `within10(d, range10)` holds exactly for
/// d <= `limit(range10)`.
#[inline]
pub fn limit(range10: i64) -> i64 {
    4 * range10 * range10 / 100
}

/// Rows and columns around a centre that the rectangle of `Blocks::around` spans for a circle
/// of `range10` tenths of a cell width (task HX-19): (rows, columns).
#[inline]
pub fn rect(range10: i32) -> (i32, i32) {
    (range10 * 1155 / 10_000 + 1, range10 / 10 + 1)
}

/// Twice the column of a cell centre in cell widths (its x in half cell widths) in odd-r offset
/// coordinates: odd rows lie half a cell to the right (§3.2).
#[inline]
fn x2(col: i32, row: i32) -> i32 {
    2 * col + (row & 1)
}

/// A lower bound of `d4` from the centre (col, row) to any centre in the block of side `bs` at
/// block column `bx` and block row `by`: the gap in half widths along x and in rows along y.
#[inline]
pub fn block_lb(col: i32, row: i32, bx: i32, by: i32, bs: i32) -> i64 {
    let x = x2(col, row);
    let (x0, x1) = (2 * bx * bs, 2 * (bx * bs + bs - 1) + 1);
    let (y0, y1) = (by * bs, by * bs + bs - 1);
    let dx = if x < x0 { x0 - x } else if x > x1 { x - x1 } else { 0 } as i64;
    let dy = if row < y0 { y0 - row } else if row > y1 { row - y1 } else { 0 } as i64;
    dx * dx + 3 * dy * dy
}

/// Keeps the better of the best so far and candidate `j` at `d`: the smaller distance, and of
/// equal distances the lower identifier. The best starts at (`limit`, `NONE`), so that only
/// units within range are taken.
#[inline]
fn better(best: &mut (i64, u32), d: i64, j: u32) {
    if d < best.0 || (d == best.0 && j < best.1) {
        *best = (d, j);
    }
}

// ---------------------------------------------------------------------------------------------
// B16: the 16-block method of HX-19, per unit.

/// Target of unit `i` through the 16-block lists of HX-19.
#[inline]
pub fn search16(units: &[Unit], blocks: &Blocks, i: usize, width: i32, height: i32) -> u32 {
    let u = &units[i];
    let (uc, ur) = (u.col as i32, u.row as i32);
    let mut best = (limit(u.range10 as i64), NONE);
    blocks.around(uc, ur, u.range10 as i32, width, height, |j| {
        let e = &units[j as usize];
        if e.player != u.player {
            better(&mut best, d4(uc, ur, e.col as i32, e.row as i32), j);
        }
    });
    best.1
}

/// Targets of units `lo..hi` through the 16-block lists, written to `out[0..hi - lo]`.
pub fn search16_range(units: &[Unit], blocks: &Blocks, width: i32, height: i32, lo: usize, hi: usize, out: &mut [u32]) {
    for i in lo..hi {
        out[i - lo] = search16(units, blocks, i, width, height);
    }
}

// ---------------------------------------------------------------------------------------------
// A and AB: the players that stepped in each block in this tick.

/// For each block of side `bs`, the set of players (one bit each) with a unit that stepped out
/// of, into or within the block in this tick.
pub struct StepSets {
    bs: i32,
    bw: i32,
    sets: Vec<u8>,
    marked: Vec<u32>,
}

impl StepSets {
    pub fn new(width: usize, height: usize, bs: i32) -> StepSets {
        let bw = (width as i32 + bs - 1) / bs;
        let bh = (height as i32 + bs - 1) / bs;
        StepSets { bs, bw, sets: vec![0; (bw * bh) as usize], marked: Vec::new() }
    }
    /// Empties every set; done at the start of each tick.
    pub fn clear(&mut self) {
        for &k in &self.marked {
            self.sets[k as usize] = 0;
        }
        self.marked.clear();
    }
    /// Records that a unit of `player` stepped out of or into the cell (col, row).
    #[inline]
    pub fn mark(&mut self, col: i32, row: i32, player: u8) {
        let k = ((row / self.bs) * self.bw + col / self.bs) as usize;
        if self.sets[k] == 0 {
            self.marked.push(k as u32);
        }
        self.sets[k] |= 1 << player;
    }
    /// Records the steps of one tick: `moved` holds (unit, cell before the step).
    pub fn record(&mut self, units: &[Unit], moved: &[(u32, u32)], width: usize) {
        self.clear();
        for &(i, old) in moved {
            let u = &units[i as usize];
            self.mark((old as usize % width) as i32, (old as usize / width) as i32, u.player);
            self.mark(u.col as i32, u.row as i32, u.player);
        }
    }
    /// True if a block that the search rectangle of unit `u` touches holds a player other than
    /// the unit's own. The rectangle holds every centre within range, so a unit for which this
    /// is false, and which did not step, has the same units within its range at the same
    /// distances as in the previous tick.
    #[inline]
    pub fn enemy_stepped(&self, u: &Unit, width: i32, height: i32) -> bool {
        if self.marked.is_empty() {
            return false;
        }
        let (col, row) = (u.col as i32, u.row as i32);
        let (dr, dc) = rect(u.range10 as i32);
        let (r0, r1) = ((row - dr).max(0) / self.bs, (row + dr).min(height - 1) / self.bs);
        let (c0, c1) = ((col - dc).max(0) / self.bs, (col + dc).min(width - 1) / self.bs);
        let others = !(1u8 << u.player);
        for by in r0..=r1 {
            for bx in c0..=c1 {
                if self.sets[(by * self.bw + bx) as usize] & others != 0 {
                    return true;
                }
            }
        }
        false
    }
}

/// Method A: searching again only on change, on 16-blocks. `out` holds the targets of the
/// previous tick (or anything, with `first` set) and receives those of this tick; `stepped[i]`
/// is true if unit i stepped in this tick. Returns the number of searches made.
pub fn changed16(units: &[Unit], blocks: &Blocks, sets: &StepSets, stepped: &[bool], first: bool, width: i32, height: i32, out: &mut Vec<u32>) -> u32 {
    if first {
        out.clear();
        out.resize(units.len(), NONE);
    }
    let mut n = 0;
    for i in 0..units.len() {
        if first || stepped[i] || sets.enemy_stepped(&units[i], width, height) {
            out[i] = search16(units, blocks, i, width, height);
            n += 1;
        }
    }
    n
}

/// Method AB: method A with its sets on 8-blocks and its searches by `Blocks8`.
pub fn changed8(units: &[Unit], blocks: &Blocks8, sets: &StepSets, stepped: &[bool], first: bool, width: i32, height: i32, out: &mut Vec<u32>) -> u32 {
    if first {
        out.clear();
        out.resize(units.len(), NONE);
    }
    let mut n = 0;
    for i in 0..units.len() {
        if first || stepped[i] || sets.enemy_stepped(&units[i], width, height) {
            out[i] = blocks.search(units, i, width, height);
            n += 1;
        }
    }
    n
}

// ---------------------------------------------------------------------------------------------
// B: 8-blocks, lists sorted by cell index, early end.

/// Lists of the units standing in each 8-block, as (cell index, unit), sorted ascending.
pub struct Blocks8 {
    bw: i32,
    bh: i32,
    width: i32,
    lists: Vec<Vec<(u32, u32)>>,
}

impl Blocks8 {
    pub fn new(width: usize, height: usize, units: &[Unit]) -> Blocks8 {
        let bw = (width as i32 + B8 - 1) / B8;
        let bh = (height as i32 + B8 - 1) / B8;
        let mut b = Blocks8 { bw, bh, width: width as i32, lists: vec![Vec::new(); (bw * bh) as usize] };
        for (i, u) in units.iter().enumerate() {
            let k = b.block(u.col as i32, u.row as i32);
            b.lists[k].push((u.cell, i as u32));
        }
        for l in b.lists.iter_mut() {
            l.sort_unstable();
        }
        b
    }
    #[inline]
    fn block(&self, col: i32, row: i32) -> usize {
        ((row / B8) * self.bw + col / B8) as usize
    }
    /// Moves unit `i`, which stepped from cell `old` to the cell of `u`, to its place in the
    /// sorted lists.
    pub fn update(&mut self, i: u32, old: u32, u: &Unit) {
        let w = self.width as u32;
        let ko = self.block((old % w) as i32, (old / w) as i32);
        let l = &mut self.lists[ko];
        let at = l.binary_search(&(old, i)).unwrap();
        l.remove(at);
        let kn = self.block(u.col as i32, u.row as i32);
        let l = &mut self.lists[kn];
        let at = l.binary_search(&(u.cell, i)).unwrap_err();
        l.insert(at, (u.cell, i));
    }
    /// Target of unit `i`. The 8-blocks of the rectangle that can hold a centre within range
    /// are visited in ascending lower bound of the distance (equal bounds by block number); the
    /// search ends once the next bound exceeds the distance of the best unit found. In a list
    /// only the entries in the rows of the range are read; they lie together because the list
    /// is sorted by cell index, which is row times width plus column.
    pub fn search(&self, units: &[Unit], i: usize, width: i32, height: i32) -> u32 {
        let u = &units[i];
        let (uc, ur) = (u.col as i32, u.row as i32);
        let lim = limit(u.range10 as i64);
        let (dr, dc) = rect(u.range10 as i32);
        let (rlo, rhi) = ((ur - dr).max(0), (ur + dr).min(height - 1));
        let (r0, r1) = (rlo / B8, rhi / B8);
        let (c0, c1) = ((uc - dc).max(0) / B8, (uc + dc).min(width - 1) / B8);
        // At most 4 x 4 blocks: the rectangle spans at most 19 rows and 17 columns.
        let mut order = [(0i64, 0u32); 16];
        let mut n = 0;
        for by in r0..=r1 {
            for bx in c0..=c1 {
                let lb = block_lb(uc, ur, bx, by, B8);
                if lb <= lim {
                    // Insertion in ascending (bound, block number).
                    let item = (lb, (by * self.bw + bx) as u32);
                    let mut at = n;
                    while at > 0 && order[at - 1] > item {
                        order[at] = order[at - 1];
                        at -= 1;
                    }
                    order[at] = item;
                    n += 1;
                }
            }
        }
        let (klo, khi) = ((rlo * self.width) as u32, ((rhi + 1) * self.width) as u32);
        let mut best = (lim, NONE);
        for &(lb, k) in &order[..n] {
            if lb > best.0 {
                break;
            }
            let l = &self.lists[k as usize];
            let start = l.partition_point(|&(c, _)| c < klo);
            for &(c, j) in &l[start..] {
                if c >= khi {
                    break;
                }
                let e = &units[j as usize];
                if e.player != u.player {
                    better(&mut best, d4(uc, ur, e.col as i32, e.row as i32), j);
                }
            }
        }
        let _ = self.bh;
        best.1
    }
}

/// Targets of units `lo..hi` through the 8-block lists, written to `out[0..hi - lo]`.
pub fn search8_range(units: &[Unit], blocks: &Blocks8, width: i32, height: i32, lo: usize, hi: usize, out: &mut [u32]) {
    for i in lo..hi {
        out[i - lo] = blocks.search(units, i, width, height);
    }
}

// ---------------------------------------------------------------------------------------------
// C: per 8-block and player, the units of other players within the largest range.

/// For each 8-block k and player p, `lists[k * PLAYERS + p]` holds every unit of another player
/// whose centre lies within `RANGE10_MAX` of some point of the block: its lower bound of `d4`
/// to the block is at most `limit(RANGE10_MAX)`. A unit of p standing in block k finds every
/// enemy within its range in that one list.
pub struct Reach8 {
    bw: i32,
    bh: i32,
    reach: i64,
    lists: Vec<Vec<u32>>,
}

impl Reach8 {
    pub fn new(width: usize, height: usize, units: &[Unit]) -> Reach8 {
        let bw = (width as i32 + B8 - 1) / B8;
        let bh = (height as i32 + B8 - 1) / B8;
        let mut r = Reach8 { bw, bh, reach: limit(RANGE10_MAX as i64), lists: vec![Vec::new(); (bw * bh) as usize * PLAYERS] };
        for (j, u) in units.iter().enumerate() {
            let (col, row) = (u.col as i32, u.row as i32);
            let (b0, b1, c0, c1) = r.blocks_near(col, row);
            for by in b0..=b1 {
                for bx in c0..=c1 {
                    if block_lb(col, row, bx, by, B8) <= r.reach {
                        r.add(bx, by, j as u32, u.player);
                    }
                }
            }
        }
        r
    }
    /// Block rows and columns that can hold a point within `RANGE10_MAX` of (col, row).
    #[inline]
    fn blocks_near(&self, col: i32, row: i32) -> (i32, i32, i32, i32) {
        let (dr, dc) = rect(RANGE10_MAX);
        (
            (row - dr).max(0) / B8,
            (row + dr).min(self.bh * B8 - 1) / B8,
            (col - dc).max(0) / B8,
            (col + dc).min(self.bw * B8 - 1) / B8,
        )
    }
    fn add(&mut self, bx: i32, by: i32, j: u32, player: u8) {
        let k = (by * self.bw + bx) as usize * PLAYERS;
        for p in 0..PLAYERS {
            if p != player as usize {
                self.lists[k + p].push(j);
            }
        }
    }
    fn remove(&mut self, bx: i32, by: i32, j: u32, player: u8) {
        let k = (by * self.bw + bx) as usize * PLAYERS;
        for p in 0..PLAYERS {
            if p != player as usize {
                let l = &mut self.lists[k + p];
                let at = l.iter().position(|&x| x == j).unwrap();
                l.swap_remove(at);
            }
        }
    }
    /// Unit `j` stepped from cell `old` to the cell of `u`: it is added to or removed from the
    /// lists of the blocks for which its being within reach changed.
    pub fn update(&mut self, j: u32, old: u32, u: &Unit, width: usize) {
        let (oc, or) = ((old as usize % width) as i32, (old as usize / width) as i32);
        let (nc, nr) = (u.col as i32, u.row as i32);
        let (a0, a1, a2, a3) = self.blocks_near(oc, or);
        let (b0, b1, b2, b3) = self.blocks_near(nc, nr);
        for by in a0.min(b0)..=a1.max(b1) {
            for bx in a2.min(b2)..=a3.max(b3) {
                let was = block_lb(oc, or, bx, by, B8) <= self.reach;
                let is = block_lb(nc, nr, bx, by, B8) <= self.reach;
                if was && !is {
                    self.remove(bx, by, j, u.player);
                } else if is && !was {
                    self.add(bx, by, j, u.player);
                }
            }
        }
    }
    /// Target of unit `i`: the best of the list of its block and player.
    pub fn search(&self, units: &[Unit], i: usize) -> u32 {
        let u = &units[i];
        let (uc, ur) = (u.col as i32, u.row as i32);
        let k = ((ur / B8) * self.bw + uc / B8) as usize * PLAYERS + u.player as usize;
        let mut best = (limit(u.range10 as i64), NONE);
        for &j in &self.lists[k] {
            let e = &units[j as usize];
            better(&mut best, d4(uc, ur, e.col as i32, e.row as i32), j);
        }
        best.1
    }
}

/// True if unit `t` is a target that unit `u` may hold under the rule: another player's unit
/// whose centre lies within the range of `u`.
#[inline]
pub fn in_range(u: &Unit, t: &Unit) -> bool {
    t.player != u.player && within10(d4(u.col as i32, u.row as i32, t.col as i32, t.row as i32), u.range10 as i64)
}
