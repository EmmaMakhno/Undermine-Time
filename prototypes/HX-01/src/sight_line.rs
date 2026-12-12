//! Two other definitions of the sight line, task HX-23 (`docs/measurements/hex-sight-exact.md`),
//! computed line by line to compare their marks with the exact rule of `sight::compute`
//! (§10.6, question Q-GEN-074). Neither is fast; both serve as references.
//!
//! 1. **Eye to eye** (the symmetric rule proposed by the task): as `sight::compute`, but the
//!    sight line ends 1 level above the target cell's ground, at the eye of a unit standing
//!    there. The radius R0 + h is unchanged.
//! 2. **Continuous line**: the straight segment from the eye to the target's ground is tested
//!    against every cell whose hexagon it crosses, not only against the cells of `Grid::line` at
//!    their centres. Each cell is a prism with a flat top at its ground. A cell other than the
//!    observer's and the target's hides the target if the segment passes below the cell's top
//!    over some stretch of positive length inside the cell's hexagon. Stretches of length 0 (the
//!    segment touching a corner) do not count. A crossed cell outside the map hides the target,
//!    as a line cell outside the map does in `Grid::line`. This is the line of radial-sweep
//!    viewshed methods such as van Kreveld (1996); that paper was not read from this session,
//!    so whether its terrain model is exactly this one is unverified.
//!
//! The hexagon of a cell in cube coordinates (q, r, s) with q + r + s = 0 is the set of points
//! whose offsets (dq, dr, ds) from the cell's centre have |dq - dr|, |dr - ds| and |ds - dq| at
//! most 1 (Red Blob Games, "Hexagonal Grids", sections "Cube coordinates" and "Rounding"). A
//! point of the segment from the observer at parameter u in 0..1 has the cube offset u t, where
//! t is the target's offset, so each of the three conditions bounds u to an interval with whole
//! end points over a whole denominator, and every comparison stays in whole numbers.
use crate::grid::Grid;
use crate::sight::Observer;
use crate::terrain::World;
use alloc::vec;
use alloc::vec::Vec;

/// Which line `compute` follows.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Rule {
    /// The line of `sight::compute`, ending on the target's ground.
    Ground,
    /// The line of `sight::compute`, ending 1 level above the target's ground.
    EyeToEye,
    /// The continuous segment from the eye to the target's ground.
    Continuous,
}

/// True if the hex line from `a` (eye at `eye`) to `b` (end point at height `end`) is clear:
/// no cell at step i of n has ground g with g n > eye (n - i) + end i (as `sight::compute`).
pub fn discrete_clear(w: &World, a: usize, b: usize, eye: i64, end: i64) -> bool {
    w.grid.line(a, b, |c, i, n| (w.ground(c) as i64) * n <= eye * (n - i) + end * i)
}

/// A fraction p / q with q > 0.
#[derive(Clone, Copy)]
struct Frac {
    p: i64,
    q: i64,
}

fn less(a: Frac, b: Frac) -> bool {
    a.p * b.q < b.p * a.q
}

/// The interval of u in [lo, hi] with |u k - m| <= 1, intersected with [lo, hi]; None if empty.
fn slab(k: i64, m: i64, lo: Frac, hi: Frac) -> Option<(Frac, Frac)> {
    if k == 0 {
        return if m.abs() <= 1 { Some((lo, hi)) } else { None };
    }
    // u k in [m - 1, m + 1].
    let (a, b) = if k > 0 {
        (Frac { p: m - 1, q: k }, Frac { p: m + 1, q: k })
    } else {
        (Frac { p: -(m + 1), q: -k }, Frac { p: -(m - 1), q: -k })
    };
    let l = if less(lo, a) { a } else { lo };
    let h = if less(b, hi) { b } else { hi };
    if less(h, l) {
        None
    } else {
        Some((l, h))
    }
}

/// True if the continuous segment from the eye over `a` (height `eye`) to the ground of `b`
/// (height `end`) is clear (rule 2 above).
pub fn continuous_clear(w: &World, a: usize, b: usize, eye: i64, end: i64) -> bool {
    let g = &w.grid;
    let (aq, ar) = g.axial(a);
    let (bq, br) = g.axial(b);
    let (tq, tr) = ((bq - aq) as i64, (br - ar) as i64);
    let ts = -tq - tr;
    // Candidate cells: the cells of the hex line, the two end cells, and their side
    // neighbours. Every point of the segment lies within 1/2 cell width of a sample point of
    // the hex line, so a crossed hexagon has its centre within 1/2 + 1/sqrt 3 + 1/sqrt 3 < sqrt 3
    // of the centre of a line cell: it is a line cell or one of its side neighbours.
    let mut line = vec![a, b];
    g.line(a, b, |c, _, _| {
        line.push(c);
        true
    });
    let (wd, ht) = (g.width as i32, g.height as i32);
    let zero = Frac { p: 0, q: 1 };
    let one = Frac { p: 1, q: 1 };
    let mut checked: Vec<(i32, i32)> = Vec::new();
    for &c in &line {
        let (cq, cr) = g.axial(c);
        for (dq, dr) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1), (1, -1), (-1, 1)] {
            let (q, r) = (cq + dq, cr + dr);
            if (q, r) == (aq, ar) || (q, r) == (bq, br) || checked.contains(&(q, r)) {
                continue;
            }
            checked.push((q, r));
            let (mq, mr) = ((q - aq) as i64, (r - ar) as i64);
            let ms = -mq - mr;
            let iv = slab(tq - tr, mq - mr, zero, one)
                .and_then(|(l, h)| slab(tr - ts, mr - ms, l, h))
                .and_then(|(l, h)| slab(ts - tq, ms - mq, l, h));
            let (l, h) = match iv {
                Some(x) => x,
                None => continue,
            };
            if !less(l, h) {
                continue; // a stretch of length 0
            }
            // Offset coordinates of the crossed cell.
            let col = q + ((r - (r & 1)) >> 1);
            if col < 0 || r < 0 || col >= wd || r >= ht {
                return false;
            }
            let gc = w.ground((r * wd + col) as usize) as i64;
            // The segment's height at u is eye + u (end - eye); its lowest point over [l, h]
            // lies at l if end >= eye, else at h.
            let u = if end >= eye { l } else { h };
            // gc > eye + u (end - eye)  <=>  gc q > eye q + p (end - eye).
            if gc * u.q > eye * u.q + u.p * (end - eye) {
                return false;
            }
        }
    }
    true
}

/// Marks what the observers see under `rule`, with the radius of §10.6 as in
/// `sight::compute`. Returns the count of line tests made.
pub fn compute(w: &World, observers: &[Observer], players: usize, seen: &mut Vec<u8>, rule: Rule) -> u64 {
    let g = &w.grid;
    let cells = g.cells();
    *seen = vec![0; players * cells];
    let mut tests = 0u64;
    for o in observers {
        let eye = w.ground(o.cell) as i64 + 1;
        let reach = o.r0 + eye as i32;
        let (oc, or) = g.col_row(o.cell);
        let base = o.player as usize * cells;
        seen[base + o.cell] = 1;
        // A cell within R cell widths lies within 7 R / 6 + 1 rows and R + 1 columns.
        let (hr, hc) = (reach * 7 / 6 + 1, reach + 1);
        for row in (or - hr).max(0)..=(or + hr).min(g.height as i32 - 1) {
            for col in (oc - hc).max(0)..=(oc + hc).min(g.width as i32 - 1) {
                let t = row as usize * g.width + col as usize;
                if t == o.cell {
                    continue;
                }
                let tg = w.ground(t) as i64;
                let h = (eye - tg).max(0) as i32;
                if !g.within(o.cell, t, o.r0 + h) {
                    continue;
                }
                tests += 1;
                let clear = match rule {
                    Rule::Ground => discrete_clear(w, o.cell, t, eye, tg),
                    Rule::EyeToEye => discrete_clear(w, o.cell, t, eye, tg + 1),
                    Rule::Continuous => continuous_clear(w, o.cell, t, eye, tg),
                };
                if clear {
                    seen[base + t] = 1;
                }
            }
        }
    }
    tests
}

/// True if an observer at `a` with base radius `r0` sees cell `b` under `rule`.
pub fn sees(w: &World, a: usize, r0: i32, b: usize, rule: Rule) -> bool {
    let eye = w.ground(a) as i64 + 1;
    let tg = w.ground(b) as i64;
    if !w.grid.within(a, b, r0 + (eye - tg).max(0) as i32) {
        return false;
    }
    match rule {
        Rule::Ground => discrete_clear(w, a, b, eye, tg),
        Rule::EyeToEye => discrete_clear(w, a, b, eye, tg + 1),
        Rule::Continuous => continuous_clear(w, a, b, eye, tg),
    }
}

/// The cells of the hex line from `a` to `b`, without the two end cells, in order.
pub fn line_cells(g: &Grid, a: usize, b: usize) -> Vec<usize> {
    let mut v = Vec::new();
    g.line(a, b, |c, _, _| {
        v.push(c);
        true
    });
    v
}
