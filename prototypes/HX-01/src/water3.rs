//! Water flow of `spec/W2-water.md` version 3, task HX-27 (`docs/measurements/hex-tick-exact.md`):
//! only the due bodies of water are formed and taken, each from the full prisms at the start of
//! the flow, in prism order of their first prisms; receivers, distances, donors and pairs as
//! W-WATER.011 to W-WATER.014. Water is held in `World::water` (one bit per prism: the entry of
//! `water.full`). Inflow sources are `water::Spring` values: `col` and `k` give the source
//! prism, `inflow` the whole prisms per update (the amount per update of W-WATER.007), `owed`
//! the counted inflow in whole prisms. The displaced prisms of W-WATER.005 are not handled: the
//! scenarios that use this module never add soil to a full prism.
//!
//! Prism order (W-WATER.015) is the order of the prism index `cell * levels + level`, because a
//! cell's index is `row * width + column`.
use crate::terrain::World;
use crate::water::Spring;
use alloc::collections::BinaryHeap;
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Reverse;

pub struct Water3 {
    levels: usize,
    /// `water.changed` of each cell, with the list of the cells whose value is true.
    changed: Vec<bool>,
    changed_list: Vec<u32>,
    /// Number of the current flow, and per cell the flow in which the cell became a changed
    /// cell of that flow (W-WATER.016).
    flow: u32,
    flow_mark: Vec<u32>,
    /// Per prism: the flow in which a move filled it, the flow in which a move emptied it.
    filled: Vec<u32>,
    emptied: Vec<u32>,
    /// Per prism: the body of the current flow it belongs to (valid if `label_flow` is the
    /// current flow).
    label: Vec<u32>,
    label_flow: Vec<u32>,
    /// Prisms of the bodies of the current flow: body b holds `prisms[start[b]..start[b + 1]]`.
    prisms: Vec<u32>,
    start: Vec<u32>,
    first: Vec<u32>,
    heap: BinaryHeap<Reverse<(u32, u32)>>,
    stack: Vec<u32>,
    /// Per prism: the take in which it became a receiver, and the take of its distance.
    rmark: Vec<u32>,
    dmark: Vec<u32>,
    dist: Vec<u32>,
    take: u32,
    recv: Vec<u64>,
    by_level: Vec<Vec<u64>>,
    queue: Vec<u32>,
    /// Cells whose water changed in the last updates, with their water before the first change
    /// (for fog memory); the caller clears it.
    pub log: Vec<(u32, u16)>,
    log_mark: Vec<u32>,
    log_epoch: u32,
    /// Every-body probe of `W2-water.md` section 9: every cell is changed at the start of each
    /// flow, so that every body is due.
    pub every_body: bool,
    pub moves: u64,
    pub bodies: u64,
    pub body_prisms: u64,
}

impl Water3 {
    /// The rule for map `w`, with every cell changed (W-WATER.002).
    pub fn new(w: &World) -> Water3 {
        let cells = w.grid.cells();
        let l = w.levels;
        Water3 {
            levels: l,
            changed: vec![true; cells],
            changed_list: (0..cells as u32).collect(),
            flow: 0,
            flow_mark: vec![0; cells],
            filled: vec![0; cells * l],
            emptied: vec![0; cells * l],
            label: vec![0; cells * l],
            label_flow: vec![0; cells * l],
            prisms: Vec::new(),
            start: Vec::new(),
            first: Vec::new(),
            heap: BinaryHeap::new(),
            stack: Vec::new(),
            rmark: vec![0; cells * l],
            dmark: vec![0; cells * l],
            dist: vec![0; cells * l],
            take: 0,
            recv: Vec::new(),
            by_level: vec![Vec::new(); l + 1],
            queue: Vec::new(),
            log: Vec::new(),
            log_mark: vec![0; cells],
            log_epoch: 1,
            every_body: false,
            moves: 0,
            bodies: 0,
            body_prisms: 0,
        }
    }

    /// W-WATER.017: a rule changed the entry or the material of a prism of cell `c`.
    #[inline]
    pub fn touch(&mut self, c: usize) {
        if !self.changed[c] {
            self.changed[c] = true;
            self.changed_list.push(c as u32);
        }
    }

    /// Starts a new log period for `log` (one per tick of the caller).
    pub fn new_log(&mut self) {
        self.log.clear();
        self.log_epoch = self.log_epoch.wrapping_add(1);
        if self.log_epoch == 0 {
            self.log_mark.iter_mut().for_each(|m| *m = 0);
            self.log_epoch = 1;
        }
    }

    #[inline]
    fn note(&mut self, w: &World, c: usize) {
        if self.log_mark[c] != self.log_epoch {
            self.log_mark[c] = self.log_epoch;
            self.log.push((c as u32, w.water[c]));
        }
    }

    /// Sets the entry of prism `p` to `full`, marks its cell (W-WATER.017) and the log.
    #[inline]
    fn set(&mut self, w: &mut World, p: usize, full: bool) {
        let (c, k) = (p / self.levels, p % self.levels);
        self.note(w, c);
        if full {
            w.water[c] |= 1 << k;
        } else {
            w.water[c] &= !(1 << k);
        }
        self.touch(c);
    }

    #[inline]
    fn full(w: &World, p: usize, l: usize) -> bool {
        w.water[p / l] & (1 << (p % l)) != 0
    }

    #[inline]
    fn dry_open(w: &World, p: usize, l: usize) -> bool {
        w.dry_open(p / l) & (1 << (p % l)) != 0
    }

    /// Whether prism `p` was a full prism at the start of the current flow.
    #[inline]
    fn start_full(&self, w: &World, p: usize) -> bool {
        self.emptied[p] == self.flow || (Self::full(w, p, self.levels) && self.filled[p] != self.flow)
    }

    /// The face neighbours of prism `p` (W-WATER.004), written to `out`; returns their count.
    #[inline]
    fn faces(w: &World, p: usize, l: usize, out: &mut [usize; 8]) -> usize {
        let (c, k) = (p / l, p % l);
        let mut nb = [0usize; 8];
        let m = w.grid.sides(c, &mut nb);
        let mut n = 0;
        for &x in &nb[..m] {
            out[n] = x * l + k;
            n += 1;
        }
        if k > 0 {
            out[n] = p - 1;
            n += 1;
        }
        if k + 1 < l {
            out[n] = p + 1;
            n += 1;
        }
        n
    }

    /// One update tick of `step_water`: W-WATER.007, W-WATER.008 and the flow W-WATER.009.
    /// `sources` must be in ascending order of their keys (row, column, level).
    pub fn update(&mut self, w: &mut World, sources: &mut [Spring]) {
        let l = self.levels;
        // W-WATER.007 and W-WATER.018 (a).
        for s in sources.iter_mut() {
            let before = s.owed;
            s.owed = s.owed.min(1) + s.inflow;
            if before < 1 && s.owed >= 1 {
                let c = s.col;
                if !self.changed[c] {
                    self.changed[c] = true;
                    self.changed_list.push(c as u32);
                }
            }
        }
        // W-WATER.008.
        for i in 0..sources.len() {
            let p = sources[i].col * l + sources[i].k;
            if sources[i].owed >= 1 && Self::dry_open(w, p, l) {
                self.set(w, p, true);
                sources[i].owed -= 1;
                sources[i].emitted += 1;
            }
        }
        // W-WATER.019.
        self.flow += 1;
        if self.every_body {
            for c in 0..w.grid.cells() {
                self.touch(c);
            }
        }
        let mut cells = core::mem::take(&mut self.changed_list);
        for &c in &cells {
            self.changed[c as usize] = false;
        }
        self.prisms.clear();
        self.start.clear();
        self.first.clear();
        self.heap.clear();
        cells.sort_unstable();
        for &c in &cells {
            self.cell_changed(w, c as usize);
        }
        cells.clear();
        // W-WATER.009: due bodies in prism order of their first prisms.
        let mut last: i64 = -1;
        let mut new_cells: Vec<u32> = cells;
        while let Some(Reverse((f, b))) = self.heap.pop() {
            if (f as i64) <= last {
                continue;
            }
            last = f as i64;
            new_cells.clear();
            self.take_body(w, b as usize, sources, &mut new_cells);
            for i in 0..new_cells.len() {
                let c = new_cells[i] as usize;
                self.cell_changed(w, c);
            }
        }
        new_cells.clear();
        if self.changed_list.is_empty() {
            self.changed_list = new_cells;
        }
    }

    /// Cell `c` becomes a changed cell of the current flow: forms the bodies of the full prisms
    /// at the start of the flow in `c` and its neighbouring cells that have no body yet.
    fn cell_changed(&mut self, w: &World, c: usize) {
        if self.flow_mark[c] == self.flow {
            return;
        }
        self.flow_mark[c] = self.flow;
        let l = self.levels;
        let mut nb = [0usize; 8];
        let m = w.grid.sides(c, &mut nb);
        nb[m] = c;
        for &x in &nb[..m + 1] {
            for k in 0..l {
                let p = x * l + k;
                if self.label_flow[p] != self.flow && self.start_full(w, p) {
                    self.form(w, p);
                }
            }
        }
    }

    /// Forms the body of prism `p` (W-WATER.010) and queues it by its first prism.
    fn form(&mut self, w: &World, p: usize) {
        let l = self.levels;
        let b = self.start.len() as u32;
        self.start.push(self.prisms.len() as u32);
        self.label_flow[p] = self.flow;
        self.label[p] = b;
        self.stack.clear();
        self.stack.push(p as u32);
        let mut first = p as u32;
        let mut f = [0usize; 8];
        while let Some(v) = self.stack.pop() {
            self.prisms.push(v);
            first = first.min(v);
            let n = Self::faces(w, v as usize, l, &mut f);
            for &q in &f[..n] {
                if self.label_flow[q] != self.flow && self.start_full(w, q) {
                    self.label_flow[q] = self.flow;
                    self.label[q] = b;
                    self.stack.push(q as u32);
                }
            }
        }
        self.first.push(first);
        self.bodies += 1;
        self.body_prisms += (self.prisms.len() - self.start[b as usize] as usize) as u64;
        self.heap.push(Reverse((first, b)));
    }

    #[inline]
    fn in_body(&self, q: usize, b: usize) -> bool {
        self.label_flow[q] == self.flow && self.label[q] as usize == b
    }

    /// Takes body `b`: W-WATER.011 to W-WATER.014. Pushes the cells whose entries its moves
    /// changed to `out`.
    fn take_body(&mut self, w: &mut World, b: usize, sources: &mut [Spring], out: &mut Vec<u32>) {
        let l = self.levels;
        self.take = self.take.wrapping_add(1);
        let t = self.take;
        let (s0, s1) = (self.start[b] as usize, if b + 1 < self.start.len() { self.start[b + 1] as usize } else { self.prisms.len() });
        // W-WATER.011: receivers, keyed (receiving level, level, prism index).
        self.recv.clear();
        let mut f = [0usize; 8];
        for i in s0..s1 {
            let v = self.prisms[i] as usize;
            let n = Self::faces(w, v, l, &mut f);
            for &q in &f[..n] {
                if self.rmark[q] != t && Self::dry_open(w, q, l) {
                    self.rmark[q] = t;
                    let z = q % l;
                    let rl = if z > 0 && Self::dry_open(w, q - 1, l) { z - 1 } else { z };
                    self.recv.push(((rl as u64) << 56) | ((z as u64) << 48) | q as u64);
                }
            }
        }
        if self.recv.is_empty() {
            return;
        }
        self.recv.sort_unstable();
        // W-WATER.012: distances from the first receiver.
        let r0 = (self.recv[0] & 0xFFFF_FFFF_FFFF) as usize;
        self.queue.clear();
        let n = Self::faces(w, r0, l, &mut f);
        for &q in &f[..n] {
            if self.in_body(q, b) && self.dmark[q] != t {
                self.dmark[q] = t;
                self.dist[q] = 1;
                self.queue.push(q as u32);
            }
        }
        let mut h = 0;
        while h < self.queue.len() {
            let v = self.queue[h] as usize;
            h += 1;
            let dv = self.dist[v];
            let n = Self::faces(w, v, l, &mut f);
            for &q in &f[..n] {
                if self.in_body(q, b) && self.dmark[q] != t {
                    self.dmark[q] = t;
                    self.dist[q] = dv + 1;
                    self.queue.push(q as u32);
                }
            }
        }
        // W-WATER.013: donor prisms per level, by descending distance, then prism order.
        for v in self.by_level.iter_mut() {
            v.clear();
        }
        for i in s0..s1 {
            let v = self.prisms[i] as usize;
            debug_assert_eq!(self.dmark[v], t, "every prism of a body has a distance");
            let key = (((u32::MAX - self.dist[v]) as u64) << 32) | v as u64;
            self.by_level[v % l].push(key);
        }
        // W-WATER.014: pairs, level by level from the highest donor level.
        let mut k = 0usize;
        let mut level = l as i64;
        'levels: while level >= 0 {
            let z = level as usize;
            level -= 1;
            let mut list = core::mem::take(&mut self.by_level[z]);
            list.sort_unstable();
            for &key in &list {
                if k >= self.recv.len() {
                    self.by_level[z] = list;
                    break 'levels;
                }
                let r = self.recv[k];
                let (rq, rl) = ((r & 0xFFFF_FFFF_FFFF) as usize, (r >> 56) as usize);
                if z <= rl {
                    self.by_level[z] = list;
                    break 'levels;
                }
                let d = (key & 0xFFFF_FFFF) as usize;
                self.set(w, rq, true);
                self.filled[rq] = self.flow;
                self.set(w, d, false);
                self.emptied[d] = self.flow;
                out.push((rq / l) as u32);
                out.push((d / l) as u32);
                self.moves += 1;
                k += 1;
            }
            self.by_level[z] = list;
            // Donor places of the sources whose source prism belongs to the body and whose
            // source level plus 1 is z, in ascending order of their keys.
            if z >= 1 {
                for si in 0..sources.len() {
                    let sp = sources[si].col * l + sources[si].k;
                    if sources[si].k + 1 != z || !self.in_body(sp, b) {
                        continue;
                    }
                    let places = sources[si].owed;
                    for _ in 0..places {
                        if k >= self.recv.len() {
                            break 'levels;
                        }
                        let r = self.recv[k];
                        let rq = (r & 0xFFFF_FFFF_FFFF) as usize;
                        let rz = ((r >> 48) & 0xFF) as usize;
                        if sources[si].k < rz {
                            break 'levels;
                        }
                        self.set(w, rq, true);
                        self.filled[rq] = self.flow;
                        sources[si].owed -= 1;
                        sources[si].emitted += 1;
                        out.push((rq / l) as u32);
                        self.moves += 1;
                        k += 1;
                    }
                }
            }
        }
    }
}
