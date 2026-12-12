//! Walk graph of positions in layers (task HX-25). A position is a place where a unit can
//! stand: a cell and a level index whose cube is open and whose cube below is solid (GDD §3.1,
//! §3.2). The surface of a cell is its highest such place; a tunnel floor under the surface is
//! another (§6.1). Layer 0 of a cell is its highest position, layer 1 the next below, and so
//! on, so a map without tunnels has one layer and equals the walk map of `path2.rs` (`Walk`).
//!
//! Rules of a step (U-MOVE.027, §10.5): a step joins positions of two side neighbours whose
//! floors differ by at most one level, and the room of both positions holds the higher floor
//! (the room of a position is the run of open cubes from its floor up to the first solid cube;
//! open sky above the surface). A step up costs `UP`, a step down `DOWN`, a flat step `ONE`
//! (the hill factors of `path2.rs`).
//!
//! **Symmetric times.** A step up costs exactly one flat step more than the same step down
//! (UP - DOWN = ONE). So the time of every route from a to b equals its symmetric time plus
//! HALF x (floor of b - floor of a), where the symmetric time of a step is ONE on flat ground
//! and S1 = (UP + DOWN) / 2 for a step up or down, the same in both directions, and HALF = ONE
//! / 2. The term HALF x (floor of b - floor of a) is the same for every route between a and b,
//! so a fastest route by symmetric time is a fastest route by time, and every search of this
//! task runs on symmetric times: an undirected graph with two step times.
use crate::crp::{DOWN, UP};
use crate::grid::{Grid, Shape, ONE};
use crate::terrain::World;
use alloc::collections::BinaryHeap;
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Reverse;

/// Floor value of a missing position.
pub const NO: i8 = 100;
/// Top of the room of a surface position: open sky.
pub const SKY: i8 = 127;
/// Symmetric time of a step up or down one level.
pub const S1: u32 = ((UP + DOWN) / 2) as u32;
/// Half the time of a flat step: the factor of the floor difference.
pub const HALF: i64 = ONE / 2;
const _: () = assert!((UP + DOWN) % 2 == 0);
const _: () = assert!(UP - DOWN == ONE);
/// Most layers this prototype builds (surface and two tunnel depths).
pub const LMAX: usize = 3;

/// Hex side neighbours in the order of `path2.rs` (east, west, north-east, north-west,
/// south-east, south-west), as (column, row) offsets for even and odd rows.
pub const HEX: [[(i32, i32); 6]; 2] = [
    [(1, 0), (-1, 0), (0, -1), (-1, -1), (0, 1), (-1, 1)],
    [(1, 0), (-1, 0), (1, -1), (0, -1), (1, 1), (0, 1)],
];
/// The opposite direction of each direction.
pub const OPP: [u8; 6] = [1, 0, 5, 4, 3, 2];

/// The walk graph. Node number of a position: layer x `n` + bordered cell. The map has a border
/// of one cell without positions, so no step checks the map edge.
pub struct LGraph {
    pub width: usize,
    pub height: usize,
    /// Width of the bordered map.
    pub pw: usize,
    /// Cells of the bordered map.
    pub n: usize,
    pub layers: usize,
    /// Floor level index of each position, NO if the position does not exist.
    pub z: Vec<i8>,
    /// Level index of the first solid cube above the floor, SKY for the surface.
    pub head: Vec<i8>,
    /// Row parity of each bordered cell.
    pub parity: Vec<u8>,
    /// Axial coordinates of each bordered cell.
    pub q: Vec<i16>,
    pub r: Vec<i16>,
    /// Index offset of each direction, for even and odd rows.
    pub delta: [[isize; 6]; 2],
}

impl LGraph {
    /// Builds the positions of `w`. A cell with a wall or building on its surface (`blocked`)
    /// has no surface position; the positions under it stay.
    pub fn new(w: &World) -> LGraph {
        let g: &Grid = &w.grid;
        assert!(g.shape == Shape::Hex, "task HX-25 builds hex cells only");
        let (pw, ph) = (g.width + 2, g.height + 2);
        let n = pw * ph;
        // Runs of open cubes per cell, from the top down.
        let mut runs: Vec<Vec<(i8, i8)>> = Vec::with_capacity(g.cells());
        let mut layers = 1;
        for c in 0..g.cells() {
            let open = w.open(c);
            let mut v = Vec::new();
            let mut k = w.levels as i32 - 1;
            while k >= 0 {
                if open & (1 << k) == 0 {
                    k -= 1;
                    continue;
                }
                let hi = k;
                while k >= 0 && open & (1 << k) != 0 {
                    k -= 1;
                }
                let lo = k + 1;
                // A floor needs a solid cube below it.
                if lo >= 1 {
                    let head = if hi == w.levels as i32 - 1 { SKY } else { (hi + 1) as i8 };
                    let surface = head == SKY;
                    if !(surface && w.blocked[c] != 0) {
                        v.push((lo as i8, head));
                    }
                }
            }
            layers = layers.max(v.len());
            runs.push(v);
        }
        assert!(layers <= LMAX);
        let mut z = vec![NO; layers * n];
        let mut head = vec![NO; layers * n];
        let mut parity = vec![0u8; n];
        let mut q = vec![0i16; n];
        let mut r = vec![0i16; n];
        for c in 0..g.cells() {
            let (col, row) = g.col_row(c);
            let p = (row as usize + 1) * pw + col as usize + 1;
            parity[p] = (row & 1) as u8;
            let (a, b) = g.axial(c);
            q[p] = a as i16;
            r[p] = b as i16;
            for (l, &(lo, hd)) in runs[c].iter().enumerate() {
                z[l * n + p] = lo;
                head[l * n + p] = hd;
            }
        }
        let pwi = pw as isize;
        let mut delta = [[0isize; 6]; 2];
        for par in 0..2 {
            for d in 0..6 {
                let (dc, dr) = HEX[par][d];
                delta[par][d] = dr as isize * pwi + dc as isize;
            }
        }
        LGraph { width: g.width, height: g.height, pw, n, layers, z, head, parity, q, r, delta }
    }

    /// Bordered cell of map cell `c`.
    #[inline]
    pub fn bcell(&self, c: usize) -> usize {
        (c / self.width + 1) * self.pw + c % self.width + 1
    }

    /// Node of the surface position of map cell `c` (layer 0).
    #[inline]
    pub fn surface(&self, c: usize) -> usize {
        self.bcell(c)
    }

    #[inline]
    pub fn cell(&self, x: usize) -> usize {
        x % self.n
    }

    /// Whether a step joins positions `a` and `b` of two side neighbours.
    #[inline]
    pub fn step_ok(&self, a: usize, b: usize) -> bool {
        let (za, zb) = (self.z[a], self.z[b]);
        if za == NO || zb == NO || (za - zb).abs() > 1 {
            return false;
        }
        let top = za.max(zb);
        top < self.head[a] && top < self.head[b]
    }

    /// Symmetric time of an allowed step.
    #[inline]
    pub fn sym(&self, a: usize, b: usize) -> u32 {
        if self.z[a] == self.z[b] {
            ONE as u32
        } else {
            S1
        }
    }

    /// Time of an allowed step from `a` to `b`.
    #[inline]
    pub fn time(&self, a: usize, b: usize) -> i64 {
        match self.z[b] - self.z[a] {
            1 => UP,
            -1 => DOWN,
            _ => ONE,
        }
    }

    /// The positions one step from `a`, written to `out`; returns their count.
    #[inline]
    pub fn neighbours(&self, a: usize, out: &mut [u32; 6 * LMAX]) -> usize {
        let p = a % self.n;
        let par = self.parity[p] as usize;
        let mut k = 0;
        for d in 0..6 {
            let qc = (p as isize + self.delta[par][d]) as usize;
            for l in 0..self.layers {
                let b = l * self.n + qc;
                if self.step_ok(a, b) {
                    out[k] = b as u32;
                    k += 1;
                }
            }
        }
        k
    }

    /// Changes the floor of the surface position of map cell `c` by `dz` levels (the terrain
    /// change scenario: raising or lowering the ground of one cell). Returns the bordered cell.
    pub fn change_surface(&mut self, c: usize, dz: i8) -> usize {
        let p = self.bcell(c);
        if self.z[p] != NO {
            self.z[p] += dz;
        }
        p
    }

    /// The number of positions.
    pub fn positions(&self) -> usize {
        self.z.iter().filter(|&&x| x != NO).count()
    }

    /// Bytes of the graph per bordered cell and layer.
    pub fn bytes(&self) -> usize {
        2 * self.z.len() + 5 * self.n
    }
}

/// Reference search: Dijkstra's search over positions with the times of steps (not the
/// symmetric times), no estimate and no limit. Used by the checks of this task, and checked
/// against `path2.rs` on a map without tunnels.
pub struct Reference {
    cost: Vec<i64>,
    mark: Vec<u32>,
    epoch: u32,
    heap: BinaryHeap<Reverse<u64>>,
}

impl Reference {
    pub fn new(g: &LGraph) -> Reference {
        let m = g.layers * g.n;
        Reference { cost: vec![0; m], mark: vec![0; m], epoch: 0, heap: BinaryHeap::new() }
    }

    /// Fastest time from position `s` to position `t`, or None if no route exists.
    pub fn run(&mut self, g: &LGraph, s: usize, t: usize) -> Option<i64> {
        self.epoch += 1;
        let (seen, shut) = (2 * self.epoch, 2 * self.epoch + 1);
        self.heap.clear();
        self.cost[s] = 0;
        self.mark[s] = seen;
        self.heap.push(Reverse(s as u64));
        let mut nb = [0u32; 6 * LMAX];
        while let Some(Reverse(key)) = self.heap.pop() {
            let x = (key & 0xF_FFFF) as usize;
            if self.mark[x] == shut {
                continue;
            }
            self.mark[x] = shut;
            if x == t {
                return Some(self.cost[x]);
            }
            let cx = self.cost[x];
            let k = g.neighbours(x, &mut nb);
            for &y in &nb[..k] {
                let y = y as usize;
                if self.mark[y] == shut {
                    continue;
                }
                let c = cx + g.time(x, y);
                if self.mark[y] != seen || c < self.cost[y] {
                    self.mark[y] = seen;
                    self.cost[y] = c;
                    self.heap.push(Reverse(((c as u64) << 20) | y as u64));
                }
            }
        }
        None
    }
}

/// Area numbers over the whole graph by breadth-first fill (reference for the two-level area
/// numbers). 0 = no position.
pub fn label_all(g: &LGraph) -> Vec<u32> {
    let m = g.layers * g.n;
    let mut area = vec![0u32; m];
    let mut next = 0;
    let mut queue: Vec<u32> = Vec::new();
    let mut nb = [0u32; 6 * LMAX];
    for s in 0..m {
        if g.z[s] == NO || area[s] != 0 {
            continue;
        }
        next += 1;
        area[s] = next;
        queue.clear();
        queue.push(s as u32);
        let mut head = 0;
        while head < queue.len() {
            let x = queue[head] as usize;
            head += 1;
            let k = g.neighbours(x, &mut nb);
            for &y in &nb[..k] {
                if area[y as usize] == 0 {
                    area[y as usize] = next;
                    queue.push(y);
                }
            }
        }
    }
    area
}

/// Checks that `route` is a chain of allowed steps from `s` to `t` and returns the sum of its
/// step times.
pub fn route_time(g: &LGraph, s: usize, t: usize, route: &[u32]) -> Option<i64> {
    if route.first() != Some(&(s as u32)) || route.last() != Some(&(t as u32)) {
        return None;
    }
    let mut nb = [0u32; 6 * LMAX];
    let mut sum = 0;
    for i in 1..route.len() {
        let (a, b) = (route[i - 1] as usize, route[i] as usize);
        let k = g.neighbours(a, &mut nb);
        if !nb[..k].contains(&(b as u32)) {
            return None;
        }
        sum += g.time(a, b);
    }
    Some(sum)
}

/// Adds tunnels at two depths to a copy of the scenario map (task HX-25, method point 6): a
/// shallow tunnel with its floor 3 levels below the ground along every 48th row, and a deep
/// tunnel with its floor 6 levels below the ground along every 48th column, each 150 cells
/// long and 2 levels high, passing under walls. Each end rises one level per cell to the
/// surface. The floor changes by at most one level from cell to cell (the floor below the
/// ground is first taken per cell, then limited to a change of one level against both
/// neighbours, repeated until no floor changes). Where the room of 2 levels would reach the
/// surface the cell is dug open to the sky (a trench). Shallow and deep tunnels cross without a
/// step between them (3 levels apart).
pub fn add_tunnels(w: &mut World) {
    let g = w.grid;
    let len = 150usize;
    let mut lines: Vec<(Vec<usize>, i32)> = Vec::new();
    for i in 0..(g.height / 48) {
        let row = 10 + 48 * i;
        let start = (37 * i) % (g.width - len);
        lines.push(((start..start + len).map(|col| row * g.width + col).collect(), 3));
    }
    for j in 0..(g.width / 48) {
        let col = 22 + 48 * j;
        let start = (53 * j) % (g.height - len);
        lines.push(((start..start + len).map(|row| row * g.width + col).collect(), 6));
    }
    for (cells, depth) in lines {
        let n = cells.len();
        let ground: Vec<i32> = cells.iter().map(|&c| w.ground(c)).collect();
        let mut floor: Vec<i32> =
            (0..n).map(|k| ground[k] - depth.min(k as i32).min((n - 1 - k) as i32)).collect();
        loop {
            let mut moved = false;
            for k in 1..n {
                let f = floor[k].clamp(floor[k - 1] - 1, floor[k - 1] + 1);
                if f != floor[k] {
                    floor[k] = f;
                    moved = true;
                }
            }
            for k in (0..n - 1).rev() {
                let f = floor[k].clamp(floor[k + 1] - 1, floor[k + 1] + 1);
                if f != floor[k] {
                    floor[k] = f;
                    moved = true;
                }
            }
            if !moved {
                break;
            }
        }
        for (k, &c) in cells.iter().enumerate() {
            let f = floor[k];
            let g0 = w.ground(c);
            if f < 1 || f >= g0 {
                continue;
            }
            if f + 2 > g0 - 1 {
                // The room of 2 levels would reach the surface: dig the cell open.
                w.carve(c, f as usize, (g0 - 1) as usize);
            } else {
                w.carve(c, f as usize, (f + 1) as usize);
            }
        }
    }
}
