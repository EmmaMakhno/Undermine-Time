//! Task HX-28 (`docs/measurements/hex-tick-exact.md`, section "Second run"): the upkeep of the
//! overlay of `alt_par.rs` after the terrain changes of one tick, with the same results as
//! `update_areas` and the landmark propagation of `alt_par.rs` (test `tests/tick_fast.rs`) and
//! less work. A child module of `alt_par`, so that it reads the stored overlay directly.
//!
//! **Area numbers.** `relabel_upper` numbers the areas (components of the upper graph) in
//! ascending order of their smallest upper node: the number of an area is 1 plus the count of
//! areas whose smallest upper node is smaller. `AreaKeep` keeps the smallest upper node of each
//! area. After a change, only the upper nodes of the blocks whose upper edges were computed
//! again ("listed blocks", set R) and their edges changed. Let F be the upper nodes outside R
//! with an upper edge to a node of R, before or after the change. Two nodes of F are joined in
//! the whole upper graph if they are joined by edges outside R, or through R; the edges outside
//! R did not change. So if the nodes of F fall into the same groups when joined through the old
//! nodes of R as when joined through the new ones, the areas outside R are the same as before.
//! Then the numbers stay the same if, in addition, (a) the areas that lie wholly inside R
//! ("islands") have the same smallest nodes before and after, and (b) every area that reaches
//! F had its smallest node outside R and gains no node of R smaller than it. In that case the
//! new nodes of R take the numbers of their areas and no other number changes. Otherwise the
//! whole upper graph is numbered again by `relabel_upper`.
//!
//! **Landmark propagation.** The propagation of `repair_one` lowers a value only to make an
//! edge feasible, and stops when every edge is feasible. Its result is the largest set of
//! values that is feasible on every edge and nowhere above the values before the change: a
//! lowering sets P(u) = P(v) + c, which is not below that largest set, and at the end every
//! edge is feasible. This result does not depend on the order of the seeds, nor on seeds whose
//! edges did not become faster: an edge that kept its time or became slower stays feasible
//! until a value at one of its ends falls, and then the propagation from that end makes it
//! feasible. So the seeds are only the slots that have a new edge, or an edge with a shorter
//! time than before.
use super::*;

/// The plan of one upkeep: the blocks to rebuild, the slots whose cross steps were computed
/// again, and the cross steps of those slots before (`cmax` entries per slot).
pub struct Plan {
    pub blocks: Vec<u32>,
    pub slots: Vec<u32>,
    old_cross: Vec<u64>,
}

/// The smallest upper node of each area number, and counters.
pub struct AreaKeep {
    amin: Vec<u32>,
    /// Upkeeps that kept the numbers, and upkeeps that numbered the whole upper graph again.
    pub kept: u64,
    pub full: u64,
}

/// A union-find over small indices.
struct Uf(Vec<u32>);
impl Uf {
    fn new(n: usize) -> Uf {
        Uf((0..n as u32).collect())
    }
    fn find(&mut self, mut x: usize) -> usize {
        while self.0[x] as usize != x {
            let p = self.0[x] as usize;
            self.0[x] = self.0[p];
            x = p;
        }
        x
    }
    fn union(&mut self, a: usize, b: usize) {
        let (ra, rb) = (self.find(a), self.find(b));
        if ra != rb {
            let (lo, hi) = if ra < rb { (ra, rb) } else { (rb, ra) };
            self.0[hi] = lo as u32;
        }
    }
}

impl AreaKeep {
    /// The smallest upper node of each area of `a`.
    pub fn new(a: &Alt) -> AreaKeep {
        let mut k = AreaKeep { amin: Vec::new(), kept: 0, full: 0 };
        k.scan(a);
        k
    }
    fn scan(&mut self, a: &Alt) {
        let top = a.label.iter().copied().max().unwrap_or(0) as usize;
        self.amin.clear();
        self.amin.resize(top + 1, NONE);
        for (u, &l) in a.label.iter().enumerate() {
            if l != 0 && self.amin[l as usize] == NONE {
                self.amin[l as usize] = u as u32;
            }
        }
    }
}

impl Alt {
    /// `plan_update`, keeping the cross steps of the recomputed slots as they were before.
    pub fn plan_update_keep(&mut self, g: &LGraph, changed: &[usize]) -> Plan {
        self.lb.block = usize::MAX;
        let mut blocks: Vec<u32> = Vec::new();
        let mut slots: Vec<u32> = Vec::new();
        for &p in changed {
            let b = self.geo.block[p];
            if !blocks.contains(&b) {
                blocks.push(b);
            }
            let par = g.parity[p] as usize;
            let mut cells = [p; 7];
            for d in 0..6 {
                cells[d + 1] = (p as isize + g.delta[par][d]) as usize;
            }
            for &qc in &cells {
                let bq = self.geo.block[qc];
                if bq == NONE || self.geo.slot[qc] == NONE {
                    continue;
                }
                for l in 0..g.layers {
                    let y = l * g.n + qc;
                    let s = self.slot_of(g, y);
                    if !slots.contains(&s) {
                        slots.push(s);
                    }
                    if bq != b && !blocks.contains(&bq) {
                        let now = self.is_boundary(g, y, bq as usize) as u8;
                        if now != self.data[bq as usize].bnd[s as usize & (self.pl - 1)] {
                            blocks.push(bq);
                        }
                    }
                }
            }
        }
        let mut old_cross = Vec::with_capacity(slots.len() * self.cmax);
        for &s in &slots {
            let base = s as usize * self.cmax;
            old_cross.extend_from_slice(&self.cross[base..base + self.cmax]);
            self.refresh_cross(g, s as usize);
        }
        Plan { blocks, slots, old_cross }
    }

    /// `update_areas` with the same area numbers as `relabel_upper` would give; `old[j]` is
    /// the block `blocks[j]` before its rebuild (as `install_blocks` returns it).
    pub fn update_areas_keep(&mut self, ak: &mut AreaKeep, blocks: &[u32], slots: &[u32], comps_changed: &[u32], old: &[BlockData]) {
        let mut changed_upper = !comps_changed.is_empty();
        let mut relist: Vec<u32> = blocks.to_vec();
        for &b in comps_changed {
            let b = b as usize;
            let (bx, by) = (b % self.geo.ncx, b / self.geo.ncx);
            for dy in -1i32..=1 {
                for dx in -1i32..=1 {
                    let (nx, ny) = (bx as i32 + dx, by as i32 + dy);
                    if nx < 0 || ny < 0 || nx >= self.geo.ncx as i32 || ny >= self.geo.ncy as i32 {
                        continue;
                    }
                    let nb = (ny as usize * self.geo.ncx + nx as usize) as u32;
                    if !relist.contains(&nb) {
                        relist.push(nb);
                    }
                }
            }
        }
        for &s in slots {
            let b = s as usize >> self.plb;
            if !relist.contains(&(b as u32)) {
                relist.push(b as u32);
            }
        }
        // The upper nodes and edges of the listed blocks before the change.
        let mut old_up: Vec<Vec<(u16, u32)>> = Vec::with_capacity(relist.len());
        let mut old_n: Vec<u16> = Vec::with_capacity(relist.len());
        for &b in &relist {
            match blocks.iter().position(|&x| x == b) {
                Some(j) => {
                    old_up.push(old[j].up.clone());
                    old_n.push(old[j].ncomp);
                }
                None => {
                    old_up.push(self.data[b as usize].up.clone());
                    old_n.push(self.data[b as usize].ncomp);
                }
            }
        }
        for (i, &b) in relist.iter().enumerate() {
            self.upper_edges(b as usize);
            if self.data[b as usize].up != old_up[i] {
                changed_upper = true;
            }
        }
        if !changed_upper {
            ak.kept += 1;
            return;
        }
        if !self.keep_numbers(ak, &relist, &old_up, &old_n) {
            ak.full += 1;
            self.relabel_upper();
            ak.scan(self);
        } else {
            ak.kept += 1;
        }
    }

    /// The test of the module comment; if it holds, writes the numbers of the new upper nodes
    /// of the listed blocks and returns true.
    fn keep_numbers(&mut self, ak: &AreaKeep, relist: &[u32], old_up: &[Vec<(u16, u32)>], old_n: &[u16]) -> bool {
        let cells = self.cells;
        let mut sorted: Vec<u32> = relist.to_vec();
        sorted.sort_unstable();
        let in_r = |b: u32| sorted.binary_search(&b).is_ok();
        let ri = |b: u32| relist.iter().position(|&x| x == b).unwrap();
        // Indices: old nodes of R, new nodes of R, then the nodes of F.
        let mut off_old = vec![0usize; relist.len() + 1];
        let mut off_new = vec![0usize; relist.len() + 1];
        for (i, &b) in relist.iter().enumerate() {
            off_old[i + 1] = off_old[i] + old_n[i] as usize;
            off_new[i + 1] = off_new[i] + self.data[b as usize].ncomp as usize;
        }
        let (no, nn) = (off_old[relist.len()], off_new[relist.len()]);
        let mut f: Vec<u32> = Vec::new();
        for (i, &b) in relist.iter().enumerate() {
            for &(_, y) in old_up[i].iter().chain(self.data[b as usize].up.iter()) {
                if !in_r(y / cells as u32) {
                    f.push(y);
                }
            }
        }
        f.sort_unstable();
        f.dedup();
        let nf = f.len();
        let fi = |y: u32| f.binary_search(&y).unwrap();
        let mut uo = Uf::new(no + nf);
        let mut un = Uf::new(nn + nf);
        for (i, &b) in relist.iter().enumerate() {
            for &(c, y) in &old_up[i] {
                let u = off_old[i] + c as usize;
                let bt = y / cells as u32;
                let v = if in_r(bt) { off_old[ri(bt)] + (y % cells as u32) as usize } else { no + fi(y) };
                uo.union(u, v);
            }
            for &(c, y) in &self.data[b as usize].up {
                let u = off_new[i] + c as usize;
                let bt = y / cells as u32;
                let v = if in_r(bt) { off_new[ri(bt)] + (y % cells as u32) as usize } else { nn + fi(y) };
                un.union(u, v);
            }
        }
        // The groups of F must be the same.
        let mut on = vec![NONE; no + nf];
        let mut nof = vec![NONE; nn + nf];
        for j in 0..nf {
            let (ro, rn) = (uo.find(no + j), un.find(nn + j));
            if on[ro] == NONE {
                on[ro] = rn as u32;
            } else if on[ro] != rn as u32 {
                return false;
            }
            if nof[rn] == NONE {
                nof[rn] = j as u32;
            } else if uo.find(no + nof[rn] as usize) != ro {
                return false;
            }
        }
        // Islands: the smallest upper node of each, before and after.
        let node = |i: usize, c: usize| (relist[i] as usize * cells + c) as u32;
        let mut isl_old: Vec<(u32, u32)> = Vec::new(); // (root, smallest node)
        for i in 0..relist.len() {
            for c in 0..old_n[i] as usize {
                let r = uo.find(off_old[i] + c);
                if on[r] == NONE {
                    let u = node(i, c);
                    match isl_old.iter_mut().find(|x| x.0 == r as u32) {
                        Some(x) => x.1 = x.1.min(u),
                        None => isl_old.push((r as u32, u)),
                    }
                }
            }
        }
        let mut isl_new: Vec<(u32, u32)> = Vec::new();
        for i in 0..relist.len() {
            for c in 0..self.data[relist[i] as usize].ncomp as usize {
                let r = un.find(off_new[i] + c);
                if nof[r] == NONE {
                    let u = node(i, c);
                    match isl_new.iter_mut().find(|x| x.0 == r as u32) {
                        Some(x) => x.1 = x.1.min(u),
                        None => isl_new.push((r as u32, u)),
                    }
                }
            }
        }
        let mut a: Vec<u32> = isl_old.iter().map(|x| x.1).collect();
        let mut b: Vec<u32> = isl_new.iter().map(|x| x.1).collect();
        a.sort_unstable();
        b.sort_unstable();
        if a != b {
            return false;
        }
        // Numbers of the new nodes of R; areas that reach F must keep their smallest node.
        let mut new_label: Vec<u32> = vec![0; nn];
        for i in 0..relist.len() {
            for c in 0..self.data[relist[i] as usize].ncomp as usize {
                let k = off_new[i] + c;
                let r = un.find(k);
                let u = node(i, c);
                let lab = if nof[r] != NONE {
                    let l = self.label[f[nof[r] as usize] as usize];
                    let m = ak.amin[l as usize];
                    if in_r(m / cells as u32) || u < m {
                        return false;
                    }
                    l
                } else {
                    let m = isl_new.iter().find(|x| x.0 == r as u32).unwrap().1;
                    self.label[m as usize]
                };
                new_label[k] = lab;
            }
        }
        // Old island labels are read at their smallest node, which is a node of an old island
        // only if that node existed before: check it.
        for &(r, m) in &isl_new {
            let _ = r;
            let i = ri(m / cells as u32);
            let c = (m % cells as u32) as usize;
            if c >= old_n[i] as usize || on[uo.find(off_old[i] + c)] != NONE {
                return false;
            }
        }
        for (i, &bb) in relist.iter().enumerate() {
            let n = self.data[bb as usize].ncomp as usize;
            for c in 0..cells {
                self.label[bb as usize * cells + c] = if c < n { new_label[off_new[i] + c] } else { 0 };
            }
        }
        true
    }

    /// The seeds of the landmark propagation: the slots of `seeds` (the order of `alt_par`)
    /// that have a new edge or an edge with a shorter time than before the change.
    pub fn seeds_keep(&self, plan: &Plan, old: &[BlockData]) -> Vec<u32> {
        let all = self.seeds(&plan.blocks, &plan.slots);
        let mut out: Vec<u32> = Vec::new();
        let mut new_e: [(u32, u32); EB] = [(0, 0); EB];
        let mut old_e: Vec<(u32, u32)> = Vec::new();
        for &s in &all {
            if out.contains(&s) {
                continue;
            }
            let su = s as usize;
            let n = self.edges_of(su, &mut new_e);
            if n == 0 {
                continue;
            }
            let (b, k) = (su >> self.plb, su & (self.pl - 1));
            let od: &BlockData = match plan.blocks.iter().position(|&x| x as usize == b) {
                Some(j) => &old[j],
                None => &self.data[b],
            };
            old_e.clear();
            if od.bnd[k] != 0 {
                let base = b * self.pl;
                for i in od.off[k] as usize..od.off[k + 1] as usize {
                    let x = od.adj[i];
                    old_e.push(((base + (x & 0xFFFF) as usize) as u32, (x >> 16) as u32));
                }
                let row: &[u64] = match plan.slots.iter().position(|&x| x == s) {
                    Some(j) => &plan.old_cross[j * self.cmax..(j + 1) * self.cmax],
                    None => &self.cross[su * self.cmax..(su + 1) * self.cmax],
                };
                for &e in row {
                    if e == u64::MAX {
                        break;
                    }
                    old_e.push(((e & 0xFFFF_FFFF) as u32, (e >> 32) as u32));
                }
            }
            let faster = new_e[..n].iter().any(|&(v, c)| !old_e.iter().any(|&(ov, oc)| ov == v && oc <= c));
            if faster {
                out.push(s);
            }
        }
        out
    }
}
