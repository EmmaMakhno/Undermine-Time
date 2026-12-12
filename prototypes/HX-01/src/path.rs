//! Route search: A* over the surface cells (GDD §10.5, `spec/U2-movement.md` U-MOVE.026 and
//! U-MOVE.027 in simplified form). A step may rise or fall by at most 1 level; a difference of
//! 2 levels or more is a cliff. Uphill a step takes 1.618 times its flat time and downhill
//! 0.618 times (the hill factors of §10.5, as whole thousandths). A square diagonal step needs
//! both side cells it passes between to be walkable within the step limit (U-MOVE.003 (d)).
//! The estimate is the grid distance times `unit.route.estimate_weight_percent`. The search
//! closes at most `unit.route.node_max` cells. The open list is a binary heap ordered by
//! (estimate total, cost, cell), so ties break the same way in every run.
use crate::grid::Grid;
use crate::terrain::World;
use alloc::collections::BinaryHeap;
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Reverse;

pub struct Search {
    cost: Vec<i64>,
    stamp: Vec<u32>,
    closed: Vec<u32>,
    epoch: u32,
    heap: BinaryHeap<Reverse<(i64, i64, u32)>>,
    pub closed_total: u64,
}

pub struct Found {
    pub reached: bool,
    pub cost: i64,
}

impl Search {
    pub fn new(cells: usize) -> Search {
        Search {
            cost: vec![0; cells],
            stamp: vec![0; cells],
            closed: vec![0; cells],
            epoch: 0,
            heap: BinaryHeap::new(),
            closed_total: 0,
        }
    }
    pub fn bytes_per_cell() -> usize {
        8 + 4 + 4
    }

    #[inline]
    fn walkable(w: &World, a: usize, b: usize) -> bool {
        w.blocked[b] == 0 && (w.ground(a) - w.ground(b)).abs() <= 1
    }

    pub fn run(&mut self, w: &World, from: usize, to: usize, node_max: u32, weight: i64) -> Found {
        let g: &Grid = &w.grid;
        self.epoch += 1;
        let e = self.epoch;
        self.heap.clear();
        self.cost[from] = 0;
        self.stamp[from] = e;
        self.heap.push(Reverse((g.distance(from, to) * weight / 100, 0, from as u32)));
        let mut closed = 0u32;
        let mut steps = [(0usize, 0i64, 0usize, 0usize); 8];
        while let Some(Reverse((_, c_cost, c))) = self.heap.pop() {
            let c = c as usize;
            if self.closed[c] == e {
                continue;
            }
            self.closed[c] = e;
            closed += 1;
            if c == to {
                self.closed_total += closed as u64;
                return Found { reached: true, cost: c_cost };
            }
            if closed >= node_max {
                break;
            }
            let k = g.steps(c, &mut steps);
            for &(n, len, s1, s2) in &steps[..k] {
                if self.closed[n] == e || !Self::walkable(w, c, n) {
                    continue;
                }
                if s1 != usize::MAX && !(Self::walkable(w, c, s1) && Self::walkable(w, c, s2)) {
                    continue;
                }
                let dz = w.ground(n) - w.ground(c);
                let step = match dz {
                    1 => len * 1618 / 1000,
                    -1 => len * 618 / 1000,
                    _ => len,
                };
                let nc = c_cost + step;
                if self.stamp[n] != e || nc < self.cost[n] {
                    self.stamp[n] = e;
                    self.cost[n] = nc;
                    let est = g.distance(n, to) * weight / 100;
                    self.heap.push(Reverse((nc + est, nc, n as u32)));
                }
            }
        }
        self.closed_total += closed as u64;
        Found { reached: false, cost: 0 }
    }
}
