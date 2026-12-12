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
#[derive(Default)]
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
    fn new(m: usize) -> Local {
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

/// Choices of the search, for the variants of the measurement.
#[derive(Clone, Copy)]
pub struct Options {
    /// Landmarks used per search: the ones whose values differ most between start and goal.
    pub active: usize,
    /// Search from both ends.
    pub both: bool,
    /// Read the positions of a kept pair from the stored trees (true) or by a search inside
    /// the block (false).
    pub stored_routes: bool,
    /// Use the landmark estimate (false: hex distance only).
    pub landmarks: bool,
}

impl Default for Options {
    fn default() -> Options {
        Options { active: 4, both: false, stored_routes: true, landmarks: true }
    }
}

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
    /// Second level, if built.
    pub upper: Option<Upper>,
    nodes: usize,
    node: Vec<Node>,
    rnode: Vec<Node>,
    epoch: u32,
    heap: BinaryHeap<Reverse<u64>>,
    rheap: BinaryHeap<Reverse<u64>>,
    ls: Local,
    lt: Local,
    lb: Local,
    /// Work arrays of the searches that find the cells of a kept pair (variant without
    /// stored trees); kept apart from `lb`, whose times the rebuild expects at INF.
    le: Local,
    pheap: BinaryHeap<Reverse<u64>>,
    chain: Vec<u32>,
    // Counters.
    pub closed: u64,
    pub relaxed: u64,
    pub pushes: u64,
    pub searches: u64,
    pub propagated: u64,
    pub relabels: u64,
    pub local_searches: u64,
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
            upper: None,
            nodes,
            node: vec![Node { g: 0, from: NONE, mark: 0 }; nodes + 2],
            rnode: vec![Node { g: 0, from: NONE, mark: 0 }; nodes + 2],
            epoch: 0,
            heap: BinaryHeap::new(),
            rheap: BinaryHeap::new(),
            ls: Local::new(cells),
            lt: Local::new(cells),
            lb: Local::new(cells),
            le: Local::new(cells),
            pheap: BinaryHeap::new(),
            chain: Vec::new(),
            closed: 0,
            relaxed: 0,
            pushes: 0,
            searches: 0,
            propagated: 0,
            relabels: 0,
            local_searches: 0,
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
        Self::local_table(g, &self.geo, self.size, self.layers, b, &mut lb);
        let pl = self.pl;
        let cells = self.cells;
        let mut d = core::mem::take(&mut self.data[b]);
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
        self.data[b] = d;
        self.lb = lb;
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
        self.update_upper(&blocks, &slots);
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
        self.lb.block = usize::MAX;
        self.le.block = usize::MAX;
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
        let with_pred = self.opt.stored_routes;
        let blocks: usize = self.data.iter().map(|d| d.bytes(with_pred)).sum::<usize>()
            + 4 * self.slot_pos.len()
            + 2 * self.local_of.len()
            + 8 * self.cross.len()
            + 4 * (self.geo.block.len() + self.geo.slot.len() + self.geo.slot_cell.len());
        let lm = 4 * self.lm.len();
        let areas = 4 * self.label.len();
        let work = 2 * 12 * self.node.len() + 3 * 14 * self.cells;
        (blocks, lm, areas, work)
    }

    pub fn pred_bytes(&self) -> usize {
        self.data.iter().map(|d| d.pred.len()).sum()
    }

    #[inline]
    fn hexd(g: &LGraph, a: usize, tq: i32, tr: i32) -> u32 {
        let (dq, dr) = (g.q[a] as i32 - tq, g.r[a] as i32 - tr);
        ((dq.abs() + dr.abs() + (dq + dr).abs()) / 2) as u32 * ONE as u32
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

    /// Searches from position `s` to position `t`. Returns the time of a fastest route (not the
    /// symmetric time) and writes the route as positions, start and goal included, to `route`.
    pub fn run(&mut self, g: &LGraph, s: usize, t: usize, route: &mut Vec<u32>) -> Option<i64> {
        route.clear();
        self.searches += 1;
        if g.z[s] == NO || g.z[t] == NO || self.area(g, s) != self.area(g, t) {
            return None;
        }
        if s == t {
            route.push(s as u32);
            return Some(0);
        }
        let sym = if self.opt.both { self.run_both(g, s, t)? } else { self.run_one(g, s, t)? };
        self.build_route(g, s, t, route);
        Some(sym as i64 + HALF * (g.z[t] as i64 - g.z[s] as i64))
    }

    /// The two local searches of a query.
    fn prepare(&mut self, g: &LGraph, s: usize, t: usize) -> (usize, usize) {
        let (bs, bt) = (self.block_of(g, s), self.block_of(g, t));
        let (li_s, li_t) = (self.local(g, s), self.local(g, t));
        Self::local_table(g, &self.geo, self.size, self.layers, bs, &mut self.ls);
        Self::local_search(&mut self.ls, li_s);
        Self::local_table(g, &self.geo, self.size, self.layers, bt, &mut self.lt);
        Self::local_search(&mut self.lt, li_t);
        self.local_searches += 2;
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
    fn run_one(&mut self, g: &LGraph, s: usize, t: usize) -> Option<u32> {
        let (bs, bt) = self.prepare(g, s, t);
        let nodes = self.nodes;
        let (sv, tv) = (vs(nodes), vt(nodes));
        let mut pt = [INF; KMAX];
        let mut ps = [INF; KMAX];
        self.virtual_values(g, bt, &self.lt, &mut pt);
        self.virtual_values(g, bs, &self.ls, &mut ps);
        let mut act = [0usize; KMAX];
        let na = self.pick(&ps, &pt, &mut act);
        let act = &act[..na];
        let tc = t % g.n;
        let (tq, tr) = (g.q[tc] as i32, g.r[tc] as i32);
        self.epoch += 1;
        let (seen, shut) = (2 * self.epoch, 2 * self.epoch + 1);
        let mut heap = core::mem::take(&mut self.heap);
        heap.clear();
        let pl = self.pl;
        // Direct route inside one block.
        if bs == bt {
            let c = self.ls.cost[self.local(g, t)];
            if c != INF {
                self.node[tv] = Node { g: c, from: sv as u32, mark: seen };
                heap.push(Reverse(Self::key(c, 0, tv)));
            }
        }
        for kk in 0..pl {
            if self.data[bs].bnd[kk] == 0 {
                continue;
            }
            let c = self.ls.cost[self.slot_local(kk)];
            if c == INF {
                continue;
            }
            let m = bs * pl + kk;
            let h = self.est(g, m, act, &pt, tq, tr);
            self.node[m] = Node { g: c, from: sv as u32, mark: seen };
            heap.push(Reverse(Self::key(c + h, h, m)));
            self.pushes += 1;
        }
        let mut found = None;
        let mut edges: [(u32, u32); EB] = [(0, 0); EB];
        let two = self.upper.is_some();
        let (lbs, lbt) = if two { (self.large(bs * pl), self.large(bt * pl)) } else { (0, 0) };
        while let Some(Reverse(key)) = heap.pop() {
            let n = (key & 0xF_FFFF) as usize;
            if self.node[n].mark == shut {
                continue;
            }
            self.node[n].mark = shut;
            self.closed += 1;
            if n == tv {
                found = Some(self.node[n].g);
                break;
            }
            let gn = self.node[n].g;
            if n >> self.plb == bt {
                let c = self.lt.cost[self.slot_local(n & (pl - 1))];
                if c != INF {
                    let nc = gn + c;
                    let st = self.node[tv];
                    if st.mark != shut && (st.mark != seen || nc < st.g) {
                        self.node[tv] = Node { g: nc, from: n as u32, mark: seen };
                        heap.push(Reverse(Self::key(nc, 0, tv)));
                        self.pushes += 1;
                    }
                }
            }
            let ne = if two && { let l = self.large(n); l != lbs && l != lbt } {
                self.edges_up(n, &mut edges)
            } else {
                self.edges_of(n, &mut edges)
            };
            for &(m, c) in &edges[..ne] {
                let m = m as usize;
                self.relaxed += 1;
                let st = self.node[m];
                if st.mark == shut {
                    continue;
                }
                let nc = gn + c;
                if st.mark != seen || nc < st.g {
                    self.node[m] = Node { g: nc, from: n as u32, mark: seen };
                    let h = self.est(g, m, act, &pt, tq, tr);
                    heap.push(Reverse(Self::key(nc + h, h, m)));
                    self.pushes += 1;
                }
            }
        }
        self.heap = heap;
        let total = found?;
        // Chain of overlay nodes from the start to the goal.
        self.chain.clear();
        let mut n = self.node[tv].from;
        while n != sv as u32 {
            self.chain.push(n);
            n = self.node[n as usize].from;
        }
        self.chain.reverse();
        if two {
            self.lower_chain(lbs, lbt);
        }
        Some(total)
    }

    /// Search from both ends with the average of the forward and backward estimates
    /// (bidirectional ALT). With p(v) = (estimate toward t) - (estimate toward s), both
    /// consistent, the step time 2c(u, v) - p(u) + p(v) is never below 0 in either direction;
    /// keys are doubled (forward 2 g + p, backward 2 g - p) so that they stay whole numbers.
    /// The search stops when the smallest forward key plus the smallest backward key reaches
    /// twice the best time found so far.
    fn run_both(&mut self, g: &LGraph, s: usize, t: usize) -> Option<u32> {
        let (bs, bt) = self.prepare(g, s, t);
        let nodes = self.nodes;
        let (sv, tv) = (vs(nodes), vt(nodes));
        let mut pt = [INF; KMAX];
        let mut ps = [INF; KMAX];
        self.virtual_values(g, bt, &self.lt, &mut pt);
        self.virtual_values(g, bs, &self.ls, &mut ps);
        let mut act = [0usize; KMAX];
        let na = self.pick(&ps, &pt, &mut act);
        let act = &act[..na];
        let (tc, sc) = (t % g.n, s % g.n);
        let (tq, tr) = (g.q[tc] as i32, g.r[tc] as i32);
        let (sq, sr) = (g.q[sc] as i32, g.r[sc] as i32);
        let pot = |a: &Alt, m: usize| -> i64 { a.est(g, m, act, &pt, tq, tr) as i64 - a.est(g, m, act, &ps, sq, sr) as i64 };
        self.epoch += 1;
        let (seen, shut) = (2 * self.epoch, 2 * self.epoch + 1);
        let mut hf = core::mem::take(&mut self.heap);
        let mut hr = core::mem::take(&mut self.rheap);
        hf.clear();
        hr.clear();
        let pl = self.pl;
        const OFF: i64 = 1 << 34;
        let kf = |f: i64, n: usize| -> u64 { (((f + OFF) as u64) << 20) | n as u64 };
        // How the best route so far is made: 0 direct inside one block, 1 forward chain to
        // `meet` then its edge to T, 2 edge from S to `meet` then its backward chain, 3 forward
        // chain to `meet` then its backward chain.
        let mut mu = u32::MAX;
        let (mut meet, mut how) = (NONE, 0u8);
        if bs == bt {
            let c = self.ls.cost[self.local(g, t)];
            if c != INF {
                mu = c;
            }
        }
        for kk in 0..pl {
            if self.data[bs].bnd[kk] != 0 {
                let c = self.ls.cost[self.slot_local(kk)];
                if c != INF {
                    let m = bs * pl + kk;
                    self.node[m] = Node { g: c, from: sv as u32, mark: seen };
                    hf.push(Reverse(kf(2 * c as i64 + pot(self, m), m)));
                    self.pushes += 1;
                }
            }
        }
        for kk in 0..pl {
            if self.data[bt].bnd[kk] != 0 {
                let c = self.lt.cost[self.slot_local(kk)];
                if c != INF {
                    let m = bt * pl + kk;
                    self.rnode[m] = Node { g: c, from: tv as u32, mark: seen };
                    hr.push(Reverse(kf(2 * c as i64 - pot(self, m), m)));
                    self.pushes += 1;
                    if self.node[m].mark == seen && c + self.node[m].g < mu {
                        mu = c + self.node[m].g;
                        meet = m as u32;
                        how = 3;
                    }
                }
            }
        }
        let mut edges: [(u32, u32); EB] = [(0, 0); EB];
        loop {
            let a = match hf.peek() {
                Some(r) => ((r.0 >> 20) as i64) - OFF,
                None => break,
            };
            let b = match hr.peek() {
                Some(r) => ((r.0 >> 20) as i64) - OFF,
                None => break,
            };
            if mu != u32::MAX && a + b >= 2 * mu as i64 {
                break;
            }
            let forward = a <= b;
            let Reverse(key) = if forward { hf.pop().unwrap() } else { hr.pop().unwrap() };
            let n = (key & 0xF_FFFF) as usize;
            let st = if forward { self.node[n] } else { self.rnode[n] };
            if st.mark == shut {
                continue;
            }
            if forward {
                self.node[n].mark = shut;
            } else {
                self.rnode[n].mark = shut;
            }
            self.closed += 1;
            let gn = st.g;
            // The edge to the virtual end node of this direction.
            let c = if forward {
                if n >> self.plb == bt { self.lt.cost[self.slot_local(n & (pl - 1))] } else { INF }
            } else if n >> self.plb == bs {
                self.ls.cost[self.slot_local(n & (pl - 1))]
            } else {
                INF
            };
            if c != INF && gn + c < mu {
                mu = gn + c;
                meet = n as u32;
                how = if forward { 1 } else { 2 };
            }
            let ne = self.edges_of(n, &mut edges);
            for &(m, c) in &edges[..ne] {
                let m = m as usize;
                self.relaxed += 1;
                let (mine, theirs) = if forward { (self.node[m], self.rnode[m]) } else { (self.rnode[m], self.node[m]) };
                if mine.mark == shut {
                    continue;
                }
                let nc = gn + c;
                if mine.mark != seen || nc < mine.g {
                    let nn = Node { g: nc, from: n as u32, mark: seen };
                    let p = pot(self, m);
                    if forward {
                        self.node[m] = nn;
                        hf.push(Reverse(kf(2 * nc as i64 + p, m)));
                    } else {
                        self.rnode[m] = nn;
                        hr.push(Reverse(kf(2 * nc as i64 - p, m)));
                    }
                    self.pushes += 1;
                    if (theirs.mark == seen || theirs.mark == shut) && nc + theirs.g < mu {
                        mu = nc + theirs.g;
                        meet = m as u32;
                        how = 3;
                    }
                }
            }
        }
        self.heap = hf;
        self.rheap = hr;
        if mu == u32::MAX {
            return None;
        }
        self.chain.clear();
        if meet == NONE {
            return Some(mu); // direct route inside one block
        }
        let meet = meet as usize;
        if how == 1 || how == 3 {
            let mut n = meet as u32;
            while n != sv as u32 {
                self.chain.push(n);
                n = self.node[n as usize].from;
            }
            self.chain.reverse();
        } else {
            self.chain.push(meet as u32);
        }
        if how == 2 || how == 3 {
            let mut n = self.rnode[meet].from;
            while n != tv as u32 {
                self.chain.push(n);
                n = self.rnode[n as usize].from;
            }
        }
        Some(mu)
    }

    /// Writes the positions of the route of the last search: the start block part from the
    /// local tree of s, the kept pairs and cross steps of the chain, the goal block part from
    /// the local tree of t.
    fn build_route(&mut self, g: &LGraph, s: usize, t: usize, route: &mut Vec<u32>) {
        let (bs, bt) = (self.block_of(g, s), self.block_of(g, t));
        if self.chain.is_empty() {
            // Direct route inside the block: the tree of s from t back to s.
            let mut li = self.local(g, t);
            let ls0 = self.local(g, s);
            while li != ls0 {
                route.push(self.pos(g, bs, li) as u32);
                li = self.back(li, self.ls.pred[li]);
            }
            route.push(s as u32);
            route.reverse();
            return;
        }
        let pl = self.pl;
        let first = self.chain[0] as usize;
        let mut li = self.slot_local(first & (pl - 1));
        let ls0 = self.local(g, s);
        while li != ls0 {
            route.push(self.pos(g, bs, li) as u32);
            li = self.back(li, self.ls.pred[li]);
        }
        route.push(s as u32);
        route.reverse();
        for i in 1..self.chain.len() {
            let (a, b) = (self.chain[i - 1] as usize, self.chain[i] as usize);
            if a >> self.plb == b >> self.plb {
                self.expand(g, a, b, route);
            } else {
                route.push(self.slot_pos[b]);
            }
        }
        let last = *self.chain.last().unwrap() as usize;
        let mut li = self.slot_local(last & (pl - 1));
        let lt0 = self.local(g, t);
        while li != lt0 {
            li = self.back(li, self.lt.pred[li]);
            route.push(self.pos(g, bt, li) as u32);
        }
    }

    /// Appends the positions of the kept pair from slot `a` to slot `b` (same block), without
    /// `a`.
    fn expand(&mut self, g: &LGraph, a: usize, b: usize, route: &mut Vec<u32>) {
        let pl = self.pl;
        let blk = a >> self.plb;
        let (ka, kb) = (a & (pl - 1), b & (pl - 1));
        let cells = self.cells;
        if !self.opt.stored_routes {
            // Search inside the block from b, then walk its tree from a to b.
            let mut lb = core::mem::take(&mut self.le);
            if lb.block != blk {
                Self::local_table(g, &self.geo, self.size, self.layers, blk, &mut lb);
            }
            Self::local_search(&mut lb, self.slot_local(kb));
            self.local_searches += 1;
            let mut li = self.slot_local(ka);
            let end = self.slot_local(kb);
            while li != end {
                li = self.back(li, lb.pred[li]);
                route.push(self.pos(g, blk, li) as u32);
            }
            lb.block = blk;
            self.le = lb;
            return;
        }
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

impl Alt {
    /// Diagnostic: estimates at the start of a search from s to t (symmetric times): hex
    /// distance bound, landmark bound over all landmarks, landmark bound over the active ones.
    pub fn bounds(&mut self, g: &LGraph, s: usize, t: usize) -> (u32, u32, u32) {
        let (bs, bt) = self.prepare(g, s, t);
        let mut pt = [INF; KMAX];
        let mut ps = [INF; KMAX];
        self.virtual_values(g, bt, &self.lt, &mut pt);
        self.virtual_values(g, bs, &self.ls, &mut ps);
        let mut act = [0usize; KMAX];
        let na = self.pick(&ps, &pt, &mut act);
        let (sc, tc) = (s % g.n, t % g.n);
        let hex = Self::hexd(g, sc, g.q[tc] as i32, g.r[tc] as i32);
        let mut all = 0;
        for i in 0..self.k {
            if ps[i] != INF && pt[i] != INF {
                all = all.max(ps[i].abs_diff(pt[i]));
            }
        }
        let mut a = 0;
        for &i in &act[..na] {
            a = a.max(ps[i].abs_diff(pt[i]));
        }
        (hex, all, a)
    }
}

/// Second overlay level (method point 3): large blocks of `f` x `f` blocks. An upper boundary
/// position is a boundary position with a cross step into another large block. For each large
/// block the level stores the symmetric time between its upper boundary positions over the
/// first level inside the large block (kept pairs only, as on the first level) and the search
/// tree of each upper boundary position over the first-level nodes of the large block.
pub struct Upper {
    pub f: usize,
    pub nbx: usize,
    pub nby: usize,
    /// First-level nodes per large block.
    pub nl: usize,
    /// 1 = the first-level node is an upper boundary position.
    pub ubnd: Vec<u8>,
    pub off: Vec<Vec<u32>>,
    /// Kept pairs: `time << 32 | first-level node`.
    pub adj: Vec<Vec<u64>>,
    pub row: Vec<Vec<u16>>,
    /// Predecessor (local first-level node) of each local node in each upper boundary
    /// position's tree, u16::MAX if none.
    pub pred: Vec<Vec<u16>>,
    dist: Vec<u32>,
    done: Vec<u32>,
    via: Vec<u8>,
    epoch: u32,
    pub settled: u64,
}

impl Alt {
    /// Large block of first-level node `s`.
    #[inline]
    fn large(&self, s: usize) -> usize {
        let up = self.upper.as_ref().unwrap();
        let b = s >> self.plb;
        let (bx, by) = (b % self.geo.ncx, b / self.geo.ncx);
        (by / up.f) * up.nbx + bx / up.f
    }

    /// Local number of first-level node `s` inside its large block.
    #[inline]
    fn ulocal(&self, s: usize) -> usize {
        let up = self.upper.as_ref().unwrap();
        let b = s >> self.plb;
        let (bx, by) = (b % self.geo.ncx, b / self.geo.ncx);
        ((by % up.f) * up.f + bx % up.f) * self.pl + (s & (self.pl - 1))
    }

    /// First-level node of local number `li` of large block `bb`.
    #[inline]
    fn uglobal(&self, bb: usize, li: usize) -> usize {
        let up = self.upper.as_ref().unwrap();
        let (j, k) = (li >> self.plb, li & (self.pl - 1));
        let (lx, ly) = (j % up.f, j / up.f);
        let (bx, by) = ((bb % up.nbx) * up.f + lx, (bb / up.nbx) * up.f + ly);
        (by * self.geo.ncx + bx) * self.pl + k
    }

    /// Builds the second level with large blocks of `f` x `f` blocks.
    pub fn build_upper(&mut self, f: usize) {
        assert!(self.geo.ncx % f == 0 && self.geo.ncy % f == 0);
        let nl = f * f * self.pl;
        assert!(nl < u16::MAX as usize);
        let (nbx, nby) = (self.geo.ncx / f, self.geo.ncy / f);
        self.upper = Some(Upper {
            f,
            nbx,
            nby,
            nl,
            ubnd: vec![0; self.nodes],
            off: vec![Vec::new(); nbx * nby],
            adj: vec![Vec::new(); nbx * nby],
            row: vec![Vec::new(); nbx * nby],
            pred: vec![Vec::new(); nbx * nby],
            dist: vec![INF; nl],
            done: vec![0; nl],
            via: vec![0; nl],
            epoch: 0,
            settled: 0,
        });
        for bb in 0..nbx * nby {
            self.rebuild_upper(bb);
        }
    }

    /// Rebuilds large block `bb` of the second level from the first level.
    pub fn rebuild_upper(&mut self, bb: usize) {
        let mut up = self.upper.take().unwrap();
        self.upper = Some(Upper { ubnd: Vec::new(), off: Vec::new(), adj: Vec::new(), row: Vec::new(), pred: Vec::new(), dist: Vec::new(), done: Vec::new(), via: Vec::new(), ..up_shell(&up) });
        let nl = up.nl;
        // Upper boundary flags of the block's first-level nodes.
        let mut is_ub = vec![false; nl];
        let mut nub = 0;
        for li in 0..nl {
            let s = self.uglobal(bb, li);
            let mut ub = false;
            if self.is_bnd(s) {
                for i in 0..self.cmax {
                    let e = self.cross[s * self.cmax + i];
                    if e == u64::MAX {
                        break;
                    }
                    if self.large((e & 0xFFFF_FFFF) as usize) != bb {
                        ub = true;
                        break;
                    }
                }
            }
            up.ubnd[s] = ub as u8;
            is_ub[li] = ub;
            nub += ub as usize;
        }
        let mut row = vec![u16::MAX; nl];
        let mut pred = vec![u16::MAX; nub * nl];
        let mut pairs: Vec<(u16, u32, u32)> = Vec::new();
        let mut heap: BinaryHeap<Reverse<u64>> = BinaryHeap::new();
        let mut edges: [(u32, u32); EB] = [(0, 0); EB];
        let mut rows = 0usize;
        for src in 0..nl {
            if !is_ub[src] {
                continue;
            }
            row[src] = rows as u16;
            let pr = &mut pred[rows * nl..(rows + 1) * nl];
            rows += 1;
            let mut need = (src + 1..nl).filter(|&v| is_ub[v]).count();
            up.epoch += 1;
            let e = up.epoch;
            heap.clear();
            let mut touched: Vec<u16> = vec![src as u16];
            up.dist[src] = 0;
            up.via[src] = 0;
            heap.push(Reverse(src as u64));
            while let Some(Reverse(key)) = heap.pop() {
                if need == 0 {
                    break;
                }
                let li = (key & 0xFFFF) as usize;
                let d = (key >> 16) as u32;
                if up.done[li] == e || d != up.dist[li] {
                    continue;
                }
                up.done[li] = e;
                up.settled += 1;
                if li > src && is_ub[li] {
                    need -= 1;
                }
                let pass = up.via[li] | (li != src && is_ub[li]) as u8;
                let s = self.uglobal(bb, li);
                let ne = self.edges_of(s, &mut edges);
                for &(m, c) in &edges[..ne] {
                    let m = m as usize;
                    if self.large(m) != bb {
                        continue;
                    }
                    let lm = self.ulocal(m);
                    if up.done[lm] == e {
                        continue;
                    }
                    let nd = d + c;
                    if up.dist[lm] == INF {
                        touched.push(lm as u16);
                    }
                    if nd < up.dist[lm] {
                        up.dist[lm] = nd;
                        up.via[lm] = pass;
                        pr[lm] = li as u16;
                        heap.push(Reverse(((nd as u64) << 16) | lm as u64));
                    } else if nd == up.dist[lm] {
                        up.via[lm] |= pass;
                    }
                }
            }
            for v in src + 1..nl {
                if is_ub[v] && up.done[v] == e && up.via[v] == 0 {
                    let t = up.dist[v];
                    pairs.push((src as u16, self.uglobal(bb, v) as u32, t));
                    pairs.push((v as u16, self.uglobal(bb, src) as u32, t));
                }
            }
            for &l in &touched {
                up.dist[l as usize] = INF;
            }
        }
        pairs.sort_unstable();
        let mut off = Vec::with_capacity(nl + 1);
        let mut adj = Vec::with_capacity(pairs.len());
        let mut i = 0;
        for li in 0..nl {
            off.push(adj.len() as u32);
            while i < pairs.len() && pairs[i].0 as usize == li {
                adj.push(((pairs[i].2 as u64) << 32) | pairs[i].1 as u64);
                i += 1;
            }
        }
        off.push(adj.len() as u32);
        up.off[bb] = off;
        up.adj[bb] = adj;
        up.row[bb] = row;
        up.pred[bb] = pred;
        self.upper = Some(up);
    }

    /// Part 4 of `update` with a second level: rebuilds the large blocks of the rebuilt
    /// blocks and of the changed cross steps.
    pub fn update_upper(&mut self, blocks: &[u32], slots: &[u32]) -> usize {
        if self.upper.is_none() {
            return 0;
        }
        let mut list: Vec<usize> = Vec::new();
        for &b in blocks {
            let bb = self.large(b as usize * self.pl);
            if !list.contains(&bb) {
                list.push(bb);
            }
        }
        for &s in slots {
            let bb = self.large(s as usize);
            if !list.contains(&bb) {
                list.push(bb);
            }
        }
        for &bb in &list {
            self.rebuild_upper(bb);
        }
        list.len()
    }

    /// Edges of first-level node `u` on the second level: its kept pairs in its large block
    /// and its cross steps into other large blocks.
    #[inline]
    fn edges_up(&self, u: usize, out: &mut [(u32, u32); EB]) -> usize {
        let up = self.upper.as_ref().unwrap();
        let bb = self.large(u);
        let li = self.ulocal(u);
        let mut n = 0;
        let off = &up.off[bb];
        for i in off[li] as usize..off[li + 1] as usize {
            let x = up.adj[bb][i];
            out[n] = ((x & 0xFFFF_FFFF) as u32, (x >> 32) as u32);
            n += 1;
        }
        for i in 0..self.cmax {
            let e = self.cross[u * self.cmax + i];
            if e == u64::MAX {
                break;
            }
            let m = (e & 0xFFFF_FFFF) as usize;
            if self.large(m) != bb {
                out[n] = (m as u32, (e >> 32) as u32);
                n += 1;
            }
        }
        n
    }

    /// Replaces the chain of the last search by first-level nodes only: each second-level pair
    /// becomes the first-level nodes of its tree.
    fn lower_chain(&mut self, bs_large: usize, bt_large: usize) {
        if self.upper.is_none() {
            return;
        }
        if self.chain.is_empty() {
            return;
        }
        let old = core::mem::take(&mut self.chain);
        let mut out: Vec<u32> = Vec::with_capacity(old.len() * 4);
        out.push(old[0]);
        for i in 1..old.len() {
            let (a, b) = (old[i - 1] as usize, old[i] as usize);
            let bb = self.large(a);
            if bb == self.large(b) && bb != bs_large && bb != bt_large {
                let up = self.upper.as_ref().unwrap();
                let (la, lb) = (self.ulocal(a), self.ulocal(b));
                let (root, end) = if la < lb { (la, lb) } else { (lb, la) };
                let r = up.row[bb][root] as usize;
                let pr = &up.pred[bb][r * up.nl..(r + 1) * up.nl];
                let at = out.len();
                let mut l = end;
                if la < lb {
                    while l != root {
                        out.push(self.uglobal(bb, l) as u32);
                        l = pr[l] as usize;
                    }
                    out[at..].reverse();
                } else {
                    while l != root {
                        l = pr[l] as usize;
                        out.push(self.uglobal(bb, l) as u32);
                    }
                }
            } else {
                out.push(b as u32);
            }
        }
        self.chain = out;
    }

    /// Bytes of the second level.
    pub fn upper_bytes(&self) -> (usize, usize) {
        match &self.upper {
            None => (0, 0),
            Some(up) => {
                let a: usize = up.adj.iter().map(|v| 8 * v.len()).sum::<usize>()
                    + up.off.iter().map(|v| 4 * v.len()).sum::<usize>()
                    + up.row.iter().map(|v| 2 * v.len()).sum::<usize>()
                    + up.ubnd.len();
                let p: usize = up.pred.iter().map(|v| 2 * v.len()).sum();
                (a, p)
            }
        }
    }
}

fn up_shell(up: &Upper) -> Upper {
    Upper {
        f: up.f,
        nbx: up.nbx,
        nby: up.nby,
        nl: up.nl,
        ubnd: Vec::new(),
        off: Vec::new(),
        adj: Vec::new(),
        row: Vec::new(),
        pred: Vec::new(),
        dist: Vec::new(),
        done: Vec::new(),
        via: Vec::new(),
        epoch: 0,
        settled: 0,
    }
}
