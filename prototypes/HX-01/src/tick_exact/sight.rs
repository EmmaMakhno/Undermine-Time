//! Task HX-30 (`docs/measurements/hex-tick-exact.md`, section "Fourth run: sight"): part 5 of
//! the tick (sight and fog memory) with the observer computation of `sight_keep.rs`. A child
//! module of `tick_exact`; a `Sim` made by `Sim::new_sight` runs `sight_keep` instead of
//! `Sim::sight`, which stays as it was. Everything else of the tick of task HX-29 is unchanged.
//!
//! The four steps, and why each gives the state of `Sim::sight`:
//!
//! 1. **Finding the observers to compute.** The code of `Sim::sight`, unchanged: the same
//!    observers are computed.
//! 2. **Computation** as jobs: the reach of each observer (main thread), then the observers
//!    sorted by row parity, then reach (largest first), then identifier, cut into batches of up
//!    to 8 of one parity (`sight_keep::observe_batch`), one job per batch. Each observer's sets
//!    do not depend on the other observers of its batch, so neither the batches nor the thread
//!    count change a set. In the same job, `sight_keep::diff` compares the new bit sets of each
//!    observer with the bit sets of its last computation.
//! 3. **Counts**, on the main thread, observers in ascending identifier as in `Sim::sight`: only
//!    the differences are applied. A cell is added to a player's list of cells whose ground came
//!    into sight (`entered`) exactly when its ground count rises from 0, as before: a cell whose
//!    ground the observer sees before and after had a count of at least 1 before the observer,
//!    so `Sim::sight` did not add it either. Within one observer the cells of that list come in
//!    ascending cell number instead of the order of the tree; the list is only used to drop fog
//!    entries and to mark cells as seen after all column changes of the tick are kept, and
//!    neither depends on the order.
//! 4. **Fog memory.** The code of `Sim::sight`, unchanged.
use super::*;
use crate::sight_keep::{self as sk_mod, diff, Bits, KeepTables, KeepWork, Lane, ADD_GROUND, ADD_UNIT, CELL, LANES, SUB_GROUND, SUB_UNIT};
use alloc::boxed::Box;

/// Times of the steps of part 5 in the last tick, in nanoseconds. `diff` is the time of the
/// differences inside the jobs, summed over the threads (time of the threads, not of the clock),
/// and is part of `compute`.
#[derive(Clone, Copy, Default, Debug)]
pub struct SightTimes {
    pub find: u64,
    pub compute: u64,
    pub diff: u64,
    pub count: u64,
    pub fog: u64,
}

/// Counts of part 5, summed over the run.
#[derive(Clone, Copy, Default, Debug)]
pub struct SightCounts {
    pub batches: u64,
    /// Entries of the differences.
    pub changed: u64,
    /// Observers computed whose cell is the cell of their last computation, and observers
    /// computed whose counts did not change.
    pub same_cell: u64,
    pub unchanged: u64,
}

/// The outputs of one batch: per lane the new bit sets and the differences.
pub struct BatchOut {
    bits: [Box<Bits>; LANES],
    diffs: [Vec<u32>; LANES],
    diff_ns: u64,
}

impl BatchOut {
    fn new() -> BatchOut {
        BatchOut { bits: core::array::from_fn(|_| Box::new([[0u64; sk_mod::ROWS]; 2])), diffs: Default::default(), diff_ns: 0 }
    }
}

/// The state of the sight of task HX-30.
pub struct SightKeep {
    pub kt: KeepTables,
    /// Per entity: the bit sets of its last computation, made at its cell `Sim::at`.
    pub bits: Vec<Box<Bits>>,
    work: Slots<KeepWork>,
    out: Slots<BatchOut>,
    /// The lanes in batch order with the identifier of each, and the first lane and lane count
    /// of each batch.
    lanes: Vec<Lane>,
    ids: Vec<u32>,
    batches: Vec<(u32, u32)>,
    /// Per entity: the batch and lane of its last computation in this tick.
    lane_of: Vec<(u32, u8)>,
    keys: Vec<(u8, i32, u32)>,
    pub sub: SightTimes,
    pub sc: SightCounts,
}

impl Sim {
    /// The tick loop of task HX-29 (route rules) with the sight of task HX-30.
    pub fn new_sight(cfg: Config, rc: rules::RulesCfg, threads: usize) -> Sim {
        let mut s = Sim::new_rules(cfg, rc, threads);
        let kt = KeepTables::new(&s.lt, s.g.width);
        let n = s.pop.units.len();
        assert_eq!(kt.max_depth, s.ot.max_depth, "the same reach reads the same cells");
        // `Sim::new` computed every observer with `sight_obs`; its lists become bit sets. Not timed.
        let width = s.g.width as i32;
        let mut bits = Vec::with_capacity(n);
        for i in 0..n {
            let mut b: Box<Bits> = Box::new([[0u64; sk_mod::ROWS]; 2]);
            let (oc, or) = s.g.col_row(s.at[i] as usize);
            for &e in &s.lists[i] {
                let c = (e & !GROUND) as i32;
                let (dc, dr) = (c % width - oc, c / width - or);
                sk_mod::set_bit(&mut b, sk_mod::UNIT, dc, dr);
                if e & GROUND != 0 {
                    sk_mod::set_bit(&mut b, sk_mod::GROUND, dc, dr);
                }
            }
            bits.push(b);
            s.lists[i] = Vec::new();
        }
        s.sight_keep = Some(Box::new(SightKeep {
            kt,
            bits,
            work: Slots::new((0..threads).map(|_| KeepWork::new()).collect()),
            out: Slots::new(Vec::new()),
            lanes: Vec::new(),
            ids: Vec::new(),
            batches: Vec::new(),
            lane_of: vec![(0, 0); n],
            keys: Vec::new(),
            sub: SightTimes::default(),
            sc: SightCounts::default(),
        }));
        s
    }

    /// Part 5 with the sight of task HX-30.
    pub(super) fn sight_keep(&mut self, host: &dyn Host) {
        let t0 = host.now();
        // Step 1: the code of `Sim::sight`.
        self.entered.clear();
        let moved = core::mem::take(&mut self.moved);
        for &(i, _) in &moved {
            let k = self.sight_block(self.pop.units[i as usize].cell as usize);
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
        self.moved = moved;
        let (wd, ht) = (self.g.width as i32, self.g.height as i32);
        let bh = (ht + SB - 1) / SB;
        let wb = (self.window + SB - 1) / SB;
        for gi in 0..self.ground_changes.len() {
            let (c, gn) = self.ground_changes[gi];
            let (c, gn) = (c as usize, gn as i32);
            let old = self.surface[c] as i32;
            self.surface[c] = gn as u8;
            let k = self.sight_block(c);
            if gn < self.low[k] {
                self.low[k] = gn;
            } else if old == self.low[k] && gn > old {
                let (col, row) = self.g.col_row(c);
                let (c0, r0) = (col / SB * SB, row / SB * SB);
                let mut m = i32::MAX;
                for r in r0..(r0 + SB).min(ht) {
                    for cc in c0..(c0 + SB).min(wd) {
                        m = m.min(self.surface[r as usize * self.g.width + cc as usize] as i32);
                    }
                }
                self.low[k] = m;
            }
            let (kx, ky) = ((k as i32) % self.bw, (k as i32) / self.bw);
            for by in (ky - wb).max(0)..=(ky + wb).min(bh - 1) {
                for bx in (kx - wb).max(0)..=(kx + wb).min(self.bw - 1) {
                    let b = (by * self.bw + bx) as usize;
                    for j in 0..self.obs_lists[b].len() {
                        let i = self.obs_lists[b][j];
                        if !self.dirty[i as usize] && self.affects(i as usize, c, gn) {
                            self.mark(i);
                        }
                    }
                }
            }
        }
        let t1 = host.now();
        // Steps 2 and 3.
        self.sight_compute_keep(host);
        let t3 = host.now();
        // Step 4: the code of `Sim::sight`.
        let cells = self.g.cells();
        let water_log = match &mut self.keep {
            Some(k) => core::mem::take(&mut k.log),
            None => core::mem::take(&mut self.water.log),
        };
        for &(c, wold) in &water_log {
            let c = c as usize;
            self.col_changes.push((c as u32, Column { solid: self.w.solid[c], water: wold, blocked: self.w.blocked[c] }));
        }
        match &mut self.keep {
            Some(k) => k.log = water_log,
            None => self.water.log = water_log,
        }
        for &(c, old) in &self.col_changes {
            let c = c as usize;
            for p in 0..PLAYERS {
                if self.seen_ever[p * cells + c] && self.counts_ground[p * cells + c] == 0 {
                    self.fog.changed_unseen(p, c, old);
                }
            }
        }
        for &(p, c) in &self.entered {
            self.fog.seen(p as usize, c as usize);
            self.seen_ever[p as usize * cells + c as usize] = true;
        }
        let t4 = host.now();
        let sk = self.sight_keep.as_mut().unwrap();
        sk.sub.find = t1 - t0;
        sk.sub.fog = t4 - t3;
    }

    /// Steps 2 and 3: the marked observers in batches as jobs, then the differences counted in
    /// ascending identifier.
    fn sight_compute_keep(&mut self, host: &dyn Host) {
        let t1 = host.now();
        let mut list = core::mem::take(&mut self.dirty_list);
        list.sort_unstable();
        let sk = self.sight_keep.as_mut().unwrap();
        // Batches: parity, then reach (largest first), then identifier.
        sk.keys.clear();
        for &i in &list {
            let u = &self.pop.units[i as usize];
            let reach = sk.kt.reach(&self.g, &self.surface, &self.low, self.bw, u.cell as usize, u.r0 as i32);
            sk.keys.push(((u.row & 1) as u8, -reach, i));
        }
        sk.keys.sort_unstable();
        sk.lanes.clear();
        sk.ids.clear();
        sk.batches.clear();
        let mut x = 0usize;
        while x < sk.keys.len() {
            let par = sk.keys[x].0;
            let start = sk.lanes.len() as u32;
            let mut n = 0u32;
            while x < sk.keys.len() && sk.keys[x].0 == par && (n as usize) < LANES {
                let (_, nr, i) = sk.keys[x];
                let u = &self.pop.units[i as usize];
                sk.lane_of[i as usize] = (sk.batches.len() as u32, n as u8);
                sk.lanes.push(Lane { cell: u.cell as usize, r0: u.r0 as i32, reach: -nr });
                sk.ids.push(i);
                n += 1;
                x += 1;
            }
            sk.batches.push((start, n));
        }
        while sk.out.len() < sk.batches.len() {
            sk.out.push(BatchOut::new());
        }
        {
            let (kt, lt, g, surface, work, out, lanes, ids, batches, olds, at) = (&sk.kt, &self.lt, &self.g, &self.surface, &sk.work, &sk.out, &sk.lanes, &sk.ids, &sk.batches, &sk.bits, &self.at);
            let oreach = &self.reach;
            let width = g.width;
            each(host, batches.len(), 1, &|tid, b| {
                let wk = unsafe { work.get(tid) };
                let bo = unsafe { out.get(b) };
                let (s, n) = batches[b];
                let (s, n) = (s as usize, n as usize);
                // Read the old bit sets before the computation, so that the differences find
                // them in the cache (this changes no value).
                let mut touch = 0u64;
                for l in 0..n {
                    let i = ids[s + l] as usize;
                    let ob: &Bits = &olds[i];
                    let sp = kt.span[oreach[i] as usize] as usize;
                    for k in sk_mod::MID as usize - sp..=sk_mod::MID as usize + sp {
                        touch ^= ob[0][k] ^ ob[1][k];
                    }
                }
                core::hint::black_box(touch);
                kt.observe_batch(lt, g, surface, &lanes[s..s + n], wk, &mut bo.bits[..n]);
                let ta = host.now();
                for l in 0..n {
                    let i = ids[s + l] as usize;
                    bo.diffs[l].clear();
                    let (os, ns) = (kt.span[oreach[i] as usize], kt.span[lanes[s + l].reach as usize]);
                    diff(&olds[i], at[i] as usize, os, &bo.bits[l], lanes[s + l].cell, ns, width, kt.col_max, &mut bo.diffs[l]);
                }
                bo.diff_ns = host.now() - ta;
            });
        }
        let t2 = host.now();
        let mut diff_ns = 0u64;
        for b in 0..sk.batches.len() {
            diff_ns += sk.out.at(b).diff_ns;
        }
        sk.sc.batches += sk.batches.len() as u64;
        let cells = self.g.cells();
        for &i in &list {
            let i = i as usize;
            let (b, l) = sk.lane_of[i];
            let bo = sk.out.at(b as usize);
            let l = l as usize;
            let u = self.pop.units[i];
            let base = u.player as usize * cells;
            for &e in &bo.diffs[l] {
                let c = (e & CELL) as usize;
                if e & ADD_UNIT != 0 {
                    self.counts_unit[base + c] += 1;
                } else if e & SUB_UNIT != 0 {
                    self.counts_unit[base + c] -= 1;
                }
                if e & ADD_GROUND != 0 {
                    let x = &mut self.counts_ground[base + c];
                    if *x == 0 {
                        self.entered.push((u.player, c as u32));
                    }
                    *x += 1;
                } else if e & SUB_GROUND != 0 {
                    self.counts_ground[base + c] -= 1;
                }
            }
            sk.sc.changed += bo.diffs[l].len() as u64;
            if self.at[i] == u.cell {
                sk.sc.same_cell += 1;
            }
            if bo.diffs[l].is_empty() {
                sk.sc.unchanged += 1;
            }
            core::mem::swap(&mut sk.bits[i], &mut bo.bits[l]);
            self.at[i] = u.cell;
            self.reach[i] = sk.lanes[(sk.batches[b as usize].0 as usize) + l].reach;
            self.eye[i] = self.surface[u.cell as usize] as i32 + 1;
            self.dirty[i] = false;
        }
        self.counts.observers += list.len() as u64;
        list.clear();
        self.dirty_list = list;
        let t3 = host.now();
        sk.sub.compute = t2 - t1;
        sk.sub.diff = diff_ns;
        sk.sub.count = t3 - t2;
    }
}

impl Sim {
    /// The two sets of observer `i` from its last computation, as cell numbers in ascending
    /// order: the cells where it sees a unit, and the cells whose ground it sees (its own cell
    /// in both). For the sight of tasks HX-27 to HX-29 and of task HX-30 (for the tests).
    pub fn observer_sets(&self, i: usize) -> (Vec<u32>, Vec<u32>) {
        let (mut unit, mut ground) = (Vec::new(), Vec::new());
        match &self.sight_keep {
            None => {
                for &e in &self.lists[i] {
                    unit.push(e & !GROUND);
                    if e & GROUND != 0 {
                        ground.push(e & !GROUND);
                    }
                }
            }
            Some(sk) => {
                let w = self.g.width as i64;
                let (oc, or) = ((self.at[i] as i64) % w, (self.at[i] as i64) / w);
                let sp = sk.kt.span[self.reach[i] as usize] as i64;
                let m = sk_mod::MID as i64;
                for k in m - sp..=m + sp {
                    for (set, out) in [(sk_mod::UNIT, &mut unit), (sk_mod::GROUND, &mut ground)] {
                        let mut x = sk.bits[i][set][k as usize];
                        while x != 0 {
                            let b = x.trailing_zeros() as i64;
                            out.push(((or - m + k) * w + oc - m + b) as u32);
                            x &= x - 1;
                        }
                    }
                }
            }
        }
        unit.sort_unstable();
        ground.sort_unstable();
        (unit, ground)
    }

    /// The two sets of every observer computed in full on the present map with `sight_obs`
    /// (task HX-27), in the form of `observer_sets` (for the tests).
    pub fn observers_full(&self) -> Vec<(Vec<u32>, Vec<u32>)> {
        let mut wk = ObsWork::new();
        let mut out = Vec::new();
        let mut all = Vec::with_capacity(self.pop.units.len());
        for u in &self.pop.units {
            out.clear();
            self.ot.observe(&self.lt, &self.g, &self.surface, &self.low, self.bw, u.cell as usize, u.r0 as i32, &mut wk, &mut out);
            let (mut unit, mut ground) = (Vec::new(), Vec::new());
            for &e in &out {
                unit.push(e & !GROUND);
                if e & GROUND != 0 {
                    ground.push(e & !GROUND);
                }
            }
            unit.sort_unstable();
            ground.sort_unstable();
            all.push((unit, ground));
        }
        all
    }
}
