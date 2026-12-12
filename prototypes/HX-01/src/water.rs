//! Water flow by candidate C, "connected body", of task PP2-01 (`docs/measurements/PP2-01.md`),
//! made independent of the grid: a body of water is a set of full cubes joined through faces.
//! A cube's faces are its side neighbours at the same level (square: 4, hex: 6) and the cubes
//! above and below it (2). Donors are the top cubes of each column of the body, taken from the
//! highest level down; receivers are the dry open cubes that touch the body, taken from the
//! lowest level up; the i-th donor moves to the i-th receiver while the receiver lies lower.
//! Volume is kept exactly: every move takes one cube from a donor and gives it to a receiver.
use crate::terrain::World;
use alloc::vec;
use alloc::vec::Vec;

/// A set of columns to examine in the next update, taken in ascending order (§19.4).
pub struct ActiveSet {
    list: Vec<u32>,
    mark: Vec<u32>,
    epoch: u32,
}

impl ActiveSet {
    pub fn new(cells: usize) -> ActiveSet {
        ActiveSet { list: Vec::new(), mark: vec![0; cells], epoch: 1 }
    }
    #[inline]
    pub fn add(&mut self, c: usize) {
        if self.mark[c] != self.epoch {
            self.mark[c] = self.epoch;
            self.list.push(c as u32);
        }
    }
    #[inline]
    pub fn add_nb(&mut self, w: &World, c: usize) {
        self.add(c);
        let mut nb = [0usize; 8];
        let k = w.grid.sides(c, &mut nb);
        for &n in &nb[..k] {
            self.add(n);
        }
    }
    pub fn take(&mut self) -> Vec<u32> {
        let mut v = core::mem::take(&mut self.list);
        v.sort_unstable();
        self.epoch = self.epoch.wrapping_add(1);
        if self.epoch == 0 {
            self.mark.iter_mut().for_each(|m| *m = 0);
            self.epoch = 1;
        }
        v
    }
}

/// A spring: a cell and level index where water enters, `inflow` cubes per update.
pub struct Spring {
    pub col: usize,
    pub k: usize,
    pub inflow: u32,
    pub owed: u32,
    pub emitted: u64,
}

pub struct Water {
    act: ActiveSet,
    label: Vec<u32>,
    rmark: Vec<u32>,
    body_id: u32,
    stack: Vec<u32>,
    donors: Vec<Vec<u32>>,
    recv: Vec<Vec<u32>>,
    pub moves: u64,
    pub body_cubes: u64,
    /// Task HX-19, diagnosis only (false in every measured scenario of HX-19): sort the donors
    /// and the receivers of each level by prism index before they are paired, so that the
    /// pairing does not depend on the prism from which the body was formed. Task HX-21 measures
    /// water with this switch on (`docs/measurements/hex-tick-fit.md`).
    pub sort_lists: bool,
}

const SPRING_FLAG: u32 = 1 << 31;

impl Water {
    pub fn new(cells: usize, l: usize) -> Water {
        Water {
            act: ActiveSet::new(cells),
            label: vec![0; cells * l],
            rmark: vec![0; cells * l],
            body_id: 0,
            stack: Vec::new(),
            donors: vec![Vec::new(); l + 1],
            recv: vec![Vec::new(); l + 1],
            moves: 0,
            body_cubes: 0,
            sort_lists: false,
        }
    }
    pub fn touch(&mut self, w: &World, c: usize) {
        self.act.add_nb(w, c);
    }
    /// Bytes of the working state of the rule for each cell.
    pub fn bytes_per_cell(l: usize) -> usize {
        4 + 4 * l * 2
    }

    pub fn update(&mut self, w: &mut World, springs: &mut [Spring]) {
        let l = w.levels;
        for s in springs.iter_mut() {
            s.owed += s.inflow;
            let b = 1u16 << s.k;
            if s.owed > 0 && w.dry_open(s.col) & b != 0 {
                w.water[s.col] |= b;
                s.owed -= 1;
                s.emitted += 1;
                self.act.add_nb(w, s.col);
                self.moves += 1;
            }
        }
        let cols = self.act.take();
        let first_id = self.body_id.wrapping_add(1);
        let mut nb = [0usize; 8];
        for &c in &cols {
            let c = c as usize;
            for k in 0..l {
                if w.water[c] & (1 << k) == 0 {
                    continue;
                }
                let id0 = c * l + k;
                let lab = self.label[id0];
                if lab >= first_id && lab <= self.body_id {
                    continue;
                }
                self.body_id += 1;
                let bid = self.body_id;
                for v in self.donors.iter_mut() {
                    v.clear();
                }
                for v in self.recv.iter_mut() {
                    v.clear();
                }
                self.stack.clear();
                self.stack.push(id0 as u32);
                self.label[id0] = bid;
                let mut any_recv = false;
                while let Some(v) = self.stack.pop() {
                    self.body_cubes += 1;
                    let v = v as usize;
                    let (cv, kv) = (v / l, v % l);
                    let run = ((w.water[cv] as u32) >> (kv + 1)).trailing_ones() as usize;
                    let above = kv + run + 1;
                    if above >= l || w.dry_open(cv) & (1 << above) != 0 {
                        self.donors[kv].push(v as u32);
                    }
                    let count = w.grid.sides(cv, &mut nb);
                    let mut visit = |n: usize, kn: usize, st: &mut Vec<u32>, label: &mut [u32], rmark: &mut [u32], recv: &mut [Vec<u32>]| {
                        let b = 1u16 << kn;
                        let id = n * l + kn;
                        if w.water[n] & b != 0 {
                            if label[id] < first_id || label[id] > bid {
                                label[id] = bid;
                                st.push(id as u32);
                            }
                        } else if w.open(n) & b != 0 && rmark[id] != bid {
                            rmark[id] = bid;
                            recv[kn].push(id as u32);
                            any_recv = true;
                        }
                    };
                    for &n in &nb[..count] {
                        visit(n, kv, &mut self.stack, &mut self.label, &mut self.rmark, &mut self.recv);
                    }
                    if kv > 0 {
                        visit(cv, kv - 1, &mut self.stack, &mut self.label, &mut self.rmark, &mut self.recv);
                    }
                    if kv + 1 < l {
                        visit(cv, kv + 1, &mut self.stack, &mut self.label, &mut self.rmark, &mut self.recv);
                    }
                }
                for (i, s) in springs.iter().enumerate() {
                    if s.owed > 0 && self.label[s.col * l + s.k] == bid {
                        for _ in 0..s.owed {
                            self.donors[s.k + 1].push(SPRING_FLAG | i as u32);
                        }
                    }
                }
                if self.sort_lists {
                    for v in self.donors.iter_mut() {
                        v.sort_unstable();
                    }
                    for v in self.recv.iter_mut() {
                        v.sort_unstable();
                    }
                }
                if !any_recv {
                    continue;
                }
                let mut dl = l as i64;
                let mut di = 0usize;
                let mut rl = 0usize;
                let mut ri = 0usize;
                loop {
                    while dl >= 0 && di >= self.donors[dl as usize].len() {
                        dl -= 1;
                        di = 0;
                    }
                    while rl <= l && ri >= self.recv[rl].len() {
                        rl += 1;
                        ri = 0;
                    }
                    if dl < 0 || rl > l || rl as i64 >= dl {
                        break;
                    }
                    let did = self.donors[dl as usize][di];
                    let rid = self.recv[rl][ri] as usize;
                    di += 1;
                    ri += 1;
                    if did & SPRING_FLAG != 0 {
                        let s = &mut springs[(did & !SPRING_FLAG) as usize];
                        s.owed -= 1;
                        s.emitted += 1;
                    } else {
                        let d = did as usize;
                        w.water[d / l] &= !(1 << (d % l));
                        self.act.add_nb(w, d / l);
                    }
                    w.water[rid / l] |= 1 << (rid % l);
                    self.label[rid] = bid;
                    self.act.add_nb(w, rid / l);
                    self.moves += 1;
                }
            }
        }
    }
}

/// The water scenario: stone ground with its top at level -1 (index 6). A basin of a quarter of
/// the map on each side, 4 levels deep, in the middle. A reservoir of an eighth of the map on
/// each side, full 3 levels deep, beside the basin with its wall open toward it at the start.
/// One spring at level -1 on the far rim of the basin, 20 cubes per update.
pub fn scenario(grid: crate::grid::Grid, l: usize) -> (World, Vec<Spring>) {
    let mut w = World::new(grid, l);
    for c in 0..grid.cells() {
        w.set_ground(c, 5);
    }
    let (wd, ht) = (grid.width, grid.height);
    let (b0c, b0r, bs) = (wd * 3 / 8, ht * 3 / 8, wd / 4);
    for row in b0r..b0r + bs {
        for col in b0c..b0c + bs {
            w.carve(row * wd + col, 2, 5);
        }
    }
    let rs = wd / 8;
    let (r0c, r0r) = (b0c - rs, b0r);
    for row in r0r..r0r + rs {
        for col in r0c..r0c + rs {
            let c = row * wd + col;
            w.carve(c, 3, 5);
            w.fill(c, 3, 5);
        }
    }
    let mut springs = Vec::new();
    let sc = (b0r + bs / 2) * wd + b0c + bs;
    w.carve(sc, 5, 5);
    springs.push(Spring { col: sc, k: 5, inflow: 20, owed: 0, emitted: 0 });
    (w, springs)
}

impl Water {
    /// Task HX-19, direct method of the still-water scenario: every column that holds water is
    /// examined in the next update, so every body of water is formed again.
    pub fn touch_all_water(&mut self, w: &World) {
        for c in 0..w.grid.cells() {
            if w.water[c] != 0 {
                self.act.add(c);
            }
        }
    }
}

/// Task HX-19, still-water scenario (`docs/measurements/hex-speed-gaps.md`, scenario 3): stone
/// ground with its top at level index 5; four lakes of 128 x 128 cells, 3 levels deep, full to
/// the brim; one spring of 20 prisms per update on the rim of a separate empty basin of 48 x 48
/// cells, 4 levels deep. Needs a map of at least 512 x 512 cells.
pub fn still_scenario(grid: crate::grid::Grid, l: usize) -> (World, Vec<Spring>) {
    let mut w = World::new(grid, l);
    for c in 0..grid.cells() {
        w.set_ground(c, 5);
    }
    let wd = grid.width;
    for &(c0, r0) in &[(40usize, 40usize), (320, 40), (40, 320), (320, 320)] {
        for row in r0..r0 + 128 {
            for col in c0..c0 + 128 {
                let c = row * wd + col;
                w.carve(c, 3, 5);
                w.fill(c, 3, 5);
            }
        }
    }
    let (b0, bs) = (232usize, 48usize);
    for row in b0..b0 + bs {
        for col in b0..b0 + bs {
            w.carve(row * wd + col, 2, 5);
        }
    }
    let sc = (b0 + bs / 2) * wd + b0 + bs;
    w.carve(sc, 5, 5);
    let springs = alloc::vec![Spring { col: sc, k: 5, inflow: 20, owed: 0, emitted: 0 }];
    (w, springs)
}
