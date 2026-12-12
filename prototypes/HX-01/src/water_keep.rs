//! Task HX-28 (`docs/measurements/hex-tick-exact.md`, section "Second run"): the flow of
//! `spec/W2-water.md` version 4 with the bodies of water kept between updates. It gives the
//! same water and the same counted inflows as `water3.rs` after every update (test
//! `tests/tick_fast.rs`), and so the same as the every-body probe.
//!
//! **What is kept.** For each full prism at the start of the last flow, the body of water it
//! belongs to (`label`); for each body, its prisms level by level and its first prism (the
//! smallest prism index, W-WATER.015); and for each body the sorted set of its receiver prisms
//! with their keys (receiving level, level, prism index) of W-WATER.011.
//!
//! **Bodies at the start of a flow** (W-WATER.010). The full prisms change between two flows
//! only in the changed cells of W-WATER.019 (every change of an entry of `water.full` marks its
//! cell, W-WATER.017). For each changed cell the full prisms at the start of the last flow are
//! compared with those now. A prism that became dry leaves its body; a prism that became full
//! joins the body of its full face neighbours, and joins their bodies into one if they belong
//! to several, or forms a body of its own if it has none. A body can split only where prisms
//! left it. The prisms that left one body fall into groups joined through faces; the full face
//! neighbours of a group in that body are its "witnesses". If the witnesses of every group are
//! still joined to each other through full prisms, the body did not split: every path inside
//! the old body between two prisms that stay full passes each group only between two
//! witnesses of that group, and joining only adds paths. Searches limited to `LOCAL_LIMIT`
//! prisms check this. Otherwise every part of the old body that is cut off holds a witness, and
//! the witnesses are sorted into bodies (`check_body`), forming a body again in full by
//! W-WATER.010 where a limited search cannot decide.
//!
//! **Receivers.** A receiver prism of a body is a dry open prism that is a face neighbour of a
//! prism of the body (W-WATER.011). Whether a prism q is a receiver of a body, and its key,
//! depend only on q, the prism below q, and the bodies of the face neighbours of q. So after
//! changes in a set of cells, only the prisms of those cells and their neighbouring cells are
//! computed again, and a prism whose face neighbour changes body is removed from every set and
//! computed again. This is also done after the moves of each body within a flow, so that a
//! body taken later reads the receivers as the earlier moves left them.
//!
//! **Moves** (W-WATER.013, W-WATER.014). A pair with a donor prism makes a move if the donor's
//! level lies above the receiving level of the receiver; the receivers come in ascending order
//! of receiving level and the donors in descending order of level, so the number of moves at a
//! donor level follows from the count of prisms at that level and the receiving levels alone.
//! If every prism of a level moves, the order inside the level (by distance, W-WATER.012) does
//! not change the result: all of them become dry. Only at the last level that moves, if some
//! but not all of its prisms move, are the distances computed (breadth-first from the first
//! receiver over the body) and the prisms with the largest distances, then the first in prism
//! order, give. A move sets its receiver full and its donor dry; the order of the moves of one
//! body changes no entry, no counted inflow and no changed cell.
//!
//! Inflow sources are `water::Spring` values as in `water3.rs`. The displaced prisms of
//! W-WATER.005 are not handled. A prism is full if its entry is true (as in `water3.rs`; the
//! scenarios never set the entry of a ground prism).
use crate::terrain::World;
use crate::water::Spring;
use alloc::collections::{BTreeSet, BinaryHeap};
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Reverse;

const NO: u32 = u32::MAX;
/// Bits of the prism index in a receiver key: key = receiving level << 26 | level << 22 | prism.
const PBITS: u32 = 22;
const PMASK: u32 = (1 << PBITS) - 1;
/// Largest count of prisms that a local search of a split check visits: the searches that join
/// the witnesses of one group, and the searches that sort the witnesses of a body.
pub const NEAR_LIMIT: usize = 64;
pub const LOCAL_LIMIT: usize = 512;

#[derive(Default)]
struct Body {
    /// Prisms of the body at each level.
    lv: Vec<Vec<u32>>,
    n: u32,
    first: u32,
    first_stale: bool,
    recv: BTreeSet<u32>,
}

pub struct WaterKeep {
    levels: usize,
    width: usize,
    height: usize,
    /// `water.changed` of each cell, with the list of the cells whose value is true.
    changed: Vec<bool>,
    changed_list: Vec<u32>,
    /// Per cell: the full prisms at the start of the last flow (bit k = level index k).
    prev: Vec<u16>,
    /// Per prism: its body (NO if it was not full at the start of the last flow), and its index
    /// in the level list of its body.
    label: Vec<u32>,
    pos: Vec<u32>,
    /// Per prism: the key under which it is in the receiver sets of the bodies of its face
    /// neighbours (NO if in none); per cell the mask of such prisms.
    rkey: Vec<u32>,
    regmask: Vec<u16>,
    bodies: Vec<Body>,
    free: Vec<u32>,
    /// Number of the current flow; per cell the flow in which it became a changed cell of that
    /// flow; per body the flow in which it was queued.
    flow: u32,
    flow_mark: Vec<u32>,
    queued: Vec<u32>,
    heap: BinaryHeap<Reverse<(u32, u32)>>,
    /// Prisms to compute again as receivers, and a mark per cell for the ring of changed cells.
    pending: Vec<u32>,
    ring_mark: Vec<u32>,
    ring_epoch: u32,
    /// Searches: a mark per prism, distances, a queue.
    mark: Vec<u32>,
    epoch: u32,
    dist: Vec<u32>,
    queue: Vec<u32>,
    /// Prisms that left a body at the start of the flow, with that body; witnesses per group.
    removed: Vec<(u32, u32)>,
    groups: Vec<(u32, u32, u32)>,
    witnesses: Vec<u32>,
    /// Cells whose water changed in the current period, with their water before the first change
    /// (for fog memory); the caller clears it with `new_log`.
    pub log: Vec<(u32, u16)>,
    log_mark: Vec<u32>,
    log_epoch: u32,
    pub moves: u64,
    pub taken: u64,
    /// Prisms visited by searches that formed a body again in full, and the count of such searches.
    pub reformed_prisms: u64,
    pub reforms: u64,
    pub splits: u64,
    pub distance_searches: u64,
}

#[inline]
fn bits(mut m: u16) -> impl Iterator<Item = usize> {
    core::iter::from_fn(move || {
        if m == 0 {
            None
        } else {
            let k = m.trailing_zeros() as usize;
            m &= m - 1;
            Some(k)
        }
    })
}

impl WaterKeep {
    /// The rule for map `w`, with every cell changed (W-WATER.002).
    pub fn new(w: &World) -> WaterKeep {
        let cells = w.grid.cells();
        let l = w.levels;
        assert!(cells * l <= 1 << PBITS && l <= 15, "prism index fits a receiver key");
        WaterKeep {
            levels: l,
            width: w.grid.width,
            height: w.grid.height,
            changed: vec![true; cells],
            changed_list: (0..cells as u32).collect(),
            prev: vec![0; cells],
            label: vec![NO; cells * l],
            pos: vec![0; cells * l],
            rkey: vec![NO; cells * l],
            regmask: vec![0; cells],
            bodies: Vec::new(),
            free: Vec::new(),
            flow: 0,
            flow_mark: vec![0; cells],
            queued: Vec::new(),
            heap: BinaryHeap::new(),
            pending: Vec::new(),
            ring_mark: vec![0; cells],
            ring_epoch: 0,
            mark: vec![0; cells * l],
            epoch: 0,
            dist: vec![0; cells * l],
            queue: Vec::new(),
            removed: Vec::new(),
            groups: Vec::new(),
            witnesses: Vec::new(),
            log: Vec::new(),
            log_mark: vec![0; cells],
            log_epoch: 1,
            moves: 0,
            taken: 0,
            reformed_prisms: 0,
            reforms: 0,
            splits: 0,
            distance_searches: 0,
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
    fn set(&mut self, w: &mut World, p: usize, full: bool) {
        let (c, k) = (p / self.levels, p % self.levels);
        if self.log_mark[c] != self.log_epoch {
            self.log_mark[c] = self.log_epoch;
            self.log.push((c as u32, w.water[c]));
        }
        if full {
            w.water[c] |= 1 << k;
        } else {
            w.water[c] &= !(1 << k);
        }
        self.touch(c);
    }

    /// The neighbouring cells of cell `c` (W-TERRAIN.021), written to `out`; returns their count.
    #[inline]
    fn sides(&self, c: usize, out: &mut [usize; 6]) -> usize {
        const EVEN: [(i32, i32); 6] = [(1, 0), (-1, 0), (0, -1), (-1, -1), (0, 1), (-1, 1)];
        const ODD: [(i32, i32); 6] = [(1, 0), (-1, 0), (1, -1), (0, -1), (1, 1), (0, 1)];
        let (col, row) = ((c % self.width) as i32, (c / self.width) as i32);
        let t = if row & 1 == 0 { &EVEN } else { &ODD };
        let mut n = 0;
        for &(dc, dr) in t {
            let (x, y) = (col + dc, row + dr);
            if x >= 0 && y >= 0 && (x as usize) < self.width && (y as usize) < self.height {
                out[n] = y as usize * self.width + x as usize;
                n += 1;
            }
        }
        n
    }

    /// The face neighbours of prism `p` (W-WATER.004); returns their count.
    #[inline]
    fn faces(&self, p: usize, out: &mut [usize; 8]) -> usize {
        let l = self.levels;
        let (c, k) = (p / l, p % l);
        let mut nb = [0usize; 6];
        let m = self.sides(c, &mut nb);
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

    /// A new number for the marks of a search.
    fn next_epoch(&mut self) -> u32 {
        self.epoch = self.epoch.wrapping_add(1);
        if self.epoch == 0 {
            self.mark.iter_mut().for_each(|m| *m = 0);
            self.epoch = 1;
        }
        self.epoch
    }

    // ----- Bodies -----

    fn new_body(&mut self) -> u32 {
        let l = self.levels;
        if let Some(b) = self.free.pop() {
            let body = &mut self.bodies[b as usize];
            debug_assert!(body.n == 0 && body.recv.is_empty());
            body.first = NO;
            body.first_stale = false;
            b
        } else {
            self.bodies.push(Body { lv: vec![Vec::new(); l], n: 0, first: NO, first_stale: false, recv: BTreeSet::new() });
            self.queued.push(0);
            (self.bodies.len() - 1) as u32
        }
    }

    #[inline]
    fn body_add(&mut self, b: u32, p: usize) {
        let k = p % self.levels;
        let body = &mut self.bodies[b as usize];
        self.pos[p] = body.lv[k].len() as u32;
        body.lv[k].push(p as u32);
        body.n += 1;
        if !body.first_stale && (p as u32) < body.first {
            body.first = p as u32;
        }
        self.label[p] = b;
    }

    #[inline]
    fn body_remove(&mut self, p: usize) {
        let k = p % self.levels;
        let b = self.label[p] as usize;
        let i = self.pos[p] as usize;
        let body = &mut self.bodies[b];
        body.lv[k].swap_remove(i);
        if i < body.lv[k].len() {
            let moved = body.lv[k][i] as usize;
            self.pos[moved] = i as u32;
        }
        body.n -= 1;
        if body.first == p as u32 {
            body.first_stale = true;
        }
        self.label[p] = NO;
        if body.n == 0 {
            debug_assert!(body.recv.is_empty());
            body.first = NO;
            body.first_stale = false;
            self.free.push(b as u32);
        }
    }

    fn first_of(&mut self, b: u32) -> u32 {
        let body = &mut self.bodies[b as usize];
        if body.first_stale {
            body.first = body.lv.iter().flat_map(|v| v.iter().copied()).min().unwrap_or(NO);
            body.first_stale = false;
        }
        body.first
    }

    // ----- Receivers -----

    /// The distinct bodies of the face neighbours of prism `q`; returns their count.
    #[inline]
    fn bodies_around(&self, q: usize, out: &mut [u32; 8]) -> usize {
        let mut f = [0usize; 8];
        let n = self.faces(q, &mut f);
        let mut m = 0;
        for &x in &f[..n] {
            let b = self.label[x];
            if b != NO && !out[..m].contains(&b) {
                out[m] = b;
                m += 1;
            }
        }
        m
    }

    /// Removes prism `q` from every receiver set and queues it to be computed again. Called
    /// before a face neighbour of `q` changes body.
    #[inline]
    fn unregister(&mut self, q: usize) {
        let key = self.rkey[q];
        if key == NO {
            return;
        }
        let mut bs = [0u32; 8];
        let m = self.bodies_around(q, &mut bs);
        for &b in &bs[..m] {
            let ok = self.bodies[b as usize].recv.remove(&key);
            debug_assert!(ok);
        }
        self.rkey[q] = NO;
        self.regmask[q / self.levels] &= !(1 << (q % self.levels));
        self.pending.push(q as u32);
    }

    /// Unregisters every face neighbour of prism `p` (before `p` changes body).
    #[inline]
    fn unregister_around(&mut self, p: usize) {
        let mut f = [0usize; 8];
        let n = self.faces(p, &mut f);
        for &q in &f[..n] {
            self.unregister(q);
        }
    }

    /// Computes prism `q` again: W-WATER.011 for the current water and the current bodies.
    fn recompute(&mut self, w: &World, q: usize) {
        let l = self.levels;
        let (c, z) = (q / l, q % l);
        let dry = w.dry_open(c);
        let mut key = NO;
        if dry & (1 << z) != 0 {
            let mut bs = [0u32; 8];
            if self.bodies_around(q, &mut bs) > 0 {
                let rl = if z > 0 && dry & (1 << (z - 1)) != 0 { z - 1 } else { z };
                key = ((rl as u32) << 26) | ((z as u32) << PBITS) | q as u32;
            }
        }
        if key == self.rkey[q] {
            return;
        }
        if self.rkey[q] != NO {
            self.unregister(q);
            self.pending.pop();
        }
        if key != NO {
            let mut bs = [0u32; 8];
            let m = self.bodies_around(q, &mut bs);
            for &b in &bs[..m] {
                self.bodies[b as usize].recv.insert(key);
            }
            self.rkey[q] = key;
            self.regmask[c] |= 1 << z;
        }
    }

    /// Computes again the prisms of the cells `cells` and their neighbouring cells that can be
    /// receivers or are in a receiver set, and every pending prism.
    fn refresh(&mut self, w: &World, cells: &[u32]) {
        let l = self.levels;
        self.ring_epoch = self.ring_epoch.wrapping_add(1);
        if self.ring_epoch == 0 {
            self.ring_mark.iter_mut().for_each(|m| *m = 0);
            self.ring_epoch = 1;
        }
        let e = self.ring_epoch;
        let mut nb = [0usize; 6];
        let mut nb2 = [0usize; 6];
        for &c in cells {
            let c = c as usize;
            let m = self.sides(c, &mut nb);
            for i in 0..=m {
                let x = if i < m { nb[i] } else { c };
                if self.ring_mark[x] == e {
                    continue;
                }
                self.ring_mark[x] = e;
                // Prisms of x with a face neighbour that belongs to a body.
                let mut adj = (self.prev[x] << 1) | (self.prev[x] >> 1);
                let m2 = self.sides(x, &mut nb2);
                for &y in &nb2[..m2] {
                    adj |= self.prev[y];
                }
                let cand = (w.dry_open(x) & adj) | self.regmask[x];
                for k in bits(cand) {
                    self.recompute(w, x * l + k);
                }
            }
        }
        while let Some(q) = self.pending.pop() {
            self.recompute(w, q as usize);
        }
    }

    // ----- Start of a flow: the bodies of W-WATER.010 -----

    /// Changes the kept bodies to the bodies of the full prisms now, for the changed cells
    /// `cells` (every cell whose full prisms can differ from those at the last flow).
    fn maintain(&mut self, w: &World, cells: &[u32]) {
        let l = self.levels;
        let mask = w.mask;
        // Prisms that became dry leave their bodies.
        self.removed.clear();
        for &c in cells {
            let c = c as usize;
            let gone = self.prev[c] & !(w.water[c] & mask);
            for k in bits(gone) {
                let p = c * l + k;
                let b = self.label[p];
                debug_assert!(b != NO);
                self.unregister_around(p);
                self.body_remove(p);
                self.removed.push((p as u32, b));
            }
        }
        // Groups of prisms that left one body, joined through faces, and their witnesses.
        self.groups.clear();
        self.witnesses.clear();
        if !self.removed.is_empty() {
            let e = self.next_epoch();
            // Mark the removed prisms with the epoch; dist holds their old body.
            for i in 0..self.removed.len() {
                let (p, b) = self.removed[i];
                self.mark[p as usize] = e;
                self.dist[p as usize] = b;
            }
            let seen = self.next_epoch();
            let mut f = [0usize; 8];
            for i in 0..self.removed.len() {
                let (p0, b) = self.removed[i];
                if self.mark[p0 as usize] != e {
                    continue;
                }
                let start = self.witnesses.len() as u32;
                self.mark[p0 as usize] = seen;
                self.queue.clear();
                self.queue.push(p0);
                let mut h = 0;
                while h < self.queue.len() {
                    let v = self.queue[h] as usize;
                    h += 1;
                    let n = self.faces(v, &mut f);
                    for &q in &f[..n] {
                        if self.mark[q] == e && self.dist[q] == b {
                            self.mark[q] = seen;
                            self.queue.push(q as u32);
                        } else if self.label[q] == b && self.mark[q] != seen {
                            self.mark[q] = seen;
                            self.witnesses.push(q as u32);
                        }
                    }
                }
                // The witness marks must not hide witnesses of a later group of another body.
                for j in start as usize..self.witnesses.len() {
                    let q = self.witnesses[j] as usize;
                    self.mark[q] = 0;
                }
                if self.witnesses.len() as u32 > start {
                    self.groups.push((b, start, self.witnesses.len() as u32));
                }
            }
        }
        // Prisms that became full join the bodies of their full face neighbours.
        for &c in cells {
            let c = c as usize;
            let now = w.water[c] & mask;
            let new = now & !self.prev[c];
            for k in bits(new) {
                let p = c * l + k;
                self.add_prism(p);
            }
        }
        for &c in cells {
            let c = c as usize;
            self.prev[c] = w.water[c] & mask;
        }
        // Split checks, one old body at a time.
        self.groups.sort_unstable();
        let mut i = 0;
        while i < self.groups.len() {
            let mut j = i + 1;
            while j < self.groups.len() && self.groups[j].0 == self.groups[i].0 {
                j += 1;
            }
            self.check_body(i, j);
            i = j;
        }
    }

    /// A prism that became full joins a body (W-WATER.010).
    fn add_prism(&mut self, p: usize) {
        let mut bs = [0u32; 8];
        let m = self.bodies_around(p, &mut bs);
        self.unregister(p);
        self.unregister_around(p);
        if m == 0 {
            let b = self.new_body();
            self.body_add(b, p);
            return;
        }
        // The largest body takes the others (fewest prisms relabelled), then the lowest number.
        let mut t = bs[0];
        for &b in &bs[1..m] {
            let (nb, nt) = (self.bodies[b as usize].n, self.bodies[t as usize].n);
            if nb > nt || (nb == nt && b < t) {
                t = b;
            }
        }
        for &b in &bs[..m] {
            if b != t {
                self.merge(b, t);
            }
        }
        self.body_add(t, p);
    }

    /// Moves every prism of body `b` to body `t`.
    fn merge(&mut self, b: u32, t: u32) {
        let keys: Vec<u32> = self.bodies[b as usize].recv.iter().copied().collect();
        for key in keys {
            self.unregister((key & PMASK) as usize);
        }
        debug_assert!(self.bodies[b as usize].recv.is_empty());
        let lv = core::mem::take(&mut self.bodies[b as usize].lv);
        for v in &lv {
            for &p in v {
                self.body_add(t, p as usize);
            }
        }
        let body = &mut self.bodies[b as usize];
        body.lv = lv;
        for v in body.lv.iter_mut() {
            v.clear();
        }
        body.n = 0;
        body.first = NO;
        body.first_stale = false;
        self.free.push(b);
    }

    /// Moves the prisms `set` of their body to a new body.
    fn split_off(&mut self, set: &[u32]) {
        self.splits += 1;
        for &p in set {
            self.unregister_around(p as usize);
        }
        let nb = self.new_body();
        for &p in set {
            self.body_remove(p as usize);
            self.body_add(nb, p as usize);
        }
    }

    /// Searches from prism `s` through the prisms of its body, until every prism of `want` is
    /// found or `limit` prisms were visited. Returns (all found, search ended because the body
    /// has no more prisms); the visited prisms are in `queue`.
    fn search(&mut self, s: usize, want: &[u32], limit: usize) -> (bool, bool) {
        let b = self.label[s];
        let e = self.next_epoch();
        let mut left = want.iter().filter(|&&q| q as usize != s).count();
        self.mark[s] = e;
        self.queue.clear();
        self.queue.push(s as u32);
        let mut h = 0;
        let mut f = [0usize; 8];
        while h < self.queue.len() {
            if left == 0 {
                return (true, false);
            }
            if self.queue.len() >= limit {
                return (false, false);
            }
            let v = self.queue[h] as usize;
            h += 1;
            let n = self.faces(v, &mut f);
            for &q in &f[..n] {
                if self.mark[q] != e && self.label[q] == b {
                    self.mark[q] = e;
                    self.queue.push(q as u32);
                    if want.contains(&(q as u32)) {
                        left -= 1;
                    }
                }
            }
        }
        (left == 0, true)
    }

    /// The split check of one old body, whose groups are `groups[gi..gj]`. Fast test: the
    /// witnesses of each group are joined (local searches); then the body did not split (module
    /// comment). Otherwise the witnesses of the body are sorted into the bodies they now belong
    /// to: a local search that finds every witness of its label confirms that label; a local
    /// search that ends without finding them has visited a whole body, which becomes a body of
    /// its own; a search that reaches the limit forms the whole label again (W-WATER.010).
    /// Every part of the old body that is cut off from the rest holds a witness, so afterwards
    /// every label that holds a witness is one body.
    fn check_body(&mut self, gi: usize, gj: usize) {
        let mut fast = true;
        for g in gi..gj {
            let (_, s, t) = self.groups[g];
            if t - s < 2 {
                continue;
            }
            let ws: Vec<u32> = self.witnesses[s as usize..t as usize].to_vec();
            if !self.joined(&ws) {
                fast = false;
                break;
            }
        }
        if fast {
            return;
        }
        let mut pending: Vec<u32> = Vec::new();
        for g in gi..gj {
            let (_, s, t) = self.groups[g];
            pending.extend_from_slice(&self.witnesses[s as usize..t as usize]);
        }
        pending.sort_unstable();
        pending.dedup();
        while let Some(&w) = pending.first() {
            let l = self.label[w as usize];
            let same: Vec<u32> = pending.iter().copied().filter(|&q| self.label[q as usize] == l).collect();
            if same.len() < 2 {
                pending.retain(|&q| q != w);
                continue;
            }
            let (all, ended) = self.search(w as usize, &same, LOCAL_LIMIT);
            if all {
                pending.retain(|&q| self.label[q as usize] != l);
                continue;
            }
            if ended {
                // The search visited a whole body: it becomes a body of its own.
                let set = core::mem::take(&mut self.queue);
                self.split_off(&set);
                self.queue = set;
                let nl = self.label[w as usize];
                pending.retain(|&q| self.label[q as usize] != nl);
                continue;
            }
            // Undecided: a limited search from another witness of the label that ends has
            // visited a whole body, which becomes a body of its own.
            let mut split = false;
            for &q in &same[1..] {
                let (_, ended2) = self.search(q as usize, &same, LOCAL_LIMIT);
                if ended2 {
                    let set = core::mem::take(&mut self.queue);
                    self.split_off(&set);
                    self.queue = set;
                    let nl = self.label[q as usize];
                    pending.retain(|&x| self.label[x as usize] != nl);
                    split = true;
                    break;
                }
            }
            if split {
                continue;
            }
            let made = self.reform(l);
            pending.retain(|&q| !made.contains(&self.label[q as usize]));
        }
    }

    /// Whether the prisms `ws` are joined through prisms of their body, found by searches of at
    /// most `NEAR_LIMIT` prisms from each of them (false: not found, which does not mean that
    /// they are not joined).
    fn joined(&mut self, ws: &[u32]) -> bool {
        let l0 = self.label[ws[0] as usize];
        if ws.iter().any(|&q| self.label[q as usize] != l0) {
            return false;
        }
        let mut uf: Vec<usize> = (0..ws.len()).collect();
        fn find(uf: &mut [usize], mut x: usize) -> usize {
            while uf[x] != x {
                uf[x] = uf[uf[x]];
                x = uf[x];
            }
            x
        }
        let mut sets = ws.len();
        let mut f = [0usize; 8];
        for i in 0..ws.len() {
            if sets == 1 {
                return true;
            }
            let e = self.next_epoch();
            let s = ws[i] as usize;
            self.mark[s] = e;
            self.queue.clear();
            self.queue.push(s as u32);
            let mut h = 0;
            while h < self.queue.len() && self.queue.len() < NEAR_LIMIT && sets > 1 {
                let v = self.queue[h] as usize;
                h += 1;
                let n = self.faces(v, &mut f);
                for &q in &f[..n] {
                    if self.mark[q] != e && self.label[q] == l0 {
                        self.mark[q] = e;
                        self.queue.push(q as u32);
                        if let Some(j) = ws.iter().position(|&x| x as usize == q) {
                            let (a, b) = (find(&mut uf, i), find(&mut uf, j));
                            if a != b {
                                uf[a] = b;
                                sets -= 1;
                            }
                        }
                    }
                }
            }
        }
        sets == 1
    }

    /// Forms the body `l` again in full (W-WATER.010): each part of it that is not joined to
    /// the part of its first listed prism becomes a body of its own. Returns the bodies made.
    fn reform(&mut self, l: u32) -> Vec<u32> {
        self.reforms += 1;
        let mut made = vec![l];
        let all: Vec<u32> = self.bodies[l as usize].lv.iter().flat_map(|v| v.iter().copied()).collect();
        self.reformed_prisms += all.len() as u64;
        let seen = self.next_epoch();
        let mut first = true;
        let mut f = [0usize; 8];
        for &p in &all {
            if self.mark[p as usize] == seen {
                continue;
            }
            // Flood fill of the part of p through prisms of the same label.
            let b = self.label[p as usize];
            let mut part: Vec<u32> = vec![p];
            self.mark[p as usize] = seen;
            let mut h = 0;
            while h < part.len() {
                let v = part[h] as usize;
                h += 1;
                let n = self.faces(v, &mut f);
                for &q in &f[..n] {
                    if self.mark[q] != seen && self.label[q] == b {
                        self.mark[q] = seen;
                        part.push(q as u32);
                    }
                }
            }
            if first {
                first = false;
            } else {
                self.split_off(&part);
                made.push(self.label[p as usize]);
            }
        }
        made
    }

    // ----- The update -----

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
            if sources[i].owed >= 1 && w.dry_open(sources[i].col) & (1 << sources[i].k) != 0 {
                self.set(w, p, true);
                sources[i].owed -= 1;
                sources[i].emitted += 1;
            }
        }
        // W-WATER.019.
        self.flow += 1;
        let mut cells = core::mem::take(&mut self.changed_list);
        for &c in &cells {
            self.changed[c as usize] = false;
        }
        self.maintain(w, &cells);
        self.refresh(w, &cells);
        self.heap.clear();
        for &c in &cells {
            self.cell_changed(c as usize);
        }
        // W-WATER.009: due bodies in prism order of their first prisms.
        let mut last: i64 = -1;
        let mut out: Vec<u32> = Vec::new();
        while let Some(Reverse((f, b))) = self.heap.pop() {
            if (f as i64) <= last {
                continue;
            }
            last = f as i64;
            out.clear();
            self.take_body(w, b, sources, &mut out);
            if !out.is_empty() {
                self.refresh(w, &out);
                for i in 0..out.len() {
                    self.cell_changed(out[i] as usize);
                }
            }
        }
        cells.clear();
        if self.changed_list.is_empty() {
            self.changed_list = cells;
        }
    }

    /// Cell `c` becomes a changed cell of the current flow (W-WATER.016): queues the bodies of
    /// the full prisms at the start of the flow in `c` and its neighbouring cells.
    fn cell_changed(&mut self, c: usize) {
        if self.flow_mark[c] == self.flow {
            return;
        }
        self.flow_mark[c] = self.flow;
        let l = self.levels;
        let mut nb = [0usize; 6];
        let m = self.sides(c, &mut nb);
        for i in 0..=m {
            let x = if i < m { nb[i] } else { c };
            for k in bits(self.prev[x]) {
                let b = self.label[x * l + k];
                if self.queued[b as usize] != self.flow {
                    self.queued[b as usize] = self.flow;
                    let f = self.first_of(b);
                    self.heap.push(Reverse((f, b)));
                }
            }
        }
    }

    /// Distances of W-WATER.012 for the prisms of body `b`, from the receiver `r0`.
    fn distances(&mut self, b: u32, r0: usize) {
        self.distance_searches += 1;
        let e = self.next_epoch();
        self.queue.clear();
        let mut f = [0usize; 8];
        let n = self.faces(r0, &mut f);
        for &q in &f[..n] {
            if self.label[q] == b && self.mark[q] != e {
                self.mark[q] = e;
                self.dist[q] = 1;
                self.queue.push(q as u32);
            }
        }
        let mut h = 0;
        while h < self.queue.len() {
            let v = self.queue[h] as usize;
            h += 1;
            let dv = self.dist[v];
            let n = self.faces(v, &mut f);
            for &q in &f[..n] {
                if self.label[q] == b && self.mark[q] != e {
                    self.mark[q] = e;
                    self.dist[q] = dv + 1;
                    self.queue.push(q as u32);
                }
            }
        }
    }

    /// Takes body `b`: W-WATER.011 to W-WATER.014. Pushes the cells whose entries its moves
    /// changed to `out`.
    fn take_body(&mut self, w: &mut World, b: u32, sources: &mut [Spring], out: &mut Vec<u32>) {
        self.taken += 1;
        let l = self.levels;
        let bi = b as usize;
        if self.bodies[bi].recv.is_empty() {
            return;
        }
        // The receivers in their order, as far as moves are made.
        let mut rec: Vec<u32> = Vec::new();
        let mut donors: Vec<u32> = Vec::new();
        let mut places: Vec<usize> = Vec::new();
        {
            let mut it = self.bodies[bi].recv.iter().copied().peekable();
            let mut partial: Option<(usize, usize)> = None;
            'levels: for z in (0..=l).rev() {
                let nz = if z < l { self.bodies[bi].lv[z].len() } else { 0 };
                if nz > 0 {
                    let mut m = 0;
                    while m < nz {
                        match it.peek() {
                            Some(&r) if (r >> 26) < z as u32 => {
                                rec.push(r);
                                it.next();
                                m += 1;
                            }
                            _ => break,
                        }
                    }
                    if m < nz {
                        if m > 0 {
                            partial = Some((z, m));
                        }
                        break 'levels;
                    }
                    donors.extend_from_slice(&self.bodies[bi].lv[z]);
                }
                if z >= 1 {
                    for (si, s) in sources.iter().enumerate() {
                        if s.k + 1 != z || self.label[s.col * l + s.k] != b {
                            continue;
                        }
                        for _ in 0..s.owed {
                            match it.peek() {
                                Some(&r) if s.k as u32 >= ((r >> PBITS) & 0xF) => {
                                    rec.push(r);
                                    it.next();
                                    places.push(si);
                                }
                                _ => break 'levels,
                            }
                        }
                    }
                }
            }
            if let Some((z, m)) = partial {
                let r0 = (*self.bodies[bi].recv.iter().next().unwrap() & PMASK) as usize;
                self.distances(b, r0);
                let mut keys: Vec<u64> = self.bodies[bi].lv[z].iter().map(|&p| (((u32::MAX - self.dist[p as usize]) as u64) << 32) | p as u64).collect();
                keys.sort_unstable();
                donors.extend(keys[..m].iter().map(|&x| x as u32));
            }
        }
        for &r in &rec {
            let q = (r & PMASK) as usize;
            self.set(w, q, true);
            out.push((q / l) as u32);
        }
        for &d in &donors {
            self.set(w, d as usize, false);
            out.push(d / l as u32);
        }
        for &si in &places {
            sources[si].owed -= 1;
            sources[si].emitted += 1;
        }
        self.moves += rec.len() as u64;
    }

    /// Bodies, prisms in bodies and receiver entries now kept (for the report).
    pub fn kept(&self) -> (usize, usize, usize) {
        let live = self.bodies.iter().filter(|b| b.n > 0);
        let (mut nb, mut np, mut nr) = (0, 0, 0);
        for b in live {
            nb += 1;
            np += b.n as usize;
            nr += b.recv.len();
        }
        (nb, np, nr)
    }

    /// Checks that the kept bodies are the bodies of W-WATER.010 of the full prisms at the
    /// start of the last flow and that each receiver set holds the receivers of W-WATER.011 of
    /// the water now (tests only; slow).
    pub fn check(&self, w: &World) -> bool {
        let l = self.levels;
        let cells = w.grid.cells();
        let n = cells * l;
        let mut comp = vec![NO; n];
        let mut f = [0usize; 8];
        for p in 0..n {
            let full = self.prev[p / l] & (1 << (p % l)) != 0;
            if full != (self.label[p] != NO) {
                return false;
            }
            if !full || comp[p] != NO {
                continue;
            }
            // Flood fill of p: every prism must have the label of p, and the body exactly these.
            let b = self.label[p];
            comp[p] = b;
            let mut st = vec![p];
            let mut count = 0u32;
            while let Some(v) = st.pop() {
                count += 1;
                let m = self.faces(v, &mut f);
                for &q in &f[..m] {
                    if self.prev[q / l] & (1 << (q % l)) != 0 && comp[q] == NO {
                        if self.label[q] != b {
                            return false;
                        }
                        comp[q] = b;
                        st.push(q);
                    }
                }
            }
            if self.bodies[b as usize].n != count {
                return false;
            }
        }
        for (b, body) in self.bodies.iter().enumerate() {
            if body.n == 0 {
                continue;
            }
            let mut want: BTreeSet<u32> = BTreeSet::new();
            for v in &body.lv {
                for &p in v {
                    if self.label[p as usize] != b as u32 {
                        return false;
                    }
                    let m = self.faces(p as usize, &mut f);
                    for &q in &f[..m] {
                        let (c, z) = (q / l, q % l);
                        let dry = w.dry_open(c);
                        if dry & (1 << z) != 0 {
                            let rl = if z > 0 && dry & (1 << (z - 1)) != 0 { z - 1 } else { z };
                            want.insert(((rl as u32) << 26) | ((z as u32) << PBITS) | q as u32);
                        }
                    }
                }
            }
            if want != body.recv {
                return false;
            }
        }
        true
    }
}
