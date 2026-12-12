//! Task HX-29 (`docs/measurements/hex-tick-exact.md`, section "Third run: route rules"): route
//! searches whose routes equal the route rules of `spec/U2-movement.md` version 4 place for
//! place, on the overlay of design D1 (`alt_par.rs`). A child module of `alt_par`, so that it
//! reads the overlay without changing it; no result of `alt_par` changes.
//!
//! **Size classes and step times (U-MOVE.006, U-MOVE.007, U-MOVE.010, U-MOVE.013, U-MOVE.025,
//! U-MOVE.027(a)).** A place (a position of `lgraph.rs`) may be an opening with an opening
//! height G (`Rules::op`). A unit can step into an opening only if its unit height is not above
//! G; it ducks there if its ducking count is above 0. A step of time T (`LGraph::time`) has two
//! halves of times floor(T / 2) and T - floor(T / 2); the half whose place is an opening in
//! which the unit ducks with the count k takes round(e^k x 2^16) / 2^16 times as long, rounded
//! to the nearest whole number (`DUCK_MUL`). The possible steps and the step times depend on
//! the unit only through its `Class`, the passing and the ducking count at each opening height.
//!
//! **Reduced times.** With HALF x (floor of y - floor of x) subtracted from the time of each
//! step x -> y (the "reduced time"), the time of a chain from a to b changes by HALF x (floor of
//! b - floor of a), the same for every chain between a and b. So, toward one target, the
//! remaining times by reduced times differ from those by times by HALF x (floor of target -
//! floor of the place), and the test of U-MOVE.027(d), step time of P -> Q plus remaining time
//! of Q equal to the remaining time of P, gives the same answer with reduced times. A step that
//! touches no opening has the reduced time `LGraph::sym` (`lgraph.rs`), the same in both
//! directions; a step into or out of an opening in which the unit ducks has a reduced time that
//! depends on its direction. Every reduced time is at least the symmetric time of the step, so
//! the landmark values of the overlay (feasible on the symmetric times) and the hex distance
//! times ONE stay lower bounds that change along a step by at most its reduced time.
//!
//! **Class tables.** For a class whose steps differ from those of the overlay (it cannot pass an
//! opening, or ducks in one), each block that holds such an opening keeps a table of the
//! reduced times of that class between every two boundary slots of the block over steps inside
//! the block (`Rules::mat`), in both directions. Every other block, and every block for a class
//! that passes every opening without ducking, uses the kept pairs of the overlay. A cross step
//! into or out of an opening takes its reduced time from the step itself.
//!
//! **The search of a group (`Alt::group_routes`).** All units of one class whose searches have
//! the same target (U-MOVE.027(a) allows them one computation of the remaining times):
//!
//! 1. Inside the block of each start s, a search from s over the class's steps gives the time
//!    from s to each boundary slot of its block (and to the target if it lies there). Inside the
//!    block of the target t, a search toward t gives the time from each boundary slot to t.
//! 2. A search from t backward over the overlay (A*, keys g + h) with the estimate h of a node:
//!    the largest of ONE x the distance of its cell to the box of the starts' cells in cube
//!    coordinates and, for 4 landmarks, the distance of its landmark value to the interval of
//!    the starts' landmark values. Each term is a lower bound of the reduced time from the
//!    nearest start to the node and changes along an edge by at most the edge's reduced time,
//!    so h is consistent: every node is closed with its remaining time, in ascending order of
//!    remaining time plus h. U_s, an upper bound of the remaining time D_s of start s, is the
//!    smallest of (time from s to slot b) + g(b) over the closed slots b of its block (and the
//!    time from s to t inside a common block). The search stops when the smallest key exceeds
//!    the largest U_s. Then every node b with remaining time plus h(b) at most max D_s is
//!    closed, and U_s = D_s for every start.
//! 3. **Remaining times inside a block.** For a block X, a search inside X toward its seeds,
//!    the boundary slots of X that the search of point 2 reached with their values g (closed:
//!    the remaining time; open: the time of a real chain to t, so never below the remaining
//!    time) and t itself with 0 if t lies in X, gives r(Q) for every place Q of X. r(Q) is the
//!    time of a real chain from Q to t, so r(Q) >= rem(Q). If Q lies on a fastest chain from a
//!    start s to t (a "fastest place" of s), a fastest chain from Q to t either stays in X to t,
//!    or leaves X for the first time from a boundary slot b of X; b is then a fastest place of s
//!    too, so rem(b) + h(b) <= rem(b) + (time from s to b) = D_s, and b was closed with g(b) =
//!    rem(b). So r(Q) = rem(Q) for every fastest place Q of every start of the group.
//! 4. **The route (U-MOVE.027(d)).** From P = s, the next place is the first neighbouring place
//!    Q in the order of U-MOVE.003 for which the step P -> Q is possible and (reduced time of
//!    the step) + rem(Q) = rem(P). P is a fastest place of s, so r(P) = rem(P). If Q satisfies
//!    the equation, Q is a fastest place of s and r(Q) = rem(Q), so the test with r gives the
//!    same answer; if Q does not, rem(Q) > rem(P) - (step time), and r(Q) >= rem(Q) fails the
//!    test too. A place whose hex distance to t times ONE exceeds rem(P) - (step time) fails it
//!    without computing r. The remaining times of a block are computed once per group, when the
//!    first route of the group needs them.
//!
//! **Detour search (U-MOVE.032)** (`detour`): a search over the places within hex distance D of
//! the unit's cell, with Dijkstra's search from the detour target over the search steps of the
//! rule and U-MOVE.027(d) from the unit's place.
//!
//! **Substitute place (U-MOVE.028)** (`Alt::substitute`): the cells around the goal cell in rings
//! of ascending hex distance, each ring in ascending row number, then column number, the places
//! of a cell in ascending level; the first place whose area number equals that of the start
//! place. The area numbers of the overlay count no opening height, as U-MOVE.031 states.
use super::*;

/// Largest opening height of the class tables.
pub const GMAX: usize = 7;

/// round(e^k x 2^16) for the ducking count k = 0 to 6: a half whose place is an opening in
/// which the unit ducks with count k takes its time multiplied by `DUCK_MUL[k]` / 2^16
/// (U-MOVE.010, U-MOVE.013: the amount per tick is multiplied by e^(-k)).
pub const DUCK_MUL: [i64; 7] = [65536, 178145, 484249, 1316326, 3578144, 9726405, 26439109];

/// What a size class does at each opening height G (index G, 1 to GMAX).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Class {
    /// Whether a unit of the class can step into an opening of height G (U-MOVE.006(d)).
    pub pass: [bool; GMAX + 1],
    /// Its ducking count in an opening of height G (U-MOVE.007).
    pub duck: [u8; GMAX + 1],
}

impl Class {
    /// The class of a unit of `size` soldiers (a worker or a spy has size 1, U-UNIT.017): unit
    /// height `base` + size / `per_level` (U-UNIT.015), full size for size 1 and multiples of
    /// `per_level` (U-UNIT.016), n_G and the ducking count of U-MOVE.007 with sizes 1 to
    /// `size_max`.
    pub fn of_size(size: u32, base: u32, per_level: u32, size_max: u32) -> Class {
        let height = |n: u32| base + n / per_level;
        let full = |n: u32| n == 1 || n % per_level == 0;
        let mut c = Class::default();
        for gh in 1..=GMAX as u32 {
            let ng = (1..=size_max).filter(|&n| full(n) && height(n) <= gh).max().unwrap_or(0);
            c.pass[gh as usize] = height(size) <= gh;
            c.duck[gh as usize] = size.saturating_sub(ng).min(DUCK_MUL.len() as u32 - 1) as u8;
        }
        c
    }
    /// Whether the class passes every opening without ducking: it steps like the overlay.
    pub fn free(&self) -> bool {
        (1..=GMAX).all(|g| self.pass[g] && self.duck[g] == 0)
    }
    /// Whether an opening of height `h` (0: no opening) changes a step of the class.
    #[inline]
    pub fn affected(&self, h: u8) -> bool {
        h != 0 && (!self.pass[h as usize] || self.duck[h as usize] != 0)
    }
}

/// The openings of the map, the size classes and the class tables.
pub struct Rules {
    /// Opening height of each place (node of the walk graph), 0 if it is no opening.
    pub op: Vec<u8>,
    pub classes: Vec<Class>,
    /// Per class: per block, the index of its table, NONE if the block holds no opening that
    /// changes a step of the class.
    tab: Vec<Vec<u32>>,
    /// Per class: the tables, `pl * pl` reduced times each, `mat[c][t * pl * pl + i * pl + j]`
    /// from slot i to slot j of the block (INF if not reachable inside the block).
    mat: Vec<Vec<u32>>,
    /// (block, class) of every table, in ascending block, then class.
    pub special: Vec<(u32, u16)>,
}

impl Rules {
    /// Whether the step from place `x` to place `y` is possible for class `c` (U-MOVE.006).
    #[inline]
    pub fn possible(&self, g: &LGraph, c: &Class, x: usize, y: usize) -> bool {
        if !g.step_ok(x, y) {
            return false;
        }
        let h = self.op[y];
        h == 0 || c.pass[h as usize]
    }

    #[inline]
    fn half(h: i64, k: u8) -> i64 {
        if k == 0 {
            h
        } else {
            (h * DUCK_MUL[k as usize] + 32768) >> 16
        }
    }

    /// Time of a possible step from `x` to `y` for class `c`.
    #[inline]
    pub fn time(&self, g: &LGraph, c: &Class, x: usize, y: usize) -> i64 {
        let t = g.time(x, y);
        let (hx, hy) = (self.op[x], self.op[y]);
        if hx == 0 && hy == 0 {
            return t;
        }
        let h1 = t / 2;
        let h2 = t - h1;
        let k1 = if hx == 0 { 0 } else { c.duck[hx as usize] };
        let k2 = if hy == 0 { 0 } else { c.duck[hy as usize] };
        Self::half(h1, k1) + Self::half(h2, k2)
    }

    /// Reduced time of a possible step (see the module comment).
    #[inline]
    pub fn red(&self, g: &LGraph, c: &Class, x: usize, y: usize) -> u32 {
        if self.op[x] == 0 && self.op[y] == 0 {
            return g.sym(x, y);
        }
        (self.time(g, c, x, y) - HALF * (g.z[y] as i64 - g.z[x] as i64)) as u32
    }

    /// The openings `op` and classes `classes` (class 0 must be free) on overlay `a`, with every
    /// class table computed.
    pub fn new(a: &Alt, g: &LGraph, op: Vec<u8>, classes: Vec<Class>) -> Rules {
        assert!(classes[0].free());
        let nb = a.geo.blocks();
        let mut tab = vec![vec![NONE; nb]; classes.len()];
        let mut mat = vec![Vec::new(); classes.len()];
        let mut special = Vec::new();
        let pp = a.pl * a.pl;
        for b in 0..nb {
            let ss = a.size * a.size;
            for (ci, c) in classes.iter().enumerate() {
                if c.free() {
                    continue;
                }
                let hit = (0..a.cells).any(|li| {
                    let x = a.pos(g, b, li);
                    let _ = ss;
                    c.affected(op[x])
                });
                if hit {
                    tab[ci][b] = (mat[ci].len() / pp) as u32;
                    let l = mat[ci].len();
                    mat[ci].resize(l + pp, INF);
                    special.push((b as u32, ci as u16));
                }
            }
        }
        let mut r = Rules { op, classes, tab, mat, special };
        let mut lw = LWork::new(a.cells);
        let mut buf = vec![INF; pp];
        for j in 0..r.special.len() {
            let (b, ci) = r.special[j];
            a.class_table(g, &r, ci as usize, b as usize, &mut lw, &mut buf);
            r.install(ci as usize, b as usize, &buf);
        }
        r
    }

    /// Stores the table `t` (as `Alt::class_table` computes it) of class `ci` for block `b`.
    pub fn install(&mut self, ci: usize, b: usize, t: &[u32]) {
        let pp = t.len();
        let at = self.tab[ci][b] as usize * pp;
        self.mat[ci][at..at + pp].copy_from_slice(t);
    }

    /// The (block, class) pairs with a table among the blocks `blocks`.
    pub fn tables_of(&self, blocks: &[u32]) -> Vec<(u32, u16)> {
        let mut v = Vec::new();
        for &b in blocks {
            for ci in 0..self.classes.len() {
                if self.tab[ci][b as usize] != NONE {
                    v.push((b, ci as u16));
                }
            }
        }
        v
    }

    /// Bytes of the class tables.
    pub fn table_bytes(&self) -> usize {
        self.mat.iter().map(|m| 4 * m.len()).sum()
    }
}

/// The arrays of one search inside a block.
pub struct LWork {
    cost: Vec<u32>,
    stamp: Vec<u32>,
    done: Vec<u32>,
    epoch: u32,
    heap: BinaryHeap<Reverse<u64>>,
    pub searches: u64,
}

impl LWork {
    pub fn new(cells: usize) -> LWork {
        LWork { cost: vec![INF; cells], stamp: vec![0; cells], done: vec![0; cells], epoch: 0, heap: BinaryHeap::new(), searches: 0 }
    }
    /// Time of local position `li` in the last search, INF if not reached.
    #[inline]
    pub fn get(&self, li: usize) -> u32 {
        if self.stamp[li] == self.epoch {
            self.cost[li]
        } else {
            INF
        }
    }
}

/// The arrays of the searches of one thread.
pub struct RWork {
    pub lw: LWork,
    g: Vec<u32>,
    mark: Vec<u32>,
    epoch: u32,
    heap: BinaryHeap<Reverse<u64>>,
    /// Remaining times inside blocks of the present group: `arena[bslot[b]..]` if
    /// `bmark[b] == bepoch`.
    bslot: Vec<u32>,
    bmark: Vec<u32>,
    bepoch: u32,
    arena: Vec<u32>,
    /// Blocks that hold a start of the present group (`smark[b] == epoch`).
    smark: Vec<u32>,
    fwd: Vec<u32>,
    ub: Vec<u64>,
    pub dw: DWork,
    // Counters.
    pub groups: u64,
    pub routes: u64,
    pub closed: u64,
    pub block_times: u64,
    pub places: u64,
    pub exhausted: u64,
}

impl RWork {
    pub fn new(a: &Alt) -> RWork {
        let nb = a.geo.blocks();
        RWork {
            lw: LWork::new(a.cells),
            g: vec![INF; a.nodes],
            mark: vec![0; a.nodes],
            epoch: 0,
            heap: BinaryHeap::new(),
            bslot: vec![0; nb],
            bmark: vec![0; nb],
            bepoch: 0,
            arena: Vec::new(),
            smark: vec![0; nb],
            fwd: Vec::new(),
            ub: Vec::new(),
            dw: DWork::new(),
            groups: 0,
            routes: 0,
            closed: 0,
            block_times: 0,
            places: 0,
            exhausted: 0,
        }
    }
}

const INF64: u64 = u64::MAX;

#[inline]
fn gap(v: u32, lo: u32, hi: u32) -> u32 {
    if v < lo {
        lo - v
    } else if v > hi {
        v - hi
    } else {
        0
    }
}

#[inline]
fn gapi(v: i32, lo: i32, hi: i32) -> u32 {
    if v < lo {
        (lo - v) as u32
    } else if v > hi {
        (v - hi) as u32
    } else {
        0
    }
}

impl Alt {
    /// Dijkstra's search inside block `b` over the steps of class `c` from the seeds (local
    /// position, time): `forward` along the steps (time from a seed), otherwise against them
    /// (time to a seed). Writes `w`.
    pub fn local_dij(&self, g: &LGraph, ru: &Rules, c: &Class, b: usize, seeds: &[(u16, u32)], forward: bool, w: &mut LWork) {
        w.epoch += 1;
        w.searches += 1;
        let e = w.epoch;
        w.heap.clear();
        for &(li, v) in seeds {
            let li = li as usize;
            if w.stamp[li] != e || v < w.cost[li] {
                w.stamp[li] = e;
                w.cost[li] = v;
                w.heap.push(Reverse(((v as u64) << 16) | li as u64));
            }
        }
        while let Some(Reverse(key)) = w.heap.pop() {
            let li = (key & 0xFFFF) as usize;
            let cx = (key >> 16) as u32;
            if w.done[li] == e || cx != w.cost[li] {
                continue;
            }
            w.done[li] = e;
            let x = self.pos(g, b, li);
            let p = x % g.n;
            let par = g.parity[p] as usize;
            for d in 0..6 {
                let qc = (p as isize + g.delta[par][d]) as usize;
                if self.geo.block[qc] as usize != b {
                    continue;
                }
                for l in 0..g.layers {
                    let y = l * g.n + qc;
                    let (from, to) = if forward { (x, y) } else { (y, x) };
                    if !ru.possible(g, c, from, to) {
                        continue;
                    }
                    let ly = self.local(g, y);
                    if w.done[ly] == e {
                        continue;
                    }
                    let nc = cx + ru.red(g, c, from, to);
                    if w.stamp[ly] != e || nc < w.cost[ly] {
                        w.stamp[ly] = e;
                        w.cost[ly] = nc;
                        w.heap.push(Reverse(((nc as u64) << 16) | ly as u64));
                    }
                }
            }
        }
    }

    /// The table of class `ci` of block `b` (see `Rules::mat`), written to `out` (`pl * pl`).
    pub fn class_table(&self, g: &LGraph, ru: &Rules, ci: usize, b: usize, w: &mut LWork, out: &mut [u32]) {
        let pl = self.pl;
        let c = &ru.classes[ci];
        for x in out.iter_mut() {
            *x = INF;
        }
        for i in 0..pl {
            if self.data[b].bnd[i] == 0 {
                continue;
            }
            self.local_dij(g, ru, c, b, &[(self.slot_local(i) as u16, 0)], true, w);
            for j in 0..pl {
                if self.data[b].bnd[j] != 0 {
                    out[i * pl + j] = w.get(self.slot_local(j));
                }
            }
        }
    }

    /// The remaining time r of local position `li` of block `x` in the present group (point 3
    /// of the module comment), computing the block once per group.
    fn block_rem(&self, g: &LGraph, ru: &Rules, c: &Class, t: usize, x: usize, li: usize, w: &mut RWork) -> u32 {
        if w.bmark[x] != w.bepoch {
            let pl = self.pl;
            let (seen, shut) = (2 * w.epoch, 2 * w.epoch + 1);
            let mut seeds: [(u16, u32); 3 * 64] = [(0, 0); 3 * 64];
            let mut ns = 0;
            for kk in 0..pl {
                if self.data[x].bnd[kk] == 0 {
                    continue;
                }
                let m = x * pl + kk;
                let mk = w.mark[m];
                if mk == seen || mk == shut {
                    seeds[ns] = (self.slot_local(kk) as u16, w.g[m]);
                    ns += 1;
                }
            }
            if self.block_of(g, t) == x {
                seeds[ns] = (self.local(g, t) as u16, 0);
                ns += 1;
            }
            let at = w.arena.len();
            w.arena.resize(at + self.cells, INF);
            if ns > 0 {
                self.local_dij(g, ru, c, x, &seeds[..ns], false, &mut w.lw);
                for l in 0..self.cells {
                    w.arena[at + l] = w.lw.get(l);
                }
            }
            w.bslot[x] = at as u32;
            w.bmark[x] = w.bepoch;
            w.block_times += 1;
        }
        w.arena[w.bslot[x] as usize + li]
    }

    /// Estimate of node `m` toward the starts (point 2 of the module comment).
    #[inline]
    fn est_set(&self, m: usize, act: &[usize], lo: &[u32; KMAX], hi: &[u32; KMAX], clo: &[i32; 3], chi: &[i32; 3]) -> u32 {
        let (q, r) = (self.slot_q[m] as i32, self.slot_r[m] as i32);
        let s = -q - r;
        let d = gapi(q, clo[0], chi[0]).max(gapi(r, clo[1], chi[1])).max(gapi(s, clo[2], chi[2]));
        let mut h = d * ONE as u32;
        let base = m * self.k;
        for &i in act {
            let pv = self.lm[base + i];
            if pv != INF {
                let x = gap(pv, lo[i], hi[i]);
                if x > h {
                    h = x;
                }
            }
        }
        h
    }

    /// Predecessors of overlay node `u` for class `ci`: every node v with an edge v -> u, and
    /// the reduced time of that edge, written to `out`; returns their count.
    #[inline]
    fn preds(&self, g: &LGraph, ru: &Rules, ci: usize, u: usize, out: &mut [(u32, u32); EB]) -> usize {
        let c = &ru.classes[ci];
        let (b, k) = (u >> self.plb, u & (self.pl - 1));
        let d = &self.data[b];
        if d.bnd[k] == 0 {
            return 0;
        }
        let pl = self.pl;
        let base = b * pl;
        let mut n = 0;
        let ti = if ru.tab[ci].is_empty() { NONE } else { ru.tab[ci][b] };
        if ti == NONE {
            for i in d.off[k] as usize..d.off[k + 1] as usize {
                let x = d.adj[i];
                out[n] = ((base + (x & 0xFFFF) as usize) as u32, (x >> 16) as u32);
                n += 1;
            }
        } else {
            let pp = pl * pl;
            let m = &ru.mat[ci][ti as usize * pp..(ti as usize + 1) * pp];
            for j in 0..pl {
                let v = m[j * pl + k];
                if v != INF && j != k {
                    out[n] = ((base + j) as u32, v);
                    n += 1;
                }
            }
        }
        let xu = self.slot_pos[u] as usize;
        for i in 0..self.cmax {
            let e = self.cross[u * self.cmax + i];
            if e == u64::MAX {
                break;
            }
            let v = (e & 0xFFFF_FFFF) as usize;
            let xv = self.slot_pos[v] as usize;
            if ru.op[xu] == 0 && ru.op[xv] == 0 {
                out[n] = (v as u32, (e >> 32) as u32);
                n += 1;
            } else if ru.possible(g, c, xv, xu) {
                out[n] = (v as u32, ru.red(g, c, xv, xu));
                n += 1;
            }
        }
        n
    }

    /// The routes of a group: the units of class `ci` whose searches start at `starts` and have
    /// the target `t` (a place of the walk graph in the area of every start). `out[k]` becomes
    /// the route of start k by U-MOVE.027(d), without the start; it is empty if the start is the
    /// target or if no chain of possible steps of the class leads from the start to t. Returns
    /// whether each start reaches t, in `reached[k]`.
    pub fn group_routes(&self, g: &LGraph, ru: &Rules, ci: usize, t: usize, starts: &[u32], w: &mut RWork, out: &mut [Vec<u32>], reached: &mut [bool]) {
        let c = &ru.classes[ci];
        let pl = self.pl;
        let kl = self.k;
        w.groups += 1;
        w.epoch += 1;
        w.bepoch += 1;
        w.arena.clear();
        w.heap.clear();
        let (seen, shut) = (2 * w.epoch, 2 * w.epoch + 1);
        let ep = w.epoch;
        let ns = starts.len();
        let bt = self.block_of(g, t);
        w.fwd.clear();
        w.fwd.resize(ns * pl, INF);
        w.ub.clear();
        w.ub.resize(ns, INF64);
        let mut lo = [INF; KMAX];
        let mut hi = [0u32; KMAX];
        let mut usable = [true; KMAX];
        let mut clo = [i32::MAX; 3];
        let mut chi = [i32::MIN; 3];
        for k in 0..ns {
            let s = starts[k] as usize;
            let bs = self.block_of(g, s);
            w.smark[bs] = ep;
            let p = s % g.n;
            let (q, r) = (g.q[p] as i32, g.r[p] as i32);
            for (a, v) in [q, r, -q - r].into_iter().enumerate() {
                clo[a] = clo[a].min(v);
                chi[a] = chi[a].max(v);
            }
            self.local_dij(g, ru, c, bs, &[(self.local(g, s) as u16, 0)], true, &mut w.lw);
            for kk in 0..pl {
                if self.data[bs].bnd[kk] != 0 {
                    w.fwd[k * pl + kk] = w.lw.get(self.slot_local(kk));
                }
            }
            if bs == bt {
                let v = w.lw.get(self.local(g, t));
                if v != INF {
                    w.ub[k] = v as u64;
                }
            }
            for i in 0..kl {
                let mut pv = INF;
                for kk in 0..pl {
                    let f = w.fwd[k * pl + kk];
                    if f == INF {
                        continue;
                    }
                    let l = self.lm[(bs * pl + kk) * kl + i];
                    if l != INF && l + f < pv {
                        pv = l + f;
                    }
                }
                if pv == INF {
                    usable[i] = false;
                } else {
                    lo[i] = lo[i].min(pv);
                    hi[i] = hi[i].max(pv);
                }
            }
        }
        // The target block: times from its boundary slots to t.
        self.local_dij(g, ru, c, bt, &[(self.local(g, t) as u16, 0)], false, &mut w.lw);
        let mut pt = [INF; KMAX];
        for kk in 0..pl {
            if self.data[bt].bnd[kk] == 0 {
                continue;
            }
            let v = w.lw.get(self.slot_local(kk));
            if v == INF {
                continue;
            }
            for i in 0..kl {
                let l = self.lm[(bt * pl + kk) * kl + i];
                if l != INF && l + v < pt[i] {
                    pt[i] = l + v;
                }
            }
        }
        let mut sc: [(u32, usize); KMAX] = [(0, 0); KMAX];
        let mut na = 0;
        if self.opt.landmarks {
            for i in 0..kl {
                if usable[i] && pt[i] != INF {
                    sc[na] = (gap(pt[i], lo[i], hi[i]), i);
                    na += 1;
                }
            }
        }
        sc[..na].sort_unstable_by(|a, b| b.cmp(a));
        let na = na.min(self.opt.active);
        let mut act = [0usize; KMAX];
        for j in 0..na {
            act[j] = sc[j].1;
        }
        let act = &act[..na];
        for kk in 0..pl {
            if self.data[bt].bnd[kk] == 0 {
                continue;
            }
            let v = w.lw.get(self.slot_local(kk));
            if v == INF {
                continue;
            }
            let m = bt * pl + kk;
            w.g[m] = v;
            w.mark[m] = seen;
            let h = self.est_set(m, act, &lo, &hi, &clo, &chi);
            w.heap.push(Reverse((((v + h) as u64) << 20) | m as u64));
        }
        let mut maxu = w.ub.iter().copied().max().unwrap_or(0);
        let mut edges: [(u32, u32); EB] = [(0, 0); EB];
        let mut done = false;
        while let Some(Reverse(key)) = w.heap.pop() {
            if (key >> 20) > maxu {
                done = true;
                break;
            }
            let n = (key & 0xF_FFFF) as usize;
            if w.mark[n] == shut {
                continue;
            }
            w.mark[n] = shut;
            w.closed += 1;
            let gn = w.g[n];
            let bn = n >> self.plb;
            if w.smark[bn] == ep {
                let kk = n & (pl - 1);
                let mut changed = false;
                for k in 0..ns {
                    if self.block_of(g, starts[k] as usize) != bn {
                        continue;
                    }
                    let f = w.fwd[k * pl + kk];
                    if f != INF && (f as u64 + gn as u64) < w.ub[k] {
                        w.ub[k] = f as u64 + gn as u64;
                        changed = true;
                    }
                }
                if changed {
                    maxu = w.ub.iter().copied().max().unwrap_or(0);
                }
            }
            let ne = self.preds(g, ru, ci, n, &mut edges);
            for &(m, cst) in &edges[..ne] {
                let m = m as usize;
                let mk = w.mark[m];
                if mk == shut {
                    continue;
                }
                let nc = gn + cst;
                if mk != seen || nc < w.g[m] {
                    w.g[m] = nc;
                    w.mark[m] = seen;
                    let h = self.est_set(m, act, &lo, &hi, &clo, &chi);
                    w.heap.push(Reverse((((nc as u64 + h as u64)) << 20) | m as u64));
                }
            }
        }
        if !done {
            w.exhausted += 1;
        }
        // Routes, one start after another.
        for k in 0..ns {
            out[k].clear();
            let s = starts[k] as usize;
            reached[k] = w.ub[k] != INF64;
            if !reached[k] || s == t {
                continue;
            }
            w.routes += 1;
            let mut p = s;
            let mut rp = self.block_rem(g, ru, c, t, self.block_of(g, p), self.local(g, p), w);
            assert_eq!(rp as u64, w.ub[k], "remaining time of the start");
            let tc = t % g.n;
            let (tq, tr) = (g.q[tc] as i32, g.r[tc] as i32);
            while p != t {
                let pc = p % g.n;
                let par = g.parity[pc] as usize;
                let mut next = None;
                'dirs: for d in 0..6 {
                    let qc = (pc as isize + g.delta[par][d]) as usize;
                    // Within one cell, ascending level: layer 0 is the highest position.
                    for l in (0..g.layers).rev() {
                        let q = l * g.n + qc;
                        if !ru.possible(g, c, p, q) {
                            continue;
                        }
                        let st = ru.red(g, c, p, q);
                        if st > rp {
                            continue;
                        }
                        let need = rp - st;
                        let (dq, dr) = (g.q[qc] as i32 - tq, g.r[qc] as i32 - tr);
                        let hd = ((dq.abs() + dr.abs() + (dq + dr).abs()) / 2) as u64 * ONE as u64;
                        if hd > need as u64 {
                            continue;
                        }
                        let rq = self.block_rem(g, ru, c, t, self.block_of(g, q), self.local(g, q), w);
                        if rq == need {
                            next = Some((q, rq));
                            break 'dirs;
                        }
                    }
                }
                let (q, rq) = next.expect("a next place of a fastest route");
                out[k].push(q as u32);
                w.places += 1;
                p = q;
                rp = rq;
            }
        }
    }

    /// The substitute place of U-MOVE.028 for a search from place `s` (open) toward goal cell
    /// `goal` (a bordered cell): the first place, in rings of cells of ascending hex distance
    /// around the goal cell, each ring in ascending row and then column number and the places of
    /// a cell in ascending level, whose area number equals that of `s`.
    pub fn substitute(&self, g: &LGraph, s: usize, goal: usize) -> Option<usize> {
        let a = self.area(g, s);
        if a == 0 {
            return None;
        }
        let (q, r) = (g.q[goal] as i32, g.r[goal] as i32);
        let (w, h) = (g.width as i32, g.height as i32);
        let dmax = 2 * (w + h);
        for d in 0..=dmax {
            for dr in -d..=d {
                let r2 = r + dr;
                if r2 < 0 || r2 >= h {
                    continue;
                }
                let (lo, hi) = ((-d).max(-d - dr), d.min(d - dr));
                let emit = |dq: i32| -> Option<usize> {
                    let q2 = q + dq;
                    let col = q2 + ((r2 - (r2 & 1)) >> 1);
                    if col < 0 || col >= w {
                        return None;
                    }
                    let p = g.bcell(r2 as usize * g.width + col as usize);
                    for l in (0..g.layers).rev() {
                        let x = l * g.n + p;
                        if g.z[x] != NO && self.area(g, x) == a {
                            return Some(x);
                        }
                    }
                    None
                };
                if dr.abs() == d {
                    for dq in lo..=hi {
                        if let Some(x) = emit(dq) {
                            return Some(x);
                        }
                    }
                } else {
                    if let Some(x) = emit(lo) {
                        return Some(x);
                    }
                    if let Some(x) = emit(hi) {
                        return Some(x);
                    }
                }
            }
        }
        None
    }
}

// ---------------------------------------------------------------------------------------------
// Detour search (U-MOVE.032).

/// The arrays of one detour search.
pub struct DWork {
    rem: Vec<u32>,
    stamp: Vec<u32>,
    done: Vec<u32>,
    epoch: u32,
    heap: BinaryHeap<Reverse<u64>>,
    pub searches: u64,
    pub found: u64,
}

impl DWork {
    pub fn new() -> DWork {
        DWork { rem: Vec::new(), stamp: Vec::new(), done: Vec::new(), epoch: 0, heap: BinaryHeap::new(), searches: 0, found: 0 }
    }
}

impl Default for DWork {
    fn default() -> DWork {
        DWork::new()
    }
}

/// The detour search of U-MOVE.032 for a unit of class `c` at place `start` whose route holds
/// the places `rest` (after its place), with D = `dmax` and `held(x)` true if an enemy unit
/// holds place x. Returns the new route (the route of the detour search followed by the places
/// of `rest` after the detour target), or None if the detour target is not reachable in the
/// detour search (the route keeps its places).
pub fn detour(g: &LGraph, ru: &Rules, c: &Class, start: usize, rest: &[u32], dmax: i32, held: &dyn Fn(usize) -> bool, w: &mut DWork) -> Option<Vec<u32>> {
    w.searches += 1;
    if rest.is_empty() {
        return None;
    }
    let pc = start % g.n;
    let (q0, r0) = (g.q[pc] as i32, g.r[pc] as i32);
    let side = (2 * dmax + 1) as usize;
    let size = side * side * g.layers;
    if w.rem.len() < size {
        w.rem.resize(size, INF);
        w.stamp.resize(size, 0);
        w.done.resize(size, 0);
    }
    let hexd = |x: usize| -> i32 {
        let p = x % g.n;
        let (dq, dr) = (g.q[p] as i32 - q0, g.r[p] as i32 - r0);
        (dq.abs() + dr.abs() + (dq + dr).abs()) / 2
    };
    // Disc index of a place within the disc.
    let idx = |x: usize| -> usize {
        let p = x % g.n;
        let (dq, dr) = (g.q[p] as i32 - q0, g.r[p] as i32 - r0);
        (((dr + dmax) as usize * side + (dq + dmax) as usize) * g.layers) + x / g.n
    };
    let ti = rest.iter().position(|&x| hexd(x as usize) == dmax).unwrap_or(rest.len() - 1);
    let tgt = rest[ti] as usize;
    let mut out: Vec<u32> = Vec::new();
    if tgt != start {
        // A search step goes into a place within D of the unit's cell that no enemy unit holds.
        let allowed = |x: usize| hexd(x) <= dmax && !held(x);
        if !allowed(tgt) {
            return None;
        }
        w.epoch += 1;
        let e = w.epoch;
        w.heap.clear();
        let it = idx(tgt);
        w.stamp[it] = e;
        w.rem[it] = 0;
        w.heap.push(Reverse(tgt as u64));
        let get = |w: &DWork, x: usize| -> u32 {
            let i = idx(x);
            if w.stamp[i] == e {
                w.rem[i]
            } else {
                INF
            }
        };
        while let Some(Reverse(key)) = w.heap.pop() {
            let y = (key & 0xF_FFFF) as usize;
            let cy = (key >> 20) as u32;
            let iy = idx(y);
            if w.done[iy] == e || cy != w.rem[iy] {
                continue;
            }
            w.done[iy] = e;
            // Only a place that a search step may enter has predecessors.
            if !allowed(y) {
                continue;
            }
            let p = y % g.n;
            let par = g.parity[p] as usize;
            for d in 0..6 {
                let qc = (p as isize + g.delta[par][d]) as usize;
                for l in 0..g.layers {
                    let x = l * g.n + qc;
                    if g.z[x] == NO || hexd(x) > dmax || !ru.possible(g, c, x, y) {
                        continue;
                    }
                    let ix = idx(x);
                    if w.done[ix] == e {
                        continue;
                    }
                    let nc = cy + ru.red(g, c, x, y);
                    if w.stamp[ix] != e || nc < w.rem[ix] {
                        w.stamp[ix] = e;
                        w.rem[ix] = nc;
                        w.heap.push(Reverse(((nc as u64) << 20) | x as u64));
                    }
                }
            }
        }
        let mut rp = get(w, start);
        if rp == INF {
            return None;
        }
        let mut p = start;
        while p != tgt {
            let pcell = p % g.n;
            let par = g.parity[pcell] as usize;
            let mut next = None;
            'dirs: for d in 0..6 {
                let qc = (pcell as isize + g.delta[par][d]) as usize;
                for l in (0..g.layers).rev() {
                    let q = l * g.n + qc;
                    if g.z[q] == NO || !allowed(q) || !ru.possible(g, c, p, q) {
                        continue;
                    }
                    let rq = get(w, q);
                    if rq == INF {
                        continue;
                    }
                    if ru.red(g, c, p, q) as u64 + rq as u64 == rp as u64 {
                        next = Some((q, rq));
                        break 'dirs;
                    }
                }
            }
            let (q, rq) = next.expect("a next place of the detour");
            out.push(q as u32);
            p = q;
            rp = rq;
        }
    }
    w.found += 1;
    out.extend_from_slice(&rest[ti + 1..]);
    Some(out)
}
