//! Task HX-27 (`docs/measurements/hex-tick-exact.md`): a copy of design D1 of `alt.rs` (task
//! HX-25) whose overlay is read by several searches at once. The overlay, the area numbers and
//! the landmark values stay in `Alt`; the arrays of one search are in `Work`, one per thread,
//! so `Alt::run` takes `&self`. The upkeep after terrain changes is split so that the block
//! rebuilds (`block_data`, one job per block) and the landmark propagation (`repair_one`, one
//! job per landmark) can run as jobs; each job writes only its own block or the values of its
//! own landmark, so the results equal those of `alt.rs` (test `tests/tick_exact.rs`). The
//! second level, the search from both ends and the variant without stored trees of `alt.rs`
//! are left out. The rest of this comment is the comment of `alt.rs`.
//!
//! Exact route search over an overlay of blocks with landmark estimates (task HX-25,
//! `docs/measurements/hex-routes-fast.md`). Hexagonal cells; positions in layers (`lgraph.rs`).
//! Every search returns the time of a fastest route (U-MOVE.027, owner's decision on
//! Q-GEN-075).
//!
//! **Graph.** All searches run on symmetric times (`lgraph.rs`): a flat step costs ONE, a step
//! up or down S1, in both directions; the time of a route is its symmetric time plus HALF x
//! (floor of goal - floor of start). The graph is undirected.
//!
//! **Overlay** (as `crp.rs`, task HX-22, on symmetric times). The map is divided into blocks of
//! `size` x `size` cells. A boundary position is a position on the edge of a block with a step
//! to a position of another block. For each block the overlay stores the symmetric time between
//! two boundary positions over steps inside the block, for each pair that no fastest route
//! inside the block joins through a third boundary position (a "kept pair"; leaving out the
//! others changes no time), and for each boundary position its search tree inside the block
//! (one byte per position), from which the positions of a kept pair are read. The steps
//! between blocks ("cross steps") are stored per boundary position.
//!
//! **Query.** A search from position s to position t first searches inside the block of s
//! from s and inside the block of t from t, over all positions of the block. The overlay search
//! then starts at the boundary positions of the block of s with their times from s, runs over
//! kept pairs and cross steps, and ends at a virtual goal node T joined to each boundary
//! position b of the block of t by the time from b to t inside the block. If s and t lie in one
//! block, T is also joined to s by the time inside the block. Every route from s to t leaves
//! the block of s for the first time at a boundary position and enters the block of t for the
//! last time at a boundary position, so this graph holds every route with its time, and the
//! time of T when it is closed is the fastest time.
//!
//! **Landmark estimate** (ALT: A*, landmarks, triangle inequality; Goldberg and Harrelson, 2005;
//! the paper was not read in this session, the attribution is unverified). For each landmark
//! L, every boundary position v stores a value P_L(v) such that |P_L(u) - P_L(v)| <= c(u, v)
//! for every edge (u, v) of the overlay with symmetric time c ("feasible"). Exact times to L
//! are feasible by the triangle inequality. For the goal node T the search takes
//! P_L(T) = min over boundary positions b of the goal block of P_L(b) + c(b, T); then
//! |P_L(b) - P_L(T)| <= c(b, T) for every such b as well (for two of them, |P_L(b1) - P_L(b2)|
//! <= the overlay time between them <= c(b1, T) + c(b2, T), so the intervals
//! [P_L(b) - c(b, T), P_L(b) + c(b, T)] meet pairwise and therefore all at one point, and the
//! smallest upper end lies in all of them). The estimate of node v is the largest of the hex
//! distance to t times ONE (the smallest step time) and |P_L(v) - P_L(T)| over the active
//! landmarks. Each term changes along an edge by at most the edge's time and is 0 at T, so the
//! estimate never exceeds the remaining time and never falls by more than an edge's time
//! ("consistent"): the first time T is closed, its time is the fastest.
//!
//! **Terrain change.** A change that makes an edge slower keeps every value feasible. A change
//! that makes an edge faster, or adds an edge, can break |P_L(u) - P_L(v)| <= c(u, v); the
//! larger of the two values is then lowered to the smaller plus c, and the lowering is
//! propagated in the order of the values, as in Dijkstra's search, to every neighbour whose
//! value exceeds the lowered value plus the edge's time ("landmark propagation"). Values only
//! fall, so the work ends, and afterwards every edge is feasible again. The values are then
//! lower bounds of the times to L, no longer exact times.
//!
//! **Area numbers in two levels.** Each block numbers the components of its positions joined
//! by steps inside the block; the upper graph joins two block components that a cross step
//! joins. The area of a position is the component of its block component in the upper graph.
//! A terrain change renumbers the components of the rebuilt blocks; the upper graph is labelled
//! again only if a rebuilt block's components or upper edges changed.
use crate::crp::Geom;
use crate::grid::{Grid, ONE};
use crate::lgraph::{LGraph, HALF, HEX, NO, OPP};
use alloc::collections::BinaryHeap;
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Reverse;

pub mod keep;
pub mod rules;

const NONE: u32 = u32::MAX;
/// Value of a landmark that cannot be reached.
pub const INF: u32 = u32::MAX;
/// Most landmarks.
pub const KMAX: usize = 32;
/// Size of the edge buffer of one overlay node.
const EB: usize = 256;

/// One step of a local search table: target local position, back code (direction x layers +
/// layer of the source, for walking the tree back), symmetric time.
#[derive(Clone, Copy, Default)]
struct LStep {
    to: u16,
    back: u8,
    cost: u32,
}

/// Search tables of one block: steps between its positions, and the arrays of one search.
#[derive(Default, Clone)]
pub struct Local {
    off: Vec<u32>,
    nb: Vec<LStep>,
    pub cost: Vec<u32>,
    done: Vec<u32>,
    via: Vec<u8>,
    pub pred: Vec<u8>,
    epoch: u32,
    buckets: [Vec<u16>; 4],
    pub block: usize,
    pub settled: u64,
    touched: Vec<u16>,
    slot_at: Vec<u16>,
    pairs: Vec<(u16, u16, u32)>,
}

impl Local {
    pub fn new(m: usize) -> Local {
        Local {
            off: vec![0; m + 1],
            nb: Vec::new(),
            cost: vec![INF; m],
            done: vec![0; m],
            via: vec![0; m],
            pred: vec![255; m],
            epoch: 0,
            buckets: Default::default(),
            block: usize::MAX,
            settled: 0,
            touched: Vec::new(),
            slot_at: vec![u16::MAX; m],
            pairs: Vec::new(),
        }
    }
}

/// Stored part of one block.
#[derive(Clone, Default)]
pub struct BlockData {
    /// 1 = the slot's position is a boundary position now.
    pub bnd: Vec<u8>,
    /// Kept pairs of slot k: `adj[off[k]..off[k+1]]`, each `time << 16 | slot`.
    pub off: Vec<u16>,
    pub adj: Vec<u64>,
    /// Row of slot k in `pred`, u16::MAX if none.
    pub row: Vec<u16>,
    /// For each boundary slot (by row) and local position: back code to the predecessor in
    /// the slot's search tree, 255 if not reached or the root.
    pub pred: Vec<u8>,
    /// Component of each local position (u16::MAX: no position), and their count.
    pub comp: Vec<u16>,
    pub ncomp: u16,
    /// Upper edges: (own component, upper node of the other block's component), sorted.
    pub up: Vec<(u16, u32)>,
}

impl BlockData {
    pub fn bytes(&self, with_pred: bool) -> usize {
        self.bnd.len()
            + 2 * self.off.len()
            + 8 * self.adj.len()
            + 2 * self.row.len()
            + if with_pred { self.pred.len() } else { 0 }
            + 2 * self.comp.len()
            + 8 * self.up.len()
    }
}

/// State of one node of a search.
#[derive(Clone, Copy)]
struct Node {
    g: u32,
    from: u32,
    mark: u32,
}

/// Choices of the search (design D1: 4 active landmarks).
#[derive(Clone, Copy)]
pub struct Options {
    /// Landmarks used per search: the ones whose values differ most between start and goal.
    pub active: usize,
    /// Use the landmark estimate (false: hex distance only).
    pub landmarks: bool,
}

impl Default for Options {
    fn default() -> Options {
        Options { active: 4, landmarks: true }
    }
}

/// The arrays and counters of one search, one per thread.
pub struct Work {
    node: Vec<Node>,
    epoch: u32,
    heap: BinaryHeap<Reverse<u64>>,
    ls: Local,
    lt: Local,
    chain: Vec<u32>,
    pub closed: u64,
    pub relaxed: u64,
    pub pushes: u64,
    pub searches: u64,
    pub local_searches: u64,
}

impl Work {
    pub fn new(a: &Alt) -> Work {
        Work {
            node: vec![Node { g: 0, from: NONE, mark: 0 }; a.nodes + 2],
            epoch: 0,
            heap: BinaryHeap::new(),
            ls: Local::new(a.cells),
            lt: Local::new(a.cells),
            chain: Vec::new(),
            closed: 0,
            relaxed: 0,
            pushes: 0,
            searches: 0,
            local_searches: 0,
        }
    }
}

/// The work arrays of one job of the landmark propagation.
#[derive(Default)]
pub struct RepairWork {
    heap: BinaryHeap<Reverse<u64>>,
    pub propagated: u64,
}

/// The landmark values while the jobs of the propagation write them: each job writes only the
/// values of its own landmark `i`, at `lm[slot * k + i]`.
pub struct LmView {
    ptr: *mut u32,
    len: usize,
}
unsafe impl Sync for LmView {}
unsafe impl Send for LmView {}

/// The overlay search with landmarks.
pub struct Alt {
    pub geo: Geom,
    pub size: usize,
    pub layers: usize,
    /// Positions per block (layers x size x size) and slots per block (layers x edge cells).
    pub cells: usize,
    /// Slot stride per block: `plr` rounded up to a power of two (node = block << plb | slot).
    pub pl: usize,
    pub plb: u32,
    pub plr: usize,
    /// Axial coordinates of the cell of each slot, for the hex distance estimate.
    slot_q: Vec<i16>,
    slot_r: Vec<i16>,
    pub data: Vec<BlockData>,
    /// Overlay node of each slot -> position node.
    pub slot_pos: Vec<u32>,
    /// Local cell number (in its block) of each bordered cell.
    local_of: Vec<u16>,
    /// Cross steps per slot: `cross[slot * cmax ..]`, each `time << 32 | slot`, u64::MAX ends.
    pub cross: Vec<u64>,
    pub cmax: usize,
    /// Landmark values, slot-major: `lm[slot * k + i]`.
    pub lm: Vec<u32>,
    pub k: usize,
    pub landmarks: Vec<u32>,
    /// Upper labels: `label[block * cells + component]`.
    pub label: Vec<u32>,
    pub opt: Options,
    pub nodes: usize,
    lb: Local,
    pheap: BinaryHeap<Reverse<u64>>,
    // Counters.
    pub propagated: u64,
    pub relabels: u64,
}

/// The virtual start node and goal node of a search.
#[inline]
fn vs(nodes: usize) -> usize {
    nodes
}
#[inline]
fn vt(nodes: usize) -> usize {
    nodes + 1
}

impl Alt {
    /// Builds the overlay, the area numbers and the landmark values (`k` landmarks spread along
    /// the map border).
    pub fn new(g: &LGraph, size: usize, k: usize) -> Alt {
        let grid = Grid::new(crate::grid::Shape::Hex, g.width, g.height);
        let geo = Geom::new(&grid, size);
        let layers = g.layers;
        let cells = layers * size * size;
        let plr = layers * geo.per;
        let pl = plr.next_power_of_two();
        let plb = pl.trailing_zeros();
        let nodes = geo.blocks() * pl;
        assert!(nodes + 2 < 1 << 20, "node numbers must fit 20 bits");
        assert!(cells < 1 << 16 && pl < 1 << 16);
        let mut slot_pos = vec![NONE; nodes];
        let mut slot_q = vec![0i16; nodes];
        let mut slot_r = vec![0i16; nodes];
        for b in 0..geo.blocks() {
            for l in 0..layers {
                for kk in 0..geo.per {
                    let p = geo.slot_cell[b * geo.per + kk] as usize;
                    slot_pos[b * pl + l * geo.per + kk] = (l * g.n + p) as u32;
                    slot_q[b * pl + l * geo.per + kk] = g.q[p];
                    slot_r[b * pl + l * geo.per + kk] = g.r[p];
                }
            }
        }
        let mut local_of = vec![u16::MAX; g.n];
        for c in 0..g.width * g.height {
            let (col, row) = (c % g.width, c / g.width);
            local_of[g.bcell(c)] = ((row % size) * size + col % size) as u16;
        }
        let cmax = 4 * layers;
        let mut a = Alt {
            data: vec![BlockData::default(); geo.blocks()],
            size,
            layers,
            cells,
            pl,
            plb,
            plr,
            slot_q,
            slot_r,
            slot_pos,
            local_of,
            cross: vec![u64::MAX; nodes * cmax],
            cmax,
            lm: Vec::new(),
            k,
            landmarks: Vec::new(),
            label: vec![0; geo.blocks() * cells],
            opt: Options::default(),
            nodes,
            lb: Local::new(cells),
            pheap: BinaryHeap::new(),
            propagated: 0,
            relabels: 0,
            geo,
        };
        for b in 0..a.geo.blocks() {
            a.rebuild_block(g, b);
        }
        for s in 0..nodes {
            a.refresh_cross(g, s);
        }
        for b in 0..a.geo.blocks() {
            a.upper_edges(b);
        }
        a.relabel_upper();
        a.choose_landmarks(g);
        a
    }

    // ----- Geometry -----

    /// Position node of local position `li` of block `b`.
    #[inline]
    fn pos(&self, g: &LGraph, b: usize, li: usize) -> usize {
        let ss = self.size * self.size;
        (li / ss) * g.n + self.geo.cell(b, li % ss)
    }

    /// Block of position `x`.
    #[inline]
    pub fn block_of(&self, g: &LGraph, x: usize) -> usize {
        self.geo.block[x % g.n] as usize
    }

    /// Local position of position `x` in its block.
    #[inline]
    fn local(&self, g: &LGraph, x: usize) -> usize {
        (x / g.n) * self.size * self.size + self.local_of[x % g.n] as usize
    }

    /// Overlay node of position `x` if it lies on a block edge, else NONE.
    #[inline]
    pub fn slot_of(&self, g: &LGraph, x: usize) -> u32 {
        let p = x % g.n;
        let s = self.geo.slot[p];
        if s == NONE {
            return NONE;
        }
        let b = self.geo.block[p] as usize;
        let kk = s as usize - b * self.geo.per;
        (b * self.pl + (x / g.n) * self.geo.per + kk) as u32
    }

    /// Local position of slot number `k` (inside its block).
    #[inline]
    fn slot_local(&self, k: usize) -> usize {
        let ss = self.size * self.size;
        (k / self.geo.per) * ss + self.geo.slot_local[k % self.geo.per] as usize
    }

    /// Whether position `x` (of block `b`) has a step to a position of another block.
    fn is_boundary(&self, g: &LGraph, x: usize, b: usize) -> bool {
        if g.z[x] == NO {
            return false;
        }
        let p = x % g.n;
        let par = g.parity[p] as usize;
        for d in 0..6 {
            let qc = (p as isize + g.delta[par][d]) as usize;
            let bq = self.geo.block[qc];
            if bq == NONE || bq as usize == b {
                continue;
            }
            for l in 0..g.layers {
                if g.step_ok(x, l * g.n + qc) {
                    return true;
                }
            }
        }
        false
    }

    // ----- Local searches -----

    /// Fills the step table of block `b` into `lc`.
    fn local_table(g: &LGraph, geo: &Geom, size: usize, layers: usize, b: usize, lc: &mut Local) {
        let ss = size * size;
        lc.nb.clear();
        lc.block = b;
        for li in 0..layers * ss {
            lc.off[li] = lc.nb.len() as u32;
            let (layer, l) = (li / ss, li % ss);
            let x = layer * g.n + geo.cell(b, l);
            if g.z[x] == NO {
                continue;
            }
            let (lr, lcc) = ((l / size) as i32, (l % size) as i32);
            let par = (lr & 1) as usize;
            for d in 0..6 {
                let (dc, dr) = HEX[par][d];
                let (nc, nr) = (lcc + dc, lr + dr);
                if nc < 0 || nr < 0 || nc >= size as i32 || nr >= size as i32 {
                    continue;
                }
                let nl = nr as usize * size + nc as usize;
                let qc = geo.cell(b, nl);
                for l2 in 0..layers {
                    let y = l2 * g.n + qc;
                    if g.step_ok(x, y) {
                        lc.nb.push(LStep {
                            to: (l2 * ss + nl) as u16,
                            back: (OPP[d] as usize * layers + layer) as u8,
                            cost: g.sym(x, y),
                        });
                    }
                }
            }
        }
        lc.off[layers * ss] = lc.nb.len() as u32;
    }

    /// Dijkstra's search inside the block of `lc` from local position `src` over all its
    /// positions, with buckets of the width ONE (every step costs at least ONE, so the cells
    /// of one bucket cannot lower each other's times). Writes `cost` and `pred`.
    fn local_search(lc: &mut Local, src: usize) {
        lc.epoch += 1;
        let e = lc.epoch;
        for b in lc.buckets.iter_mut() {
            b.clear();
        }
        let m = lc.cost.len();
        for i in 0..m {
            lc.cost[i] = INF;
        }
        lc.cost[src] = 0;
        lc.pred[src] = 255;
        lc.buckets[0].push(src as u16);
        let mut open = 1usize;
        let mut cur = 0u32;
        let width = ONE as u32;
        while open > 0 {
            let bi = (cur & 3) as usize;
            while let Some(l) = lc.buckets[bi].pop() {
                open -= 1;
                let l = l as usize;
                if lc.done[l] == e {
                    continue;
                }
                lc.done[l] = e;
                lc.settled += 1;
                let cl = lc.cost[l];
                for i in lc.off[l] as usize..lc.off[l + 1] as usize {
                    let st = lc.nb[i];
                    let nl = st.to as usize;
                    if lc.done[nl] == e {
                        continue;
                    }
                    let nc = cl + st.cost;
                    if nc < lc.cost[nl] {
                        lc.cost[nl] = nc;
                        lc.pred[nl] = st.back;
                        lc.buckets[((nc / width) & 3) as usize].push(nl as u16);
                        open += 1;
                    }
                }
            }
            cur += 1;
        }
    }

    /// The local position before `li` in a search tree, given its back code.
    #[inline]
    fn back(&self, li: usize, code: u8) -> usize {
        let ss = self.size * self.size;
        let (layer, l) = (li / ss, li % ss);
        let _ = layer;
        let (d, l2) = (code as usize / self.layers, code as usize % self.layers);
        let (lr, lc) = ((l / self.size) as i32, (l % self.size) as i32);
        let (dc, dr) = HEX[(lr & 1) as usize][d];
        l2 * ss + (lr + dr) as usize * self.size + (lc + dc) as usize
    }

    // ----- Building -----

    /// Rebuilds the stored part of block `b`: boundary flags, kept pairs with their times and
    /// trees, and the components of its positions.
    pub fn rebuild_block(&mut self, g: &LGraph, b: usize) {
        let mut lb = core::mem::take(&mut self.lb);
        let mut d = core::mem::take(&mut self.data[b]);
        self.block_data(g, b, &mut lb, &mut d);
        self.data[b] = d;
        self.lb = lb;
    }

    /// The stored part of block `b` as `rebuild_block` computes it, written to `d` (whose
    /// memory is reused) with the work arrays `lb`; reads only the walk graph and the geometry,
    /// so jobs on several threads may compute different blocks at once.
    pub fn block_data(&self, g: &LGraph, b: usize, lb: &mut Local, d: &mut BlockData) {
        Self::local_table(g, &self.geo, self.size, self.layers, b, lb);
        let pl = self.pl;
        let cells = self.cells;
        d.bnd.clear();
        d.bnd.resize(pl, 0);
        for k in 0..self.plr {
            let x = self.pos(g, b, self.slot_local(k));
            d.bnd[k] = self.is_boundary(g, x, b) as u8;
        }
        d.row.clear();
        d.row.resize(pl, u16::MAX);
        let nb_rows = d.bnd.iter().filter(|&&x| x != 0).count();
        d.pred.clear();
        d.pred.resize(nb_rows * cells, 255);
        // Local slot of each local position, for the "passes another boundary position" test.
        let mut pairs = core::mem::take(&mut lb.pairs);
        pairs.clear();
        let mut rows = 0u16;
        let mut slot_at = core::mem::take(&mut lb.slot_at);
        for x in slot_at.iter_mut() {
            *x = u16::MAX;
        }
        let mut touched = core::mem::take(&mut lb.touched);
        for k in 0..pl {
            if d.bnd[k] != 0 {
                slot_at[self.slot_local(k)] = k as u16;
            }
        }
        // Boundary slots after each slot.
        let mut after = [0u16; 512];
        let mut acc = 0u16;
        for k in (0..self.plr).rev() {
            after[k] = acc;
            acc += d.bnd[k] as u16;
        }
        for k in 0..self.plr {
            if d.bnd[k] == 0 {
                continue;
            }
            d.row[k] = rows;
            let pred = &mut d.pred[rows as usize * cells..(rows as usize + 1) * cells];
            rows += 1;
            let src = self.slot_local(k);
            let mut need = after[k] as usize;
            lb.epoch += 1;
            let e = lb.epoch;
            for bk in lb.buckets.iter_mut() {
                bk.clear();
            }
            lb.cost[src] = 0;
            lb.via[src] = 0;
            lb.done[src] = 0;
            // Costs are INF outside a search; the touched ones are reset after it.
            touched.clear();
            touched.push(src as u16);
            lb.buckets[0].push(src as u16);
            let mut open = 1usize;
            let mut cur = 0u32;
            let width = ONE as u32;
            'search: while open > 0 && need > 0 {
                let bi = (cur & 3) as usize;
                while let Some(l) = lb.buckets[bi].pop() {
                    open -= 1;
                    let l = l as usize;
                    if lb.done[l] == e {
                        continue;
                    }
                    lb.done[l] = e;
                    lb.settled += 1;
                    let cl = lb.cost[l];
                    let ls = slot_at[l];
                    if ls != u16::MAX && (ls as usize) > k {
                        need -= 1;
                        if need == 0 {
                            break 'search;
                        }
                    }
                    let pass = lb.via[l] | (l != src && ls != u16::MAX) as u8;
                    for i in lb.off[l] as usize..lb.off[l + 1] as usize {
                        let st = lb.nb[i];
                        let nl = st.to as usize;
                        if lb.done[nl] == e {
                            continue;
                        }
                        let nc = cl + st.cost;
                        if lb.cost[nl] == INF {
                            touched.push(nl as u16);
                        }
                        if nc < lb.cost[nl] {
                            lb.cost[nl] = nc;
                            lb.via[nl] = pass;
                            pred[nl] = st.back;
                            lb.buckets[((nc / width) & 3) as usize].push(nl as u16);
                            open += 1;
                        } else if nc == lb.cost[nl] {
                            lb.via[nl] |= pass;
                        }
                    }
                }
                cur += 1;
            }
            for v in k + 1..pl {
                if d.bnd[v] == 0 {
                    continue;
                }
                let lv = self.slot_local(v);
                if lb.done[lv] == e && lb.via[lv] == 0 {
                    let t = lb.cost[lv];
                    pairs.push((k as u16, v as u16, t));
                    pairs.push((v as u16, k as u16, t));
                }
            }
            for &l in &touched {
                lb.cost[l as usize] = INF;
            }
        }
        pairs.sort_unstable();
        d.off.clear();
        d.adj.clear();
        let mut i = 0;
        for k in 0..pl {
            d.off.push(d.adj.len() as u16);
            while i < pairs.len() && pairs[i].0 as usize == k {
                d.adj.push(((pairs[i].2 as u64) << 16) | pairs[i].1 as u64);
                i += 1;
            }
        }
        d.off.push(d.adj.len() as u16);
        lb.pairs = pairs;
        lb.slot_at = slot_at;
        lb.touched = touched;
        // Components inside the block.
        d.comp.clear();
        d.comp.resize(cells, u16::MAX);
        let mut nc = 0u16;
        let mut queue: Vec<u16> = Vec::new();
        for s in 0..cells {
            if d.comp[s] != u16::MAX || g.z[self.pos(g, b, s)] == NO {
                continue;
            }
            d.comp[s] = nc;
            queue.clear();
            queue.push(s as u16);
            let mut h = 0;
            while h < queue.len() {
                let x = queue[h] as usize;
                h += 1;
                for j in lb.off[x] as usize..lb.off[x + 1] as usize {
                    let y = lb.nb[j].to as usize;
                    if d.comp[y] == u16::MAX {
                        d.comp[y] = nc;
                        queue.push(y as u16);
                    }
                }
            }
            nc += 1;
        }
        d.ncomp = nc;
    }

    /// Recomputes the cross steps of slot `s`.
    fn refresh_cross(&mut self, g: &LGraph, s: usize) {
        let base = s * self.cmax;
        for i in 0..self.cmax {
            self.cross[base + i] = u64::MAX;
        }
        let x = self.slot_pos[s] as usize;
        if x == NONE as usize || g.z[x] == NO {
            return;
        }
        let p = x % g.n;
        let b = self.geo.block[p];
        let par = g.parity[p] as usize;
        let mut k = 0;
        for d in 0..6 {
            let qc = (p as isize + g.delta[par][d]) as usize;
            let bq = self.geo.block[qc];
            if bq == NONE || bq == b {
                continue;
            }
            for l in 0..g.layers {
                let y = l * g.n + qc;
                if g.step_ok(x, y) {
                    let sy = self.slot_of(g, y);
                    self.cross[base + k] = ((g.sym(x, y) as u64) << 32) | sy as u64;
                    k += 1;
                }
            }
        }
    }

    /// Recomputes the upper edges of block `b` from its cross steps.
    fn upper_edges(&mut self, b: usize) -> bool {
        let mut up: Vec<(u16, u32)> = Vec::new();
        let pl = self.pl;
        for k in 0..pl {
            if self.data[b].bnd[k] == 0 {
                continue;
            }
            let c = self.data[b].comp[self.slot_local(k)];
            let s = b * pl + k;
            for i in 0..self.cmax {
                let e = self.cross[s * self.cmax + i];
                if e == u64::MAX {
                    break;
                }
                let t = (e & 0xFFFF_FFFF) as usize;
                let bt = t >> self.plb;
                let ct = self.data[bt].comp[self.slot_local(t & (pl - 1))];
                up.push((c, (bt * self.cells + ct as usize) as u32));
            }
        }
        up.sort_unstable();
        up.dedup();
        let changed = up != self.data[b].up;
        self.data[b].up = up;
        changed
    }

    /// Labels the upper graph again by breadth-first fill.
    fn relabel_upper(&mut self) {
        self.relabels += 1;
        for x in self.label.iter_mut() {
            *x = 0;
        }
        let mut next = 0u32;
        let mut queue: Vec<u32> = Vec::new();
        for b in 0..self.geo.blocks() {
            for c in 0..self.data[b].ncomp as usize {
                let u = b * self.cells + c;
                if self.label[u] != 0 {
                    continue;
                }
                next += 1;
                self.label[u] = next;
                queue.clear();
                queue.push(u as u32);
                let mut h = 0;
                while h < queue.len() {
                    let x = queue[h] as usize;
                    h += 1;
                    let (bx, cx) = (x / self.cells, (x % self.cells) as u16);
                    let up = &self.data[bx].up;
                    // The list is sorted by component.
                    let start = up.partition_point(|e| e.0 < cx);
                    for &(c2, y) in &up[start..] {
                        if c2 != cx {
                            break;
                        }
                        if self.label[y as usize] == 0 {
                            self.label[y as usize] = next;
                            queue.push(y);
                        }
                    }
                }
            }
        }
    }

    /// Area number of position `x` (0 if it does not exist).
    #[inline]
    pub fn area(&self, g: &LGraph, x: usize) -> u32 {
        if g.z[x] == NO {
            return 0;
        }
        let b = self.block_of(g, x);
        let c = self.data[b].comp[self.local(g, x)];
        if c == u16::MAX {
            return 0;
        }
        self.label[b * self.cells + c as usize]
    }

    // ----- Landmarks -----

    /// Chooses `k` landmarks spread along the map border: for each of `k` points at equal
    /// distances along the border, the boundary position nearest to it (hex distance, then
    /// lowest node number) in the largest area. Then computes their values.
    fn choose_landmarks(&mut self, g: &LGraph) {
        // Largest area by count of boundary positions.
        let mut count: Vec<(u32, u32)> = Vec::new();
        {
            let mut tally: alloc::collections::BTreeMap<u32, u32> = alloc::collections::BTreeMap::new();
            for s in 0..self.nodes {
                if self.is_bnd(s) {
                    *tally.entry(self.area(g, self.slot_pos[s] as usize)).or_insert(0) += 1;
                }
            }
            for (a, c) in tally {
                count.push((c, a));
            }
        }
        count.sort_unstable();
        let main = count.last().map_or(0, |x| x.1);
        let (w, h) = (g.width as i64, g.height as i64);
        let per = 2 * (w + h - 2);
        self.landmarks.clear();
        for i in 0..self.k as i64 {
            let mut t = i * per / self.k as i64;
            let (col, row) = if t < w - 1 {
                (t, 0)
            } else {
                t -= w - 1;
                if t < h - 1 {
                    (w - 1, t)
                } else {
                    t -= h - 1;
                    if t < w - 1 {
                        (w - 1 - t, h - 1)
                    } else {
                        t -= w - 1;
                        (0, h - 1 - t)
                    }
                }
            };
            let c = (row * w + col) as usize;
            let p = g.bcell(c);
            let (tq, tr) = (g.q[p] as i32, g.r[p] as i32);
            let mut best = (i32::MAX, NONE);
            for s in 0..self.nodes {
                if !self.is_bnd(s) {
                    continue;
                }
                let x = self.slot_pos[s] as usize;
                if self.area(g, x) != main {
                    continue;
                }
                let pc = x % g.n;
                let (dq, dr) = (g.q[pc] as i32 - tq, g.r[pc] as i32 - tr);
                let dd = (dq.abs() + dr.abs() + (dq + dr).abs()) / 2;
                if dd < best.0 {
                    best = (dd, s as u32);
                }
            }
            self.landmarks.push(best.1);
        }
        self.compute_landmarks();
    }

    #[inline]
    fn is_bnd(&self, s: usize) -> bool {
        self.data[s >> self.plb].bnd[s & (self.pl - 1)] != 0
    }

    /// Exact symmetric times from every landmark to every boundary position (Dijkstra's search
    /// over the overlay).
    pub fn compute_landmarks(&mut self) {
        let k = self.k;
        self.lm = vec![INF; self.nodes * k];
        for i in 0..k {
            let l = self.landmarks[i] as usize;
            let mut heap: BinaryHeap<Reverse<u64>> = BinaryHeap::new();
            self.lm[l * k + i] = 0;
            heap.push(Reverse(l as u64));
            while let Some(Reverse(key)) = heap.pop() {
                let u = (key & 0xF_FFFF) as usize;
                let pu = (key >> 20) as u32;
                if pu != self.lm[u * k + i] {
                    continue;
                }
                let mut edges: [(u32, u32); EB] = [(0, 0); EB];
                let ne = self.edges_of(u, &mut edges);
                for &(v, c) in &edges[..ne] {
                    let nv = pu + c;
                    if nv < self.lm[v as usize * k + i] {
                        self.lm[v as usize * k + i] = nv;
                        heap.push(Reverse(((nv as u64) << 20) | v as u64));
                    }
                }
            }
        }
    }

    /// The overlay edges of slot `u` (kept pairs and cross steps) with their symmetric times.
    #[inline]
    fn edges_of(&self, u: usize, out: &mut [(u32, u32); EB]) -> usize {
        let (b, k) = (u >> self.plb, u & (self.pl - 1));
        let d = &self.data[b];
        if d.bnd[k] == 0 {
            return 0;
        }
        let mut n = 0;
        let base = b * self.pl;
        for i in d.off[k] as usize..d.off[k + 1] as usize {
            let x = d.adj[i];
            if n < EB {
                out[n] = ((base + (x & 0xFFFF) as usize) as u32, (x >> 16) as u32);
                n += 1;
            }
        }
        for i in 0..self.cmax {
            let e = self.cross[u * self.cmax + i];
            if e == u64::MAX {
                break;
            }
            if n < EB {
                out[n] = ((e & 0xFFFF_FFFF) as u32, (e >> 32) as u32);
                n += 1;
            }
        }
        assert!(n < EB, "edge buffer");
        n
    }

    /// Landmark propagation: makes every edge of the slots in `seeds` feasible again for every
    /// landmark, and propagates each lowered value.
    pub fn repair(&mut self, seeds: &[u32]) {
        let k = self.k;
        let mut edges: [(u32, u32); EB] = [(0, 0); EB];
        let mut heap = core::mem::take(&mut self.pheap);
        heap.clear();
        for &u in seeds {
            let u = u as usize;
            let ne = self.edges_of(u, &mut edges);
            for &(v, c) in &edges[..ne] {
                let v = v as usize;
                for i in 0..k {
                    let (pu, pv) = (self.lm[u * k + i], self.lm[v * k + i]);
                    if pv != INF && (pu == INF || pu > pv + c) {
                        self.lm[u * k + i] = pv + c;
                        heap.push(Reverse((((pv + c) as u64) << 25) | ((i as u64) << 20) | u as u64));
                    } else if pu != INF && (pv == INF || pv > pu + c) {
                        self.lm[v * k + i] = pu + c;
                        heap.push(Reverse((((pu + c) as u64) << 25) | ((i as u64) << 20) | v as u64));
                    }
                }
            }
        }
        while let Some(Reverse(key)) = heap.pop() {
            let u = (key & 0xF_FFFF) as usize;
            let i = ((key >> 20) & 31) as usize;
            let pu = (key >> 25) as u32;
            if self.lm[u * k + i] != pu {
                continue;
            }
            self.propagated += 1;
            let ne = self.edges_of(u, &mut edges);
            for &(v, c) in &edges[..ne] {
                let v = v as usize;
                let nv = pu + c;
                if nv < self.lm[v * k + i] {
                    self.lm[v * k + i] = nv;
                    heap.push(Reverse(((nv as u64) << 25) | ((i as u64) << 20) | v as u64));
                }
            }
        }
        self.pheap = heap;
    }

    // ----- Terrain change -----

    /// Updates every stored structure after the floors of the surface positions of the bordered
    /// cells `changed` changed (one tick): rebuilds the blocks they touch and the cross steps
    /// around them, then the area numbers, then the landmark values. Returns the count of
    /// blocks rebuilt.
    pub fn update(&mut self, g: &LGraph, changed: &[usize]) -> usize {
        let (blocks, slots, comps_changed) = self.update_blocks(g, changed);
        self.update_areas(&blocks, &slots, &comps_changed);
        self.update_landmarks(&blocks, &slots);
        blocks.len()
    }

    /// Part 1 of `update`: the blocks to rebuild (the block of each changed cell, and each
    /// neighbouring block in which a position next to it starts or stops being a boundary
    /// position), their rebuild, and the cross steps of the slots at and next to each changed
    /// cell. Returns the rebuilt blocks, the slots whose cross steps were recomputed, and
    /// whether the components of a rebuilt block changed.
    pub fn update_blocks(&mut self, g: &LGraph, changed: &[usize]) -> (Vec<u32>, Vec<u32>, Vec<u32>) {
        let (blocks, slots) = self.plan_update(g, changed);
        let mut comps_changed = Vec::new();
        for &b in &blocks {
            let b = b as usize;
            let before = (self.data[b].ncomp, self.data[b].comp.clone());
            self.rebuild_block(g, b);
            if before.0 != self.data[b].ncomp || before.1 != self.data[b].comp {
                comps_changed.push(b as u32);
            }
        }
        (blocks, slots, comps_changed)
    }

    /// The first half of `update_blocks`: the blocks to rebuild and the slots whose cross
    /// steps change, in the order of `update_blocks`; recomputes those cross steps. The blocks
    /// are then computed by `block_data` (one job per block) and stored by `install_blocks`.
    pub fn plan_update(&mut self, g: &LGraph, changed: &[usize]) -> (Vec<u32>, Vec<u32>) {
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
        for &s in &slots {
            self.refresh_cross(g, s as usize);
        }
        (blocks, slots)
    }

    /// The second half of `update_blocks`: stores the block `blocks[j]` computed into `new[j]`
    /// (which receives the old block, so that its memory is reused). Returns the blocks whose
    /// components changed, in the order of `blocks`.
    pub fn install_blocks(&mut self, blocks: &[u32], new: &mut [BlockData]) -> Vec<u32> {
        let mut comps_changed = Vec::new();
        for (j, &b) in blocks.iter().enumerate() {
            let b = b as usize;
            core::mem::swap(&mut self.data[b], &mut new[j]);
            if new[j].ncomp != self.data[b].ncomp || new[j].comp != self.data[b].comp {
                comps_changed.push(b as u32);
            }
        }
        comps_changed
    }

    /// The seeds of the landmark propagation of `update_landmarks`, in its order.
    pub fn seeds(&self, blocks: &[u32], slots: &[u32]) -> Vec<u32> {
        let mut seeds: Vec<u32> = slots.to_vec();
        for &b in blocks {
            for k in 0..self.pl {
                if self.data[b as usize].bnd[k] != 0 {
                    seeds.push((b as usize * self.pl + k) as u32);
                }
            }
        }
        seeds
    }

    /// Takes the landmark values out, for the jobs of `repair_one`; `put_lm` gives them back.
    pub fn take_lm(&mut self) -> Vec<u32> {
        core::mem::take(&mut self.lm)
    }
    pub fn put_lm(&mut self, lm: Vec<u32>) {
        self.lm = lm;
    }

    /// The landmark propagation of `repair` for landmark `i` alone, on the values `lm` taken by
    /// `take_lm`. It reads and writes only the values of landmark `i`, and makes the same
    /// changes to them in the same order as `repair`: the seed edges in the same order, then
    /// the lowered values in ascending order of (value, slot), which is the order in which the
    /// heap of `repair` takes the entries of landmark `i`.
    pub fn repair_one(&self, lm: &LmView, i: usize, seeds: &[u32], w: &mut RepairWork) {
        let k = self.k;
        assert!(i < k && self.nodes * k == lm.len);
        let p = lm.ptr;
        // Each job writes only entries x with x mod k = i; no other job reads them.
        let get = |x: usize| unsafe { *p.add(x) };
        let set = |x: usize, v: u32| unsafe { *p.add(x) = v };
        let mut edges: [(u32, u32); EB] = [(0, 0); EB];
        let heap = &mut w.heap;
        heap.clear();
        for &u in seeds {
            let u = u as usize;
            let ne = self.edges_of(u, &mut edges);
            for &(v, c) in &edges[..ne] {
                let v = v as usize;
                let (pu, pv) = (get(u * k + i), get(v * k + i));
                if pv != INF && (pu == INF || pu > pv + c) {
                    set(u * k + i, pv + c);
                    heap.push(Reverse((((pv + c) as u64) << 20) | u as u64));
                } else if pu != INF && (pv == INF || pv > pu + c) {
                    set(v * k + i, pu + c);
                    heap.push(Reverse((((pu + c) as u64) << 20) | v as u64));
                }
            }
        }
        while let Some(Reverse(key)) = heap.pop() {
            let u = (key & 0xF_FFFF) as usize;
            let pu = (key >> 20) as u32;
            if get(u * k + i) != pu {
                continue;
            }
            w.propagated += 1;
            let ne = self.edges_of(u, &mut edges);
            for &(v, c) in &edges[..ne] {
                let v = v as usize;
                let nv = pu + c;
                if nv < get(v * k + i) {
                    set(v * k + i, nv);
                    heap.push(Reverse(((nv as u64) << 20) | v as u64));
                }
            }
        }
    }

    /// The jobs' view of the landmark values `lm` (taken by `take_lm`).
    pub fn lm_view(lm: &mut [u32]) -> LmView {
        LmView { ptr: lm.as_mut_ptr(), len: lm.len() }
    }

    /// Part 2 of `update`: the upper edges of the rebuilt blocks, of the blocks of the changed
    /// cross steps, and of the neighbours of each block whose components changed (their upper
    /// edges name those components); the upper graph is labelled again only if a block's
    /// components or upper edges changed.
    pub fn update_areas(&mut self, blocks: &[u32], slots: &[u32], comps_changed: &[u32]) {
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
        for &b in &relist {
            if self.upper_edges(b as usize) {
                changed_upper = true;
            }
        }
        if changed_upper {
            self.relabel_upper();
        }
    }

    /// Part 3 of `update`: landmark propagation from every edge of the rebuilt blocks and of
    /// the changed cross steps.
    pub fn update_landmarks(&mut self, blocks: &[u32], slots: &[u32]) {
        let mut seeds: Vec<u32> = slots.to_vec();
        for &b in blocks {
            for k in 0..self.pl {
                if self.data[b as usize].bnd[k] != 0 {
                    seeds.push((b as usize * self.pl + k) as u32);
                }
            }
        }
        self.repair(&seeds);
    }

    /// Labels the whole upper graph again (for timing the worst case of part 2).
    pub fn relabel_all(&mut self) {
        self.relabel_upper();
    }

    // ----- Query -----

    /// Bytes of the stored overlay, landmark values, area numbers and work arrays.
    pub fn bytes(&self) -> (usize, usize, usize, usize) {
        let with_pred = true;
        let blocks: usize = self.data.iter().map(|d| d.bytes(with_pred)).sum::<usize>()
            + 4 * self.slot_pos.len()
            + 2 * self.local_of.len()
            + 8 * self.cross.len()
            + 4 * (self.geo.block.len() + self.geo.slot.len() + self.geo.slot_cell.len());
        let lm = 4 * self.lm.len();
        let areas = 4 * self.label.len();
        let work = 12 * (self.nodes + 2) + 3 * 14 * self.cells;
        (blocks, lm, areas, work)
    }

    pub fn pred_bytes(&self) -> usize {
        self.data.iter().map(|d| d.pred.len()).sum()
    }

    /// Estimate of slot `m` toward the goal of landmark values `pt` (active landmarks
    /// `act`) and cell (tq, tr).
    #[inline]
    fn est(&self, g: &LGraph, m: usize, act: &[usize], pt: &[u32; KMAX], tq: i32, tr: i32) -> u32 {
        let (dq, dr) = (self.slot_q[m] as i32 - tq, self.slot_r[m] as i32 - tr);
        let mut h = ((dq.abs() + dr.abs() + (dq + dr).abs()) / 2) as u32 * ONE as u32;
        let _ = g;
        let base = m * self.k;
        for &i in act {
            let pv = self.lm[base + i];
            let d = pv.abs_diff(pt[i]);
            if pv != INF && d > h {
                h = d;
            }
        }
        h
    }

    /// Landmark values of a virtual node joined to the boundary slots of block `b` by the
    /// times in `lc` (the smallest upper end of the intervals, see the module comment).
    fn virtual_values(&self, g: &LGraph, b: usize, lc: &Local, out: &mut [u32; KMAX]) {
        let _ = g;
        for i in 0..self.k {
            out[i] = INF;
        }
        for kk in 0..self.pl {
            if self.data[b].bnd[kk] == 0 {
                continue;
            }
            let c = lc.cost[self.slot_local(kk)];
            if c == INF {
                continue;
            }
            let s = b * self.pl + kk;
            for i in 0..self.k {
                let pv = self.lm[s * self.k + i];
                if pv != INF && pv + c < out[i] {
                    out[i] = pv + c;
                }
            }
        }
    }

    #[inline]
    fn key(f: u32, h: u32, n: usize) -> u64 {
        ((f as u64) << 36) | (((h >> 12) as u64 & 0xFFFF) << 20) | n as u64
    }

    /// Searches from position `s` to position `t` with the work arrays `w`. Returns the time of
    /// a fastest route (not the symmetric time) and writes the route as positions, start and
    /// goal included, to `route`. Reads the overlay only, so searches on several threads, each
    /// with its own `Work`, may run at once.
    pub fn run(&self, g: &LGraph, w: &mut Work, s: usize, t: usize, route: &mut Vec<u32>) -> Option<i64> {
        route.clear();
        w.searches += 1;
        if g.z[s] == NO || g.z[t] == NO || self.area(g, s) != self.area(g, t) {
            return None;
        }
        if s == t {
            route.push(s as u32);
            return Some(0);
        }
        let sym = self.run_one(g, w, s, t)?;
        self.build_route(g, w, s, t, route);
        Some(sym as i64 + HALF * (g.z[t] as i64 - g.z[s] as i64))
    }

    /// The two local searches of a query.
    fn prepare(&self, g: &LGraph, w: &mut Work, s: usize, t: usize) -> (usize, usize) {
        let (bs, bt) = (self.block_of(g, s), self.block_of(g, t));
        let (li_s, li_t) = (self.local(g, s), self.local(g, t));
        Self::local_table(g, &self.geo, self.size, self.layers, bs, &mut w.ls);
        Self::local_search(&mut w.ls, li_s);
        Self::local_table(g, &self.geo, self.size, self.layers, bt, &mut w.lt);
        Self::local_search(&mut w.lt, li_t);
        w.local_searches += 2;
        (bs, bt)
    }

    /// Picks the active landmarks: those with the largest |value at start - value at goal|.
    fn pick(&self, ps: &[u32; KMAX], pt: &[u32; KMAX], act: &mut [usize; KMAX]) -> usize {
        if !self.opt.landmarks {
            return 0;
        }
        let mut sc: [(u32, usize); KMAX] = [(0, 0); KMAX];
        let mut n = 0;
        for i in 0..self.k {
            if ps[i] != INF && pt[i] != INF {
                sc[n] = (ps[i].abs_diff(pt[i]), i);
                n += 1;
            }
        }
        sc[..n].sort_unstable_by(|a, b| b.cmp(a));
        let m = n.min(self.opt.active);
        for j in 0..m {
            act[j] = sc[j].1;
        }
        m
    }

    /// Search from one end (A* toward the goal). Returns the symmetric time.
    fn run_one(&self, g: &LGraph, w: &mut Work, s: usize, t: usize) -> Option<u32> {
        let (bs, bt) = self.prepare(g, w, s, t);
        let nodes = self.nodes;
        let (sv, tv) = (vs(nodes), vt(nodes));
        let mut pt = [INF; KMAX];
        let mut ps = [INF; KMAX];
        self.virtual_values(g, bt, &w.lt, &mut pt);
        self.virtual_values(g, bs, &w.ls, &mut ps);
        let mut act = [0usize; KMAX];
        let na = self.pick(&ps, &pt, &mut act);
        let act = &act[..na];
        let tc = t % g.n;
        let (tq, tr) = (g.q[tc] as i32, g.r[tc] as i32);
        w.epoch += 1;
        let (seen, shut) = (2 * w.epoch, 2 * w.epoch + 1);
        let mut heap = core::mem::take(&mut w.heap);
        heap.clear();
        let pl = self.pl;
        // Direct route inside one block.
        if bs == bt {
            let c = w.ls.cost[self.local(g, t)];
            if c != INF {
                w.node[tv] = Node { g: c, from: sv as u32, mark: seen };
                heap.push(Reverse(Self::key(c, 0, tv)));
            }
        }
        for kk in 0..pl {
            if self.data[bs].bnd[kk] == 0 {
                continue;
            }
            let c = w.ls.cost[self.slot_local(kk)];
            if c == INF {
                continue;
            }
            let m = bs * pl + kk;
            let h = self.est(g, m, act, &pt, tq, tr);
            w.node[m] = Node { g: c, from: sv as u32, mark: seen };
            heap.push(Reverse(Self::key(c + h, h, m)));
            w.pushes += 1;
        }
        let mut found = None;
        let mut edges: [(u32, u32); EB] = [(0, 0); EB];
        while let Some(Reverse(key)) = heap.pop() {
            let n = (key & 0xF_FFFF) as usize;
            if w.node[n].mark == shut {
                continue;
            }
            w.node[n].mark = shut;
            w.closed += 1;
            if n == tv {
                found = Some(w.node[n].g);
                break;
            }
            let gn = w.node[n].g;
            if n >> self.plb == bt {
                let c = w.lt.cost[self.slot_local(n & (pl - 1))];
                if c != INF {
                    let nc = gn + c;
                    let st = w.node[tv];
                    if st.mark != shut && (st.mark != seen || nc < st.g) {
                        w.node[tv] = Node { g: nc, from: n as u32, mark: seen };
                        heap.push(Reverse(Self::key(nc, 0, tv)));
                        w.pushes += 1;
                    }
                }
            }
            let ne = self.edges_of(n, &mut edges);
            for &(m, c) in &edges[..ne] {
                let m = m as usize;
                w.relaxed += 1;
                let st = w.node[m];
                if st.mark == shut {
                    continue;
                }
                let nc = gn + c;
                if st.mark != seen || nc < st.g {
                    w.node[m] = Node { g: nc, from: n as u32, mark: seen };
                    let h = self.est(g, m, act, &pt, tq, tr);
                    heap.push(Reverse(Self::key(nc + h, h, m)));
                    w.pushes += 1;
                }
            }
        }
        w.heap = heap;
        let total = found?;
        // Chain of overlay nodes from the start to the goal.
        w.chain.clear();
        let mut n = w.node[tv].from;
        while n != sv as u32 {
            w.chain.push(n);
            n = w.node[n as usize].from;
        }
        w.chain.reverse();
        Some(total)
    }

    /// Writes the positions of the route of the last search: the start block part from the
    /// local tree of s, the kept pairs and cross steps of the chain, the goal block part from
    /// the local tree of t.
    fn build_route(&self, g: &LGraph, w: &Work, s: usize, t: usize, route: &mut Vec<u32>) {
        let (bs, bt) = (self.block_of(g, s), self.block_of(g, t));
        if w.chain.is_empty() {
            // Direct route inside the block: the tree of s from t back to s.
            let mut li = self.local(g, t);
            let ls0 = self.local(g, s);
            while li != ls0 {
                route.push(self.pos(g, bs, li) as u32);
                li = self.back(li, w.ls.pred[li]);
            }
            route.push(s as u32);
            route.reverse();
            return;
        }
        let pl = self.pl;
        let first = w.chain[0] as usize;
        let mut li = self.slot_local(first & (pl - 1));
        let ls0 = self.local(g, s);
        while li != ls0 {
            route.push(self.pos(g, bs, li) as u32);
            li = self.back(li, w.ls.pred[li]);
        }
        route.push(s as u32);
        route.reverse();
        for i in 1..w.chain.len() {
            let (a, b) = (w.chain[i - 1] as usize, w.chain[i] as usize);
            if a >> self.plb == b >> self.plb {
                self.expand(g, a, b, route);
            } else {
                route.push(self.slot_pos[b]);
            }
        }
        let last = *w.chain.last().unwrap() as usize;
        let mut li = self.slot_local(last & (pl - 1));
        let lt0 = self.local(g, t);
        while li != lt0 {
            li = self.back(li, w.lt.pred[li]);
            route.push(self.pos(g, bt, li) as u32);
        }
    }

    /// Appends the positions of the kept pair from slot `a` to slot `b` (same block), without
    /// `a`, from the stored tree of the lower slot.
    fn expand(&self, g: &LGraph, a: usize, b: usize, route: &mut Vec<u32>) {
        let pl = self.pl;
        let blk = a >> self.plb;
        let (ka, kb) = (a & (pl - 1), b & (pl - 1));
        let cells = self.cells;
        // The tree of the lower slot holds a fastest route of the pair (the reversed route of a
        // fastest route is a fastest route on symmetric times).
        let (root, end) = if ka < kb { (ka, kb) } else { (kb, ka) };
        let row = self.data[blk].row[root] as usize;
        let lroot = self.slot_local(root);
        let mut li = self.slot_local(end);
        let at = route.len();
        if ka < kb {
            while li != lroot {
                route.push(self.pos(g, blk, li) as u32);
                li = self.back(li, self.data[blk].pred[row * cells + li]);
            }
            route[at..].reverse();
        } else {
            while li != lroot {
                li = self.back(li, self.data[blk].pred[row * cells + li]);
                route.push(self.pos(g, blk, li) as u32);
            }
        }
    }
}
