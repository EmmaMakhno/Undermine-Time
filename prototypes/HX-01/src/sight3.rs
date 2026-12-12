//! Sight computed again only on change, task HX-19 (`docs/measurements/hex-speed-gaps.md`,
//! scenario 4). Sight is the method of `sight2` (question Q-GEN-074, option 1). Each player
//! keeps, per cell, the count of its observers that see the cell; the cell is visible to the
//! player while the count is above 0. An observer is computed again only when it steps into
//! another cell, or when the ground changes in a cell its last computation read: a table entry
//! it examined, its own cell, or a cell of a block whose lowest ground changed and lay in the
//! window of blocks it read. Its old visible cells lower the counts and its new ones raise them.
//! The visible cells of every player are then the same as those of a full computation.
use crate::grid::Grid;
use crate::sight2::{Deltas, Read, SightTables};
use crate::terrain::World;
use crate::units::Unit;
use alloc::vec;
use alloc::vec::Vec;

const B: i32 = 16;

/// The lowest ground of every block of 16 x 16 cells, and the count of blocks along a row.
pub fn block_low(w: &World) -> (Vec<i32>, i32) {
    let g = &w.grid;
    let (wd, ht) = (g.width as i32, g.height as i32);
    let (bw, bh) = ((wd + B - 1) / B, (ht + B - 1) / B);
    let mut low = vec![i32::MAX; (bw * bh) as usize];
    for c in 0..g.cells() {
        let (col, row) = g.col_row(c);
        let k = ((row / B) * bw + col / B) as usize;
        low[k] = low[k].min(w.ground(c));
    }
    (low, bw)
}

/// A change of the ground of one cell in this tick.
#[derive(Clone, Copy)]
pub struct GroundChange {
    pub cell: u32,
    pub old: i8,
    pub new: i8,
}

pub struct SightChange {
    players: usize,
    cells: usize,
    pub counts: Vec<u16>,
    lists: Vec<Vec<u32>>,
    read: Vec<Read>,
    at: Vec<u32>,
    surface: Vec<i8>,
    low: Vec<i32>,
    bw: i32,
    obs_lists: Vec<Vec<u32>>,
    obs_block: Vec<u32>,
    dirty: Vec<bool>,
    dirty_list: Vec<u32>,
    scratch: Vec<u32>,
    /// (player, cell) whose count rose from 0 in the last call.
    pub entered: Vec<(u8, u32)>,
    pub recomputed: u64,
}

impl SightChange {
    /// Computes every observer once (not timed by the scenario).
    pub fn new(w: &World, t: &mut SightTables, d: &Deltas, units: &[Unit], players: usize) -> SightChange {
        let g = &w.grid;
        let cells = g.cells();
        let surface: Vec<i8> = (0..cells).map(|c| w.ground(c) as i8).collect();
        let (low, bw) = block_low(w);
        let bh = (g.height as i32 + B - 1) / B;
        let mut s = SightChange {
            players,
            cells,
            counts: vec![0; players * cells],
            lists: vec![Vec::new(); units.len()],
            read: vec![Read::default(); units.len()],
            at: units.iter().map(|u| u.cell).collect(),
            surface,
            low,
            bw,
            obs_lists: vec![Vec::new(); (bw * bh) as usize],
            obs_block: Vec::new(),
            dirty: vec![true; units.len()],
            dirty_list: (0..units.len() as u32).collect(),
            scratch: Vec::new(),
            entered: Vec::new(),
            recomputed: 0,
        };
        for (i, u) in units.iter().enumerate() {
            let k = s.block_of(g, u.cell as usize);
            s.obs_lists[k].push(i as u32);
            s.obs_block.push(k as u32);
        }
        s.recompute(g, t, d, units);
        s
    }

    #[inline]
    fn block_of(&self, g: &Grid, c: usize) -> usize {
        let (col, row) = g.col_row(c);
        ((row / B) * self.bw + col / B) as usize
    }

    #[inline]
    pub fn visible(&self, p: usize, c: usize) -> bool {
        self.counts[p * self.cells + c] > 0
    }

    #[inline]
    fn mark(&mut self, i: u32) {
        if !self.dirty[i as usize] {
            self.dirty[i as usize] = true;
            self.dirty_list.push(i);
        }
    }

    /// One tick: `moved` lists the units that stepped (unit, old cell), `changes` the ground
    /// changes of the tick in the order they were made. The world already holds them.
    pub fn tick(&mut self, g: &Grid, t: &mut SightTables, d: &Deltas, units: &[Unit], moved: &[(u32, u32)], changes: &[GroundChange]) {
        self.mark_changes(g, t, d, units, moved, changes);
        self.recompute(g, t, d, units);
    }

    /// The first part of `tick`, for task HX-21: clears `entered`, takes the steps and the
    /// ground changes and marks the observers to compute again, without computing them.
    pub fn mark_changes(&mut self, g: &Grid, t: &SightTables, d: &Deltas, units: &[Unit], moved: &[(u32, u32)], changes: &[GroundChange]) {
        self.entered.clear();
        for &(i, _) in moved {
            let u = &units[i as usize];
            let k = self.block_of(g, u.cell as usize);
            let old = self.obs_block[i as usize] as usize;
            if k != old {
                let l = &mut self.obs_lists[old];
                let p = l.iter().position(|&x| x == i).unwrap();
                l.swap_remove(p);
                self.obs_lists[k].push(i);
                self.obs_block[i as usize] = k as u32;
            }
            self.mark(i);
        }
        let (wd, ht) = (g.width as i32, g.height as i32);
        let bh = (ht + B - 1) / B;
        for ch in changes {
            let c = ch.cell as usize;
            self.surface[c] = ch.new;
            let k = self.block_of(g, c);
            let before = self.low[k];
            if (ch.new as i32) < before {
                self.low[k] = ch.new as i32;
            } else if ch.old as i32 == before && ch.new > ch.old {
                // The lowest cell may have risen: scan the block again.
                let (col, row) = g.col_row(c);
                let (c0, r0) = (col / B * B, row / B * B);
                let mut m = i32::MAX;
                for r in r0..(r0 + B).min(ht) {
                    for cc in c0..(c0 + B).min(wd) {
                        m = m.min(self.surface[r as usize * g.width + cc as usize] as i32);
                    }
                }
                self.low[k] = m;
            }
            let block_changed = self.low[k] != before;
            let (kx, ky) = ((k as i32) % self.bw, (k as i32) / self.bw);
            // A window reaches at most r_max + 1 cells from its observer, and a table entry
            // at most r_max: 3 blocks on each side cover both.
            for by in (ky - 3).max(0)..=(ky + 3).min(bh - 1) {
                for bx in (kx - 3).max(0)..=(kx + 3).min(self.bw - 1) {
                    let n = self.obs_lists[(by * self.bw + bx) as usize].len();
                    for j in 0..n {
                        let i = self.obs_lists[(by * self.bw + bx) as usize][j];
                        if self.dirty[i as usize] {
                            continue;
                        }
                        let oc_cell = self.at[i as usize] as usize;
                        let rd = self.read[i as usize];
                        let hit = if block_changed {
                            let (oc, or) = g.col_row(oc_cell);
                            let wide = rd.wide;
                            ky >= (or - wide).max(0) / B
                                && ky <= (or + wide).min(ht - 1) / B
                                && kx >= (oc - wide).max(0) / B
                                && kx <= (oc + wide).min(wd - 1) / B
                        } else {
                            false
                        };
                        if hit || t.examined(g, d, oc_cell, &rd, c) {
                            self.mark(i);
                        }
                    }
                }
            }
        }
    }

    /// Task HX-21: the observers marked by `mark_changes`, in ascending identifier. Each is
    /// computed by `SightTables::observe` on `surface()` and `low()`, which jobs on several
    /// threads may do, and then passed to `apply` in this order. The list is handed back with
    /// `give_back`.
    pub fn take_dirty(&mut self) -> Vec<u32> {
        let mut list = core::mem::take(&mut self.dirty_list);
        list.sort_unstable();
        list
    }

    /// Task HX-21: hands back the emptied list of `take_dirty`, to keep its memory.
    pub fn give_back(&mut self, mut list: Vec<u32>) {
        list.clear();
        self.dirty_list = list;
    }

    /// The ground of every cell, kept up to date by `mark_changes`.
    pub fn surface(&self) -> &[i8] {
        &self.surface
    }

    /// The lowest ground of every block, kept up to date by `mark_changes`.
    pub fn low(&self) -> &[i32] {
        &self.low
    }

    /// Task HX-21: takes the computation of observer `i` (its marked cells `new`, own cell first,
    /// and what it read) exactly as `recompute` does: new cells are counted before the old ones
    /// are removed. On return `new` holds the observer's old cells.
    pub fn apply(&mut self, i: usize, u: &Unit, new: &mut Vec<u32>, rd: Read) {
        self.dirty[i] = false;
        let base = u.player as usize * self.cells;
        for &c in new.iter() {
            let x = &mut self.counts[base + c as usize];
            if *x == 0 {
                self.entered.push((u.player, c));
            }
            *x += 1;
        }
        for &c in &self.lists[i] {
            self.counts[base + c as usize] -= 1;
        }
        core::mem::swap(&mut self.lists[i], new);
        self.read[i] = rd;
        self.at[i] = u.cell;
        self.recomputed += 1;
    }

    fn recompute(&mut self, g: &Grid, t: &mut SightTables, d: &Deltas, units: &[Unit]) {
        let mut list = core::mem::take(&mut self.dirty_list);
        list.sort_unstable();
        for &i in &list {
            let i = i as usize;
            self.dirty[i] = false;
            let u = &units[i];
            let base = u.player as usize * self.cells;
            // New cells are counted before old ones are removed, so a cell the observer sees
            // before and after never drops to 0.
            self.scratch.clear();
            let rd = t.observe(g, &self.surface, &self.low, d, u.cell as usize, u.r0 as i32, &mut self.scratch);
            for &c in &self.scratch {
                let x = &mut self.counts[base + c as usize];
                if *x == 0 {
                    self.entered.push((u.player, c));
                }
                *x += 1;
            }
            for &c in &self.lists[i] {
                self.counts[base + c as usize] -= 1;
            }
            core::mem::swap(&mut self.lists[i], &mut self.scratch);
            self.read[i] = rd;
            self.at[i] = u.cell;
            self.recomputed += 1;
        }
        list.clear();
        self.dirty_list = list;
        let _ = self.players;
    }

    /// Bytes of the state of this method: counts, visible lists, what each computation read,
    /// ground copy, block minima and block lists.
    pub fn bytes(&self) -> usize {
        self.counts.len() * 2
            + self.lists.iter().map(|l| l.capacity() * 4).sum::<usize>()
            + self.read.len() * core::mem::size_of::<Read>()
            + self.surface.len()
            + self.low.len() * 4
            + self.obs_lists.iter().map(|l| l.capacity() * 4).sum::<usize>()
    }
}
