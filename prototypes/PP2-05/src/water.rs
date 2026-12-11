//! Water rule C of task PP2-01, "connected body" (GDD §7.1), copied without
//! change from `prototypes/PP2-03/src/water.rs`, which copied it from
//! `prototypes/PP2-01/src/water.rs`. The changes of PP2-03: the rule is no trait object, and the set of columns to
//! examine can be read and replaced, because it is part of the reversible
//! state (F-SNAP.001).

use crate::world::{ActiveSet, World};

/// A spring (§7.1): adds water at a fixed inflow at the level of its cube.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Spring {
    /// Column of the spring cube.
    pub col: usize,
    /// Level index of the spring cube.
    pub k: usize,
    /// Inflow per update, fixed-point cubes (F-TICK.028).
    pub per_update: i64,
    /// Inflow counted up and not yet moved, fixed-point cubes.
    pub acc: i64,
    /// Whole cubes the spring has added.
    pub emitted: u64,
}

/// Candidate C, "connected body": each update finds every body of water that
/// touches an active column (cubes joined through their faces). Donors are
/// the cubes of the top run of full cubes of each column whose run ends under
/// a dry open cube or the top of the world; they are taken from the highest
/// level down, so a column loses cubes from its top. Receivers are the dry
/// open cubes that touch the body, taken from the lowest level up. The i-th
/// donor moves to the i-th receiver while the receiver lies lower than the
/// donor. Each receiver takes at most one cube per update, so the edge of the
/// water advances at most one cell per update. A spring is a donor of the
/// body that holds its cube, at one level above its cube. Within one level,
/// donors and receivers keep the order in which the fill of the body found
/// them, which is fixed.
pub struct RuleC {
    act: ActiveSet,
    label: Vec<u32>,
    rmark: Vec<u32>,
    body_id: u32,
    stack: Vec<u32>,
    donors: Vec<Vec<u32>>,
    recv: Vec<Vec<u32>>,
    /// Bodies examined, and their cubes, for the report.
    pub bodies: u64,
    pub body_cubes: u64,
}

const SPRING_FLAG: u32 = 1 << 31;

impl RuleC {
    pub fn new(cells: usize, l: usize) -> RuleC {
        RuleC {
            act: ActiveSet::new(cells),
            label: vec![0; cells * l],
            rmark: vec![0; cells * l],
            body_id: 0,
            stack: Vec::new(),
            donors: vec![Vec::new(); l + 1],
            recv: vec![Vec::new(); l + 1],
            bodies: 0,
            body_cubes: 0,
        }
    }
}

impl RuleC {
    pub fn touch(&mut self, w: &World, c: usize) {
        self.act.add_nb(w, c);
    }

    /// The columns to examine in the next update: a state value of the
    /// reversible state (it decides which bodies the next update moves).
    pub fn pending(&self) -> Vec<u32> {
        self.act.sorted()
    }

    pub fn set_pending(&mut self, cols: &[u32]) {
        self.act.set(cols);
    }

    pub fn update(&mut self, w: &mut World, springs: &mut [Spring], one: i64, _upd: u64) -> u64 {
        let l = w.l;
        let mut count = 0;
        // A spring whose own cube is dry fills it first.
        for s in springs.iter_mut() {
            let b = 1u16 << s.k;
            if s.acc >= one && w.dry_open(s.col) & b != 0 {
                w.water[s.col] |= b;
                s.acc -= one;
                s.emitted += 1;
                self.act.add_nb(w, s.col);
                count += 1;
            }
        }
        let cols = self.act.take();
        let first_id = self.body_id.wrapping_add(1);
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
                // Fill one body.
                self.body_id += 1;
                let bid = self.body_id;
                self.bodies += 1;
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
                    // Top of the run of full cubes that holds this cube.
                    let run = ((w.water[cv] as u32) >> (kv + 1)).trailing_ones() as usize;
                    let above = kv + run + 1;
                    if above >= l || w.dry_open(cv) & (1 << above) != 0 {
                        self.donors[kv].push(v as u32);
                    }
                    let mut visit = |n: usize, kn: usize, st: &mut Vec<u32>, label: &mut [u32], rmark: &mut [u32], recv: &mut [Vec<u32>]| {
                        let b = 1u16 << kn;
                        let id = n * l + kn;
                        if w.water[n] & b != 0 {
                            // A cube of a body that this update has already
                            // examined, or a cube moved in this update, is
                            // not examined again in this update.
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
                    for d in 0..4 {
                        if let Some(n) = w.nb4(cv, d) {
                            visit(n, kv, &mut self.stack, &mut self.label, &mut self.rmark, &mut self.recv);
                        }
                    }
                    if kv > 0 {
                        visit(cv, kv - 1, &mut self.stack, &mut self.label, &mut self.rmark, &mut self.recv);
                    }
                    if kv + 1 < l {
                        visit(cv, kv + 1, &mut self.stack, &mut self.label, &mut self.rmark, &mut self.recv);
                    }
                }
                // Springs of this body are donors one level above their cube.
                for (i, s) in springs.iter().enumerate() {
                    if s.acc >= one && self.label[s.col * l + s.k] == bid {
                        let whole = (s.acc / one) as usize;
                        for _ in 0..whole {
                            self.donors[s.k + 1].push(SPRING_FLAG | i as u32);
                        }
                    }
                }
                if !any_recv {
                    continue;
                }
                // Pair donors from the highest level down with receivers
                // from the lowest level up.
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
                        s.acc -= one;
                        s.emitted += 1;
                    } else {
                        let d = did as usize;
                        w.water[d / l] &= !(1 << (d % l));
                        self.act.add_nb(w, d / l);
                    }
                    w.water[rid / l] |= 1 << (rid % l);
                    self.label[rid] = bid;
                    self.act.add_nb(w, rid / l);
                    count += 1;
                }
            }
        }
        count
    }
}
