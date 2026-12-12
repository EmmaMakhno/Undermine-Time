//! Task HX-30 (`docs/measurements/hex-tick-exact.md`, section "Fourth run: sight"): the
//! observer computation of `sight_obs.rs` (task HX-27), with the same two sets per observer
//! (§10.6; ground: Q-GEN-074, eye to eye: Q-GEN-084, recommended option 1), computed with less
//! work. `sight_obs.rs` is unchanged.
//!
//! Terms used here:
//!
//! - A **batch** is up to 8 observers whose rows have the same parity, so that they use the same
//!   line tree; a **lane** is one observer of a batch.
//! - The **window** of an observer is the 64 x 64 cells around its cell: row offsets and column
//!   offsets -31 to 32 (offset coordinates, as `sight_tree.rs`). Every cell of its line tree
//!   lies in it (asserted when the tables are built).
//! - The **bit sets** of an observer are its two sets as bits over its window: set `UNIT` holds
//!   the cells where it sees a unit (and its own cell), set `GROUND` the cells whose ground it
//!   sees (and its own cell). Row offset dr and column offset dc are bit `dc + 31` of word
//!   `dr + 31`.
//!
//! Three changes, none of which changes a set:
//!
//! 1. **Batches.** The horizon of a node is the larger of its parent's horizon and its cell's
//!    slope (`sight_tree.rs`). The tree depends only on the parity of the observer's row, so the
//!    observers of one batch follow the same nodes in the same order; `observe_batch` keeps the
//!    8 horizons of a node side by side and takes the 8 maxima together. Slope ranks lie below
//!    2^15 (asserted) and the slope of a cell outside the map is above every rank, so ranks are
//!    held as 16-bit signed numbers, which compare as the ranks do. A lane whose reach is smaller
//!    than the largest reach of its batch also computes the nodes beyond its reach; their
//!    horizons are never read for that lane (proof at `observe_batch`).
//! 2. **Bit sets.** The target pass sets bits instead of writing a list. A cell outside the map
//!    is never in a set (its need exceeds its limit), so the bit sets need no map position.
//! 3. **Differences.** `diff` compares the new bit sets of an observer with the bit sets of its
//!    last computation, moved to the new window, word by word, and gives only the cells whose
//!    counts change. A cell in both old and new set adds 1 and removes 1 from that count in the
//!    order of work of `Sim::sight`; leaving both out gives the same count after the observer.
//!
//! `observe_batch` and `diff` read only the map, the tables and the old bit sets, and write
//! only their work arrays and their outputs, so batches run as jobs on several threads.
use crate::grid::Grid;
use crate::sight_obs::B;
use crate::sight_tree::LineTrees;
use alloc::boxed::Box;
use alloc::vec;
use alloc::vec::Vec;

/// Height differences d = ground - eye lie in -D..=D (as `sight_tree.rs`).
const D: i32 = 16;
const DW: usize = (2 * D + 1) as usize;
/// Observers of a batch.
pub const LANES: usize = 8;
/// Horizon of the observer's cell, and slope of a cell outside the map: below and above every
/// rank (the values of `sight_tree.rs`, as signed 16-bit numbers).
const LOWEST: i16 = 0;
const OUTSIDE: i16 = i16::MAX;
/// Rows of the window, and the offset of the observer's row and column in it.
pub const ROWS: usize = 64;
pub const MID: i32 = 31;
/// The two bit sets.
pub const UNIT: usize = 0;
pub const GROUND: usize = 1;
/// The bit sets of one observer.
pub type Bits = [[u64; ROWS]; 2];
/// Bits of a difference entry (`diff`): the observer's unit count, or ground count, of the cell
/// rises or falls by 1. Cell numbers lie below 2^28.
pub const ADD_UNIT: u32 = 1 << 28;
pub const SUB_UNIT: u32 = 1 << 29;
pub const ADD_GROUND: u32 = 1 << 30;
pub const SUB_GROUND: u32 = 1 << 31;
pub const CELL: u32 = ADD_UNIT - 1;

/// A cell of the tree as the target pass reads it: its index, the parent of its target node
/// plus 1 (`Tree::ctpar1`), its need, and its word and bit in the window.
#[derive(Clone, Copy, Debug)]
struct Target {
    j: u16,
    tpar1: u16,
    need: u8,
    word: u8,
    bit: u8,
}

/// Tables of both row parities for one map width.
pub struct KeepTables {
    pub r_max: i32,
    /// Per parity: per node, cell index and parent shifted by 1 in one word (as `sight_obs`).
    node: [Vec<u32>; 2],
    /// Per parity: rank-table row `depth * DW` of each cell, and its index offset on the map.
    crow: [Vec<u16>; 2],
    delta: [Vec<i32>; 2],
    /// Per parity and reach R: the cells of the tree within reach R that are the target of a
    /// line (only these can be in a set).
    targets: [Vec<Vec<Target>>; 2],
    /// The largest column offset of a cell of the trees: an observer whose column changes by at
    /// most `31 - col_max` keeps every old cell inside its new window.
    pub col_max: i32,
    /// For each reach R: the largest row offset of a target cell within reach R (both
    /// parities). The bit sets of a computation with reach R use only the words
    /// `31 - span[R]..=31 + span[R]`; the other words are not cleared and are never read.
    pub span: Vec<i32>,
    /// The rank table of `LineTrees` as signed numbers in 2,048 entries, so that an index masked
    /// to 11 bits needs no check. Every index of the computation lies below the length of the
    /// table of `LineTrees` (at most 2,048, asserted), where the two tables are equal.
    rank: Box<[i16; 2048]>,
    /// For each reach R: the largest hex distance of a cell that a computation with reach R
    /// reads (over both parities), as `ObsTables::max_depth`.
    pub max_depth: Vec<i32>,
}

/// Work arrays of one thread, 65,536 entries each so that a 16-bit index needs no check.
pub struct KeepWork {
    hor: Box<[[i16; LANES]; 1 << 16]>,
    /// Per cell and lane: the slope rank of the cell's ground, and of the eye of a unit standing
    /// on it (1 level above the ground), and the ground.
    slope: Box<[[i16; LANES]; 1 << 16]>,
    eslope: Box<[[i16; LANES]; 1 << 16]>,
    ground: Box<[[u8; LANES]; 1 << 16]>,
}

fn big<T: Copy + Default>() -> Box<[T; 1 << 16]> {
    match vec![T::default(); 1 << 16].into_boxed_slice().try_into() {
        Ok(b) => b,
        Err(_) => unreachable!(),
    }
}

impl KeepWork {
    pub fn new() -> KeepWork {
        KeepWork { hor: big(), slope: big(), eslope: big(), ground: big() }
    }
}

impl Default for KeepWork {
    fn default() -> KeepWork {
        KeepWork::new()
    }
}

/// One observer of a batch: its cell, base radius and reach (from `KeepTables::reach`).
#[derive(Clone, Copy, Debug)]
pub struct Lane {
    pub cell: usize,
    pub r0: i32,
    pub reach: i32,
}

/// Sets the bit of the cell at offset (dc, dr) in set `s`.
#[inline]
pub fn set_bit(b: &mut Bits, s: usize, dc: i32, dr: i32) {
    b[s][(dr + MID) as usize] |= 1u64 << (dc + MID);
}

impl KeepTables {
    pub fn new(lt: &LineTrees, width: usize) -> KeepTables {
        assert!(lt.rank.iter().all(|&r| (r as i32) < OUTSIDE as i32), "every rank fits a signed 16-bit number");
        let mut node: [Vec<u32>; 2] = [Vec::new(), Vec::new()];
        let mut crow: [Vec<u16>; 2] = [Vec::new(), Vec::new()];
        let mut delta: [Vec<i32>; 2] = [Vec::new(), Vec::new()];
        let mut targets: [Vec<Vec<Target>>; 2] = [Vec::new(), Vec::new()];
        let mut max_depth = vec![0i32; lt.r_max as usize + 1];
        let mut col_max = 0i32;
        for (ti, t) in lt.trees.iter().enumerate() {
            node[ti] = t.cid.iter().zip(t.parent.iter()).map(|(&c, &p)| c as u32 | (if p == u32::MAX { 0 } else { p + 1 }) << 16).collect();
            crow[ti] = t.cdepth.iter().map(|&d| d as u16 * DW as u16).collect();
            delta[ti] = t.cdcol.iter().zip(t.cdrow.iter()).map(|(&c, &r)| r as i32 * width as i32 + c as i32).collect();
            for j in 0..t.cdcol.len() {
                let (dc, dr) = (t.cdcol[j] as i32, t.cdrow[j] as i32);
                assert!((-MID..=MID).contains(&dc) && (-MID..=MID).contains(&dr), "every cell of the trees lies in the window");
                col_max = col_max.max(dc.abs());
            }
            for r in 0..=lt.r_max as usize {
                let nc = t.cupto[r] as usize;
                let m = t.cdepth[..nc].iter().map(|&d| d as i32).max().unwrap_or(0);
                max_depth[r] = max_depth[r].max(m);
                // A cell that is the target of no line has need 255 and is never in a set.
                let o: Vec<Target> = (0..nc)
                    .filter(|&j| t.cneed[j] != u8::MAX)
                    .map(|j| Target {
                        j: j as u16,
                        tpar1: t.ctpar1[j],
                        need: t.cneed[j],
                        word: (t.cdrow[j] as i32 + MID) as u8,
                        bit: (t.cdcol[j] as i32 + MID) as u8,
                    })
                    .collect();
                targets[ti].push(o);
            }
        }
        assert!(col_max < MID, "an observer that steps to a neighbouring cell keeps its old cells in the new window");
        let mut span = vec![0i32; lt.r_max as usize + 1];
        for tv in &targets {
            for (r, v) in tv.iter().enumerate() {
                for x in v {
                    span[r] = span[r].max((x.word as i32 - MID).abs());
                }
            }
        }
        assert!(lt.rank.len() <= 2048, "the rank table fits 2,048 entries");
        let mut rank: Box<[i16; 2048]> = Box::new([0; 2048]);
        for (k, &r) in lt.rank.iter().enumerate() {
            rank[k] = r as i16;
        }
        KeepTables { r_max: lt.r_max, node, crow, delta, targets, col_max, span, rank, max_depth }
    }

    /// The reach of the observer at `cell` with base radius `r0`: the reach of
    /// `ObsTables::observe` (option REACH of `sight_tree::compute`).
    pub fn reach(&self, g: &Grid, surface: &[u8], low: &[i32], bw: i32, cell: usize, r0: i32) -> i32 {
        let (wd, ht) = (g.width as i32, g.height as i32);
        let eye = surface[cell] as i32 + 1;
        let (oc, or) = g.col_row(cell);
        let mut r = (r0 + eye).min(self.r_max);
        loop {
            let (hr, hc) = (r * 7 / 6 + 1, r + 1);
            let mut lowest = i32::MAX;
            for by in ((or - hr).max(0) / B)..=((or + hr).min(ht - 1) / B) {
                for bx in ((oc - hc).max(0) / B)..=((oc + hc).min(wd - 1) / B) {
                    lowest = lowest.min(low[(by * bw + bx) as usize]);
                }
            }
            let next = r.min(r0 + (eye - lowest).max(0));
            if next == r {
                return r;
            }
            r = next;
        }
    }

    /// Computes up to 8 observers whose rows have the same parity. For lane l, `outs[l]`
    /// receives the bit sets of the observer: the sets of `ObsTables::observe` for the same
    /// observer (set `UNIT`: every cell of its output; set `GROUND`: the cells marked `GROUND`).
    ///
    /// Proof that the extra nodes of a lane change nothing: a lane with reach R reads, in the
    /// target pass, the horizon of the parent of the target node of a cell j only if j lies
    /// within reach R and its need is at most its limit R0 + h, which is at most R. That target
    /// node then lies within `upto[R]`, and so does its parent and every node on its path (a
    /// parent's least need is at most its child's). The horizon of such a node depends only on
    /// the slopes of the cells of its path, all within reach R, which pass 1 writes for this
    /// lane. Slopes of cells beyond reach R hold values of earlier batches; they reach only
    /// nodes beyond `upto[R]`, whose horizons the lane does not read.
    pub fn observe_batch(&self, lt: &LineTrees, g: &Grid, surface: &[u8], lanes: &[Lane], wk: &mut KeepWork, outs: &mut [Box<Bits>]) {
        let n = lanes.len();
        assert!((1..=LANES).contains(&n) && outs.len() == n);
        let (wd, ht) = (g.width as i32, g.height as i32);
        let ti = (g.col_row(lanes[0].cell).1 & 1) as usize;
        let tree = &lt.trees[ti];
        let rank: &[i16; 2048] = &self.rank;
        let mut reach_max = 0i32;
        // Per lane: eye, base radius and reach; a lane beyond `n` has reach -1, so that no
        // target passes its test.
        let mut eye = [0i16; LANES];
        let mut r0 = [0i16; LANES];
        let mut rch = [-1i16; LANES];
        // A lane beyond `n` reads stale values in passes 2 and 3; its reach -1 fails every test.
        // Pass 1, per lane: ground and the two slope ranks of every cell within its reach.
        for (l, ln) in lanes.iter().enumerate() {
            let cell = ln.cell;
            let (oc, or) = g.col_row(cell);
            assert_eq!((or & 1) as usize, ti, "one parity per batch");
            let reach = ln.reach;
            reach_max = reach_max.max(reach);
            let nc = tree.cupto[reach as usize] as usize;
            let e = surface[cell] as i32 + 1;
            (eye[l], r0[l], rch[l]) = (e as i16, ln.r0 as i16, reach as i16);
            let off = (D - e) as usize;
            let crow = &self.crow[ti][..nc];
            let d = &self.delta[ti][..nc];
            let margin = reach * 6 / 5 + 2;
            let inside = oc >= margin && or >= margin && oc + margin < wd && or + margin < ht;
            let slope = &mut wk.slope[..nc];
            let eslope = &mut wk.eslope[..nc];
            let ground = &mut wk.ground[..nc];
            if inside {
                let oi = cell as i32;
                for ((((sl, se), gr), &dj), &rw) in slope.iter_mut().zip(eslope.iter_mut()).zip(ground.iter_mut()).zip(d.iter()).zip(crow.iter()) {
                    let gc = surface[(oi + dj) as usize];
                    let x = off + rw as usize + gc as usize;
                    gr[l] = gc;
                    sl[l] = rank[x & 2047];
                    se[l] = rank[(x + 1) & 2047];
                }
            } else {
                for j in 0..nc {
                    let (cc, cr) = (oc + tree.cdcol[j] as i32, or + tree.cdrow[j] as i32);
                    if cc < 0 || cr < 0 || cc >= wd || cr >= ht {
                        ground[j][l] = 16;
                        slope[j][l] = OUTSIDE;
                        eslope[j][l] = OUTSIDE;
                    } else {
                        let gc = surface[(cr * wd + cc) as usize];
                        let x = off + crow[j] as usize + gc as usize;
                        ground[j][l] = gc;
                        slope[j][l] = rank[x & 2047];
                        eslope[j][l] = rank[(x + 1) & 2047];
                    }
                }
            }
        }
        // Pass 2: the horizons of all lanes, node by node.
        let ne_max = tree.upto[reach_max as usize] as usize;
        {
            let slope: &[[i16; LANES]; 1 << 16] = &wk.slope;
            let hor: &mut [[i16; LANES]; 1 << 16] = &mut wk.hor;
            hor[0] = [LOWEST; LANES];
            for (k, &pc) in self.node[ti][..ne_max].iter().enumerate() {
                let s = slope[(pc & 0xffff) as usize];
                let hp = hor[(pc >> 16) as usize];
                let mut h = [0i16; LANES];
                for x in 0..LANES {
                    h[x] = if s[x] > hp[x] { s[x] } else { hp[x] };
                }
                hor[(k + 1) & 0xffff] = h;
            }
        }
        // Pass 3: the bit sets of all lanes, target by target. For lane l, a target cell j is
        // tested by `ObsTables::observe` if j lies within the lane's reach R, which for a target
        // cell holds exactly when its need is at most R (asserted in `new`); the test there
        // passes if the need is at most the limit R0 + max(0, eye - ground) of a ground below 16
        // (a cell outside the map has ground 16 and limit -1), and the eye of a unit on the cell
        // is not below the horizon; the ground is seen if its slope is not below the horizon.
        for (l, out) in outs.iter_mut().enumerate() {
            let sp = self.span[lanes[l].reach as usize];
            for s in 0..2 {
                for w in (MID - sp) as usize..=(MID + sp) as usize {
                    out[s][w] = 0;
                }
            }
            set_bit(out, UNIT, 0, 0);
            set_bit(out, GROUND, 0, 0);
        }
        let slope: &[[i16; LANES]; 1 << 16] = &wk.slope;
        let eslope: &[[i16; LANES]; 1 << 16] = &wk.eslope;
        let hor: &[[i16; LANES]; 1 << 16] = &wk.hor;
        let ground: &[[u8; LANES]; 1 << 16] = &wk.ground;
        for t in &self.targets[ti][reach_max as usize] {
            let j = t.j as usize;
            let need = t.need as i16;
            let gr = ground[j];
            let (sl, se, hp) = (slope[j], eslope[j], hor[t.tpar1 as usize]);
            let (mut mu, mg) = lane_masks(&Pass3 { ground: gr, slope: sl, eslope: se, hor: hp, need, eye, r0, reach: rch });
            if mu == 0 {
                continue;
            }
            let w = (t.word & 63) as usize;
            let b = 1u64 << (t.bit & 63);
            while mu != 0 {
                let l = mu.trailing_zeros() as usize;
                let out: &mut Bits = &mut outs[l];
                out[UNIT][w] |= b;
                if mg & (1 << l) != 0 {
                    out[GROUND][w] |= b;
                }
                mu &= mu - 1;
            }
        }
    }
}

/// The values of one target cell for the 8 lanes of a batch, as the target pass reads them.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pass3 {
    pub ground: [u8; LANES],
    pub slope: [i16; LANES],
    pub eslope: [i16; LANES],
    pub hor: [i16; LANES],
    pub need: i16,
    pub eye: [i16; LANES],
    pub r0: [i16; LANES],
    pub reach: [i16; LANES],
}

/// The test of the target pass for the 8 lanes: bit l of the first result is set if lane l
/// sees a unit on the cell, bit l of the second if it also sees the cell's ground. A lane sees a
/// unit if the ground lies below 16, the need is at most the lane's limit
/// R0 + max(0, eye - ground) and at most its reach, and the eye slope is not below the horizon;
/// it sees the ground if in addition the ground slope is not below the horizon. This portable
/// version is the definition; `lane_masks` gives the same bits (test
/// `tests/tick_sight.rs::lane_masks_equal_portable`).
pub fn lane_masks_portable(p: &Pass3) -> (u32, u32) {
    let (mut mu, mut mg) = (0u32, 0u32);
    for l in 0..LANES {
        let gl = p.ground[l] as i16;
        let lim = p.r0[l] + if p.eye[l] > gl { p.eye[l] - gl } else { 0 };
        let ok = gl < 16 && p.need <= lim && p.need <= p.reach[l] && p.eslope[l] >= p.hor[l];
        mu |= (ok as u32) << l;
        mg |= ((ok && p.slope[l] >= p.hor[l]) as u32) << l;
    }
    (mu, mg)
}

/// `lane_masks_portable` with the 128-bit instructions of SSE2, which every x86-64 processor has
/// (16-bit lanes; comparisons of signed numbers as in the portable version).
#[cfg(target_arch = "x86_64")]
#[inline]
pub fn lane_masks(p: &Pass3) -> (u32, u32) {
    use core::arch::x86_64::*;
    // SAFETY: SSE2 is part of the x86-64 base instruction set; every load reads 8 or 16 bytes
    // of an array of that size.
    unsafe {
        let zero = _mm_setzero_si128();
        let ld = |a: &[i16; LANES]| _mm_loadu_si128(a.as_ptr() as *const __m128i);
        let g = _mm_unpacklo_epi8(_mm_loadl_epi64(p.ground.as_ptr() as *const __m128i), zero);
        let lim = _mm_add_epi16(ld(&p.r0), _mm_max_epi16(_mm_sub_epi16(ld(&p.eye), g), zero));
        let need = _mm_set1_epi16(p.need);
        let hor = ld(&p.hor);
        let below = _mm_cmplt_epi16(g, _mm_set1_epi16(16));
        let bad = _mm_or_si128(_mm_or_si128(_mm_cmpgt_epi16(need, lim), _mm_cmpgt_epi16(need, ld(&p.reach))), _mm_cmpgt_epi16(hor, ld(&p.eslope)));
        let ok = _mm_andnot_si128(bad, below);
        let gok = _mm_andnot_si128(_mm_cmpgt_epi16(hor, ld(&p.slope)), ok);
        let m = _mm_movemask_epi8(_mm_packs_epi16(ok, gok)) as u32;
        (m & 0xff, m >> 8)
    }
}

/// On other processors, the portable version.
#[cfg(not(target_arch = "x86_64"))]
#[inline]
pub fn lane_masks(p: &Pass3) -> (u32, u32) {
    lane_masks_portable(p)
}

/// Pushes one entry per set bit of `x` with `flags`; bit b stands for cell `base + b`.
#[inline]
fn push_bits(mut x: u64, base: i64, flags: u32, out: &mut Vec<u32>) {
    while x != 0 {
        let b = x.trailing_zeros() as i64;
        out.push((base + b) as u32 | flags);
        x &= x - 1;
    }
}

/// The differences between the old bit sets of an observer, computed at cell `old_cell` with
/// row span `old_span` (`KeepTables::span` of its reach), and its new bit sets, computed at cell
/// `new_cell` with row span `new_span`, on a map `width` cells wide: one entry per cell and count
/// that changes, with the bits `ADD_UNIT`, `SUB_UNIT`, `ADD_GROUND` and `SUB_GROUND`. Words
/// outside a span are taken as empty. If the column changed by at most `31 - col_max` and the
/// row by at most 31, the old sets are moved to the new window and compared word by word: a
/// cell gets at most one entry per count, so the order of the entries does not matter.
/// Otherwise every new cell is added and then every old cell removed, the order of work of
/// `Sim::sight`.
#[allow(clippy::too_many_arguments)]
pub fn diff(old: &Bits, old_cell: usize, old_span: i32, new: &Bits, new_cell: usize, new_span: i32, width: usize, col_max: i32, out: &mut Vec<u32>) {
    let w = width as i64;
    let (oc0, or0) = ((old_cell % width) as i64, (old_cell / width) as i64);
    let (oc1, or1) = ((new_cell % width) as i64, (new_cell / width) as i64);
    let shift = oc0 - oc1;
    let drow = or1 - or0;
    let m = MID as i64;
    let (os, ns) = (old_span as i64, new_span as i64);
    // Cell number of bit 0 of word k of a window centred at (c, r).
    let base = |c: i64, r: i64, k: i64| (r - m + k) * w + c - m;
    if shift.abs() <= (MID - col_max) as i64 && drow.abs() <= m {
        // New words m - ns..=m + ns, and old words m - os..=m + os, which are new words
        // m - os - drow..=m + os - drow.
        let lo = (m - ns).min(m - os - drow);
        let hi = (m + ns).max(m + os - drow);
        for kn in lo..=hi {
            let ko = kn + drow;
            for s in 0..2 {
                let nw = if (kn - m).abs() <= ns { new[s][kn as usize] } else { 0 };
                let ow = if (ko - m).abs() <= os {
                    let x = old[s][ko as usize];
                    if shift >= 0 {
                        x << shift
                    } else {
                        x >> -shift
                    }
                } else {
                    0
                };
                if nw == ow {
                    continue;
                }
                let b = base(oc1, or1, kn);
                let (add, sub) = if s == UNIT { (ADD_UNIT, SUB_UNIT) } else { (ADD_GROUND, SUB_GROUND) };
                push_bits(nw & !ow, b, add, out);
                push_bits(ow & !nw, b, sub, out);
            }
        }
    } else {
        for s in 0..2 {
            let add = if s == UNIT { ADD_UNIT } else { ADD_GROUND };
            for k in m - ns..=m + ns {
                push_bits(new[s][k as usize], base(oc1, or1, k), add, out);
            }
        }
        for s in 0..2 {
            let sub = if s == UNIT { SUB_UNIT } else { SUB_GROUND };
            for k in m - os..=m + os {
                push_bits(old[s][k as usize], base(oc0, or0, k), sub, out);
            }
        }
    }
}
