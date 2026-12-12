//! Exact route search over an overlay of blocks (task HX-22; method of Delling, Goldberg, Pajor
//! and Werneck, "Customizable Route Planning", 2011; the paper could not be read from this
//! session, so the method is stated here in full and the attribution is unverified).
//! Hexagonal cells only.
//!
//! The map is divided into blocks of `size` x `size` cells in (column, row). A boundary cell
//! is a passable cell of a block with an allowed step to a passable cell of another block;
//! only the cells on the edge of a block can be boundary cells, so each edge cell has a fixed
//! slot number. For each block the overlay stores the exact time between every two of its
//! boundary cells over steps that stay inside the block (one search from each boundary cell),
//! and for each pair one route: the direction back to the predecessor of every cell of the
//! block in the search tree of each boundary cell. A pair (u, v) is left out when some fastest
//! route from u to v inside the block passes another boundary cell w: then the pair (u, w) and
//! the pair (w, v) are both shorter and together give the same time, so leaving the pair out
//! changes no time (all step times are above 0, so the argument holds by induction on time).
//!
//! A query searches one graph: the single cells of the start block and of the goal block, and
//! the boundary cells of every other block, joined by the stored times and by the steps between
//! neighbouring blocks. Every route of the map is a route of this graph with the same time (a
//! route enters and leaves every other block at boundary cells), and every route of this graph
//! is a route of the map, so the fastest time in this graph is the fastest time of the map.
//! The search orders its open list by (time plus estimate, time, node number). The estimate
//! is the hex distance times the time of a flat step plus a height term (see `estimate`); it
//! never decreases by more than the time of a step, so the first time the goal is closed its
//! time is the fastest.
//!
//! The same code checks the rules of the steps of `path2.rs` (`Walk`): a step joins two side
//! neighbours whose ground differs by at most one level; a step up costs 1618/1000 and a step
//! down 618/1000 of a flat step (the hill factors of `path2.rs`).
use crate::grid::{Grid, Shape, ONE};
use crate::path2::Walk;
use alloc::collections::BinaryHeap;
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Reverse;

const NONE: u32 = u32::MAX;
const CLOSED: i8 = 100;
/// Time of a step up one level and of a step down one level (hill factors of `path2.rs`).
pub const UP: i64 = ONE * 1618 / 1000;
pub const DOWN: i64 = ONE * 618 / 1000;
/// Height factors of the estimate: every step costs at least ONE + A * (level change) for
/// every A from A_LOW to A_HIGH (up: UP >= ONE + A_HIGH; down: DOWN >= ONE - A_LOW).
const A_HIGH: i64 = UP - ONE;
/// A step up costs exactly one flat step more than the same step down, so the time of a route
/// from a to b equals the time of the reversed route plus ONE times (ground of b - ground of a)
/// for every route. The rebuild relies on this.
const _: () = assert!(UP - DOWN == ONE);
const A_LOW: i64 = ONE - DOWN;

// Hex side neighbours in the order of `path2.rs` (east, west, north-east, north-west,
// south-east, south-west), as (column, row) offsets for even and odd rows.
const HEX: [[(i32, i32); 6]; 2] = [
    [(1, 0), (-1, 0), (0, -1), (-1, -1), (0, 1), (-1, 1)],
    [(1, 0), (-1, 0), (1, -1), (0, -1), (1, 1), (0, 1)],
];
/// The opposite direction of each direction.
const OPP: [u8; 6] = [1, 0, 5, 4, 3, 2];

#[inline]
fn hill(dz: i32) -> i64 {
    match dz {
        1 => UP,
        -1 => DOWN,
        _ => ONE,
    }
}

/// The stored part of one block: boundary flags, the kept pairs with their times (forward
/// lists per source slot and backward lists per target slot), and the route table.
#[derive(Clone, Default)]
pub struct BlockData {
    /// 1 = the slot's cell is a boundary cell now.
    pub boundary: Vec<u8>,
    /// Forward pairs of slot k: `fwd[fwd_off[k]..fwd_off[k+1]]`, each `time << 16 | slot`.
    pub fwd_off: Vec<u32>,
    pub fwd: Vec<u64>,
    /// Backward pairs into slot k, the same layout.
    pub bwd_off: Vec<u32>,
    pub bwd: Vec<u64>,
    /// For source slot k and local cell l: the direction from l to its predecessor in the
    /// search tree of k (`pred[k * cells + l]`), 255 if l was not reached.
    pub pred: Vec<u8>,
}

impl BlockData {
    pub fn bytes(&self) -> usize {
        self.boundary.len() + 4 * (self.fwd_off.len() + self.bwd_off.len()) + 8 * (self.fwd.len() + self.bwd.len()) + self.pred.len()
    }
}

/// Fixed geometry of the partition: block of each cell, slot of each edge cell.
#[derive(Clone)]
pub struct Geom {
    pub size: usize,
    pub ncx: usize,
    pub ncy: usize,
    pub per: usize,
    pub pw: usize,
    /// Block of each bordered cell (NONE on the border).
    pub block: Vec<u32>,
    /// Global slot of each bordered cell on the edge of its block, else NONE.
    pub slot: Vec<u32>,
    /// Bordered cell of each global slot.
    pub slot_cell: Vec<u32>,
    /// Local cell number of each slot number (inside a block).
    pub slot_local: Vec<u16>,
    /// Slot number of each local cell, or u16::MAX inside.
    pub local_slot: Vec<u16>,
}

impl Geom {
    pub fn new(g: &Grid, size: usize) -> Geom {
        assert!(g.shape == Shape::Hex, "task HX-22 builds hex cells only");
        assert!(g.width % size == 0 && g.height % size == 0 && size % 2 == 0 && size >= 4);
        let (ncx, ncy) = (g.width / size, g.height / size);
        let pw = g.width + 2;
        let n = pw * (g.height + 2);
        let mut slot_local = Vec::new();
        let mut local_slot = vec![u16::MAX; size * size];
        for l in 0..size * size {
            let (lr, lc) = (l / size, l % size);
            if lr == 0 || lc == 0 || lr == size - 1 || lc == size - 1 {
                local_slot[l] = slot_local.len() as u16;
                slot_local.push(l as u16);
            }
        }
        let per = slot_local.len();
        let mut block = vec![NONE; n];
        let mut slot = vec![NONE; n];
        let mut slot_cell = vec![NONE; ncx * ncy * per];
        for c in 0..g.cells() {
            let (col, row) = g.col_row(c);
            let (col, row) = (col as usize, row as usize);
            let p = (row + 1) * pw + col + 1;
            let b = (row / size) * ncx + col / size;
            block[p] = b as u32;
            let l = (row % size) * size + col % size;
            if local_slot[l] != u16::MAX {
                let s = b * per + local_slot[l] as usize;
                slot[p] = s as u32;
                slot_cell[s] = p as u32;
            }
        }
        Geom { size, ncx, ncy, per, pw, block, slot, slot_cell, slot_local, local_slot }
    }
    pub fn blocks(&self) -> usize {
        self.ncx * self.ncy
    }
    /// Bordered cell of local cell `l` of block `b`.
    #[inline]
    pub fn cell(&self, b: usize, l: usize) -> usize {
        let (bx, by) = (b % self.ncx, b / self.ncx);
        let (lr, lc) = (l / self.size, l % self.size);
        (by * self.size + lr + 1) * self.pw + bx * self.size + lc + 1
    }
}

/// Work arrays of the searches inside one block while it is rebuilt.
pub struct Scratch {
    cost: Vec<u32>,
    stamp: Vec<u32>,
    done: Vec<u32>,
    via: Vec<u8>,
    epoch: u32,
    /// Bucket queue: bucket k holds cells whose time lies in [k DOWN, (k + 1) DOWN), kept in
    /// 8 rotating buckets (a step costs at most UP < 3 DOWN, so open times span 4 buckets).
    buckets: [Vec<u16>; 8],
    /// Local neighbours of each local cell: (local cell, time), u16::MAX if none.
    nb: Vec<[(u16, u32); 6]>,
    pub settled: u64,
}

impl Scratch {
    pub fn new(size: usize) -> Scratch {
        let n = size * size;
        Scratch {
            cost: vec![0; n],
            stamp: vec![0; n],
            done: vec![0; n],
            via: vec![0; n],
            epoch: 0,
            buckets: Default::default(),
            nb: vec![[(u16::MAX, 0); 6]; n],
            settled: 0,
        }
    }
}

/// Whether bordered cell `p` of block `b` has an allowed step to a cell of another block.
fn is_boundary(w: &Walk, geo: &Geom, b: u32, p: usize) -> bool {
    if w.ground[p] == CLOSED {
        return false;
    }
    let par = w.parity[p] as usize;
    for st in &w.steps[par] {
        let n = (p as isize + st.delta) as usize;
        if geo.block[n] != b && geo.block[n] != NONE && w.ground[n] != CLOSED && w.walkable(p, n) {
            return true;
        }
    }
    false
}

/// Rebuilds the stored part of block `b` from the ground of `w`: one search inside the block
/// from each boundary cell (task HX-22, method point 1).
pub fn build_block(w: &Walk, geo: &Geom, b: usize, d: &mut BlockData, sc: &mut Scratch) {
    let s = geo.size;
    let cells = s * s;
    let per = geo.per;
    // Local neighbours with their step times.
    for l in 0..cells {
        let p = geo.cell(b, l);
        let mut row = [(u16::MAX, 0u32); 6];
        if w.ground[p] != CLOSED {
            let (lr, lc) = ((l / s) as i32, (l % s) as i32);
            let par = (lr & 1) as usize;
            for k in 0..6 {
                let (dc, dr) = HEX[par][k];
                let (nc, nr) = (lc + dc, lr + dr);
                if nc < 0 || nr < 0 || nc >= s as i32 || nr >= s as i32 {
                    continue;
                }
                let nl = (nr as usize) * s + nc as usize;
                let q = geo.cell(b, nl);
                if w.ground[q] != CLOSED && w.walkable(p, q) {
                    row[k] = (nl as u16, hill(w.ground[q] as i32 - w.ground[p] as i32) as u32);
                }
            }
        }
        sc.nb[l] = row;
    }
    d.boundary.clear();
    d.boundary.resize(per, 0);
    for k in 0..per {
        let p = geo.cell(b, geo.slot_local[k] as usize);
        d.boundary[k] = is_boundary(w, geo, b as u32, p) as u8;
    }
    d.pred.clear();
    d.pred.resize(per * cells, 255);
    let mut pairs: Vec<(u16, u16, u32)> = Vec::new();
    for k in 0..per {
        if d.boundary[k] == 0 {
            continue;
        }
        let src = geo.slot_local[k] as usize;
        // Only boundary cells after slot k are needed: the pairs (v, k) with v < k follow from
        // the search of v by the relation of UP and DOWN.
        let mut need = (k + 1..per).filter(|&v| d.boundary[v] != 0).count();
        sc.epoch += 1;
        let e = sc.epoch;
        for b in sc.buckets.iter_mut() {
            b.clear();
        }
        sc.cost[src] = 0;
        sc.stamp[src] = e;
        sc.via[src] = 0;
        // Every step costs at least DOWN, so no cell of the current bucket can lower the time
        // of another cell of that bucket: the cells of a bucket close in any order with their
        // final times (Dial's buckets of the width of the smallest step time).
        let width = DOWN as u32;
        sc.buckets[0].push(src as u16);
        let mut open = 1usize;
        let mut cur = 0u32;
        let pred = &mut d.pred[k * cells..(k + 1) * cells];
        'search: while open > 0 && need > 0 {
            let bi = (cur & 7) as usize;
            while let Some(l) = sc.buckets[bi].pop() {
                open -= 1;
                let l = l as usize;
                if sc.done[l] == e {
                    continue;
                }
                sc.done[l] = e;
                sc.settled += 1;
                let cl = sc.cost[l];
                // A route that continues from l passes another boundary cell if l is one.
                let ls = geo.local_slot[l];
                if ls != u16::MAX && (ls as usize) > k && d.boundary[ls as usize] != 0 {
                    need -= 1;
                    if need == 0 {
                        break 'search;
                    }
                }
                let pass = sc.via[l] | (l != src && ls != u16::MAX && d.boundary[ls as usize] != 0) as u8;
                let row = sc.nb[l];
                for (kk, &(nl, t)) in row.iter().enumerate() {
                    if nl == u16::MAX {
                        continue;
                    }
                    let nl = nl as usize;
                    if sc.done[nl] == e {
                        continue;
                    }
                    let nc = cl + t;
                    if sc.stamp[nl] != e || nc < sc.cost[nl] {
                        sc.stamp[nl] = e;
                        sc.cost[nl] = nc;
                        sc.via[nl] = pass;
                        pred[nl] = OPP[kk];
                        sc.buckets[((nc / width) & 7) as usize].push(nl as u16);
                        open += 1;
                    } else if nc == sc.cost[nl] {
                        sc.via[nl] |= pass;
                    }
                }
            }
            cur += 1;
        }
        let gk = w.ground[geo.cell(b, src)] as i64;
        for v in k + 1..per {
            if d.boundary[v] == 0 {
                continue;
            }
            let lv = geo.slot_local[v] as usize;
            if sc.done[lv] == e && sc.via[lv] == 0 {
                let t = sc.cost[lv];
                let gv = w.ground[geo.cell(b, lv)] as i64;
                let back = (t as i64 + ONE * (gk - gv)) as u32;
                pairs.push((k as u16, v as u16, t));
                pairs.push((v as u16, k as u16, back));
            }
        }
    }
    // Forward lists by source slot, backward lists by target slot.
    pairs.sort_unstable();
    d.fwd_off.clear();
    d.fwd.clear();
    let mut i = 0;
    for k in 0..per {
        d.fwd_off.push(d.fwd.len() as u32);
        while i < pairs.len() && pairs[i].0 as usize == k {
            d.fwd.push(((pairs[i].2 as u64) << 16) | pairs[i].1 as u64);
            i += 1;
        }
    }
    d.fwd_off.push(d.fwd.len() as u32);
    for x in pairs.iter_mut() {
        *x = (x.1, x.0, x.2);
    }
    pairs.sort_unstable();
    d.bwd_off.clear();
    d.bwd.clear();
    let mut i = 0;
    for v in 0..per {
        d.bwd_off.push(d.bwd.len() as u32);
        while i < pairs.len() && pairs[i].0 as usize == v {
            d.bwd.push(((pairs[i].2 as u64) << 16) | pairs[i].1 as u64);
            i += 1;
        }
    }
    d.bwd_off.push(d.bwd.len() as u32);
}

/// State of one node of the query graph: time from the search's origin, the node before it,
/// and a mark: 2 e when reached in search number e, 2 e + 1 when closed.
#[derive(Clone, Copy)]
struct Node {
    cost: i64,
    from: u32,
    mark: u32,
}

/// Offset added to time plus estimate in a key: the estimate can be below 0 (by at most 14
/// levels times A_LOW) near a cell far above the goal.
const KEY_OFFSET: i64 = 1 << 24;

/// The overlay search.
pub struct Crp {
    pub geo: Geom,
    pub data: Vec<BlockData>,
    nc: usize,
    // Work array of the query graph: cells 0..nc, then slots.
    node: Vec<Node>,
    epoch: u32,
    heap: BinaryHeap<Reverse<u64>>,
    // Arrays of the local searches of the command case.
    lcost: Vec<i64>,
    lstamp: Vec<u32>,
    lclosed: Vec<u32>,
    lfrom: Vec<u32>,
    lepoch: u32,
    lheap: BinaryHeap<Reverse<u64>>,
    /// Axial q, r and ground of the cell of each slot, side by side for the estimate.
    slot_qrg: Vec<[i16; 3]>,
    pub scratch: Scratch,
    pub closed_total: u64,
    pub relaxed_total: u64,
    pub refused: u64,
    pub pushes: u64,
    /// Nodes closed that are boundary cells of the overlay, and the checks made from them.
    pub closed_slots: u64,
    pub relaxed_slots: u64,
    /// Variant of the estimate: false = hex distance times a flat step plus the height term
    /// (`est`), true = hex distance times the time of a step down (the smallest step time).
    pub plain_estimate: bool,
}

impl Crp {
    pub fn new(w: &Walk, g: &Grid, size: usize) -> Crp {
        let geo = Geom::new(g, size);
        let nc = w.ground.len();
        let ns = geo.blocks() * geo.per;
        let total = nc + ns;
        assert!(total < 1 << 20, "node numbers must fit the 20 bits of a key");
        let mut c = Crp {
            data: vec![BlockData::default(); geo.blocks()],
            nc,
            node: vec![Node { cost: 0, from: NONE, mark: 0 }; total],
            epoch: 0,
            heap: BinaryHeap::new(),
            lcost: vec![0; nc],
            lstamp: vec![0; nc],
            lclosed: vec![0; nc],
            lfrom: vec![NONE; nc],
            lepoch: 0,
            lheap: BinaryHeap::new(),
            slot_qrg: vec![[0; 3]; ns],
            scratch: Scratch::new(size),
            closed_total: 0,
            relaxed_total: 0,
            refused: 0,
            pushes: 0,
            closed_slots: 0,
            relaxed_slots: 0,
            plain_estimate: false,
            geo,
        };
        for b in 0..c.geo.blocks() {
            c.rebuild(w, b);
        }
        c
    }

    /// Rebuilds block `b` (method point 4) and refreshes the ground of its slots.
    pub fn rebuild(&mut self, w: &Walk, b: usize) {
        build_block(w, &self.geo, b, &mut self.data[b], &mut self.scratch);
        self.refresh_slots(w, b);
    }

    /// Copies the axial position and the ground of the cells of block `b`'s slots.
    pub fn refresh_slots(&mut self, w: &Walk, b: usize) {
        for k in 0..self.geo.per {
            let s = b * self.geo.per + k;
            let p = self.geo.slot_cell[s] as usize;
            self.slot_qrg[s] = [w.q[p], w.r[p], w.ground[p] as i16];
        }
    }

    /// The blocks to rebuild after the ground of bordered cell `p` changed: its own block, and
    /// each neighbouring block in which a cell next to `p` changes whether it is a boundary
    /// cell (method point 4). `w` holds the ground after the change.
    pub fn blocks_to_rebuild(&self, w: &Walk, p: usize, out: &mut Vec<u32>) {
        let b = self.geo.block[p];
        if !out.contains(&b) {
            out.push(b);
        }
        let par = w.parity[p] as usize;
        for st in &w.steps[par] {
            let n = (p as isize + st.delta) as usize;
            let bn = self.geo.block[n];
            if bn == NONE || bn == b || out.contains(&bn) {
                continue;
            }
            let k = self.geo.slot[n] as usize - bn as usize * self.geo.per;
            let now = is_boundary(w, &self.geo, bn, n) as u8;
            if now != self.data[bn as usize].boundary[k] {
                out.push(bn);
            }
        }
    }

    pub fn bytes(&self) -> usize {
        let blocks: usize = self.data.iter().map(|d| d.bytes()).sum();
        let geo = 4 * (self.geo.block.len() + self.geo.slot.len() + self.geo.slot_cell.len());
        let work = 16 * self.node.len() + (8 + 4 + 4 + 4) * self.lcost.len() + 6 * self.slot_qrg.len();
        blocks + geo + work
    }
    pub fn stored_bytes(&self) -> usize {
        self.data.iter().map(|d| d.bytes()).sum()
    }
    pub fn pairs(&self) -> usize {
        self.data.iter().map(|d| d.fwd.len()).sum()
    }
    pub fn boundary_cells(&self) -> usize {
        self.data.iter().map(|d| d.boundary.iter().map(|&x| x as usize).sum::<usize>()).sum()
    }

    #[inline]
    fn est(q: i32, r: i32, z: i32, tq: i32, tr: i32, tz: i32) -> i64 {
        let (dq, dr) = (q - tq, r - tr);
        let hd = ((dq.abs() + dr.abs() + (dq + dr).abs()) / 2) as i64;
        let dz = (tz - z) as i64;
        hd * ONE + if dz >= 0 { dz * A_HIGH } else { dz * A_LOW }
    }

    /// Lower bound of the time from node `n` to the cell (tq, tr, tz): the hex distance times
    /// the time of a flat step, plus A times the rise to the goal, with A_HIGH for a rise and
    /// A_LOW for a fall. A step changes the hex distance by at most 1 and costs at least
    /// ONE + A times its rise for both factors, so the estimate falls by at most the time of
    /// each step.
    #[inline]
    fn estimate(&self, w: &Walk, n: usize, tq: i32, tr: i32, tz: i32) -> i64 {
        if self.plain_estimate {
            let c = self.cell_of(n);
            let (dq, dr) = (w.q[c] as i32 - tq, w.r[c] as i32 - tr);
            return ((dq.abs() + dr.abs() + (dq + dr).abs()) / 2) as i64 * DOWN;
        }
        if n < self.nc {
            Self::est(w.q[n] as i32, w.r[n] as i32, w.ground[n] as i32, tq, tr, tz)
        } else {
            let x = self.slot_qrg[n - self.nc];
            Self::est(x[0] as i32, x[1] as i32, x[2] as i32, tq, tr, tz)
        }
    }

    /// The node of bordered cell `p` in the query graph: the cell itself in a block searched
    /// over cells, else its slot.
    #[inline]
    fn node_of(&self, p: usize, cell_a: u32, cell_b: u32) -> usize {
        let b = self.geo.block[p];
        if b == cell_a || b == cell_b {
            p
        } else {
            self.nc + self.geo.slot[p] as usize
        }
    }

    #[inline]
    fn cell_of(&self, n: usize) -> usize {
        if n < self.nc {
            n
        } else {
            self.geo.slot_cell[n - self.nc] as usize
        }
    }

    /// Open-list key: time plus estimate above, node number in the low 20 bits. Times stay
    /// below 2^35 on a map of 512 x 512 cells, so the key fits 64 bits.
    #[inline]
    fn key(f: i64, n: usize) -> u64 {
        (((f + KEY_OFFSET) as u64) << 20) | n as u64
    }

    /// Searches from map cell `from` to map cell `to` (method points 2, 3 and 6). Returns the
    /// fastest time and writes the route as bordered cells, start and goal included, to `route`.
    pub fn run(&mut self, w: &Walk, g: &Grid, from: usize, to: usize, route: &mut Vec<u32>) -> Option<i64> {
        route.clear();
        let (s, t) = (w.index(g, from), w.index(g, to));
        if w.area[s] != w.area[t] {
            self.refused += 1;
            return None;
        }
        let (bs, bt) = (self.geo.block[s], self.geo.block[t]);
        let (tq, tr, tz) = (w.q[t] as i32, w.r[t] as i32, w.ground[t] as i32);
        self.epoch += 1;
        let (seen, shut) = (2 * self.epoch, 2 * self.epoch + 1);
        self.heap.clear();
        self.node[s] = Node { cost: 0, from: NONE, mark: seen };
        self.heap.push(Reverse(Self::key(self.estimate(w, s, tq, tr, tz), s)));
        let per = self.geo.per;
        let mut found = None;
        while let Some(Reverse(key)) = self.heap.pop() {
            let n = (key & 0xF_FFFF) as usize;
            if self.node[n].mark == shut {
                continue;
            }
            self.node[n].mark = shut;
            self.closed_total += 1;
            if n == t {
                found = Some(self.node[t].cost);
                break;
            }
            let cn = self.node[n].cost;
            let p = self.cell_of(n);
            let bp = self.geo.block[p];
            if n >= self.nc {
                // Stored pairs of the slot's block.
                self.closed_slots += 1;
                let sl = n - self.nc;
                let k = sl - bp as usize * per;
                let d = &self.data[bp as usize];
                let (a, z) = (d.fwd_off[k] as usize, d.fwd_off[k + 1] as usize);
                let base = self.nc + bp as usize * per;
                for i in a..z {
                    let x = self.data[bp as usize].fwd[i];
                    let m = base + (x & 0xFFFF) as usize;
                    self.relaxed_total += 1;
                    self.relaxed_slots += 1;
                    if self.node[m].mark == shut {
                        continue;
                    }
                    let nc = cn + (x >> 16) as i64;
                    if self.node[m].mark != seen || nc < self.node[m].cost {
                        self.node[m] = Node { cost: nc, from: n as u32, mark: seen };
                        let f = nc + self.estimate(w, m, tq, tr, tz);
                        self.pushes += 1; self.heap.push(Reverse(Self::key(f, m)));
                    }
                }
            }
            // Steps: all steps from a cell node, only steps into another block from a slot.
            let par = w.parity[p] as usize;
            let gp = w.ground[p];
            for st in &w.steps[par] {
                let q = (p as isize + st.delta) as usize;
                let bq = self.geo.block[q];
                if bq == NONE || w.ground[q] == CLOSED || !w.walkable(p, q) {
                    continue;
                }
                if n >= self.nc && bq == bp {
                    continue;
                }
                let m = self.node_of(q, bs, bt);
                self.relaxed_total += 1;
                if self.node[m].mark == shut {
                    continue;
                }
                let nc = cn + hill(w.ground[q] as i32 - gp as i32);
                if self.node[m].mark != seen || nc < self.node[m].cost {
                        self.node[m] = Node { cost: nc, from: n as u32, mark: seen };
                    let f = nc + self.estimate(w, m, tq, tr, tz);
                    self.pushes += 1; self.heap.push(Reverse(Self::key(f, m)));
                }
            }
        }
        let total = found?;
        // Chain of nodes from the goal back to the start, then the cells (method point 3).
        let mut chain: Vec<u32> = Vec::new();
        let mut n = t as u32;
        while n != NONE {
            chain.push(n);
            n = self.node[n as usize].from;
        }
        chain.reverse();
        route.push(s as u32);
        for i in 1..chain.len() {
            self.expand(chain[i - 1] as usize, chain[i] as usize, route);
        }
        Some(total)
    }

    /// Appends the cells of the step or stored pair from node `a` to node `b`, without `a`.
    fn expand(&self, a: usize, b: usize, route: &mut Vec<u32>) {
        if a >= self.nc && b >= self.nc {
            let (sa, sb) = (a - self.nc, b - self.nc);
            let per = self.geo.per;
            let (ba, bb) = (sa / per, sb / per);
            if ba == bb {
                let cells = self.geo.size * self.geo.size;
                let s = self.geo.size;
                let (ka, kb) = (sa % per, sb % per);
                // The search tree of the lower slot holds a fastest route of the pair; walked
                // from the other end it gives the cells in reverse order, or, for the tree of
                // b, in order (the reversed route of a fastest route is a fastest route).
                let (root, end) = if ka < kb { (ka, kb) } else { (kb, ka) };
                let pred = &self.data[ba].pred[root * cells..(root + 1) * cells];
                let lroot = self.geo.slot_local[root] as usize;
                let mut l = self.geo.slot_local[end] as usize;
                let at = route.len();
                if ka < kb {
                    while l != lroot {
                        route.push(self.geo.cell(ba, l) as u32);
                        let k = pred[l] as usize;
                        let (lr, lc) = ((l / s) as i32, (l % s) as i32);
                        let (dc, dr) = HEX[(lr & 1) as usize][k];
                        l = ((lr + dr) as usize) * s + (lc + dc) as usize;
                    }
                    route[at..].reverse();
                } else {
                    while l != lroot {
                        let k = pred[l] as usize;
                        let (lr, lc) = ((l / s) as i32, (l % s) as i32);
                        let (dc, dr) = HEX[(lr & 1) as usize][k];
                        l = ((lr + dr) as usize) * s + (lc + dc) as usize;
                        route.push(self.geo.cell(ba, l) as u32);
                    }
                }
                return;
            }
        }
        route.push(self.cell_of(b) as u32);
    }

    /// Searches inside block `blk` from bordered cell `from` over all its cells (forward).
    fn local_all(&mut self, w: &Walk, from: usize, blk: u32) {
        self.lepoch += 1;
        let e = self.lepoch;
        self.lheap.clear();
        self.lcost[from] = 0;
        self.lstamp[from] = e;
        self.lfrom[from] = NONE;
        self.lheap.push(Reverse(from as u64));
        while let Some(Reverse(key)) = self.lheap.pop() {
            let c = (key & 0xF_FFFF) as usize;
            if self.lclosed[c] == e {
                continue;
            }
            self.lclosed[c] = e;
            self.closed_total += 1;
            let cc = self.lcost[c];
            let par = w.parity[c] as usize;
            for st in &w.steps[par] {
                let nb = (c as isize + st.delta) as usize;
                if self.geo.block[nb] != blk || w.ground[nb] == CLOSED || self.lclosed[nb] == e || !w.walkable(c, nb) {
                    continue;
                }
                let nc = cc + hill(w.ground[nb] as i32 - w.ground[c] as i32);
                if self.lstamp[nb] != e || nc < self.lcost[nb] {
                    self.lstamp[nb] = e;
                    self.lcost[nb] = nc;
                    self.lfrom[nb] = c as u32;
                    self.lheap.push(Reverse(((nc as u64) << 20) | nb as u64));
                }
            }
        }
    }

    /// Routes for the units of one command with one goal (method point 5): one search
    /// backward from the goal over the cells of the goal block and the overlay of all other
    /// blocks, until every boundary cell of every start block that can reach the goal is
    /// closed; then each unit adds a search inside its own start block. Returns the time of
    /// each unit's route and writes the routes.
    pub fn command(&mut self, w: &Walk, g: &Grid, starts: &[usize], to: usize, routes: &mut Vec<Vec<u32>>, times: &mut Vec<Option<i64>>) {
        let t = w.index(g, to);
        let bt = self.geo.block[t];
        let per = self.geo.per;
        routes.clear();
        times.clear();
        // Targets: boundary slots of the start blocks (other than the goal block) in the
        // goal's area, and start cells inside the goal block.
        let mut sblocks: Vec<u32> = Vec::new();
        let mut cells_s: Vec<usize> = Vec::new();
        for &a in starts {
            let p = w.index(g, a);
            cells_s.push(p);
            let b = self.geo.block[p];
            if !sblocks.contains(&b) {
                sblocks.push(b);
            }
        }
        let ta = w.area[t];
        let mut targets: Vec<usize> = Vec::new();
        for &b in &sblocks {
            if b == bt {
                continue;
            }
            for k in 0..per {
                let sl = b as usize * per + k;
                let p = self.geo.slot_cell[sl] as usize;
                if self.data[b as usize].boundary[k] != 0 && w.area[p] == ta {
                    targets.push(self.nc + sl);
                }
            }
        }
        for &p in &cells_s {
            if self.geo.block[p] == bt && w.area[p] == ta && !targets.contains(&p) {
                targets.push(p);
            }
        }
        // Estimate toward the start blocks: centre cell, largest hex distance R from it to a
        // cell of a start block, highest ground there.
        let (mut r_max, mut z_max) = (0i32, i32::MIN);
        let c0 = cells_s[0];
        let (cq, cr) = (w.q[c0] as i32, w.r[c0] as i32);
        for &b in &sblocks {
            for l in 0..self.geo.size * self.geo.size {
                let p = self.geo.cell(b as usize, l);
                let (dq, dr) = (w.q[p] as i32 - cq, w.r[p] as i32 - cr);
                r_max = r_max.max((dq.abs() + dr.abs() + (dq + dr).abs()) / 2);
                if w.ground[p] != CLOSED {
                    z_max = z_max.max(w.ground[p] as i32);
                }
            }
        }
        let est = |q: i32, r: i32, z: i32| -> i64 {
            let (dq, dr) = (q - cq, r - cr);
            let hd = ((dq.abs() + dr.abs() + (dq + dr).abs()) / 2 - r_max).max(0) as i64;
            let dz = (z - z_max) as i64;
            hd * ONE + (dz * A_HIGH).max(dz * A_LOW)
        };
        self.epoch += 1;
        let (seen, shut) = (2 * self.epoch, 2 * self.epoch + 1);
        self.heap.clear();
        self.node[t] = Node { cost: 0, from: NONE, mark: seen };
        self.heap.push(Reverse(Self::key(est(w.q[t] as i32, w.r[t] as i32, w.ground[t] as i32), t)));
        let mut left = targets.len();
        targets.sort_unstable();
        while left > 0 {
            let n = match self.heap.pop() {
                Some(Reverse(key)) => (key & 0xF_FFFF) as usize,
                None => break,
            };
            if self.node[n].mark == shut {
                continue;
            }
            self.node[n].mark = shut;
            self.closed_total += 1;
            if targets.binary_search(&n).is_ok() {
                left -= 1;
            }
            let cn = self.node[n].cost;
            let p = self.cell_of(n);
            let bp = self.geo.block[p];
            if n >= self.nc {
                let sl = n - self.nc;
                let k = sl - bp as usize * per;
                let base = self.nc + bp as usize * per;
                let (a, z) = (self.data[bp as usize].bwd_off[k] as usize, self.data[bp as usize].bwd_off[k + 1] as usize);
                for i in a..z {
                    let x = self.data[bp as usize].bwd[i];
                    let m = base + (x & 0xFFFF) as usize;
                    self.relaxed_total += 1;
                    if self.node[m].mark == shut {
                        continue;
                    }
                    let nc = cn + (x >> 16) as i64;
                    if self.node[m].mark != seen || nc < self.node[m].cost {
                        self.node[m] = Node { cost: nc, from: n as u32, mark: seen };
                        let x = self.slot_qrg[m - self.nc];
                        let f = nc + est(x[0] as i32, x[1] as i32, x[2] as i32);
                        self.heap.push(Reverse(Self::key(f, m)));
                    }
                }
            }
            // Steps into p from its neighbours (walkability is symmetric).
            let par = w.parity[p] as usize;
            let gp = w.ground[p];
            for st in &w.steps[par] {
                let q = (p as isize + st.delta) as usize;
                let bq = self.geo.block[q];
                if bq == NONE || w.ground[q] == CLOSED || !w.walkable(p, q) {
                    continue;
                }
                if n >= self.nc && bq == bp {
                    continue;
                }
                let m = self.node_of(q, bt, bt);
                self.relaxed_total += 1;
                if self.node[m].mark == shut {
                    continue;
                }
                let nc = cn + hill(gp as i32 - w.ground[q] as i32);
                if self.node[m].mark != seen || nc < self.node[m].cost {
                        self.node[m] = Node { cost: nc, from: n as u32, mark: seen };
                    let f = nc + est(w.q[q] as i32, w.r[q] as i32, w.ground[q] as i32);
                    self.heap.push(Reverse(Self::key(f, m)));
                }
            }
        }
        // Each unit: its start block over cells, then the closed boundary cells.
        for &s in &cells_s {
            let mut route = Vec::new();
            let bs = self.geo.block[s];
            if w.area[s] != ta {
                times.push(None);
                routes.push(route);
                continue;
            }
            if bs == bt {
                // The backward search closed s; follow it to the goal.
                times.push(Some(self.node[s].cost));
                route.push(s as u32);
                let mut n = s;
                while n != t {
                    let m = self.node[n].from as usize;
                    self.expand(n, m, &mut route);
                    n = m;
                }
                routes.push(route);
                continue;
            }
            self.local_all(w, s, bs);
            let mut best: Option<(i64, usize)> = None;
            for k in 0..per {
                if self.data[bs as usize].boundary[k] == 0 {
                    continue;
                }
                let sl = bs as usize * per + k;
                let p = self.geo.slot_cell[sl] as usize;
                let n = self.nc + sl;
                if self.lclosed[p] == self.lepoch && self.node[n].mark == shut {
                    let c = self.lcost[p] + self.node[n].cost;
                    if best.map_or(true, |(b, _)| c < b) {
                        best = Some((c, k));
                    }
                }
            }
            let (c, k) = match best {
                Some(x) => x,
                None => {
                    times.push(None);
                    routes.push(route);
                    continue;
                }
            };
            times.push(Some(c));
            let sl = bs as usize * per + k;
            let p = self.geo.slot_cell[sl] as usize;
            let mut x = p;
            while x != NONE as usize {
                route.push(x as u32);
                x = self.lfrom[x] as usize;
            }
            route.reverse();
            let mut n = self.nc + sl;
            while n != t {
                let m = self.node[n].from as usize;
                self.expand(n, m, &mut route);
                n = m;
            }
            routes.push(route);
        }
    }
}

/// Checks that `route` is a chain of allowed steps from `from` to `to` and returns the sum of
/// its step times (used by the tests and the binary).
pub fn route_time(w: &Walk, g: &Grid, from: usize, to: usize, route: &[u32]) -> Option<i64> {
    if route.first() != Some(&(w.index(g, from) as u32)) || route.last() != Some(&(w.index(g, to) as u32)) {
        return None;
    }
    let mut sum = 0;
    for i in 1..route.len() {
        let (a, b) = (route[i - 1] as usize, route[i] as usize);
        let par = w.parity[a] as usize;
        let ok = w.steps[par].iter().any(|s| (a as isize + s.delta) as usize == b);
        if !ok || w.ground[a] == CLOSED || w.ground[b] == CLOSED || !w.walkable(a, b) {
            return None;
        }
        sum += hill(w.ground[b] as i32 - w.ground[a] as i32);
    }
    Some(sum)
}

/// Changes the ground of map cell `c` by `dz` levels in the walk map and labels the areas
/// again (used by the terrain change scenario). Returns the bordered cell.
pub fn change_ground(w: &mut Walk, g: &Grid, c: usize, dz: i8) -> usize {
    let p = w.index(g, c);
    if w.ground[p] != CLOSED {
        w.ground[p] += dz;
    }
    p
}

/// Labels the areas of `w` again after ground changes.
pub fn relabel(w: &mut Walk) {
    for a in w.area.iter_mut() {
        *a = 0;
    }
    w.label_areas();
}
