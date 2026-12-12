//! Route search, second version. Same rules as `path.rs` (step limit 1 level, hill factors,
//! square corner rule, weighted estimate, node limit), with four changes that every large-map
//! strategy game needs and that apply to both grids alike:
//! 1. Area numbers: every cell gets the number of the connected area of cells joined by steps,
//!    computed once per map. A search between two areas is refused at once, instead of closing
//!    `unit.route.node_max` places before it gives up.
//! 2. A border of closed cells around the map, so that no step checks the map edge.
//! 3. Neighbour index offsets precomputed per grid and row parity; the ground of each cell in
//!    one byte, closed cells holding a value no step can reach.
//! 4. The open list holds one 64-bit key per entry: estimate total above, cell below.
use crate::grid::{Grid, Shape, DIAGONAL, ONE};
use crate::terrain::World;
use alloc::collections::BinaryHeap;
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Reverse;

const CLOSED: i8 = 100;

#[derive(Clone, Copy)]
pub(crate) struct Step {
    pub(crate) delta: isize,
    pub(crate) len: i64,
    pub(crate) side1: isize,
    pub(crate) side2: isize,
}

pub struct Walk {
    pub(crate) shape: Shape,
    pub(crate) pw: usize,
    pub(crate) ground: Vec<i8>,
    pub(crate) parity: Vec<u8>,
    pub(crate) q: Vec<i16>,
    pub(crate) r: Vec<i16>,
    pub(crate) area: Vec<u32>,
    pub(crate) steps: [Vec<Step>; 2],
    cost: Vec<i64>,
    stamp: Vec<u32>,
    closed: Vec<u32>,
    epoch: u32,
    heap: BinaryHeap<Reverse<u64>>,
    pub closed_total: u64,
    pub refused: u64,
}

impl Walk {
    pub fn new(w: &World) -> Walk {
        let g: &Grid = &w.grid;
        let (pw, ph) = (g.width + 2, g.height + 2);
        let n = pw * ph;
        let mut ground = vec![CLOSED; n];
        let mut parity = vec![0u8; n];
        let mut q = vec![0i16; n];
        let mut r = vec![0i16; n];
        for c in 0..g.cells() {
            let (col, row) = g.col_row(c);
            let p = (row as usize + 1) * pw + col as usize + 1;
            ground[p] = if w.blocked[c] != 0 { CLOSED } else { w.ground(c) as i8 };
            parity[p] = (row & 1) as u8;
            let (a, b) = match g.shape {
                Shape::Square => (col, row),
                Shape::Hex => g.axial(c),
            };
            q[p] = a as i16;
            r[p] = b as i16;
        }
        let pwi = pw as isize;
        let mk = |dc: isize, dr: isize| dr * pwi + dc;
        let steps = match g.shape {
            Shape::Square => {
                let mut v = Vec::new();
                for &(dc, dr) in &[(0, -1), (1, 0), (0, 1), (-1, 0)] {
                    v.push(Step { delta: mk(dc, dr), len: ONE, side1: 0, side2: 0 });
                }
                for &(dc, dr) in &[(1, -1), (1, 1), (-1, 1), (-1, -1)] {
                    v.push(Step { delta: mk(dc, dr), len: DIAGONAL, side1: mk(dc, 0), side2: mk(0, dr) });
                }
                [v.clone(), v]
            }
            Shape::Hex => {
                let even = [(1, 0), (-1, 0), (0, -1), (-1, -1), (0, 1), (-1, 1)];
                let odd = [(1, 0), (-1, 0), (1, -1), (0, -1), (1, 1), (0, 1)];
                let f = |t: &[(isize, isize)]| t.iter().map(|&(dc, dr)| Step { delta: mk(dc, dr), len: ONE, side1: 0, side2: 0 }).collect::<Vec<_>>();
                [f(&even), f(&odd)]
            }
        };
        let mut walk = Walk {
            shape: g.shape,
            pw,
            ground,
            parity,
            q,
            r,
            area: vec![0; n],
            steps,
            cost: vec![0; n],
            stamp: vec![0; n],
            closed: vec![0; n],
            epoch: 0,
            heap: BinaryHeap::new(),
            closed_total: 0,
            refused: 0,
        };
        walk.label_areas();
        walk
    }

    /// Index in the bordered map of map cell `c`.
    pub fn index(&self, g: &Grid, c: usize) -> usize {
        let (col, row) = g.col_row(c);
        (row as usize + 1) * self.pw + col as usize + 1
    }

    pub fn bytes_per_cell() -> usize {
        1 + 1 + 2 + 2 + 4 + 8 + 4 + 4
    }

    #[inline]
    pub(crate) fn walkable(&self, a: usize, b: usize) -> bool {
        (self.ground[a] as i32 - self.ground[b] as i32).abs() <= 1
    }

    #[inline]
    pub(crate) fn can_step(&self, c: usize, s: &Step) -> Option<usize> {
        let n = (c as isize + s.delta) as usize;
        if !self.walkable(c, n) {
            return None;
        }
        if s.side1 != 0 {
            let a = (c as isize + s.side1) as usize;
            let b = (c as isize + s.side2) as usize;
            if !(self.walkable(c, a) && self.walkable(c, b)) {
                return None;
            }
        }
        Some(n)
    }

    /// Area numbers by breadth-first fill over steps in both directions; ascending cell order.
    pub fn label_areas(&mut self) {
        let mut next = 0u32;
        let mut queue: Vec<u32> = Vec::new();
        for start in 0..self.ground.len() {
            if self.ground[start] == CLOSED || self.area[start] != 0 {
                continue;
            }
            next += 1;
            self.area[start] = next;
            queue.clear();
            queue.push(start as u32);
            let mut head = 0;
            while head < queue.len() {
                let c = queue[head] as usize;
                head += 1;
                let par = self.parity[c] as usize;
                for k in 0..self.steps[par].len() {
                    let s = self.steps[par][k];
                    if let Some(n) = self.can_step(c, &s) {
                        if self.area[n] == 0 {
                            self.area[n] = next;
                            queue.push(n as u32);
                        }
                    }
                }
            }
        }
    }

    #[inline]
    pub(crate) fn estimate(&self, a: usize, tq: i32, tr: i32, weight: i64) -> i64 {
        let dq = self.q[a] as i32 - tq;
        let dr = self.r[a] as i32 - tr;
        let d = match self.shape {
            Shape::Square => {
                let (x, y) = (dq.unsigned_abs() as i64, dr.unsigned_abs() as i64);
                let (big, small) = if x > y { (x, y) } else { (y, x) };
                (big - small) * ONE + small * DIAGONAL
            }
            Shape::Hex => ((dq.abs() + dr.abs() + (dq + dr).abs()) / 2) as i64 * ONE,
        };
        d * weight / 100
    }

    /// Searches from map cell `from` to map cell `to`. Returns the route's time in fixed point,
    /// or None if no route was found within the node limit or the areas differ.
    pub fn run(&mut self, g: &Grid, from: usize, to: usize, node_max: u32, weight: i64) -> Option<i64> {
        let (s, t) = (self.index(g, from), self.index(g, to));
        if self.area[s] != self.area[t] {
            self.refused += 1;
            return None;
        }
        self.epoch += 1;
        let e = self.epoch;
        let (tq, tr) = (self.q[t] as i32, self.r[t] as i32);
        self.heap.clear();
        self.cost[s] = 0;
        self.stamp[s] = e;
        self.heap.push(Reverse(((self.estimate(s, tq, tr, weight) as u64) << 20) | s as u64));
        let mut closed = 0u32;
        while let Some(Reverse(key)) = self.heap.pop() {
            let c = (key & 0xF_FFFF) as usize;
            if self.closed[c] == e {
                continue;
            }
            self.closed[c] = e;
            closed += 1;
            if c == t {
                self.closed_total += closed as u64;
                return Some(self.cost[c]);
            }
            if closed >= node_max {
                break;
            }
            let cc = self.cost[c];
            let gc = self.ground[c];
            let par = self.parity[c] as usize;
            for k in 0..self.steps[par].len() {
                let st = self.steps[par][k];
                let n = match self.can_step(c, &st) {
                    Some(n) => n,
                    None => continue,
                };
                if self.closed[n] == e {
                    continue;
                }
                let step = match self.ground[n] - gc {
                    1 => st.len * 1618 / 1000,
                    -1 => st.len * 618 / 1000,
                    _ => st.len,
                };
                let nc = cc + step;
                if self.stamp[n] != e || nc < self.cost[n] {
                    self.stamp[n] = e;
                    self.cost[n] = nc;
                    let f = nc + self.estimate(n, tq, tr, weight);
                    self.heap.push(Reverse(((f as u64) << 20) | n as u64));
                }
            }
        }
        self.closed_total += closed as u64;
        None
    }
}
