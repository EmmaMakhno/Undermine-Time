//! Hierarchical route search (HPA*, Botea, Müller and Schaeffer 2004; the paper was not read in
//! this task, the method is stated here in full). The map is divided into blocks of
//! `size` x `size` cells in (column, row). Where steps cross from one block to a neighbouring
//! block, each unbroken run of crossing cells along the border gives one crossing: the middle
//! cell of the run and the cell it steps to. These cells are the nodes of a small graph. Its
//! edges are the crossing steps, and within each block the cost of the cheapest route between
//! every two of its nodes that stays inside the block. A search then runs over that graph,
//! from the cheapest routes from the start to the nodes of its block, to the cheapest routes
//! from the nodes of the goal's block to the goal. The detailed route is filled in block by
//! block with searches that stay inside one block. The same code serves both grids: only the
//! steps of `Walk` differ. A terrain change rebuilds the edges of the blocks it touches.
use crate::grid::Grid;
use crate::path2::{Step, Walk};
use alloc::collections::BinaryHeap;
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Reverse;

const NONE: u32 = u32::MAX;

pub struct Hpa {
    size: usize,
    cluster: Vec<u32>,
    node_of: Vec<u32>,
    node_cell: Vec<u32>,
    /// Edges: (node, cost, start of its stored route in `pool`, length). A crossing step has
    /// no stored route (length 0).
    edges: Vec<Vec<(u32, i64, u32, u32)>>,
    pool: Vec<u32>,
    /// Number of the connected area of each cell inside its own block.
    block_area: Vec<u32>,
    nodes_in: Vec<Vec<u32>>,
    // Work arrays of the local searches (bordered-map size).
    lcost: Vec<i64>,
    lstamp: Vec<u32>,
    lfrom: Vec<u32>,
    lclosed: Vec<u32>,
    lepoch: u32,
    lheap: BinaryHeap<Reverse<u64>>,
    // Work arrays of the graph search (node count).
    gcost: Vec<i64>,
    gstamp: Vec<u32>,
    gclosed: Vec<u32>,
    gfrom: Vec<u32>,
    gepoch: u32,
    pub local_closed: u64,
    pub graph_closed: u64,
    pub route_cells: u64,
}

#[inline]
fn hill(len: i64, dz: i32) -> i64 {
    match dz {
        1 => len * 1618 / 1000,
        -1 => len * 618 / 1000,
        _ => len,
    }
}

impl Hpa {
    pub fn new(w: &Walk, g: &Grid, size: usize) -> Hpa {
        let n = w.ground.len();
        let ncx = g.width.div_ceil(size);
        let mut cluster = vec![NONE; n];
        for c in 0..g.cells() {
            let (col, row) = g.col_row(c);
            cluster[w.index(g, c)] = ((row as usize / size) * ncx + col as usize / size) as u32;
        }
        let clusters = ncx * g.height.div_ceil(size);
        let mut h = Hpa {
            size,
            cluster,
            node_of: vec![NONE; n],
            node_cell: Vec::new(),
            edges: Vec::new(),
            pool: Vec::new(),
            block_area: vec![0; n],
            nodes_in: vec![Vec::new(); clusters],
            lcost: vec![0; n],
            lstamp: vec![0; n],
            lfrom: vec![NONE; n],
            lclosed: vec![0; n],
            lepoch: 0,
            lheap: BinaryHeap::new(),
            gcost: Vec::new(),
            gstamp: Vec::new(),
            gclosed: Vec::new(),
            gfrom: Vec::new(),
            gepoch: 0,
            local_closed: 0,
            graph_closed: 0,
            route_cells: 0,
        };
        h.build(w, g);
        h
    }

    fn node(&mut self, cell: usize) -> u32 {
        if self.node_of[cell] == NONE {
            let id = self.node_cell.len() as u32;
            self.node_of[cell] = id;
            self.node_cell.push(cell as u32);
            self.edges.push(Vec::new());
            self.nodes_in[self.cluster[cell] as usize].push(id);
        }
        self.node_of[cell]
    }

    pub fn node_count(&self) -> usize {
        self.node_cell.len()
    }
    pub fn pool_len(&self) -> usize {
        self.pool.len()
    }

    fn build(&mut self, w: &Walk, g: &Grid) {
        // Areas inside each block, by fill over steps that stay in the block.
        let mut next = 0u32;
        let mut queue: Vec<u32> = Vec::new();
        for c0 in 0..g.cells() {
            let start = w.index(g, c0);
            if w.ground[start] >= 100 || self.block_area[start] != 0 {
                continue;
            }
            next += 1;
            self.block_area[start] = next;
            queue.clear();
            queue.push(start as u32);
            let mut head = 0;
            while head < queue.len() {
                let c = queue[head] as usize;
                head += 1;
                let par = w.parity[c] as usize;
                for st in &w.steps[par] {
                    if let Some(nb) = w.can_step(c, st) {
                        if self.cluster[nb] == self.cluster[c] && self.block_area[nb] == 0 {
                            self.block_area[nb] = next;
                            queue.push(nb as u32);
                        }
                    }
                }
            }
        }
        // Crossings: (from block, to block, area of the cell, area of the next cell, position
        // along the border, cell, next cell, cost). A run of crossings is split where the areas
        // differ, so every area that touches a border gets its own crossing.
        let mut cross: Vec<(u32, u32, u32, u32, i32, u32, u32, i64)> = Vec::new();
        for c in 0..g.cells() {
            let p = w.index(g, c);
            let a = self.cluster[p];
            let (col, row) = g.col_row(c);
            let par = w.parity[p] as usize;
            for s in &w.steps[par] {
                if let Some(nb) = w.can_step(p, s) {
                    let b = self.cluster[nb];
                    if b != a && b != NONE {
                        let ncx = g.width.div_ceil(self.size) as u32;
                        let pos = if a / ncx == b / ncx { row } else { col };
                        let cost = hill(s.len, w.ground[nb] as i32 - w.ground[p] as i32);
                        cross.push((a, b, self.block_area[p], self.block_area[nb], pos, p as u32, nb as u32, cost));
                    }
                }
            }
        }
        cross.sort_unstable();
        let mut i = 0;
        while i < cross.len() {
            let mut j = i + 1;
            while j < cross.len()
                && (cross[j].0, cross[j].1, cross[j].2, cross[j].3) == (cross[i].0, cross[i].1, cross[i].2, cross[i].3)
                && cross[j].4 - cross[j - 1].4 <= 1
            {
                j += 1;
            }
            let m = cross[(i + j - 1) / 2];
            let u = self.node(m.5 as usize);
            let v = self.node(m.6 as usize);
            self.edges[u as usize].push((v, m.7, 0, 0));
            i = j;
        }
        // Edges inside each block.
        for b in 0..self.nodes_in.len() {
            let list = self.nodes_in[b].clone();
            for &u in &list {
                let from = self.node_cell[u as usize] as usize;
                self.local(w, from, b as u32, usize::MAX, false);
                for &v in &list {
                    let vc = self.node_cell[v as usize] as usize;
                    if v != u && self.lclosed[vc] == self.lepoch {
                        let cst = self.lcost[vc];
                        // Store the route from u to v, without u, in order.
                        let at = self.pool.len();
                        let mut c = vc;
                        while c != from {
                            self.pool.push(c as u32);
                            c = self.lfrom[c] as usize;
                        }
                        self.pool[at..].reverse();
                        let len = (self.pool.len() - at) as u32;
                        self.edges[u as usize].push((v, cst, at as u32, len));
                    }
                }
            }
        }
        let n = self.node_cell.len();
        self.gcost = vec![0; n + 1];
        self.gstamp = vec![0; n + 1];
        self.gclosed = vec![0; n + 1];
        self.gfrom = vec![NONE; n + 1];
    }

    /// The step from cell `a` to the neighbouring cell `b`, if it is allowed.
    fn step_between<'a>(w: &'a Walk, a: usize, b: usize) -> Option<&'a Step> {
        let par = w.parity[a] as usize;
        w.steps[par].iter().find(|s| (a as isize + s.delta) as usize == b && w.can_step(a, s).is_some())
    }

    /// Cheapest routes inside block `blk` from cell `from` (forward), or toward cell `from`
    /// (backward: costs of routes from each cell to `from`). Stops early when `stop` is closed.
    /// Results stay in `lcost`/`lclosed` under the current `lepoch`.
    fn local(&mut self, w: &Walk, from: usize, blk: u32, stop: usize, backward: bool) -> Option<i64> {
        self.lepoch += 1;
        let e = self.lepoch;
        self.lheap.clear();
        self.lcost[from] = 0;
        self.lstamp[from] = e;
        self.lheap.push(Reverse(from as u64));
        while let Some(Reverse(key)) = self.lheap.pop() {
            let c = (key & 0xF_FFFF) as usize;
            if self.lclosed[c] == e {
                continue;
            }
            self.lclosed[c] = e;
            self.local_closed += 1;
            if c == stop {
                return Some(self.lcost[c]);
            }
            let cc = self.lcost[c];
            let par = w.parity[c] as usize;
            for s in &w.steps[par] {
                let nb = (c as isize + s.delta) as usize;
                if self.cluster[nb] != blk || self.lclosed[nb] == e {
                    continue;
                }
                let step = if backward {
                    match Self::step_between(w, nb, c) {
                        Some(st) => hill(st.len, w.ground[c] as i32 - w.ground[nb] as i32),
                        None => continue,
                    }
                } else {
                    if w.can_step(c, s).is_none() {
                        continue;
                    }
                    hill(s.len, w.ground[nb] as i32 - w.ground[c] as i32)
                };
                let nc = cc + step;
                if self.lstamp[nb] != e || nc < self.lcost[nb] {
                    self.lstamp[nb] = e;
                    self.lcost[nb] = nc;
                    self.lfrom[nb] = c as u32;
                    self.lheap.push(Reverse(((nc as u64) << 20) | nb as u64));
                }
            }
        }
        None
    }

    /// Searches from map cell `from` to map cell `to`, fills in the detailed route block by
    /// block, and returns its time in fixed point.
    pub fn run(&mut self, w: &Walk, g: &Grid, from: usize, to: usize, node_max: u32, weight: i64) -> Option<i64> {
        let (s, t) = (w.index(g, from), w.index(g, to));
        if w.area[s] != w.area[t] {
            return None;
        }
        let (bs, bt) = (self.cluster[s], self.cluster[t]);
        let mut direct = None;
        if bs == bt {
            direct = self.local(w, s, bs, t, false);
        }
        // Costs from the start to the nodes of its block.
        self.local(w, s, bs, usize::MAX, false);
        let starts: Vec<(u32, i64)> = self.nodes_in[bs as usize]
            .iter()
            .filter(|&&u| self.lclosed[self.node_cell[u as usize] as usize] == self.lepoch)
            .map(|&u| (u, self.lcost[self.node_cell[u as usize] as usize]))
            .collect();
        // Costs from the nodes of the goal's block to the goal.
        self.local(w, t, bt, usize::MAX, true);
        let goal_nodes = self.nodes_in[bt as usize].clone();
        let mut to_goal = vec![-1i64; goal_nodes.len()];
        for (k, &u) in goal_nodes.iter().enumerate() {
            let c = self.node_cell[u as usize] as usize;
            if self.lclosed[c] == self.lepoch {
                to_goal[k] = self.lcost[c];
            }
        }
        // Search over the graph; the goal is the extra node `n`.
        let n = self.node_cell.len();
        let (tq, tr) = (w.q[t] as i32, w.r[t] as i32);
        self.gepoch += 1;
        let e = self.gepoch;
        let mut heap: BinaryHeap<Reverse<(i64, u32)>> = BinaryHeap::new();
        for &(u, c) in &starts {
            let ui = u as usize;
            if self.gstamp[ui] != e || c < self.gcost[ui] {
                self.gstamp[ui] = e;
                self.gcost[ui] = c;
                self.gfrom[ui] = NONE;
                let est = w.estimate(self.node_cell[ui] as usize, tq, tr, weight);
                heap.push(Reverse((c + est, u)));
            }
        }
        let mut closed = 0u32;
        let mut found = None;
        while let Some(Reverse((_, u))) = heap.pop() {
            let ui = u as usize;
            if self.gclosed[ui] == e {
                continue;
            }
            self.gclosed[ui] = e;
            closed += 1;
            if ui == n {
                found = Some(self.gcost[n]);
                break;
            }
            if closed >= node_max {
                break;
            }
            let cu = self.gcost[ui];
            if self.cluster[self.node_cell[ui] as usize] == bt {
                if let Some(k) = goal_nodes.iter().position(|&x| x == u) {
                    if to_goal[k] >= 0 {
                        let c = cu + to_goal[k];
                        if self.gstamp[n] != e || c < self.gcost[n] {
                            self.gstamp[n] = e;
                            self.gcost[n] = c;
                            self.gfrom[n] = u;
                            heap.push(Reverse((c, n as u32)));
                        }
                    }
                }
            }
            for k in 0..self.edges[ui].len() {
                let (v, c, _, _) = self.edges[ui][k];
                let vi = v as usize;
                if self.gclosed[vi] == e {
                    continue;
                }
                let nc = cu + c;
                if self.gstamp[vi] != e || nc < self.gcost[vi] {
                    self.gstamp[vi] = e;
                    self.gcost[vi] = nc;
                    self.gfrom[vi] = u;
                    let est = w.estimate(self.node_cell[vi] as usize, tq, tr, weight);
                    heap.push(Reverse((nc + est, v)));
                }
            }
        }
        self.graph_closed += closed as u64;
        let total = match (found, direct) {
            (Some(a), Some(d)) => {
                if d <= a {
                    return Some(d);
                }
                a
            }
            (None, Some(d)) => return Some(d),
            (Some(a), None) => a,
            (None, None) => return None,
        };
        // Fill in the detailed route: the route from the start to the first node and from the
        // last node to the goal by searches inside their blocks; between nodes, the stored
        // routes of the edges are copied.
        let mut chain = Vec::new();
        let mut u = self.gfrom[n];
        while u != NONE {
            chain.push(u);
            u = self.gfrom[u as usize];
        }
        chain.reverse();
        let mut route: Vec<u32> = Vec::new();
        let first = self.node_cell[chain[0] as usize] as usize;
        let last = self.node_cell[*chain.last().unwrap() as usize] as usize;
        let mut refined = 0i64;
        if first != s {
            refined += self.local(w, s, bs, first, false).expect("route to the first node");
            let mut c = first;
            let at = route.len();
            while c != s {
                route.push(c as u32);
                c = self.lfrom[c] as usize;
            }
            route[at..].reverse();
        }
        for k in 1..chain.len() {
            let (a, b) = (chain[k - 1] as usize, chain[k]);
            // The cheapest stored edge from a to b.
            let mut best: Option<(i64, u32, u32)> = None;
            for &(v, c, at, len) in &self.edges[a] {
                if v == b && best.map_or(true, |x| c < x.0) {
                    best = Some((c, at, len));
                }
            }
            let (c, at, len) = best.expect("edge of the chain");
            refined += c;
            if len == 0 {
                route.push(self.node_cell[b as usize]);
            } else {
                route.extend_from_slice(&self.pool[at as usize..(at + len) as usize]);
            }
        }
        if last != t {
            refined += self.local(w, last, bt, t, false).expect("route from the last node");
            let mut c = t;
            let at = route.len();
            while c != last {
                route.push(c as u32);
                c = self.lfrom[c] as usize;
            }
            route[at..].reverse();
        }
        self.route_cells += route.len() as u64;
        debug_assert_eq!(refined, total);
        Some(refined)
    }
}
