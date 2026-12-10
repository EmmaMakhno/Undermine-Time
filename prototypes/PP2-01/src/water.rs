//! The three candidate water rules (GDD §7.1, §21: "cell-to-cell water flow
//! rule, chosen by measured speed"). Water is counted in whole cubes: a cube
//! of open space is full or dry. Every rule moves whole cubes, so the volume
//! is conserved exactly. Every rule works only on the columns that changed in
//! the previous update and their neighbours (the active set), in ascending
//! column order.

use crate::sim::{Spring, WaterRule};
use crate::world::{ActiveSet, World};

/// Candidate A, "local fall and spread": a cube falls into a dry cube below
/// it; otherwise it moves sideways into a dry cube at the same level if it
/// spills over an edge, if water stands on it, or if it lies under a ceiling
/// with water behind it. No pressure: water does not rise in a second shaft.
pub struct RuleA {
    act: ActiveSet,
    moved: Vec<u16>,
    moved_list: Vec<u32>,
}

impl RuleA {
    pub fn new(cells: usize) -> RuleA {
        RuleA { act: ActiveSet::new(cells), moved: vec![0; cells], moved_list: Vec::new() }
    }
}

/// Moves one water cube; marks the target as moved for this update.
#[inline]
fn move_cube(w: &mut World, act: &mut ActiveSet, moved: &mut [u16], moved_list: &mut Vec<u32>, c: usize, k: usize, n: usize, kn: usize) {
    w.water[c] &= !(1 << k);
    w.water[n] |= 1 << kn;
    if moved[n] == 0 {
        moved_list.push(n as u32);
    }
    moved[n] |= 1 << kn;
    act.add_nb(w, c);
    act.add_nb(w, n);
}

/// The local moves of candidate A for one column. Returns the moves made.
fn local_column(w: &mut World, act: &mut ActiveSet, moved: &mut [u16], moved_list: &mut Vec<u32>, c: usize, upd: u64) -> u64 {
    let l = w.l;
    let mut count = 0;
    for k in 0..l {
        let b = 1u16 << k;
        if w.water[c] & b == 0 || moved[c] & b != 0 {
            continue;
        }
        // Fall.
        if k > 0 && w.dry_open(c) & (b >> 1) != 0 {
            move_cube(w, act, moved, moved_list, c, k, c, k - 1);
            count += 1;
            continue;
        }
        let above_full = k + 1 < l && w.water[c] & (b << 1) != 0;
        let above_closed = k + 1 < l && w.open(c) & (b << 1) == 0;
        let r = (upd % 4) as usize;
        let mut target = None;
        // Spill over an edge first.
        if k > 0 {
            for i in 0..4 {
                let d = (i + r) % 4;
                if let Some(n) = w.nb4(c, d) {
                    let f = w.dry_open(n);
                    if f & b != 0 && f & (b >> 1) != 0 {
                        target = Some(n);
                        break;
                    }
                }
            }
        }
        if target.is_none() {
            for i in 0..4 {
                let d = (i + r) % 4;
                if let Some(n) = w.nb4(c, d) {
                    if w.dry_open(n) & b == 0 {
                        continue;
                    }
                    let behind = w.nb4(c, (d + 2) % 4).map(|o| w.water[o] & b != 0).unwrap_or(false);
                    if above_full || (above_closed && behind) {
                        target = Some(n);
                        break;
                    }
                }
            }
        }
        if let Some(n) = target {
            move_cube(w, act, moved, moved_list, c, k, n, k);
            count += 1;
        }
    }
    count
}

/// Spring of candidates A and B: fills its own cube, else the dry cube
/// below it, else a dry cube beside it at the same level.
fn spring_local(w: &World, s: &Spring) -> Option<(usize, usize)> {
    let (c, k) = (s.col, s.k);
    let b = 1u16 << k;
    if w.dry_open(c) & b != 0 {
        return Some((c, k));
    }
    if w.water[c] & b == 0 {
        return None; // the spring cube is closed
    }
    if k > 0 && w.dry_open(c) & (b >> 1) != 0 {
        return Some((c, k - 1));
    }
    for d in 0..4 {
        if let Some(n) = w.nb4(c, d) {
            if w.dry_open(n) & b != 0 {
                return Some((n, k));
            }
        }
    }
    None
}

impl WaterRule for RuleA {
    fn name(&self) -> &'static str {
        "A"
    }

    fn touch(&mut self, w: &World, c: usize) {
        self.act.add_nb(w, c);
    }

    fn update(&mut self, w: &mut World, springs: &mut [Spring], one: i64, upd: u64) -> u64 {
        let mut count = 0;
        for s in springs.iter_mut() {
            while s.acc >= one {
                let Some((n, kn)) = spring_local(w, s) else { break };
                w.water[n] |= 1 << kn;
                self.act.add_nb(w, n);
                s.acc -= one;
                s.emitted += 1;
            }
        }
        let cols = self.act.take();
        for &c in &cols {
            count += local_column(w, &mut self.act, &mut self.moved, &mut self.moved_list, c as usize, upd);
        }
        for &c in &self.moved_list {
            self.moved[c as usize] = 0;
        }
        self.moved_list.clear();
        count
    }
}

/// Candidate B, "local moves and pressure search": the moves of A, then for
/// each surface cube of an active column a search through the full cubes
/// connected to it, going down, sideways, and up to below its own level, for
/// a dry cube below its level. The surface cube moves there. This carries
/// pressure through a U-shaped tunnel. The search does not pass through a
/// cube that moved in this update, so the edge of the water advances at most
/// one cell per update. The search visits at most
/// proto.pressure.search_cube_max cubes.
pub struct RuleB {
    act: ActiveSet,
    moved: Vec<u16>,
    moved_list: Vec<u32>,
    seen: Vec<u32>,
    gen: u32,
    /// Per search of this update: highest level of a search that ended with
    /// no result and no cap, or -1.
    failed: Vec<i32>,
    gen0: u32,
    queue: Vec<u32>,
    cap: usize,
    /// Searches made, for the report.
    pub searches: u64,
    pub visited: u64,
}

impl RuleB {
    pub fn new(cells: usize, l: usize, cap: usize) -> RuleB {
        RuleB {
            act: ActiveSet::new(cells),
            moved: vec![0; cells],
            moved_list: Vec::new(),
            seen: vec![0; cells * l],
            gen: 0,
            failed: Vec::new(),
            gen0: 1,
            queue: Vec::new(),
            cap,
            searches: 0,
            visited: 0,
        }
    }

    /// Search from cube (c, k) through full cubes at levels <= trav_max for a
    /// dry open cube at a level below target_lt. Returns the dry cube.
    fn search(&mut self, w: &World, c: usize, k: usize, trav_max: usize, target_lt: usize) -> Option<(usize, usize)> {
        let l = w.l;
        let start = (c * l + k) as u32;
        // Skip a start that a failed, uncapped search of this update covered.
        let sg = self.seen[start as usize];
        if sg >= self.gen0 && sg <= self.gen {
            let fl = self.failed[(sg - self.gen0) as usize];
            if fl >= trav_max as i32 {
                return None;
            }
        }
        self.gen = self.gen.wrapping_add(1);
        if self.gen == 0 {
            self.seen.iter_mut().for_each(|s| *s = 0);
            self.gen = 1;
            self.gen0 = 1;
            self.failed.clear();
        }
        let g = self.gen;
        self.failed.push(-1);
        self.searches += 1;
        self.queue.clear();
        self.queue.push(start);
        self.seen[start as usize] = g;
        let mut head = 0;
        while head < self.queue.len() {
            if head >= self.cap {
                self.visited += head as u64;
                return None; // capped: not recorded as failed
            }
            let v = self.queue[head] as usize;
            head += 1;
            let (cv, kv) = (v / l, v % l);
            // 6 neighbours: 4 sideways, below, above.
            let mut nbs: [(usize, usize, bool); 6] = [(0, 0, false); 6];
            for d in 0..4 {
                if let Some(n) = w.nb4(cv, d) {
                    nbs[d] = (n, kv, true);
                }
            }
            if kv > 0 {
                nbs[4] = (cv, kv - 1, true);
            }
            if kv + 1 < l {
                nbs[5] = (cv, kv + 1, true);
            }
            for &(n, kn, ok) in nbs.iter() {
                if !ok {
                    continue;
                }
                let b = 1u16 << kn;
                if w.dry_open(n) & b != 0 {
                    if kn < target_lt {
                        self.visited += head as u64;
                        return Some((n, kn));
                    }
                } else if w.water[n] & b != 0 && kn <= trav_max && self.moved[n] & b == 0 {
                    let id = n * l + kn;
                    if self.seen[id] != g {
                        self.seen[id] = g;
                        self.queue.push(id as u32);
                    }
                }
            }
        }
        self.visited += head as u64;
        let i = (g - self.gen0) as usize;
        self.failed[i] = trav_max as i32;
        None
    }
}

impl WaterRule for RuleB {
    fn name(&self) -> &'static str {
        "B"
    }

    fn touch(&mut self, w: &World, c: usize) {
        self.act.add_nb(w, c);
    }

    fn update(&mut self, w: &mut World, springs: &mut [Spring], one: i64, upd: u64) -> u64 {
        let l = w.l;
        let mut count = 0;
        // A new range of search numbers for this update.
        self.gen0 = self.gen.wrapping_add(1);
        self.failed.clear();
        for i in 0..springs.len() {
            while springs[i].acc >= one {
                let s = springs[i].clone();
                let t = match spring_local(w, &s) {
                    Some(t) => Some(t),
                    None if w.water[s.col] & (1 << s.k) != 0 => self.search(w, s.col, s.k, s.k, s.k + 1),
                    None => None,
                };
                let Some((n, kn)) = t else { break };
                w.water[n] |= 1 << kn;
                self.act.add_nb(w, n);
                springs[i].acc -= one;
                springs[i].emitted += 1;
            }
        }
        let cols = self.act.take();
        for &c in &cols {
            count += local_column(w, &mut self.act, &mut self.moved, &mut self.moved_list, c as usize, upd);
        }
        // Pressure searches from surface cubes.
        for &c in &cols {
            let c = c as usize;
            for k in 0..l {
                let b = 1u16 << k;
                if w.water[c] & b == 0 || self.moved[c] & b != 0 {
                    continue;
                }
                let surface = k + 1 == l || w.dry_open(c) & (b << 1) != 0;
                if !surface {
                    continue;
                }
                if k > 0 && w.dry_open(c) & (b >> 1) != 0 {
                    continue;
                }
                if let Some((n, kn)) = self.search(w, c, k, k, k) {
                    move_cube(w, &mut self.act, &mut self.moved, &mut self.moved_list, c, k, n, kn);
                    count += 1;
                }
            }
        }
        for &c in &self.moved_list {
            self.moved[c as usize] = 0;
        }
        self.moved_list.clear();
        count
    }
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

impl WaterRule for RuleC {
    fn name(&self) -> &'static str {
        "C"
    }

    fn touch(&mut self, w: &World, c: usize) {
        self.act.add_nb(w, c);
    }

    fn update(&mut self, w: &mut World, springs: &mut [Spring], one: i64, _upd: u64) -> u64 {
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
