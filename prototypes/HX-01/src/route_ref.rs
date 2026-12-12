//! Task HX-29 (`docs/measurements/hex-tick-exact.md`, section "Third run: route rules"): the
//! reference of the route tests. Every function here works over every place of the map, with
//! the times of the steps (not reduced times), and shares no search code with
//! `alt_par::rules`; it shares only the walk graph (`lgraph.rs`), the openings and the classes.
//!
//! - `remaining`: Dijkstra's search from one target over every place, against the possible
//!   steps of a class (U-MOVE.006, U-MOVE.027(a) to (c)), with an optional filter of the search
//!   steps (U-MOVE.032).
//! - `route_d`: U-MOVE.027(d) step by step.
//! - `substitute`: U-MOVE.028 by sorting every place of the map.
//! - `order_route` and `detour_route`: the route of an order or U-MOVE.019 search, and of a
//!   detour search.
use crate::alt_par::rules::{Class, DUCK_MUL};
use crate::lgraph::{LGraph, LMAX, NO};
use alloc::collections::BinaryHeap;
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Reverse;

/// No remaining time.
pub const NONE: i64 = i64::MAX;

/// Whether the step from place `x` to place `y` is possible for class `c` (U-MOVE.006).
pub fn possible(g: &LGraph, op: &[u8], c: &Class, x: usize, y: usize) -> bool {
    g.step_ok(x, y) && (op[y] == 0 || c.pass[op[y] as usize])
}

/// Time of a possible step: halves of floor(T / 2) and T - floor(T / 2), the half in an opening
/// where the class ducks with count k multiplied by `DUCK_MUL[k]` / 2^16 and rounded to the
/// nearest whole number.
pub fn time(g: &LGraph, op: &[u8], c: &Class, x: usize, y: usize) -> i64 {
    let t = g.time(x, y);
    let first = t / 2;
    let second = t - first;
    let scale = |h: i64, place: usize| -> i64 {
        let k = if op[place] == 0 { 0 } else { c.duck[op[place] as usize] as usize };
        if k == 0 {
            h
        } else {
            (2 * h * DUCK_MUL[k] + 65536) / 131072
        }
    };
    scale(first, x) + scale(second, y)
}

/// The places of the neighbouring cells of the cell of place `x`, in the order of U-MOVE.003:
/// the cells east, west, upper right, upper left, lower right, lower left, and the places of
/// one cell in ascending level. Returns the places and their count.
pub fn neighbours(g: &LGraph, x: usize) -> ([usize; 6 * LMAX], usize) {
    let p = x % g.n;
    let par = g.parity[p] as usize;
    let mut out = [0usize; 6 * LMAX];
    let mut k = 0;
    for d in 0..6 {
        let qc = (p as isize + g.delta[par][d]) as usize;
        let mut cell = [(0i8, 0usize); LMAX];
        let mut m = 0;
        for l in 0..g.layers {
            let y = l * g.n + qc;
            if g.z[y] != NO {
                cell[m] = (g.z[y], y);
                m += 1;
            }
        }
        cell[..m].sort_unstable();
        for e in &cell[..m] {
            out[k] = e.1;
            k += 1;
        }
    }
    (out, k)
}

/// Remaining times toward target `t` over every place: `rem[x]` is the smallest time of a
/// chain of search steps from x to t (NONE if there is none). A search step from x to y is a
/// possible step for which `allow(y)` holds.
pub fn remaining(g: &LGraph, op: &[u8], c: &Class, t: usize, allow: &dyn Fn(usize) -> bool) -> Vec<i64> {
    let m = g.layers * g.n;
    let mut rem = vec![NONE; m];
    let mut heap: BinaryHeap<Reverse<(i64, usize)>> = BinaryHeap::new();
    rem[t] = 0;
    heap.push(Reverse((0, t)));
    while let Some(Reverse((d, y))) = heap.pop() {
        if d != rem[y] || !allow(y) {
            continue;
        }
        let (nb, k) = neighbours(g, y);
        for &x in &nb[..k] {
            if !possible(g, op, c, x, y) {
                continue;
            }
            let nd = d + time(g, op, c, x, y);
            if nd < rem[x] {
                rem[x] = nd;
                heap.push(Reverse((nd, x)));
            }
        }
    }
    rem
}

/// U-MOVE.027(d): the route from `s` toward `t` with the remaining times `rem`, without `s`;
/// None if `s` has no remaining time.
pub fn route_d(g: &LGraph, op: &[u8], c: &Class, s: usize, t: usize, rem: &[i64], allow: &dyn Fn(usize) -> bool) -> Option<Vec<u32>> {
    if rem[s] == NONE {
        return None;
    }
    let mut out = Vec::new();
    let mut p = s;
    while p != t {
        let (nb, k) = neighbours(g, p);
        let q = nb[..k]
            .iter()
            .copied()
            .find(|&q| allow(q) && possible(g, op, c, p, q) && rem[q] != NONE && time(g, op, c, p, q) + rem[q] == rem[p])
            .expect("a next place");
        out.push(q as u32);
        p = q;
    }
    Some(out)
}

/// Hex distance between the cells of two bordered cells.
pub fn hex(g: &LGraph, a: usize, b: usize) -> i32 {
    let (dq, dr) = (g.q[a] as i32 - g.q[b] as i32, g.r[a] as i32 - g.r[b] as i32);
    (dq.abs() + dr.abs() + (dq + dr).abs()) / 2
}

/// U-MOVE.028: among every place with the label of `s` in `labels` (a labelling of the whole
/// map, `lgraph::label_all`), the first by (hex distance of its cell to the goal cell `goal`,
/// row number, column number, level).
pub fn substitute(g: &LGraph, labels: &[u32], s: usize, goal: usize) -> Option<usize> {
    let a = labels[s];
    let mut best: Option<((i32, usize, usize, i8), usize)> = None;
    for x in 0..g.layers * g.n {
        if g.z[x] == NO || labels[x] != a {
            continue;
        }
        let p = x % g.n;
        let key = (hex(g, p, goal), p / g.pw, p % g.pw, g.z[x]);
        if best.is_none_or(|b| key < b.0) {
            best = Some((key, x));
        }
    }
    best.map(|b| b.1)
}

/// The route of an order or U-MOVE.019 search from place `s` toward the goal place `goal`
/// (U-MOVE.027, U-MOVE.028), and whether the goal lay in another area.
pub fn order_route(g: &LGraph, op: &[u8], c: &Class, labels: &[u32], s: usize, goal: usize) -> (Vec<u32>, bool) {
    let any = |_: usize| true;
    if labels[s] == labels[goal] {
        let rem = remaining(g, op, c, goal, &any);
        return (route_d(g, op, c, s, goal, &rem, &any).unwrap_or_default(), false);
    }
    let sub = substitute(g, labels, s, goal % g.n).expect("the start area holds the start");
    if sub == s {
        return (Vec::new(), true);
    }
    let rem = remaining(g, op, c, sub, &any);
    (route_d(g, op, c, s, sub, &rem, &any).unwrap_or_default(), true)
}

/// The detour search of U-MOVE.032 for a unit at place `start` with the route `rest`, D =
/// `dmax`, and `held` the places that enemy units hold. Returns the new route, or None if the
/// route keeps its places.
pub fn detour_route(g: &LGraph, op: &[u8], c: &Class, start: usize, rest: &[u32], dmax: i32, held: &[u32]) -> Option<Vec<u32>> {
    if rest.is_empty() {
        return None;
    }
    let cell = start % g.n;
    let ti = rest.iter().position(|&x| hex(g, x as usize % g.n, cell) == dmax).unwrap_or(rest.len() - 1);
    let tgt = rest[ti] as usize;
    let mut out = Vec::new();
    if tgt != start {
        let allow = |y: usize| hex(g, y % g.n, cell) <= dmax && !held.contains(&(y as u32));
        if !allow(tgt) {
            return None;
        }
        let rem = remaining(g, op, c, tgt, &allow);
        out = route_d(g, op, c, start, tgt, &rem, &allow)?;
    }
    out.extend_from_slice(&rest[ti + 1..]);
    Some(out)
}
