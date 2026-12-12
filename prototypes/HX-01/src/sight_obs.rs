//! Task HX-27 (`docs/measurements/hex-tick-exact.md`): the exact line tree of `sight_tree.rs`
//! (task HX-23) for one observer at a time, with two results per computation:
//!
//! - the cells whose ground the observer sees: the line from its eye to the cell's ground, the
//!   rule of `sight::compute` (§10.6, Q-GEN-074 option 2), as `LineTrees::compute`;
//! - the cells where it sees a unit: the line from its eye to the eye of a unit standing there,
//!   1 level above the cell's ground (Q-GEN-084, recommended option 1), as
//!   `LineTrees::compute_with` with the option `EYE`.
//!
//! Both use the radius R0 + h of §10.6 and the same horizons. A target point 1 level higher has
//! a slope at least as large, so every cell of the first set is in the second. `observe` writes
//! each cell of the second set once, with `GROUND` set if it is also in the first.
//!
//! The tables are built from the public fields of `LineTrees`, so `sight_tree.rs` is unchanged.
//! `observe` reads only the ground of the cells and the lowest ground of the blocks, and writes
//! only its work arrays and its output, so jobs on several threads, each with its own `ObsWork`,
//! may compute different observers at once.
use crate::grid::Grid;
use crate::sight_tree::LineTrees;
use alloc::boxed::Box;
use alloc::vec;
use alloc::vec::Vec;

/// Height differences d = ground - eye lie in -D..=D (as `sight_tree.rs`).
const D: i32 = 16;
const DW: usize = (2 * D + 1) as usize;
/// Horizon of the observer's cell, and slope of a cell outside the map (as `sight_tree.rs`).
const LOWEST: u16 = 0;
const OUTSIDE: u16 = u16::MAX;
/// Side of the blocks of the lowest ground.
pub const B: i32 = 16;
/// Bit of an output entry: the observer also sees the cell's ground.
pub const GROUND: u32 = 1 << 31;

/// Tables of both row parities for one map width.
pub struct ObsTables {
    pub r_max: i32,
    /// Per parity: per node, cell index and parent shifted by 1 in one word (as `compute`).
    node: [Vec<u32>; 2],
    /// Per parity: rank-table row `depth * DW` of each cell, and its index offset on the map.
    crow: [Vec<u16>; 2],
    delta: [Vec<i32>; 2],
    /// For each reach R: the largest hex distance of a cell that a computation with reach R
    /// reads (over both parities).
    pub max_depth: Vec<i32>,
}

/// Work arrays of one thread, 65,536 entries each so that a 16-bit index needs no check.
pub struct ObsWork {
    hor: Box<[u16; 1 << 16]>,
    slope: Box<[u16; 1 << 16]>,
    ground: Box<[u8; 1 << 16]>,
}

fn big<T: Copy + Default>() -> Box<[T; 1 << 16]> {
    match vec![T::default(); 1 << 16].into_boxed_slice().try_into() {
        Ok(b) => b,
        Err(_) => unreachable!(),
    }
}

impl ObsWork {
    pub fn new() -> ObsWork {
        ObsWork { hor: big(), slope: big(), ground: big() }
    }
}

impl Default for ObsWork {
    fn default() -> ObsWork {
        ObsWork::new()
    }
}

impl ObsTables {
    pub fn new(lt: &LineTrees, width: usize) -> ObsTables {
        let mut node: [Vec<u32>; 2] = [Vec::new(), Vec::new()];
        let mut crow: [Vec<u16>; 2] = [Vec::new(), Vec::new()];
        let mut delta: [Vec<i32>; 2] = [Vec::new(), Vec::new()];
        let mut max_depth = vec![0i32; lt.r_max as usize + 1];
        for (ti, t) in lt.trees.iter().enumerate() {
            node[ti] = t.cid.iter().zip(t.parent.iter()).map(|(&c, &p)| c as u32 | (if p == u32::MAX { 0 } else { p + 1 }) << 16).collect();
            crow[ti] = t.cdepth.iter().map(|&d| d as u16 * DW as u16).collect();
            delta[ti] = t.cdcol.iter().zip(t.cdrow.iter()).map(|(&c, &r)| r as i32 * width as i32 + c as i32).collect();
            for r in 0..=lt.r_max as usize {
                let nc = t.cupto[r] as usize;
                let m = t.cdepth[..nc].iter().map(|&d| d as i32).max().unwrap_or(0);
                max_depth[r] = max_depth[r].max(m);
            }
        }
        ObsTables { r_max: lt.r_max, node, crow, delta, max_depth }
    }

    /// Computes the observer at `cell` with base radius `r0`: pushes to `out` its own cell and
    /// every cell where it sees a unit, each once, with `GROUND` if it also sees the cell's
    /// ground. `surface` is the ground of every cell and `low` the lowest ground of every block
    /// of B x B cells, `bw` blocks per row. Returns the reach: no cell beyond it lies within the
    /// observer's radius, and the computation read only cells within `max_depth[reach]` steps.
    #[allow(clippy::too_many_arguments)]
    pub fn observe(&self, lt: &LineTrees, g: &Grid, surface: &[u8], low: &[i32], bw: i32, cell: usize, r0: i32, wk: &mut ObsWork, out: &mut Vec<u32>) -> i32 {
        let (wd, ht) = (g.width as i32, g.height as i32);
        let eye = surface[cell] as i32 + 1;
        let (oc, or) = g.col_row(cell);
        // The reach of `sight_tree::compute` (option REACH).
        let reach = {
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
                    break r;
                }
                r = next;
            }
        };
        let ti = (or & 1) as usize;
        let tree = &lt.trees[ti];
        let ne = tree.upto[reach as usize] as usize;
        let nc = tree.cupto[reach as usize] as usize;
        out.push(cell as u32 | GROUND);
        let rank = &lt.rank[(D - eye) as usize..];
        let mut lim = [-1i32; 32];
        for (gg, l) in lim.iter_mut().enumerate().take(16) {
            *l = r0 + (eye - gg as i32).max(0);
        }
        let crow = &self.crow[ti][..nc];
        let d = &self.delta[ti][..nc];
        let oi = cell as i32;
        let margin = reach * 6 / 5 + 2;
        let inside = oc >= margin && or >= margin && oc + margin < wd && or + margin < ht;
        {
            let slope = &mut wk.slope[..nc];
            let ground = &mut wk.ground[..nc];
            if inside {
                for (((sl, gr), &dj), &rw) in slope.iter_mut().zip(ground.iter_mut()).zip(d.iter()).zip(crow.iter()) {
                    let gc = surface[(oi + dj) as usize];
                    *gr = gc;
                    *sl = rank[rw as usize + gc as usize];
                }
            } else {
                for j in 0..nc {
                    let (cc, cr) = (oc + tree.cdcol[j] as i32, or + tree.cdrow[j] as i32);
                    if cc < 0 || cr < 0 || cc >= wd || cr >= ht {
                        ground[j] = 16;
                        slope[j] = OUTSIDE;
                    } else {
                        let gc = surface[(cr * wd + cc) as usize];
                        ground[j] = gc;
                        slope[j] = rank[crow[j] as usize + gc as usize];
                    }
                }
            }
        }
        let slope: &[u16; 1 << 16] = &wk.slope;
        let hor: &mut [u16; 1 << 16] = &mut wk.hor;
        hor[0] = LOWEST;
        for (k, &pc) in self.node[ti][..ne].iter().enumerate() {
            let s = slope[(pc & 0xffff) as usize];
            let hp = hor[(pc >> 16) as usize];
            hor[(k + 1) & 0xffff] = if s > hp { s } else { hp };
        }
        let ground = &wk.ground[..nc];
        let cneed = &tree.cneed[..nc];
        let ctpar1 = &tree.ctpar1[..nc];
        for j in 0..nc {
            let gj = ground[j] as usize;
            if cneed[j] as i32 > lim[gj & 31] {
                continue;
            }
            let hp = hor[ctpar1[j] as usize];
            // The eye of a unit standing on the cell, 1 level above its ground.
            if rank[crow[j] as usize + gj + 1] < hp {
                continue;
            }
            let c = if inside {
                (oi + d[j]) as u32
            } else {
                ((or + tree.cdrow[j] as i32) * wd + oc + tree.cdcol[j] as i32) as u32
            };
            let gbit = if slope[j & 0xffff] >= hp { GROUND } else { 0 };
            out.push(c | gbit);
        }
        reach
    }
}
